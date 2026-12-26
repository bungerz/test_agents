//! Things: getting what they are made of, making them, and trying what nobody told them.

use crate::home::*;
use crate::mind::*;
use crate::works;
use crate::world::{Shared, Square};
use nature::acts::{Act, Outcome, Try, Why, ACTS};
use nature::life::How;
use nature::luck::Luck;
use nature::senses::*;
use nature::things::*;
use serde::{Deserialize, Serialize};

/// What lies about and grows in a square, and how it is come by.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Raw {
    Wood,
    /// hours to pick up 1 kg of what lies about; loose earth or rock; which deposit
    Stone { pick: f32, loose: bool, at: u8 },
    /// hours for 1 kg with a good blade
    Plant(f32, bool),
    /// comes with hunting (which kind of leftover)
    Game(u8),
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Place {
    pub raws: Vec<(DesignId, Raw)>,
    pub power: Power,
    pub code: u8,
    /// layers of clothing a naked body lacks in each season
    pub cold: [f32; 4],
    pub rain: f32,
    pub water: bool,
    pub made: i32,
    /// looks of things that homes here have, and which share of the homes has them
    pub common: Vec<(DesignId, f32)>,
}
pub const GAME: [&str; 5] = ["hide", "bone", "sinew", "horn", "fat"];
pub const NEVER: f32 = 1e9;

pub fn place(s: &Shared, sq: &Square, i: usize) -> Place {
    let (n, land, k) = (&s.nature, &s.land, &s.kinds);
    let mut raws = vec![];
    let q = &land.sq[i];
    let bulk = |name: &str| n.t.find(&Shape::Piece { stuff: n.m.id(name), form: Form::Bulk, size: 0, sharp: 0, worked: 0, fine: 0 }).unwrap();
    let fit = |p: usize| sq.life.plant_fit[p];
    for (name, trees) in [("hard wood", ["oak", "hazel", "linden and willow"].as_slice()), ("soft wood", ["pine"].as_slice())] {
        let f: f32 = trees.iter().map(|t| fit(k.plants.iter().position(|p| p.name == *t).unwrap())).sum();
        if f > 0.03 && sq.life.wood_full[0] > 0.0 {
            raws.push((bulk(name), Raw::Wood));
        }
    }
    for (j, d) in sq.stones.iter().enumerate() {
        if d.top + d.deep > 1.0 {
            let st = n.m.raw[d.raw as usize].stuff;
            let b = n.t.find(&Shape::Piece { stuff: st, form: Form::Bulk, size: 0, sharp: 0, worked: 0, fine: 0 }).unwrap();
            raws.push((b, Raw::Stone { pick: 0.02 + 3000.0 / d.top.max(1.0), loose: n.m.get(st).p.loose > 0.5, at: j as u8 }));
        }
    }
    for p in &k.parts {
        let f = fit(p.plant as usize);
        if k.food(p.stuff).cooked <= 0.0 && f * p.per_km2 > 5.0 {
            let b = n.t.find(&Shape::Piece { stuff: p.stuff, form: Form::Bulk, size: 0, sharp: 0, worked: 0, fine: 0 }).unwrap();
            raws.push((b, Raw::Plant(1.0 / (p.hand * f.powf(0.6).max(0.05) * 1.2), matches!(p.by, How::Chop))));
        }
    }
    for (g, name) in GAME.iter().enumerate() {
        raws.push((bulk(name), Raw::Game(g as u8)));
    }
    let (water, wind) = land.flows(i);
    let power = Power { water, wind, beasts: 0.0, fire: 0.05 };
    let cold = std::array::from_fn(|q| (0..3).map(|m| ((19.0 - land.warmth(i, q * 3 + m)) / 11.0).clamp(0.0, 4.0)).sum::<f32>() / 3.0);
    Place { raws, power, code: power.code(), cold, rain: q.rain, water: q.river > 0.4 || q.coast, made: s.now, common: vec![] }
}

/// What this thing gives in this use, here.
pub fn yields_here(s: &Shared, p: &Place, h: &Home, d: DesignId, u: usize) -> f32 {
    let t = s.nature.t.get(d);
    if u < TASKS {
        let power = Power { beasts: h.herd.iter().filter(|b| s.kinds.beasts[b.kind as usize].pull >= 1.0).map(|b| b.n * (0.3 + 0.7 * b.tame)).sum::<f32>().floor(), ..p.power };
        if driven(&t.can, &power) {
            return speeds(&t.can, &power, true)[u];
        }
    }
    yields(&s.nature.m, t.shape, &t.can, &t.speed, u)
}

/// After something changed: which of their things they know to be good for what, and how they prepare their food.
pub fn refresh(s: &Shared, p: &Place, h: &mut Home) {
    h.stale = false;
    for u in 0..USES {
        h.speed[u] = if u < TASKS { HANDS[u] } else { 0.0 };
        h.best[u] = NONE;
    }
    for i in 0..h.know.len() {
        if let Way::Use(u, d) = h.know[i].way {
            if taken(s, h, u, d) { continue; }
            if h.has(d) {
                let y = yields_here(s, p, h, d, u as usize);
                if y > h.speed[u as usize] { h.speed[u as usize] = y; h.best[u as usize] = d; }
            }
        }
    }
    // The best clothes go round first.
    let mut lack = h.who.len() as f32;
    let clothes: Vec<DesignId> = h.know.iter().filter_map(|k| match k.way { Way::Use(u, d) if u == WEAR as u8 && !taken(s, h, u, d) => Some(d), _ => None }).collect();
    let mut w: Vec<(f32, f32)> = h.items.iter().filter(|i| clothes.contains(&i.d)).map(|i| { let t = s.nature.t.get(i.d); (yields(&s.nature.m, t.shape, &t.can, &t.speed, WEAR), i.n) }).collect();
    w.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    h.worn = 0.0;
    for (y, c) in w { let c = c.min(lack); h.worn += y * c / h.who.len().max(1) as f32; lack -= c; }
    if s.opts.please && s.opts.cut.uses >> PLEASE & 1 == 0 {
        // All that is pleasant to look at, taken together.
        let mut sum = 0.0;
        for it in &h.items { sum += charm(s, p, h, it.d); }
        h.speed[PLEASE] = sum;
    }
    // Food as it is, or in the best way they know. An hour is worth about what an hour of looking for food brings.
    let v = h.margin.max(300.0) * 0.7;
    for f in 0..s.foods.len() {
        h.kcal[f] = s.raw[f];
        h.prep[f] = s.free[f];
    }
    for i in 0..h.know.len() {
        if let Way::Prep(f, bits) = h.know[i].way {
            if let Some((kcal, t)) = prepared(s, p, h, f as usize, bits) {
                let f = f as usize;
                if kcal - t * v > h.kcal[f] - h.prep[f] * v { h.kcal[f] = kcal; h.prep[f] = t; }
            }
        }
    }
}
/// Is this use of it taken away from everybody (see `Cut`)?
fn taken(s: &Shared, h: &Home, u: u8, d: DesignId) -> bool { s.opts.cut.uses >> u & 1 == 1 || s.opts.cut.acts > 0 && made_by(s, h, d, s.opts.cut.acts) }
/// Whoever does not know how it is made got it from somebody who made it in one of the ways there are.
fn made_by(s: &Shared, h: &Home, d: DesignId, acts: u32) -> bool {
    let mut ways = h.know.iter().filter_map(|k| match k.way { Way::Make(t) if k.gives == d => Some(1u32 << t.act as u32), _ => None }).peekable();
    if ways.peek().is_some() { return ways.any(|a| acts & a > 0); }
    let all = s.nature.acts_for(d);
    all > 0 && all & !acts == 0
}
/// kcal from 1 kg treated so, and the hours it takes. None: cannot be done with what they have.
pub fn prepared(s: &Shared, p: &Place, h: &Home, f: usize, bits: u8) -> Option<(f32, f32)> {
    let x = s.kinds.food(s.foods[f]);
    let mut t = x.free;
    if bits & 2 > 0 {
        let g = h.speed[Task::Grind as usize].max(h.speed[Task::Pound as usize] * 0.6);
        t += 1.0 / g.max(0.02);
    }
    let pot = h.speed[COOK] >= 0.5;
    if bits & 4 > 0 {
        if !p.water && !pot { return None; }
        t += 0.12;
    }
    if bits & 1 > 0 {
        // Small dry seeds fall through a fire: they need a pot, or are pounded and baked on a hot stone.
        let small = !x.meat && x.cooked > 2.0 * x.raw;
        if small && !pot && bits & 2 == 0 { return None; }
        t += 0.06 + 0.4 / h.speed[Task::Chop as usize].max(4.0);
    }
    Some((s.kinds.kcal(s.foods[f], bits & 1 > 0, bits & 2 > 0, bits & 4 > 0), t))
}

