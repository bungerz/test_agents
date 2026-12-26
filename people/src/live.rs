//! One season in one home.

use crate::craft::*;
use crate::ground;
use crate::home::*;
use crate::mind::*;
use crate::works;
use crate::world::{Shared, Square};
use nature::body;
use nature::life::How;
use nature::luck::Luck;
use nature::things::*;

const SOURCES: usize = 48;
/// In place of a position in what they know: nothing they know belongs to it (their own field).
const NO_KNOW: u16 = u16::MAX;
pub static CLOCK: [std::sync::atomic::AtomicU64; 12] = [const { std::sync::atomic::AtomicU64::new(0) }; 12];
/// A clock to see where the time goes. A web page has none: there it stands still.
#[derive(Clone, Copy)]
pub struct Clock(#[cfg(not(target_arch = "wasm32"))] std::time::Instant);
impl Clock {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn now() -> Self { Clock(std::time::Instant::now()) }
    #[cfg(target_arch = "wasm32")]
    pub fn now() -> Self { Clock() }
}
#[cfg(target_arch = "wasm32")]
pub fn tick(_: usize, _: &mut Clock) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn tick(i: usize, t: &mut Clock) { CLOCK[i].fetch_add(t.0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed); *t = Clock::now(); }

/// Births, illness and death in one season. Returns how many were born and how many died.
fn bodies(s: &Shared, h: &mut Home, l: &mut Luck, crowd: f32) -> (u32, u32) {
    let (mut born, mut died) = (0, 0);
    let fed = h.now_fed;
    let hunger = (0.8 - fed).max(0.0);
    // Illness goes round where many live close together.
    let ill = 0.0007 * (1.0 + crowd / 150.0).ln();
    let mut dead: Vec<Id> = vec![];
    h.who.retain_mut(|p| {
        let age = p.age(s.now);
        p.health = (p.health + 0.15 * (1.0 - p.health) - 0.6 * (1.0 - fed).max(0.0) - 0.02 * h.cold).clamp(0.2, 1.0);
        let weak = if age < 5.0 || age > 60.0 { 3.0 } else { 1.0 };
        let r = body::dying(age) / 4.0 * (1.0 + 2.0 * (1.0 - p.health)) + weak * ill + weak * (0.04 * hunger + 0.5 * hunger * hunger) + 0.0008 * weak * h.cold;
        if l.chance(r.min(1.0)) { died += 1; dead.push(p.id); false } else { true }
    });
    if !dead.is_empty() {
        for p in &mut h.who { if dead.contains(&p.with) { p.with = 0; } }
    }
    let men: Vec<Id> = h.who.iter().filter(|p| !p.woman).map(|p| p.id).collect();
    let mut babies = vec![];
    for p in &mut h.who {
        if !p.woman { continue; }
        let age = p.age(s.now);
        if p.due == s.now {
            p.due = -1;
            p.gave_birth = s.now;
            babies.push((p.id, p.with, p.curious, p.bold));
        } else if p.due < 0 && p.with != 0 && men.contains(&p.with) && s.now - p.gave_birth >= 9 {
            if l.chance(3.0 * body::conceive(age) * fed.min(1.0).powi(3) * p.health) { p.due = s.now + 3; }
        }
    }
    for (mother, father, c, b) in babies {
        let f = h.who.iter().find(|p| p.id == father).copied();
        let (fc, fb) = f.map_or((c, b), |f| (f.curious, f.bold));
        born += 1;
        h.who.push(Person {
            id: s.id(h.id, born as u64), mother, father, born: s.now, woman: l.chance(0.49), health: 0.9,
            curious: ((c + fc) * 0.5 + 0.12 * l.bell()).clamp(0.02, 1.0), bold: ((b + fb) * 0.5 + 0.12 * l.bell()).clamp(0.02, 1.0),
            with: 0, due: -1, gave_birth: -99,
        });
    }
    (born, died)
}

#[derive(Clone, Copy)]
enum From { Part(usize), Beast(usize), Plot(usize) }

/// kg an hour that this source gives them here now, before carrying and preparing.
fn rate(s: &Shared, sq: &Square, h: &Home, f: From, sp: &[f32; TASKS], hands: f32) -> f32 {
    (1.0 - s.opts.cut.harm) * match f {
        From::Part(j) => sq.life.picking(&s.kinds, 0, j, sp),
        From::Beast(j) => sq.life.hunting(&s.kinds, 0, j, sp, hands.max(0.5)) * (1.0 + 2.0 * sq.done[works::FENCE]),
        From::Plot(j) => {
            let g = &sq.patches[h.plots[j].at as usize];
            let p = &s.kinds.parts[s.seed_part[h.plots[j].plant as usize]];
            let thick = g.ripe / g.ha.max(0.01);
            let cut = if matches!(p.by, How::Soft) { 1.0 + 0.5 * (sp[Task::CutSoft as usize] - 0.15) } else if matches!(p.by, How::Dig) { (sp[Task::Dig as usize] / 0.25).min(1.8) } else { 1.0 };
            p.hand * g.reaping(thick) * cut
        }
    }
}

/// kcal an hour, everything counted until it is eaten.
fn sees(s: &Shared, sq: &Square, h: &Home, f: From, sp: &[f32; TASKS], hands: f32, haul: f32) -> f32 {
    let (food, meat, fat) = match f {
        From::Part(j) => { if sq.life.parts[j] < 20.0 { return 0.0; } (s.part_food[j], 1.0, 0.0) }
        From::Beast(j) => { let b = &s.kinds.beasts[j]; if sq.life.beasts[j] < b.kg { return 0.0; } (if b.place == 2 { s.fish } else { s.meat }, b.meat, b.fat * 7500.0) }
        From::Plot(j) => (s.seed_food[h.plots[j].plant as usize], 1.0, 0.0),
    };
    let cut = if let From::Beast(_) = f { 0.05 / sp[Task::CutSoft as usize].max(0.1) } else { 0.0 };
    (h.kcal[food] * meat + fat) / (1.0 / rate(s, sq, h, f, sp, hands).max(1e-5) + haul * 0.5 + h.prep[food] * meat + cut)
}

/// How well they would eat here, going by what they know how to get. Used by those who look around for a better place.
pub fn promise(s: &Shared, sq: &Square, h: &Home) -> f32 {
    let mut sp = [0.0; TASKS];
    sp.copy_from_slice(&h.speed[..TASKS]);
    let hands = h.hands(s.now).max(0.5);
    let mut best = [0.0f32; 4];
    for k in &h.know {
        let Way::Get(src) = k.way else { continue };
        let (r, f, share) = match src {
            Src::Part(j) => (sq.life.picking(&s.kinds, 0, j as usize, &sp), s.part_food[j as usize], 1.0),
            Src::Beast(j) => (sq.life.hunting(&s.kinds, 0, j as usize, &sp, hands), s.meat, s.kinds.beasts[j as usize].meat),
        };
        let v = r * h.kcal[f] * share / (1.0 + r * h.prep[f]);
        let i = (0..4).min_by(|&a, &b| best[a].partial_cmp(&best[b]).unwrap()).unwrap();
        best[i] = best[i].max(v);
    }
    best.iter().sum::<f32>() / 4.0
}

pub fn season(s: &Shared, sq: &mut Square, i: usize, h: &mut Home, crowd: f32) {
    let mut l = Luck::new(s.luck, s.now as u32, h.id, 1);
    let mut tt = Clock::now();
    let (b, d) = bodies(s, h, &mut l, crowd);
    sq.log.born += b;
    sq.log.died += d;
    // Those who died in a fight or on the water since they last met the others count too.
    h.social.lost = h.social.lost.saturating_add(d.min(200) as u8);
    if !h.who.iter().any(|p| p.age(s.now) >= 13.0) { return; }
    let cold = &sq.place.cold;
    h.sky = [cold.iter().sum::<f32>() / 4.0, cold.iter().fold(0.0f32, |a, b| a.max(*b)), sq.place.rain];
    if h.stale { refresh(s, &sq.place, h); }
    let hands = h.hands(s.now);
    let total = hands * body::HOURS * 3.0;
    let mut left = total;
    let mut work = [0.0f32; TASKS];
    h.used = 0.0;
    let q = s.q as usize;
    ground::notice(s, sq, h, &mut l);
    ground::herd(s, sq, h, &mut left, &mut l);
    ground::tend(s, sq, h, &mut left, &mut work, &mut l);
    h.brought = 0;
    tick(0, &mut tt);
    // Food.
    let mut sp = [0.0; TASKS];
    for t in 0..TASKS { sp[t] = h.speed[t] * practised(h.skill[t]).powf(0.5); }
    let need = h.mouths(s.now) * 198_000.0 * (1.0 + 0.04 * sq.place.cold[q]);
    let mut have = h.store();
    let want = need * (1.0 + h.aim[q]);
    let mut list: [(f32, From, u16); SOURCES] = [(0.0, From::Part(0), 0); SOURCES];
    let mut n = 0;
    for (j, k) in h.know.iter().enumerate() {
        if let Way::Get(src) = k.way {
            if n < SOURCES {
                list[n] = (k.v[q], match src { Src::Part(p) => From::Part(p as usize), Src::Beast(b) => From::Beast(b as usize) }, j as u16);
                n += 1;
            }
        }
    }
    let mut reaped = [(0.0f32, 0.0f32); 8];
    for j in 0..h.plots.len().min(8) {
        let g = &sq.patches[h.plots[j].at as usize];
        if g.ripe > 1.0 && n < SOURCES { list[n] = (9e9, From::Plot(j), NO_KNOW); n += 1; }
    }
    // Now and then somebody tastes what they never ate, or goes after what they never hunted.
    if l.chance(0.08 * h.curious(s.now) + if h.fed < 0.9 { 0.1 } else { 0.0 }) && n < SOURCES {
        let x = l.below(s.kinds.parts.len() + s.kinds.beasts.len());
        let src = if x < s.kinds.parts.len() { Src::Part(x as u8) } else { Src::Beast((x - s.kinds.parts.len()) as u8) };
        let food = match src { Src::Part(p) => s.kinds.food(s.kinds.parts[p as usize].stuff).cooked > 0.0, _ => true };
        if food && h.knows(&Way::Get(src)).is_none() && h.full() < HEAD {
            h.know.push(Known::new(Way::Get(src), 100.0, s.now));
            list[n] = (100.0, match src { Src::Part(p) => From::Part(p as usize), Src::Beast(b) => From::Beast(b as usize) }, h.know.len() as u16 - 1);
            list.swap(0, n);
            n += 1;
        }
    }
    let path = 1.0 - 0.5 * sq.done[works::PATH];
    let haul = 1.5 / h.speed[Task::Haul as usize].max(16.0) * 1.5 * path;
    let mut spent_food = 0.0;
    let mut sum_kcal = 0.0;
    for _ in 0..20 {
        // A field is ripe now and not later: it is brought in also when the store is full, and spares them other trips.
        let ripe = (0..n).any(|x| list[x].2 == NO_KNOW && list[x].0 > 1e9);
        if n == 0 || have >= want && !ripe || left <= 5.0 { break; }
        if have >= need && !ripe && spent_food > total * 0.75 { break; }
        let mut a = 0;
        for x in 0..n {
            // They walk the land and see what stands and moves there. What it is worth to eat they learned.
            if list[x].2 != NO_KNOW { list[x].0 = sees(s, sq, h, list[x].1, &sp, hands, haul); }
            if list[x].0 > list[a].0 { a = x; }
        }
        let (_, f, at) = list[a];
        let (food, meat) = match f {
            From::Part(j) => (s.part_food[j], 1.0),
            From::Beast(j) => (if s.kinds.beasts[j].place == 2 { s.fish } else { s.meat }, s.kinds.beasts[j].meat),
            From::Plot(j) => (s.seed_food[h.plots[j].plant as usize], 1.0),
        };
        let v = rate(s, sq, h, f, &sp, hands);
        // kcal of one kg brought home, and the hours it takes until it is eaten.
        let fat = match f { From::Beast(j) => s.kinds.beasts[j].fat * 7500.0, _ => 0.0 };
        let kcal = h.kcal[food] * meat + fat;
        let cut = if let From::Beast(_) = f { 0.05 / sp[Task::CutSoft as usize].max(0.1) } else { 0.0 };
        let hours = 1.0 / v.max(1e-5) + haul * 0.5 + h.prep[food] * meat + cut;
        let real = kcal / hours;
        let stock = match f { From::Part(j) => sq.life.parts[j] * 0.3, From::Beast(j) => sq.life.beasts[j] * 0.15, From::Plot(j) => sq.patches[h.plots[j].at as usize].ripe };
        // Always a part only: then they see whether it still goes as they thought.
        let mut time = (left * 0.35).max(12.0).min(left);
        let lacking = if let From::Plot(_) = f { f32::MAX } else { want - have };
        time = time.min(lacking / real.max(1.0)).min(stock * hours);
        if let From::Plot(_) = f { time = (stock * hours).min(left); }
        if real < 30.0 || time <= 0.05 {
            if at != NO_KNOW { let k = &mut h.know[at as usize]; k.v[q] += 0.5 * (real.min(k.v[q]) - k.v[q]); k.last = s.now; }
            n -= 1;
            list[a] = list[n];
            continue;
        }
        let kg = time / hours;
        match f {
            From::Part(j) => {
                let got = sq.life.take_part(0, j, kg);
                h.food[food] += got;
                let plant = s.kinds.food(s.foods[food]).seed_of;
                if got > 10.0 && plant < 32 { h.brought |= 1 << plant; }
                let t = match s.kinds.parts[j].by { How::Soft => Some(Task::CutSoft), How::Dig => Some(Task::Dig), How::Chop => Some(Task::Chop), How::None => None };
                if let Some(t) = t { work[t as usize] += kg / v; }
            }
            From::Beast(j) => {
                let b = &s.kinds.beasts[j];
                // Big animals come whole or not at all.
                let got = if b.kg > 25.0 { l.count(kg / b.kg) as f32 * b.kg } else { kg };
                let got = sq.life.take_beast(&s.kinds, 0, j, got);
                h.food[food] += got * b.meat;
                h.social.thanks[works::FENCE] += got / v * 2.0 * sq.done[works::FENCE];
                h.food[s.fat] += got * b.fat;
                for (g, part) in [b.hide, b.bone, b.sinew, b.horn, 0.0].into_iter().enumerate() { h.game[g] += got * part * 0.6; }
                let w = [(b.near * sp[Task::Near as usize], Task::Near), (b.far * sp[Task::Far as usize], Task::Far), (b.snare * sp[Task::Snare as usize], Task::Snare)];
                let t = w.iter().max_by(|a, b| a.0.partial_cmp(&b.0).unwrap()).unwrap().1;
                work[t as usize] += kg / v;
                work[Task::CutSoft as usize] += got * cut;
                // Sometimes a young one is brought home alive.
                if got > 0.0 && b.place != 2 && l.chance(0.04 * h.curious(s.now)) || got > 0.0 && b.calm > 0.0 && h.knows(&Way::Keep(j as u8)).is_some() && !h.herd.iter().any(|x| x.kind == j as u8 && x.n > 2.0) && l.chance(0.3) {
                    match h.herd.iter_mut().find(|x| x.kind == j as u8) {
                        Some(x) => x.n += (sq.life.take_beast(&s.kinds, 0, j, b.kg) / b.kg).round(),
                        None => if h.herd.len() < 3 { let n = (sq.life.take_beast(&s.kinds, 0, j, 2.0 * b.kg) / b.kg).round(); if n > 0.0 { h.herd.push(Herd { kind: j as u8, n, tame: 0.0 }) } },
                    }
                }
            }
            From::Plot(j) => {
                h.brought |= 1 << h.plots[j].plant;
                let g = &mut sq.patches[h.plots[j].at as usize];
                let kg = kg.min(g.ripe);
                g.ripe -= kg;
                h.food[food] += kg;
                work[Task::CutSoft as usize] += kg / v;
                if j < 8 { reaped[j].0 += kg * h.kcal[food]; reaped[j].1 += time; }
                h.social.thanks[works::LEAD] += kg * h.kcal[food] * g.led / h.margin.max(200.0);
                if g.ripe < 5.0 {
                    g.ripe = 0.0;
                    let ha = g.ha;
                    let cut = h.speed[Task::CutSoft as usize] > 0.5;
                    nature::life::select(&mut g.line, cut, true);
                    g.tire(&s.kinds, reaped[j].0 / h.kcal[food].max(1.0) / ha);
                }
                sq.log.field += kg * h.kcal[food];
            }
        }
        if h.prep[food] > 0.0 { work[Task::Grind as usize] += kg * h.prep[food] * 0.6; }
        work[Task::Haul as usize] += kg * haul * 0.5;
        h.social.thanks[works::PATH] += kg * haul * 0.5 * (1.0 / path - 1.0);
        left -= time;
        h.used += time;
        spent_food += time;
        sum_kcal += kg * kcal;
        sq.log.food_hours += time;
        have = h.store();
        if at != NO_KNOW {
            let k = &mut h.know[at as usize];
            k.v[q] += 0.4 * (real - k.v[q]);
            k.n = k.n.saturating_add(1);
            k.last = s.now;
            k.good = (k.good * 0.9 + 0.1 * (time / 50.0).min(2.0)).min(1.5);
            h.margin += 0.1 * (real - h.margin);
        }
        list[a].0 = if at == NO_KNOW { if sq.patches[match f { From::Plot(j) => h.plots[j].at, _ => 0 } as usize].ripe > 1.0 { 9e9 } else { 0.0 } } else { real };
        if list[a].0 < 30.0 { n -= 1; list[a] = list[n]; }
    }
    for j in (0..h.plots.len().min(8)).rev() {
        h.plots[j].got += reaped[j].0;
        h.plots[j].hours += reaped[j].1;
        // Once a year they look back, also when nothing came up.
        if s.q == (ground::ripe_in(s, h.plots[j].plant as usize) + 1) % 4 && h.plots[j].seed > 0.0 { ground::weigh(s, sq, h, j, &mut l); }
    }
    sq.log.kcal += sum_kcal;
    h.social.got = sum_kcal;
    tick(1, &mut tt);
    eat(s, sq, h, need, q);
    tick(2, &mut tt);
    // Wood for the fire: to cook on, and to keep warm.
    let wood = 56.0 * h.mouths(s.now).max(0.5).powf(0.6) * (0.5 + sq.place.cold[q]) * 3.0 * (1.1 - 0.5 * (h.speed[nature::senses::ROOF] / (4.0 * h.who.len().max(1) as f32)).min(1.0));
    let chop = sp[Task::Chop as usize].max(1.0);
    let time = (wood / chop + wood * path / sp[Task::Haul as usize].max(16.0)).min(left * 0.8);
    let warm = if sq.life.wood_full[0] > 0.0 { let part = time / (wood / chop + wood * path / sp[Task::Haul as usize].max(16.0)); sq.life.wood[0] = (sq.life.wood[0] - wood * part).max(0.0); left -= time; h.used += time; h.social.thanks[works::PATH] += wood * part / sp[Task::Haul as usize].max(16.0) * (1.0 - path); work[Task::Chop as usize] += wood * part / chop; work[Task::Haul as usize] += wood * part / sp[Task::Haul as usize].max(16.0); part } else { 0.3 };
    // With what time is left: things, tries, visits.
    h.spoilt = h.spoilt.min(1e8);
    make_things(s, sq, h, &mut left);
    make_for(s, sq, h, &mut left);
    tick(3, &mut tt);
    if h.now_fed > 0.8 {
        if l.chance(0.15) { come_across(s, sq, h, &mut left, &mut l); }
        try_things(s, sq, h, &mut left, &mut l);
        if l.chance(0.3 * h.curious(s.now)) { try_food(s, sq, h, &mut l); }
        crate::marks::season(s, sq, h, &mut left, &mut l);
    }
    tick(4, &mut tt);
    // How they prepare what they ate: that did good too.
    let mut ate = 0u32;
    for k in &h.know {
        if k.last == s.now { match k.way { Way::Get(Src::Part(p)) => ate |= 1u32.checked_shl(s.part_food[p as usize] as u32).unwrap_or(0), Way::Get(Src::Beast(b)) => ate |= if s.kinds.beasts[b as usize].place == 2 { 1 << s.fish } else { 1 << s.meat }, Way::Field(p) => ate |= 1 << s.seed_food[p as usize], _ => {} } }
    }
    for k in &mut h.know {
        match k.way {
            Way::Prep(f, _) if ate >> f & 1 == 1 => { k.good = (k.good * 0.9 + 0.12).min(1.5); k.last = s.now; }
            // The thing they take in hand for it, not all that would do as well.
            // Whoever works with a thing for a season notices how good it really is, whatever they had heard of it.
            Way::Use(u, d) if h.best[u as usize] == d => { if (u as usize) < TASKS && work[u as usize] > 3.0 || u as usize >= TASKS {
                k.good = (k.good * 0.9 + 0.12).min(1.5);
                k.last = s.now;
                k.v[0] += 0.5 * (h.speed[u as usize] * l.between(0.9, 1.1) - k.v[0]);
            } }
            _ => {}
        }
    }
    for t in 0..TASKS {
        h.work[t] = 0.75 * h.work[t] + 0.25 * work[t];
        h.skill[t] = h.skill[t] * 0.985 + work[t];
        h.wish[t] *= 0.85;
    }
    for u in TASKS..h.wish.len() { h.wish[u] *= 0.85; }
    // Land in sight that one cannot walk to: whoever is curious would like to be over there.
    if !s.land.across[i].is_empty() { h.wish[Task::Float as usize] += h.curious(s.now); }
    h.spare += 0.3 * ((left / total.max(1.0)).clamp(0.0, 1.0) - h.spare);
    sq.log.lives += h.who.len() as f32;
    sq.log.used += h.used;
    h.social.time = left.max(0.0);
    h.social.earned *= 0.75;
    h.social.paid *= 0.75;
    for x in &mut h.social.long { *x *= 0.975; }
    for k in &mut h.know { k.hours *= 0.985; }
    if s.opts.please { get_used_to(s, h); }
    // Cold: what they wear, the roof, the fire.
    let roof = (h.speed[nature::senses::ROOF] / (4.0 * h.who.len().max(1) as f32)).min(1.0);
    h.cold = (sq.place.cold[q] - h.worn - 0.7 * warm - 0.5 * roof).max(0.0);
    for g in &mut h.game { *g *= 0.7; }
    tick(5, &mut tt);
}

fn eat(s: &Shared, sq: &mut Square, h: &mut Home, need: f32, q: usize) {
    let mut lack = need;
    for &f in &s.by_keeping {
        if lack <= 0.0 { break; }
        let v = h.kcal[f];
        if v <= 0.0 || h.food[f] <= 0.0 { continue; }
        let aside = if s.kinds.food(s.foods[f]).seed_of < 32 { ground::set_aside(s, h, f) } else { 0.0 };
        let kg = (lack / v).min((h.food[f] - aside).max(0.0));
        h.food[f] -= kg;
        lack -= kg * v;
    }
    if lack > need * 0.4 {
        // Before anyone starves the seeds are eaten too.
        for f in 0..s.foods.len() {
            let v = h.kcal[f];
            if v <= 0.0 || h.food[f] <= 0.0 || lack <= 0.0 { continue; }
            let kg = (lack / v).min(h.food[f]);
            h.food[f] -= kg;
            lack -= kg * v;
        }
    }
    let fed = 1.0 - (lack / need.max(1.0)).max(0.0);
    h.now_fed = fed;
    h.fed += 0.3 * (fed - h.fed);
    sq.log.fed += fed * h.who.len() as f32;
    // What is left spoils sooner or later: damp, mice, mould.
    let kg: f32 = h.food.iter().sum();
    let dry = (h.speed[nature::senses::KEEP] * 0.7 / kg.max(1.0)).min(1.0);
    let mut lost = 0.0;
    for f in 0..s.foods.len() {
        if h.food[f] <= 0.0 { continue; }
        let keeps = s.kinds.food(s.foods[f]).keeps;
        let part = 1.0 - (-3.0 / (keeps * (0.35 + 0.65 * dry)).max(0.1)).exp();
        let mice = 0.08 * (1.0 - dry) + 0.02 * dry;
        let x = h.food[f] * (part + mice).min(1.0);
        h.food[f] -= x;
        lost += x * h.kcal[f];
    }
    h.spoilt += 0.3 * (lost - h.spoilt);
    // They remember which season left them hungry, and lay in more before it next year. What rotted they do not gather again.
    if fed < 0.97 {
        for (back, w) in [(1, 0.5), (2, 0.35), (3, 0.15)] {
            let a = &mut h.aim[(q + 4 - back) % 4];
            *a = (*a + w * (1.0 - fed) * 1.5 + 0.03 * w).min(6.0);
        }
    }
    let over = lost / need.max(1.0);
    if over > 0.2 { let a = &mut h.aim[(q + 3) % 4]; *a = (*a - 0.1 * (over - 0.2).min(1.0)).max(0.0); }
}