/// What is common lies close; for rare stones one walks and digs longer. A deep pit shortens that.
fn down(deep: f32, pit: f32) -> f32 { (1.0 + 2e7 / deep.max(1e4) * (1.0 - 0.9 * pit)).min(30.0) * (1.0 - 0.5 * pit) }
/// Hours for 1 kg of something that lies or grows here.
pub fn raw_hours(s: &Shared, sq: &Square, h: &Home, r: &Raw) -> f32 {
    let sp = &h.speed;
    let carry = 0.8 / sp[Task::Haul as usize].max(16.0) * (1.0 - 0.5 * sq.done[works::PATH]);
    match *r {
        Raw::Wood => 1.0 / sp[Task::Chop as usize].max(1.0) * (sq.life.wood_full[0] / sq.life.wood[0].max(1.0)).min(8.0).sqrt() + carry,
        Raw::Stone { pick, loose, at } => {
            let deep = sq.stones[at as usize].deep;
            let dig = if deep < 1.0 { NEVER } else if loose { 1.0 / (sp[Task::Dig as usize] * 1500.0) } else { 1.0 / sp[Task::Mine as usize].max(1e-6) };
            // What is common lies close; for rare stones one walks and digs longer.
            pick.min(dig * down(deep, sq.done[works::PIT])) + carry + 0.02
        }
        Raw::Plant(x, chop) => x * if chop { 1.5 / (0.5 + (sp[Task::Chop as usize] / 20.0).min(2.5)) } else { 1.5 / (0.3 + 0.9 * sp[Task::CutSoft as usize].min(2.5)) } + carry,
        Raw::Game(g) => if h.game[g as usize] > 0.05 { 0.05 + 0.03 / sp[Task::CutSoft as usize].max(0.1) } else { let _ = s; NEVER },
    }
}

/// Hours it takes them here to come by one of these (1 kg if it is loose matter), everything counted, if they know how.
pub fn cost(s: &Shared, sq: &Square, h: &Home, d: DesignId, deep: u8, take: Option<&mut Vec<(DesignId, f32)>>) -> f32 {
    cost2(s, sq, h, d, 1.0, deep, take, &mut vec![])
}
/// The same for one of `many` that are made in one go.
pub fn cost_of_many(s: &Shared, sq: &Square, h: &Home, d: DesignId, many: f32, take: Option<&mut Vec<(DesignId, f32)>>) -> f32 {
    cost2(s, sq, h, d, many.max(1.0), 6, take, &mut vec![])
}
/// `seen`: what was worked out already, so that a tool that goes into ten things is not thought through ten times.
pub type Seen = Vec<(DesignId, f32)>;
pub fn cost2(s: &Shared, sq: &Square, h: &Home, d: DesignId, many: f32, deep: u8, mut take: Option<&mut Vec<(DesignId, f32)>>, seen: &mut Seen) -> f32 {
    if take.is_none() {
        if let Some(x) = seen.iter().find(|x| x.0 == d) { return x.1; }
    }
    if let Some((_, r)) = sq.place.raws.iter().find(|r| r.0 == d) {
        if let Some(t) = take.as_mut() { t.push((d, 1.0)); }
        return raw_hours(s, sq, h, r);
    }
    if deep == 0 { return NEVER; }
    let mut best = NEVER;
    for k in &h.know {
        if k.gives != d { continue; }
        let Way::Make(t) = k.way else { continue };
        let Some(Ok(o)) = s.nature.known(&t) else { continue };
        let mut mine = vec![];
        // Nobody makes a thing out of itself.
        if take.is_none() { seen.push((d, NEVER)); }
        let gives: f32 = s.nature.outcome(o).made.iter().filter(|m| m.0 == d).map(|m| m.1).sum();
        let c = try_cost2(s, sq, h, &t, k.hours, s.nature.outcome(o), many / gives.max(0.01), deep - 1, take.is_some().then_some(&mut mine), seen);
        if take.is_none() { if let Some(i) = seen.iter().rposition(|x| x.0 == d) { seen.swap_remove(i); } }
        let out: f32 = s.nature.outcome(o).made.iter().filter(|m| m.0 == d).map(|m| m.1).sum();
        if out > 0.0 && c / out < best {
            best = c / out;
            if let Some(t) = take.as_mut() {
                t.clear();
                t.extend(mine.iter().map(|x| (x.0, x.1 / out)));
            }
        }
    }
    if take.is_none() { seen.push((d, best)); }
    best
}
pub fn try_cost(s: &Shared, sq: &Square, h: &Home, t: &Try, o: &Outcome, deep: u8, take: Option<&mut Vec<(DesignId, f32)>>) -> f32 {
    try_cost2(s, sq, h, t, h.knows(&Way::Make(*t)).map_or(0.0, |i| h.know[i].hours), o, 1.0, deep, take, &mut vec![])
}
/// `many`: how often it is done in one go.
fn try_cost2(s: &Shared, sq: &Square, h: &Home, t: &Try, own: f32, o: &Outcome, many: f32, deep: u8, mut take: Option<&mut Vec<(DesignId, f32)>>, seen: &mut Seen) -> f32 {
    let whole = s.opts.whole;
    let mut hours = o.hours / skill(s, h, t.act, own);
    // A fire has to be looked after, however little is in it, and an oven has to get hot even if it is nearly empty.
    let mut fire = 1.0;
    if whole && t.act == Act::Heat && o.batch > 1.0 {
        let fires = (many / o.batch).ceil().max(1.0) * o.batch / many.max(0.01);
        hours = (0.05 + (o.hours - 0.05).max(0.0) * fires) / skill(s, h, t.act, own);
        if t.with != NONE { fire = 0.6 + 0.4 * fires; }
    }
    let mut one = |d: DesignId, n: f32, take: &mut Option<&mut Vec<(DesignId, f32)>>| {
        let mut v = vec![];
        let c = cost2(s, sq, h, d, (n * many).max(0.01), deep, take.is_some().then_some(&mut v), seen);
        if let Some(x) = take.as_mut() { x.extend(v.iter().map(|y| (y.0, y.1 * n))); }
        c * n
    };
    for &(d, n) in &o.uses {
        hours += one(d, if d == t.fuel { n * fire } else { n }, &mut take);
        if hours >= NEVER { return NEVER; }
    }
    for &(d, w) in &o.wears {
        if d == NONE { continue; }
        if whole && !h.has(d) {
            // The tool has to be there, all of it. It stays with them.
            let n = (w / s.nature.t.get(d).can.life.max(1.0)).max(1.0 / many.max(0.01));
            hours += one(d, n, &mut take);
            if hours >= NEVER { return NEVER; }
            if let Some(x) = take.as_mut() { x.push((d, -n)); }
            continue;
        }
        // They have to have the tool. What is worn off has to be made again.
        let worn = (w / s.nature.t.get(d).can.life.max(1.0)).min(1.0);
        hours += if h.has(d) { if worn > 0.02 { (one(d, worn, &mut None)).min(worn * 20.0) } else { 0.0 } } else { one(d, worn.max(0.2), &mut None) };
        if hours >= NEVER { return NEVER; }
    }
    if !whole && t.act == Act::Heat && t.with != NONE && !h.has(t.with) {
        hours += one(t.with, 0.1, &mut None);
    }
    hours
}
/// What they think it takes to come by this, going by what it took last time.
pub fn about(s: &Shared, sq: &Square, h: &Home, d: DesignId) -> f32 {
    if d == NONE { return 0.0; }
    if s.nature.t.is_bulk(d) {
        if let Some((_, r)) = sq.place.raws.iter().find(|r| r.0 == d) { return raw_hours(s, sq, h, r); }
    }
    h.know.iter().find(|k| k.gives == d).map_or(NEVER, |k| k.v[0])
}
/// They remember what it took, or that it could not be done here.
fn remember_cost(h: &mut Home, d: DesignId, c: f32) {
    for k in h.know.iter_mut().filter(|k| k.gives == d) {
        k.v[0] = if c >= NEVER { (k.v[0] * 1.5 + 30.0).min(2000.0) } else { c };
    }
}
/// Practised hands are up to twice as fast.
pub fn practised(hours: f32) -> f32 {
    1.0 + 1.0 * (1.0 - (-hours / 1500.0).exp())
}
/// Practice never quite ends: ten times as much of it makes hands twice as fast, as was measured for many kinds of handwork (an exponent of about 0.3).
/// A home that makes a little of everything has about as much as before (some 1,000 hours: 1.6 times), whoever begins is slow.
pub fn mastery(hours: f32) -> f32 { 0.4 * (1.0 + hours / 10.0).powf(0.3) }
/// How much of the practice in other things of the same kind of work helps with this one.
pub const ALIKE: f32 = 0.1;
/// `own`: hours they have spent on just this.
fn skill(s: &Shared, h: &Home, a: Act, own: f32) -> f32 {
    let x = h.skill[work_of(a)];
    if s.opts.hands { return mastery(own + ALIKE * x); }
    if s.opts.whole { mastery(x) } else { practised(x) }
}
/// Which kind of work an act mostly is.
fn work_of(a: Act) -> usize {
    (match a {
        Act::Strike | Act::Rub => Task::Peck, Act::Cut => Task::Carve, Act::Press => Task::Wheel, Act::Hammer | Act::Pour => Task::Pound,
        Act::Twist => Task::Spin, Act::Cross => Task::Weave, Act::Join | Act::Lay | Act::Enclose => Task::Carve, _ => Task::Air,
    }) as usize
}
/// How many of `n` they can make with the hides, bones and sinews that are left.
fn enough_for(sq: &Square, h: &Home, take: &[(DesignId, f32)], n: f32) -> f32 {
    let mut need = [0.0f32; GAME.len()];
    for &(d, kg) in take { if kg > 0.0 { if let Some(&(_, Raw::Game(g))) = sq.place.raws.iter().find(|r| r.0 == d) { need[g as usize] += kg; } } }
    need.iter().zip(&h.game).filter(|x| *x.0 > 0.0).map(|(need, have)| (have / need).floor()).fold(n, f32::min)
}
/// The raw matter that was used up is gone from the land.
pub fn use_up(sq: &mut Square, h: &mut Home, take: &[(DesignId, f32)], n: f32) {
    for &(d, kg) in take {
        // A tool that had to be made for it is theirs now.
        if kg < 0.0 { if !h.has(d) { h.add_item(d, 1.0); } continue; }
        if let Some(&(_, r)) = sq.place.raws.iter().find(|r| r.0 == d) {
            let kg = kg * n;
            match r {
                Raw::Wood => sq.life.wood[0] = (sq.life.wood[0] - kg).max(0.0),
                Raw::Stone { at, loose, .. } => {
                    let pit = sq.done[works::PIT];
                    let x = &mut sq.stones[at as usize];
                    let top = kg.min(x.top);
                    if pit > 0.0 && !loose { h.social.thanks[works::PIT] += ((kg - top) / h.speed[Task::Mine as usize].max(1e-3) * (down(x.deep, 0.0) - down(x.deep, pit))).min(300.0); }
                    x.top -= top;
                    x.deep = (x.deep - (kg - top)).max(0.0);
                }
                Raw::Game(g) => h.game[g as usize] = (h.game[g as usize] - kg).max(0.0),
                Raw::Plant(..) => {}
            }
        }
    }
}

/// What somebody would do in a season for the first pretty thing, in hours: set once so that people spend about as much of their
/// work on making things as in small societies of today (19%, Bhui and others 2019), and not changed afterwards.
pub const DULL: f32 = 40.0;
/// After about so many seasons a pretty thing is just there.
pub const WEARS_OFF: f32 = 8.0;
/// How much this thing pleases them now: what shines draws the eye, new things more than old ones, and what others do not have.
pub fn charm(s: &Shared, p: &Place, h: &Home, d: DesignId) -> f32 {
    let t = s.nature.t.get(d);
    let look = s.nature.t.look(d);
    let new = 1.0 - h.used_to.iter().find(|x| x.0 == look).map_or(0.0, |x| x.1);
    let rare = 1.0 - p.common.binary_search_by_key(&look, |x| x.0).map_or(0.0, |i| p.common[i].1);
    yields(&s.nature.m, t.shape, &t.can, &t.speed, PLEASE) * new * rare
}
/// How much more they would count for with the others here, in hours a season, if the others felt so much more for them. It is
/// measured against what an ordinary home here is worth to the others: where all are looked up to, nobody is. As large a wish as
/// the one for pretty things. Whoever lives alone has nobody to count for.
pub fn counts(h: &Home, now: i32, more: f32) -> f32 {
    let [up, others] = h.up;
    if others < 0.0 { return 0.0; }
    let f = |x: f32| x / (x.abs() + others + 20.0);
    DULL * h.mouths(now) * (f(up + more) - f(up))
}
/// What the others would think of them for having this. They ask themselves: would I be glad of it (hours a season), and who here has
/// none? About every other season somebody comes by, and what people feel fades over some 25 seasons.
pub fn shown(s: &Shared, common: &[(DesignId, f32)], h: &Home, d: DesignId, good: f32) -> f32 {
    if !s.opts.regard || good <= 0.0 { return 0.0; }
    let look = s.nature.t.look(d);
    let rare = 1.0 - common.binary_search_by_key(&look, |x| x.0).map_or(0.0, |i| common[i].1);
    counts(h, s.now, (0.1 * good).min(5.0) * 0.43 * 25.0 * rare)
}
/// The thing in the other's home they would be most glad of, in hours a season.
pub fn glad(s: &Shared, h: &Home, o: &Home) -> f32 {
    let (mut best, mut on) = (0.0f32, None);
    for k in &o.know {
        let Way::Use(u, d) = k.way else { continue };
        let u = u as usize;
        if u > COOK && u != PLEASE || !o.has(d) || h.has(d) { continue; }
        let y = k.v[0];
        best = best.max(if u < TASKS { h.work[u] * (1.0 - h.speed[u] / y.max(h.speed[u]).max(0.01)) } else { h.easier2(s, u, d, y, &mut on) });
    }
    best
}
/// What is seen every day is no longer seen. What was gone for years is nearly new again.
pub fn get_used_to(s: &Shared, h: &mut Home) {
    let have: Vec<DesignId> = h.items.iter().map(|i| s.nature.t.look(i.d)).collect();
    for x in &mut h.used_to { if have.contains(&x.0) { x.1 += (1.0 - x.1) / WEARS_OFF; } else { x.1 *= 0.95; } }
    h.used_to.retain(|x| x.1 > 0.05);
    for l in have { if !h.used_to.iter().any(|x| x.0 == l) { h.used_to.push((l, 1.0 / WEARS_OFF)); } }
    h.stale = true;
}
/// Which looks how many of the homes here have. One's own does not count: a home alone has nothing in common with anybody.
pub fn common(s: &Shared, homes: &[Home]) -> Vec<(DesignId, f32)> {
    let mut v: Vec<DesignId> = vec![];
    for h in homes { let mut x: Vec<DesignId> = h.items.iter().map(|i| s.nature.t.look(i.d)).collect(); x.sort_unstable(); x.dedup(); v.extend(x); }
    v.sort_unstable();
    let n = (homes.len() as f32 - 1.0).max(1.0);
    v.chunk_by(|a, b| a == b).map(|x| (x[0], ((x.len() as f32 - 1.0) / n).min(1.0))).collect()
}

/// How much trouble it is, in hours a season, to be without anything for this use. These are troubles of the body.
/// `y`: how much they would have.
pub fn trouble(s: &Shared, h: &Home, u: usize, y: f32) -> f32 {
    let m = h.mouths(s.now).max(0.5);
    let [year, worst, rain] = h.sky;
    match u {
        WEAR => m * (15.0 * worst + 36.0 * year) * (1.0 - (y / (1.6 * (0.2 + worst))).min(1.0)),
        ROOF => m * (9.0 + 15.0 * (rain / 800.0).min(2.0) + 12.0 * worst) * (1.0 - (y / (4.0 * m)).min(1.0)),
        // What spoils has to be found again.
        KEEP => (h.spoilt / h.margin.max(300.0)).min(200.0) * (1.0 - (y / (150.0 * m)).min(1.0)),
        COOK => m * 6.0 * (1.0 - (y / (2.0 * m)).min(1.0)),
        // Nothing pleasant about them: each further thing helps a little less, and there is no point at which it is enough.
        PLEASE => if s.opts.please { m * DULL / (1.0 + y) } else { 0.0 },
        _ => 0.0,
    }
}
impl Home {
    /// Hours of trouble one more thing of this kind would spare them in a season, if it is as good as they are told.
    pub fn easier(&self, s: &Shared, u: usize, d: DesignId, y: f32) -> f32 { self.easier2(s, u, d, y, &mut None) }
    /// `on`: how many of them there are to clothe and how many clothes they have, once it is worked out.
    pub fn easier2(&self, s: &Shared, u: usize, d: DesignId, y: f32, on: &mut Option<(f32, f32)>) -> f32 {
        if u == PLEASE {
            if self.has(d) || !s.opts.please { return 0.0; }
            // They see it in the other's hands: it is new to them unless they are used to such things.
            let new = 1.0 - self.used_to.iter().find(|x| x.0 == s.nature.t.look(d)).map_or(0.0, |x| x.1);
            return 0.5 * (trouble(s, self, u, self.speed[u]) - trouble(s, self, u, self.speed[u] + y * new));
        }
        let (now, then) = if u == WEAR {
            // It goes to whoever has nothing on, or takes the place of something thinner.
            let (heads, have) = *on.get_or_insert_with(|| {
                let clothes: Vec<DesignId> = self.know.iter().filter_map(|k| match k.way { Way::Use(u, d) if u == WEAR as u8 => Some(d), _ => None }).collect();
                (enough(self, s.now, WEAR).max(1.0), self.items.iter().filter(|i| clothes.contains(&i.d)).map(|i| i.n).sum())
            });
            (self.worn, self.worn + if have < heads { y } else { (y - self.worn).max(0.0) } / heads)
        } else {
            if self.has(d) { return 0.0; }
            (self.speed[u], y.max(self.speed[u]))
        };
        trouble(s, self, u, now) - trouble(s, self, u, then)
    }
}
/// How many of these they have use for at once.
pub fn enough(h: &Home, now: i32, u: usize) -> f32 {
    if u == WEAR { h.who.iter().filter(|p| p.age(now) > 1.0).count() as f32 } else { 1.0 }
}

/// Things wear out. What broke and was worth its trouble is made again; so is anything better they know of.
pub fn make_things(s: &Shared, sq: &mut Square, h: &mut Home, left: &mut f32) {
    let mut broke = false;
    for it in &mut h.items {
        let c = &s.nature.t.get(it.d).can;
        let hours: f32 = bits(s.nature.t.helps(it.d)).filter(|&t| s.nature.t.get(it.d).speed[t] >= h.speed[t] * 0.99).map(|t| h.work[t]).fold(0.0, f32::max);
        it.left -= 3.0 / s.nature.t.months(it.d).max(3.0) + hours / (c.life.max(5.0) * it.n);
        if it.left <= 0.0 { broke = true; }
    }
    if broke {
        h.items.retain_mut(|i| { if i.left <= 0.0 { i.n -= 1.0; i.left = 1.0; } i.n >= 0.5 });
        h.stale = true;
    }
    // Who waited for a season in vain counts on it less.
    for g in &mut h.social.gets { if g.waits > 0 && g.waits < s.now { g.sure *= 0.5; g.waits = 0; } }
    if h.stale { refresh(s, &sq.place, h); }
    // For each use: is there something they know that would be better by more than it costs?
    let mut short: Vec<DesignId> = vec![];
    for _ in 0..3 {
        let mut best: Option<(f32, DesignId, usize, f32)> = None;
        let plenty: [f32; USES] = std::array::from_fn(|u| enough(h, s.now, u));
        for k in &h.know {
            let Way::Use(u, d) = k.way else { continue };
            let u = u as usize;
            let y = k.v[0];
            if u == PLEASE && !s.opts.please { continue; }
            if y <= h.speed[u] * 1.03 && u != WEAR && u != PLEASE || short.contains(&d) { continue; }
            if u < TASKS && h.work[u] * (1.0 - h.speed[u] / y) + h.wish[u] * (y / (h.speed[u] + y) - 0.45) <= 0.5 { continue; }
            let have = h.items.iter().find(|i| i.d == d).map_or(0.0, |i| i.n);
            let most = plenty[u];
            if have >= most || have > 0.0 && u < TASKS { continue; }
            let (gain, count) = if u < TASKS {
                (h.work[u] * (1.0 - h.speed[u] / y) + h.wish[u] * (y / (h.speed[u] + y) - 0.45), 1.0)
            } else if u <= COOK {
                (trouble(s, h, u, h.speed[u] * if u == WEAR { have / most } else { 1.0 }) - trouble(s, h, u, y), (most - have).max(1.0))
            } else if u == PLEASE {
                // It wears off: over the years about half of what it is at first.
                let c = charm(s, &sq.place, h, d);
                (0.5 * (trouble(s, h, u, h.speed[u]) - trouble(s, h, u, h.speed[u] + c)), 1.0)
            } else {
                (h.wish[u] * 0.2, 1.0)
            };
            let gain = gain + if s.opts.regard && have < 0.5 { shown(s, &sq.place.common, h, d, gain) } else { 0.0 };
            if gain <= 0.5 { continue; }
            let c = about(s, sq, h, d) * count;
            let t = s.nature.t.get(d);
            let lasts = (s.nature.t.months(d) / 3.0).min(if u < TASKS { t.can.life / h.work[u].max(1.0) } else if u == PLEASE { WEARS_OFF } else { 40.0 }).clamp(0.3, 16.0);
            let worth = gain * lasts - c;
            if worth > 0.0 && c < *left && best.map_or(true, |b| worth > b.0) {
                best = Some((worth, d, u, count));
            }
        }
        let Some((worth, d, u, count)) = best else { break };
        let one = {
            let one = cost_of_many(s, sq, h, d, count, None);
            let thought = about(s, sq, h, d) * count;
            remember_cost(h, d, one);
            // It takes more than they thought: not now.
            if one >= NEVER || one * count > thought + worth || one * count > *left { continue; }
            one
        };
        // Somebody else may let them have it for less: then they wait and ask.
        if let Some(g) = h.social.gets.iter_mut().find(|g| g.d == d) {
            if g.hours < 0.9 * one * count && g.sure > 0.35 { if g.waits == 0 { g.waits = s.now; } short.push(d); continue; }
        }

        let mut take = vec![];
        cost_of_many(s, sq, h, d, count, Some(&mut take));
        // There is not enough of what the hunt left them: fewer, or not now.
        let count = enough_for(sq, h, &take, count);
        if count < 1.0 { short.push(d); continue; }
        let c = one * count;
        use_up(sq, h, &take, count);
        *left -= c;
        h.used += c;
        sq.log.own += c;
        note_work(s, h, d, count);
        h.add_item(d, count);
        good(s, h, d, u);
        refresh(s, &sq.place, h);
    }
}
/// Others would be glad of things they know how to make. With time left they make some, first what saves the others most
/// for each hour it takes. What nobody took last time still lies there: that many fewer.
pub fn make_for(s: &Shared, sq: &mut Square, h: &mut Home, left: &mut f32) {
    let mut wanted: Vec<(f32, DesignId, f32, u8)> = std::mem::take(&mut h.social.wanted).into_iter().map(|(d, good, n)| (good / about(s, sq, h, d).max(0.1), d, good, n)).collect();
    wanted.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
    // Whoever got much of their food for things lately gives more of their time to it.
    let part = if s.opts.seek { 0.5 + 0.5 * (h.social.earned / (h.mouths(s.now).max(0.3) * 198_000.0)).min(1.0) } else { 0.5 };
    for (_, d, good, n) in wanted {
        if about(s, sq, h, d) > (*left * part).min(good) { continue; }
        let c = cost_of_many(s, sq, h, d, n as f32, None);
        remember_cost(h, d, c);
        if c > good { continue; }
        let own = if h.best[WEAR] == d { enough(h, s.now, WEAR) } else if h.best.contains(&d) { 1.0 } else { 0.0 };
        let lie = (h.items.iter().find(|x| x.d == d).map_or(0.0, |x| x.n) - own).max(0.0);
        let n = (n as f32 - lie).min((*left * part / c.max(0.1)).floor());
        if n < 1.0 { continue; }
        let c = if s.opts.whole { cost_of_many(s, sq, h, d, n, None) } else { c };
        if c > good || c * n > *left { continue; }
        let mut take = vec![];
        cost_of_many(s, sq, h, d, n, Some(&mut take));
        let n = enough_for(sq, h, &take, n);
        if n < 1.0 { continue; }
        use_up(sq, h, &take, n);
        *left -= c * n;
        h.used += c * n;
        sq.log.others += c * n;
        note_work(s, h, d, n);
        h.add_item(d, n);
    }
    if h.stale { refresh(s, &sq.place, h); }
}
/// Remember which kinds of work went into making this, so that better tools for them are worth something.
fn note_work(s: &Shared, h: &mut Home, d: DesignId, n: f32) { note_work2(s, h, d, n, 0) }
fn note_work2(s: &Shared, h: &mut Home, d: DesignId, n: f32, deep: u8) {
    for i in 0..h.know.len() {
        if h.know[i].gives == d {
            if let Way::Make(t) = h.know[i].way {
                h.know[i].last = s.now;
                h.know[i].n = h.know[i].n.saturating_add(1);
                if let Some(Ok(o)) = s.nature.known(&t) {
                    let w = work_of(t.act);
                    let hours = s.nature.outcome(o).hours * n;
                    h.work[w] += 0.3 * hours;
                    h.skill[w] += hours;
                    if s.opts.hands {
                        h.know[i].hours += hours;
                        // What went into it was made by the same hands.
                        if deep < 6 { for &(y, m) in &s.nature.outcome(o).uses { if y != d && !s.nature.t.is_bulk(y) { note_work2(s, h, y, n * m, deep + 1); } } }
                    }
                }
            }
        }
    }
}
/// It did good: so did everything that was needed for it.
fn good(s: &Shared, h: &mut Home, d: DesignId, u: usize) {
    let now = s.now;
    let mut todo = vec![d];
    let mut seen = 0;
    while let Some(x) = todo.pop() {
        seen += 1;
        if seen > 24 { break; }
        for i in 0..h.know.len() {
            let k = &mut h.know[i];
            if k.gives == x || x == d && k.way == Way::Use(u as u8, d) {
                k.good = (k.good * 0.8 + 0.3).min(1.5);
                k.last = now;
                if let Way::Make(t) = k.way {
                    for y in [t.on, t.also, t.with, t.fuel] {
                        if y != NONE && !s.nature.t.is_bulk(y) || y != NONE && s.is_made(y) { todo.push(y); }
                    }
                }
            }
        }
    }
}

/// Which part of what they did failed. Everybody can see that: the tool got blunt, the fire was too weak, the stuff tore.
fn slot(w: Why) -> u8 {
    match w {
        Why::ToolTooSoft | Why::NoEdge | Why::TooWeakABlow | Why::CannotMakeAHole => 2,
        Why::FireNotHotEnough => 3,
        Why::VesselBreaksInFire | Why::NoPrintToPourIn => 2,
        Why::NothingToTieWith | Why::NothingToGlueWith => 2,
        Why::PieceTooBig => 5,
        Why::DoesNotStand | Why::ShattersOrTears | Why::NotWetEnough | Why::NoStrands | Why::ItBurns => 0,
        Why::NothingHappens => 9,
    }
}

/// Some try something out, now and then: whoever is curious, whoever has time, whoever is in trouble.
pub fn try_things(s: &Shared, sq: &mut Square, h: &mut Home, left: &mut f32, l: &mut Luck) {
    // First what they set out to do last season.
    if let Some((t, u)) = h.next.take() {
        see(s, sq, h, &t, u as usize, left, l, false);
    }
    let urge = s.opts.tries * h.curious(s.now) * (0.3 + 1.4 * h.spare).min(1.0) * if h.stuck.is_some() { 1.5 } else { 1.0 };
    let n = l.count(urge);
    for _ in 0..n {
        if *left < 10.0 { return; }
        // What troubles them most, or anything at all.
        let mut w = [0.0f32; USES];
        for u in 0..USES {
            w[u] = 1.0 + h.wish[u] * 0.5 + if u < TASKS { h.work[u] } else if u <= COOK || u == PLEASE { trouble(s, h, u, h.speed[u]) } else { 0.0 };
        }
        if !s.opts.please { w[PLEASE] = 0.0; }
        let total: f32 = w.iter().sum();
        let mut x = l.unit() * total;
        let mut u = 0;
        for (i, v) in w.iter().enumerate() {
            x -= v;
            if x <= 0.0 { u = i; break; }
        }
        if let Some((t, _, v)) = h.stuck { if l.chance(0.4) { u = v as usize; let _ = t; } }
        let hand = at_hand(s, sq, h);
        let makes: Vec<Known> = h.know.iter().filter(|k| k.gives != NONE).copied().collect();
        let burns: Vec<DesignId> = h.know.iter().filter_map(|k| match k.way { Way::Use(x, d) if x as usize == FUEL => Some(d), _ => None }).collect();
        // Some of what is at hand looks more promising for this than the rest.
        let look: Vec<f32> = hand.iter().map(|&d| if s.opts.ideas && d != NONE { { let b = s.nature.t.bits[d as usize]; guess(&h.ideas, u as u8, b) + s.opts.wonder / 3.0 * unsure(&h.ideas, u as u8, b) * l.bell() } } else { 0.0 }).collect();
        let top = h.know.iter().filter_map(|k| match k.way { Way::Use(x, d) if x as usize == u => Some((d, k.v[0])), _ => None }).max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).map(|x| x.0);
        let mut best: Option<(f32, Try)> = None;
        for _ in 0..s.opts.thoughts {
            let Some(t) = think_of(s, h, u, &hand, &look, &makes, &burns, top, l) else { continue };
            if makes.iter().any(|k| k.way == Way::Make(t)) { continue; }
            // Will anything come of it? And would it be any good?
            // Where they are not sure, a hunch decides: that is how they get to know what they do not know.
            let g = if s.opts.ideas {
                let (a, b, e) = (about_act(t.act), before(s, &t), expected(s, &t));
                guess(&h.ideas, a, b).clamp(-1.5, 1.5) * 1.5 + guess(&h.ideas, u as u8, e).clamp(-3.0, 6.0) * 0.5
                    + s.opts.wonder * (unsure(&h.ideas, a, b) * l.bell() + 0.7 * unsure(&h.ideas, u as u8, e) * l.bell())
            } else { 0.0 } + 0.5 * l.bell();
            if best.map_or(true, |b| g > b.0) { best = Some((g, t)); }
        }
        let Some((_, t)) = best else { continue };
        if s.nature.known(&t).is_some() {
            see(s, sq, h, &t, u, left, l, false);
        } else {
            // Nobody ever did this. It takes some preparing.
            sq.asked.push(t);
            h.next = Some((t, u as u8));
            break;
        }
    }
}

/// Everything within reach: what lies about, what they have, what they can make.
fn at_hand(s: &Shared, sq: &Square, h: &Home) -> Vec<DesignId> {
    let mut v: Vec<DesignId> = sq.place.raws.iter().filter(|r| !matches!(r.1, Raw::Game(g) if h.game[g as usize] < 0.3)).map(|r| r.0).collect();
    v.extend(h.items.iter().map(|i| i.d));
    v.extend(h.know.iter().filter(|k| k.gives != NONE).map(|k| k.gives));
    v.sort_unstable();
    v.dedup();
    let _ = s;
    v
}
const FORMS: [Form; 11] = MAKEABLE;

/// One thought of what might be done. Mostly something they know, with one part of it changed.
fn think_of(s: &Shared, h: &Home, u: usize, hand: &[DesignId], look: &[f32], makes: &[Known], known: &[DesignId], now: Option<DesignId>, l: &mut Luck) -> Option<Try> {
    let any = |l: &mut Luck| {
        if hand.is_empty() { return NONE; }
        let mut a = l.below(hand.len());
        if l.chance(0.6) { for _ in 0..3 { let b = l.below(hand.len()); if look[b] > look[a] { a = b; } } }
        hand[a]
    };
    // What burns, as far as they noticed.
    let fuel = |l: &mut Luck| {
        if !known.is_empty() && l.chance(0.8) { known[l.below(known.len())] } else { any(l) }
    };
    let mut t = match h.stuck {
        Some((t, _, v)) if v as usize == u && l.chance(0.6) => t,
        _ => {
            // Whatever is best for this so far, or something else they can do, or something out of the blue.
            let from = now.and_then(|d| makes.iter().find(|k| k.gives == d));
            match from {
                Some(k) if l.chance(0.5) => { let Way::Make(t) = k.way else { return None }; t }
                _ if !makes.is_empty() && l.chance(0.5) => { let Way::Make(t) = makes[l.below(makes.len())].way else { return None }; t }
                _ => {
                    let a = ACTS[l.below(ACTS.len())];
                    let mut t = Try::new(a, any(l));
                    t.form = FORMS[l.below(FORMS.len())];
                    t.size = l.below(8) as u8;
                    t.with = if l.chance(0.6) { any(l) } else { NONE };
                    t.also = if matches!(a, Act::Join | Act::Lay | Act::Enclose | Act::Mix | Act::Press) { any(l) } else { NONE };
                    t.fuel = if matches!(a, Act::Heat | Act::Pour | Act::Hammer | Act::Dip) { fuel(l) } else { NONE };
                    t.joint = JOINTS[l.below(JOINTS.len())];
                    t.air = l.chance(0.75) as u8;
                    return Some(clean(s, h, t));
                }
            }
        }
    };
    let which = match h.stuck {
        Some((x, w, _)) if x == t && l.chance(0.7) => match slot(w) { 9 => l.below(8) as u8, x => x },
        _ => l.below(8) as u8,
    };
    match which {
        0 => t.on = any(l),
        1 => t.also = any(l),
        2 => t.with = if l.chance(0.15) { NONE } else { any(l) },
        3 => if l.chance(0.5) { t.fuel = fuel(l) } else { t.with = any(l) },
        4 => t.form = FORMS[l.below(FORMS.len())],
        5 => t.size = (t.size as i32 + if l.chance(0.5) { 1 } else { -1 }).clamp(0, 14) as u8,
        6 => { t.joint = JOINTS[l.below(JOINTS.len())]; t.air = 1 - t.air.min(1) }
        _ => {
            // Do something further to what it gives: join it to another thing, heat it, shape it.
            let of = makes.iter().find(|k| k.way == Way::Make(t)).map(|k| k.gives).unwrap_or(t.on);
            let a = ACTS[l.below(ACTS.len())];
            t = Try { act: a, on: of, also: any(l), with: any(l), fuel: fuel(l), form: t.form, size: t.size, joint: JOINTS[l.below(JOINTS.len())], air: l.chance(0.75) as u8, place: 0 };
        }
    }
    Some(clean(s, h, t))
}
/// What they have before their eyes when they are about to do something: the stuff, what it is to become, and what is in their hand.
/// (The first bits are the signs of the thing worked on.)
fn before(s: &Shared, t: &Try) -> u64 {
    let b = |d: DesignId| if d == NONE { 0 } else { s.nature.t.bits[d as usize] };
    let (on, with) = (b(t.on), b(t.with));
    let hard = |d: DesignId| s.nature.t.stuff_of(d).map_or(0.0, |x| s.nature.m.get(x).p.hard);
    // (A lump is what there is when no other form is meant: it needs no sign of its own.)
    let mut v = on & ((1 << 49) - 1);
    if !matches!(t.act, Act::Join | Act::Lay | Act::Soak | Act::Dip | Act::Mix) && (t.act != Act::Heat) { v |= (form_bit(t.form) >> 24) << 49; }
    v |= ((t.with != NONE) as u64) << 59 | ((with >> 38 & 1) << 60) | (((t.with != NONE && hard(t.with) >= hard(t.on)) as u64) << 61) | ((with >> 41 & 1) << 62) | (((t.also != NONE) as u64) << 63);
    v
}
/// The number under which they file what they learned about an act.
pub fn about_act(a: Act) -> u8 { 48 + a as u8 }

/// Leaves out what plays no part in this act, so that the same deed is always the same thought.
fn clean(_s: &Shared, _h: &Home, mut t: Try) -> Try {
    let fire = matches!(t.act, Act::Heat | Act::Pour) || t.act == Act::Hammer && t.fuel != NONE || t.act == Act::Dip;
    if !fire { t.fuel = NONE; t.air = 1; }
    if !matches!(t.act, Act::Join | Act::Enclose | Act::Soak | Act::Mix | Act::Press | Act::Heat | Act::Pour | Act::Hammer) { t.also = NONE; }
    if t.act != Act::Join { t.joint = Joint::Tied; }
    if matches!(t.act, Act::Join | Act::Heat | Act::Soak | Act::Dip | Act::Mix | Act::Pour) { t.form = Form::Lump; }
    if matches!(t.act, Act::Join | Act::Soak | Act::Dip) || t.act == Act::Heat && t.also == NONE { t.size = 0; }
    t
}
/// What they expect to see and feel in the result, before they have done it.
fn expected(s: &Shared, t: &Try) -> u64 {
    let of = |d: DesignId| if d == NONE { 0 } else { s.nature.t.bits[d as usize] };
    let stuff: u64 = (1 << 23) - 1;
    match t.act {
        Act::Join => of(t.on) | of(t.also) | PUT_TOGETHER,
        Act::Lay => of(t.on) | MANY,
        Act::Enclose => of(t.on) & stuff | of(t.also) & stuff | ROOM,
        Act::Twist => of(t.on) & stuff | form_bit(Form::Cord),
        Act::Heat | Act::Soak | Act::Dip | Act::Mix | Act::Pour => of(t.on),
        _ => of(t.on) & stuff | form_bit(t.form) | if t.form == Form::Flake { 1 << 38 } else { 0 },
    }
}

/// They do it, and look at what came of it.
pub fn see(s: &Shared, sq: &mut Square, h: &mut Home, t: &Try, u: usize, left: &mut f32, l: &mut Luck, found: bool) {
    let t = &s.nature.plainer.get(t).copied().unwrap_or(*t);
    let Some(r) = s.nature.known(t) else { return };
    if !found { sq.log.tried += 1; if r.is_ok() { sq.log.worked += 1; } }
    let o = match r {
        Ok(o) => s.nature.outcome(o),
        Err(why) => {
            if s.opts.ideas { learn(&mut h.ideas, about_act(t.act), before(s, t), last_time(&mut h.lately, about_act(t.act), before(s, t)), -0.7, s.now, s.opts.words, l); }
            *left -= 2.0;
            h.used += 2.0;
            h.stuck = Some((*t, why, u as u8));
            let need = match slot(why) { 2 if matches!(why, Why::TooWeakABlow) => Task::Pound as usize, 2 => Task::Carve as usize, 3 => if l.chance(0.5) { OVEN } else { FUEL }, _ => return };
            h.wish[need] = (h.wish[need] + 4.0).min(60.0);
            return;
        }
    };
    let c = try_cost(s, sq, h, t, o, 5, None);
    // Nobody spends a season on a whim.
    if !found && c > (*left * 0.5).min(150.0) { return; }
    if !found {
        let mut take = vec![];
        try_cost(s, sq, h, t, o, 5, Some(&mut take));
        if enough_for(sq, h, &take, 1.0) < 1.0 { return; }
        use_up(sq, h, &take, 1.0);
        *left -= c + 2.0;
        h.used += c + 2.0;
        h.stuck = None;
    }
    let mut joy: f32 = 0.0;
    for &(d, amount) in &o.made {
        if amount < 0.05 { continue; }
        let sign = s.nature.t.bits[d as usize];
        let known = h.know.iter().any(|k| k.gives == d);
        let loose = s.nature.t.is_bulk(d);
        // They play with it: is it good for what they had in mind, or for anything else they do?
        let mut useful = false;
        // Something that looks like nothing they know is a small joy, something of use a big one.
        let look = s.nature.t.look(d);
        if !h.know.iter().any(|k| k.gives != NONE && s.nature.t.look(k.gives) == look) && !h.items.iter().any(|i| s.nature.t.look(i.d) == look) && look == d { joy = joy.max(0.5); }
        let _ = u;
        for u in 0..USES {
            if u != FUEL && loose || u == PLEASE && !s.opts.please { continue; }
            let y = if u == PLEASE { charm(s, &sq.place, h, d) } else { yields_here(s, &sq.place, h, d, u) };
            let seen = (y / without(u)).max(1.0).ln().min(6.0);
            // Where nothing comes of it, and nobody thought it would, there is nothing to learn.
            if seen < 0.05 && (!s.opts.ideas || guess(&h.ideas, u as u8, sign) < 0.4) { continue; }
            let like = h.know.iter().filter_map(|k| match k.way { Way::Use(x, d) if x as usize == u => Some((d, k.v[0])), _ => None }).max_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            if s.opts.ideas {
                learn(&mut h.ideas, u as u8, sign, like.map_or(0, |x| s.nature.t.bits[x.0 as usize]), seen, s.now, s.opts.words, l);
            }
            // Better than all they know, or cheaper.
            let better = u == PLEASE && y > 0.35 || y > without(u) * 1.05 && u != PLEASE && like.map_or(true, |x| y > x.1 * 1.03 || y > x.1 * 0.7 && c < 0.7 * about(s, sq, h, x.0));
            if better && h.knows(&Way::Use(u as u8, d)).is_none() {
                h.know.push(Known::new(Way::Use(u as u8, d), if u == PLEASE { yields_here(s, &sq.place, h, d, u) } else { y }, s.now));
                useful = true;
                joy = 1.5;
                if !found && y > like.map_or(without(u), |x| x.1) * 1.03 { sq.log.better += 1; }
            }
        }
        if (useful || !known && !loose && l.chance(0.5) || loose && s.is_made(d) && !known) && h.knows(&Way::Make(*t)).is_none() {
            let mut k = Known::new(Way::Make(*t), c / amount, s.now);
            k.gives = d;
            // Of two ways to the same thing they keep the easier one.
            match h.know.iter().position(|x| x.gives == d) {
                Some(i) if k.v[0] < h.know[i].v[0] => h.know[i] = k,
                Some(_) => {}
                None => h.know.push(k),
            }
        }
        if !loose { h.add_item(d, amount.max(1.0).floor()); }
        h.stale = true;
    }
    if s.opts.ideas { learn(&mut h.ideas, about_act(t.act), before(s, t), last_time(&mut h.lately, about_act(t.act), before(s, t)), joy, s.now, s.opts.words, l); }
    h.forget(s.now, s.opts.hands);
}

/// Stones fall and split, a hearth stands on whatever ground there is, rain soaks what lies outside. Nature does things too,
/// and whoever is about may see what came of it.
pub fn come_across(s: &Shared, sq: &mut Square, h: &mut Home, left: &mut f32, l: &mut Luck) {
    let raws: Vec<DesignId> = sq.place.raws.iter().filter(|r| !matches!(r.1, Raw::Game(_))).map(|r| r.0).collect();
    let Some(&on) = l.pick(&raws) else { return };
    // Under trees and bushes broken branches lie about.
    let woods: Vec<DesignId> = raws.iter().copied().filter(|&d| s.nature.t.stuff_of(d).map_or(false, |x| { let p = s.nature.m.get(x).p; p.fibre <= 0.6 && p.stiff > 1.0 && p.hard < 60.0 && p.burn > 0.0 })).collect();
    let mut t = match l.below(if woods.is_empty() { 3 } else { 4 }) {
        3 => Try { form: Form::Rod, size: 2 + l.below(2) as u8, ..Try::new(Act::Cut, *l.pick(&woods).unwrap()) },
        0 => Try { form: if l.chance(0.7) { Form::Flake } else { Form::Lump }, size: l.below(5) as u8, ..Try::new(Act::Strike, on) },
        1 => {
            let wood = sq.place.raws.iter().find(|r| matches!(r.1, Raw::Wood)).map_or(NONE, |r| r.0);
            Try { fuel: wood, also: if l.chance(0.3) { *l.pick(&raws).unwrap() } else { NONE }, ..Try::new(Act::Heat, on) }
        }
        // Something lies in a puddle with something else.
        _ => {
            let mine: Vec<DesignId> = h.items.iter().map(|i| i.d).collect();
            Try { also: if l.chance(0.5) { *l.pick(&raws).unwrap() } else { NONE }, ..Try::new(Act::Soak, if l.chance(0.5) { l.pick(&mine).copied().unwrap_or(on) } else { on }) }
        }
    };
    if t.act == Act::Strike && t.form == Form::Flake {
        // Another stone falls on it.
        t.with = h.items.iter().map(|i| i.d).find(|&d| matches!(s.nature.t.get(d).shape, Shape::Piece { form: Form::Lump, .. })).unwrap_or(NONE);
    }
    let mut w = 0;
    for u in 0..=COOK { if (if u < TASKS { h.work[u] } else { trouble(s, h, u, h.speed[u]) }) > (if w < TASKS { h.work[w] } else { trouble(s, h, w, h.speed[w]) }) && l.chance(0.7) { w = u; } }
    if s.nature.known(&t).is_some() { if matches!(s.nature.known(&t), Some(Ok(_))) { see(s, sq, h, &t, w, left, l, true); } } else { sq.asked.push(t); }
}

/// Something new is done to a food, or eaten for the first time.
pub fn try_food(s: &Shared, sq: &Square, h: &mut Home, l: &mut Luck) {
    // Whatever they brought home this season.
    let have: Vec<usize> = h.know.iter().filter(|k| k.last == s.now && k.n > 0).filter_map(|k| match k.way { Way::Get(Src::Part(p)) => Some(s.part_food[p as usize]), Way::Get(Src::Beast(b)) => Some(if s.kinds.beasts[b as usize].place == 2 { s.fish } else { s.meat }), Way::Field(p) => Some(s.seed_food[p as usize]), _ => None }).collect();
    if have.is_empty() { return; }
    let f = have[l.below(have.len())];
    let old = h.know.iter().filter_map(|k| match k.way { Way::Prep(g, b) if g as usize == f => Some(b), _ => None }).last().unwrap_or(0);
    let bits = (old ^ 1 << l.below(3)) & 7;
    if bits == 0 || h.knows(&Way::Prep(f as u8, bits)).is_some() { return; }
    let Some((kcal, t)) = prepared(s, &sq.place, h, f, bits) else { return };
    // Their bodies tell them whether they are fuller than usual after the same trouble.
    let v = h.margin.max(300.0) * 0.7;
    if kcal - t * v > h.kcal[f] - h.prep[f] * v {
        h.know.push(Known::new(Way::Prep(f as u8, bits), kcal, s.now));
        h.stale = true;
        h.forget(s.now, s.opts.hands);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    fn world() -> World { World::new(7, 8, 1, Default::default()) }

    /// From the hides, bones and sinews of one hunt they make as many things as these give, and not one more.
    #[test]
    fn nothing_is_made_of_hides_they_do_not_have() {
        let w = world();
        let sq = w.sq.iter().find(|q| !q.homes.is_empty()).unwrap();
        let mut h = sq.homes[0].clone();
        let hide = sq.place.raws.iter().find(|r| matches!(r.1, Raw::Game(0))).unwrap().0;
        let wood = sq.place.raws.iter().find(|r| matches!(r.1, Raw::Wood)).unwrap().0;
        h.game[0] = 5.0;
        assert_eq!(enough_for(sq, &h, &[(hide, 2.0), (wood, 9.0)], 5.0), 2.0);
        assert_eq!(enough_for(sq, &h, &[(hide, 2.0)], 1.0), 1.0);
        assert_eq!(enough_for(sq, &h, &[(hide, 3.0), (hide, 3.0)], 1.0), 0.0);
        assert_eq!(enough_for(sq, &h, &[(wood, 9.0)], 5.0), 5.0);
    }
    /// What `twins` takes away is gone: clothes keep nobody warm, and a thing is known by how it was made, also by those who only got it.
    #[test]
    fn what_is_taken_away_is_of_no_use() {
        let mut w = world();
        let n = &mut w.s.nature;
        let (hide, stone) = (n.bulk("hide"), n.bulk("flint"));
        let id = n.m.id("granite");
        let pebble = n.piece(id, Form::Lump, 4, 0, 0, 0);
        let flake = n.attempt(&Try { form: Form::Flake, size: 2, with: pebble, ..Try::new(Act::Strike, stone) }).unwrap().made[0].0;
        let coat = n.attempt(&Try { form: Form::Sheet, size: 4, with: flake, ..Try::new(Act::Cut, hide) }).unwrap().made[0].0;
        let sq = w.sq.iter().find(|q| !q.homes.is_empty()).unwrap();
        let mut h = sq.homes[0].clone();
        h.know.push(Known::new(Way::Use(WEAR as u8, coat), 1.0, 0));
        h.know.push(Known::new(Way::Use(Task::CutSoft as u8, flake), 1.0, 0));
        h.add_item(coat, 9.0);
        h.add_item(flake, 1.0);
        let place = sq.place.clone();
        let mut look = |w: &mut World, uses: u32, acts: u32| { (w.s.opts.cut.uses, w.s.opts.cut.acts) = (uses, acts); refresh(&w.s, &place, &mut h); (h.worn > 0.0, h.best[Task::CutSoft as usize] == flake) };
        assert_eq!(look(&mut w, 0, 0), (true, true));
        assert_eq!(look(&mut w, 1 << WEAR, 0), (false, true));
        assert_eq!(look(&mut w, 0, 1 << Act::Cut as u32), (false, true));
        assert_eq!(look(&mut w, 0, 1 << Act::Strike as u32), (true, false));
        // Also in a world that was saved.
        let mut w = World::from_bytes(&w.bytes());
        assert_eq!(look(&mut w, 0, 1 << Act::Strike as u32), (true, false));
    }
    /// Hide and bark in a puddle become leather, and people can think of it and come across it.
    #[test]
    fn leather_can_be_found() {
        let mut w = world();
        let (hide, bark) = (w.s.nature.m.id("hide"), w.s.nature.m.id("bark"));
        let n = &mut w.s.nature;
        let (hide, bark) = (n.t.bulk(&n.m, hide), n.t.bulk(&n.m, bark));
        let t = Try { also: bark, ..Try::new(Act::Soak, hide) };
        let h = w.homes().next().unwrap().clone();
        assert_eq!(clean(&w.s, &h, t).also, bark);
        let made = w.s.nature.attempt(&clean(&w.s, &h, t)).unwrap().made[0].0;
        assert_eq!(w.s.nature.t.stuff_of(made), Some(w.s.nature.m.id("leather")));
    }
    /// What they have before their eyes says whether it holds water, and no two different views look the same.
    #[test]
    fn every_sign_is_seen_before_a_try() {
        let mut w = world();
        let n = &mut w.s.nature;
        let id = n.m.id("limestone");
        let (bowl, lump) = (n.piece(id, Form::Vessel, 8, 0, 0, 0), n.piece(id, Form::Lump, 8, 0, 0, 0));
        let look = |on, form| before(&w.s, &Try { form, ..Try::new(Act::Strike, on) });
        assert!(look(bowl, Form::Lump) >> 48 & 1 == 1 && look(lump, Form::Lump) >> 48 & 1 == 0);
        let mut all: Vec<u64> = FORMS.iter().map(|&f| look(lump, f)).collect();
        all.sort(); all.dedup();
        assert_eq!(all.len(), FORMS.len());
    }
    /// A thing pleases less the longer they have it and the more of the others have one, and what shines pleases most.
    #[test]
    fn what_is_old_or_common_no_longer_pleases() {
        let mut w = world();
        w.s.opts.please = true;
        let n = &mut w.s.nature;
        let (gold, wood) = (n.m.id("native copper"), n.m.id("hard wood"));
        let (bead, stick) = (n.piece(gold, Form::Lump, 2, 0, 0, 0), n.piece(wood, Form::Rod, 2, 0, 0, 0));
        let sq = w.sq.iter().find(|q| !q.homes.is_empty()).unwrap();
        let (mut p, mut h) = (sq.place.clone(), sq.homes[0].clone());
        p.common.clear();
        assert!(charm(&w.s, &p, &h, bead) > 2.0 * charm(&w.s, &p, &h, stick));
        let first = charm(&w.s, &p, &h, bead);
        h.add_item(bead, 1.0);
        for _ in 0..16 { get_used_to(&w.s, &mut h); }
        let later = charm(&w.s, &p, &h, bead);
        assert!(later < 0.3 * first);
        h.items.clear();
        for _ in 0..60 { get_used_to(&w.s, &mut h); }
        assert!(charm(&w.s, &p, &h, bead) > 0.9 * first);
        // Nine homes, and the others all have one.
        let mut homes = vec![h.clone(); 9];
        for x in &mut homes { x.add_item(bead, 1.0); }
        p.common = common(&w.s, &homes);
        assert_eq!(charm(&w.s, &p, &h, bead), 0.0);
        p.common = common(&w.s, &homes[..1]);
        assert!(charm(&w.s, &p, &h, bead) > 0.9 * first);
    }
    /// There is no amount of pretty things that is enough, but each further one is worth less.
    #[test]
    fn wanting_does_not_end() {
        let mut w = world();
        w.s.opts.please = true;
        let h = w.homes().next().unwrap();
        let t: Vec<f32> = [0.0, 1.0, 2.0, 50.0, 51.0].iter().map(|y| trouble(&w.s, h, PLEASE, *y)).collect();
        assert!(t[0] - t[1] > t[1] - t[2] && t[3] > t[4] && t[4] > 0.0);
        w.s.opts.please = false;
        assert_eq!(trouble(&w.s, w.homes().next().unwrap(), PLEASE, 0.0), 0.0);
    }
    /// One bowl alone pays for the whole fire; of many each pays its part. And a tool that had to be made for it stays with them.
    #[test]
    fn a_fire_costs_a_whole_fire_and_a_tool_stays() {
        let mut w = world();
        let n = &mut w.s.nature;
        let (clay, wood, flint) = (n.bulk("clay"), n.bulk("hard wood"), n.bulk("flint"));
        let shape = Try { form: Form::Vessel, size: 4, ..Try::new(Act::Press, clay) };
        let bowl = n.attempt(&shape).unwrap().made[0].0;
        let burn = Try { fuel: wood, ..Try::new(Act::Heat, bowl) };
        let pot = n.attempt(&burn).unwrap().made[0].0;
        let flake_try = Try { form: Form::Flake, size: 2, ..Try::new(Act::Strike, flint) };
        let k = w.sq.iter().position(|q| !q.homes.is_empty()).unwrap();
        for (d, r) in [(clay, Raw::Stone { pick: 0.05, loose: true, at: 0 }), (wood, Raw::Wood), (flint, Raw::Stone { pick: 0.05, loose: false, at: 0 })] { if !w.sq[k].place.raws.iter().any(|x| x.0 == d) { w.sq[k].place.raws.push((d, r)); } }
        let mut h = w.sq[k].homes[0].clone();
        for (t, d) in [(shape, bowl), (burn, pot)] { let mut x = Known::new(Way::Make(t), 5.0, 0); x.gives = d; h.know.push(x); }
        let hours = |w: &World, n: f32| cost_of_many(&w.s, &w.sq[k], &h, pot, n, None);
        let (a, b) = (hours(&w, 1.0), hours(&w, 30.0));
        assert_eq!(a, b);
        w.s.opts.whole = true;
        let (one, many) = (hours(&w, 1.0), hours(&w, 30.0));
        // An hour and a half by the fire, at a beginner's pace: for one, or shared by 30.
        let fire = 1.5 / mastery(0.0);
        assert!(one < NEVER && (one - many - fire * (1.0 - 1.0 / 30.0)).abs() < 0.01, "{one} {many}");
        // A tool that is not there.
        let stone = w.s.nature.m.id("granite");
        let pebble = w.s.nature.piece(stone, Form::Lump, 4, 0, 0, 0);
        let t = Try { with: pebble, ..flake_try };
        let flake = w.s.nature.attempt(&t).unwrap().made[0].0;
        let mut x = Known::new(Way::Make(t), 1.0, 0); x.gives = flake; h.know.push(x);
        assert_eq!(cost_of_many(&w.s, &w.sq[k], &h, flake, 1.0, None), NEVER);
        h.add_item(pebble, 1.0);
        assert!(cost_of_many(&w.s, &w.sq[k], &h, flake, 1.0, None) < NEVER);
        h.items.clear();
        let mut sq = std::mem::take(&mut w.sq[k]);
        use_up(&mut sq, &mut h, &[(pebble, -1.0)], 3.0);
        assert!(h.has(pebble) && h.items[0].n == 1.0);
    }
    /// Whoever does one thing for years is far faster than a home that does a little of everything, and a beginner is slow.
    #[test]
    fn practice_goes_on() {
        assert!(mastery(0.0) < 0.5 && (mastery(1000.0) - practised(1000.0)).abs() < 0.2);
        assert!(mastery(30_000.0) > 2.5 * mastery(1000.0));
    }
    /// Whoever has made one thing for years is quick at just that, hardly at another, and showing it does not pass on the hands.
    #[test]
    fn a_craft_is_in_the_hands() {
        let mut w = world();
        w.s.opts.hands = true;
        let mut h = w.homes().next().unwrap().clone();
        let n = &mut w.s.nature;
        let clay = n.bulk("clay");
        let bowl = Try { form: Form::Vessel, size: 4, ..Try::new(Act::Press, clay) };
        let mut k = Known::new(Way::Make(bowl), 1.0, 0);
        k.gives = n.attempt(&bowl).unwrap().made[0].0;
        h.know.push(k);
        note_work(&w.s, &mut h, k.gives, 4000.0);
        let own = h.know[h.knows(&Way::Make(bowl)).unwrap()].hours;
        assert!(own > 50.0, "{own}");
        let (this, other) = (skill(&w.s, &h, bowl.act, own), skill(&w.s, &h, bowl.act, 0.0));
        assert!(this > 1.5 * other && other > mastery(0.0), "{this} {other}");
    }
    /// What a thing in their house is good for takes no room; what they heard about things of others does, and goes first.
    #[test]
    fn what_lies_before_their_eyes_need_not_be_kept_in_mind() {
        let w = world();
        let mut h = w.homes().next().unwrap().clone();
        h.know.clear(); h.ideas.clear(); h.social = Default::default(); h.links.clear(); h.items.clear();
        for d in 0..30 { h.know.push(Known::new(Way::Use(1, d), 5.0, 100)); if d < 20 { h.items.push(Item { d, n: 1.0, left: 1.0 }); } }
        let head = crate::mind::HEAD as u32;
        for d in 0..head { let mut k = Known::new(Way::Make(Try { size: (d % 15) as u8, ..Try::new(Act::Cut, 1000 + d) }), 5.0, 100); k.gives = 1000 + d; h.know.push(k); }
        let mut o = h.clone();
        o.forget(101, false);
        h.forget(101, true);
        let makes = |h: &Home| h.know.iter().filter(|k| matches!(k.way, Way::Make(_))).count();
        let had = |h: &Home| h.know.iter().filter(|k| matches!(k.way, Way::Use(_, d) if d < 20)).count();
        assert_eq!((makes(&h), had(&h), h.know.len()), (head as usize, 20, head as usize + 20));
        assert_eq!(o.know.len(), head as usize);
    }
    /// To count for something is measured against the others, alone it means nothing, and what everybody has impresses nobody.
    #[test]
    fn whoever_lives_alone_has_nobody_to_count_for() {
        let mut w = world();
        w.s.opts.regard = true;
        let mut h = w.homes().next().unwrap().clone();
        h.up = [0.0, -1.0];
        assert_eq!(counts(&h, 0, 100.0), 0.0);
        h.up = [50.0, 50.0];
        let (one, two) = (counts(&h, 0, 50.0), counts(&h, 0, 100.0));
        assert!(one > 0.0 && two > one && two < 2.0 * one && counts(&h, 0, -50.0) < 0.0);
        h.up = [50.0, 500.0];
        assert!(counts(&h, 0, 50.0) < one);
        let d = w.s.nature.bulk("clay");
        let look = w.s.nature.t.look(d);
        assert!(shown(&w.s, &[], &h, d, 20.0) > 0.0 && shown(&w.s, &[(look, 1.0)], &h, d, 20.0) == 0.0);
        w.s.opts.regard = false;
        assert_eq!(shown(&w.s, &[], &h, d, 20.0), 0.0);
    }
}
