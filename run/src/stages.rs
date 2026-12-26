//! Only to test, never a world that counts: people placed by hand in nine states of civilisation, to see what breaks in all of them.
//! What counts as living on was written down before the first run: `results/stages/README.md`. Nothing in nature or people knows of this.

use nature::life::{Line, Patch};
use nature::luck::Luck;
use nature::senses::{without, PLEASE, USES};
use nature::things::*;
use people::craft;
use people::home::{Herd, Home, Plot, FOODS};
use people::mind::{Known, Way};
use people::together::{self, Act, Group, Said, Say, What, Who};
use people::world::{Opts, Square, World};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const NAMES: [&str; 8] = ["camp", "village", "crafts", "city", "two cities", "empire", "books", "machines"];

/// A world that grew by itself, and the same land as it was before anybody came.
struct Ground { w: World, fresh: Vec<Square>, pool: Vec<Home>, l: Luck, /// good places, best first
    site: Vec<usize> }

fn ground(file: &str, map: u64, opts: Opts) -> Ground {
    let mut w = World::load(file).unwrap();
    let new = World::new(w.s.seed, w.s.land.w, 0, Opts { lands: opts.lands, ..Opts::default() });
    w.s.opts = opts;
    let now = w.s.now;
    let mut pool: Vec<Home> = w.homes().filter(|h| h.who.len() >= 3 && h.who.iter().any(|p| p.with != 0 && p.woman && p.age(now) < 35.0) && h.fed > 0.9).cloned().collect();
    pool.sort_by_key(|h| h.id);
    // Good places first: by a river, not steep, where something that can be sown grows well.
    let mut v: Vec<(f32, usize)> = (0..w.sq.len()).filter(|&i| w.s.land.sq[i].land && w.sq[i].place.water && w.s.land.sq[i].steep < 150.0).map(|i| (best_plant(&w, i).1, i)).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let site = v.into_iter().map(|x| x.1).collect();
    Ground { w, fresh: new.sq, pool, l: Luck::new(map, 0, 0, 90), site }
}
/// The plant that feeds most here, and kcal from a well kept ha (as it comes, before cooking).
fn best_plant(w: &World, i: usize) -> (usize, f32) {
    let (s, g) = (&w.s, &w.s.land.sq[i]);
    (0..s.kinds.plants.len()).filter(|&p| s.kinds.plants[p].sow).map(|p| {
        let x = patch(w, i, p, 1.0, 0);
        let x = Patch { sown: s.kinds.plants[p].seed, ready: 1.0, weeded: 1.0, fenced: 1.0, ..x };
        (p, (x.promise(&s.kinds, g.warm, g.rain) - s.kinds.plants[p].seed) * s.kinds.food(s.foods[s.seed_food[p]]).cooked)
    }).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
}
fn patch(w: &World, i: usize, p: usize, ha: f32, by: u32) -> Patch {
    Patch { sq: 0, by, bare: 0.0, ha, line: Line { kind: p as u8, ..Default::default() }, sown: 0.0, sown_month: 0, ready: 0.0, soil: (0.5 + 0.6 * w.s.land.sq[i].soil).min(1.3), water: 0.0, weeded: 0.0, fenced: 0.0, ripe: 0.0, stood: 0.0, led: 0.0, idle: 0 }
}

impl Ground {
    /// These squares are empty again, as before anybody came. The squares around them stay as they grew, with all who live there; what lies
    /// further away than `r` becomes sea, so that a hundred years take minutes.
    fn clear(&mut self, at: &[usize], r: i32) {
        let w = self.w.s.land.w as i32;
        let far = |i: usize, j: usize| { let (i, j) = (i as i32, j as i32); (i % w - j % w).abs().max((i / w - j / w).abs()) };
        for i in 0..self.w.sq.len() {
            if at.contains(&i) { self.w.sq[i] = std::mem::take(&mut self.fresh[i]); }
            else if at.iter().all(|&j| far(i, j) > r) { self.w.s.land.sq[i].land = false; self.w.s.land.across[i].clear(); self.w.sq[i] = Default::default(); }
        }
    }
    /// A family of the grown world comes to live here, as if it had always done so. Nobody here has done anything to them yet.
    fn family(&mut self, i: usize) -> usize {
        let now = self.w.s.now;
        let mut h = self.pool[self.l.below(self.pool.len())].clone();
        h.id = self.l.next() | 1;
        let ids: HashMap<u64, u64> = h.who.iter().map(|p| (p.id, self.l.next() | 1)).collect();
        for p in &mut h.who { p.id = ids[&p.id]; p.with = ids.get(&p.with).copied().unwrap_or(0); p.mother = ids.get(&p.mother).copied().unwrap_or(p.mother); p.father = ids.get(&p.father).copied().unwrap_or(p.father); }
        h.sq = i as u32;
        h.since = now - 80;
        h.social = Default::default();
        h.plots.clear();
        h.deeds.clear();
        h.rows.clear();
        h.links.clear();
        h.tried.clear();
        h.stuck = None;
        h.next = None;
        h.stale = true;
        h.food = [0.0; FOODS];
        self.w.sq[i].homes.push(h);
        let j = self.w.sq[i].homes.len() - 1;
        // A good year's food, of what grows here, and how to cook it.
        let (p, _) = best_plant(&self.w, i);
        self.cooks(i, j, p);
        let f = self.w.s.seed_food[p];
        let h = &mut self.w.sq[i].homes[j];
        h.food[f] = 1.25 * 4.0 * together::need(h, now) / h.kcal[f].max(500.0);
        j
    }
    /// They know every way of preparing this that works, so that a broken grindstone does not spoil a full store.
    fn cooks(&mut self, i: usize, j: usize, p: usize) {
        let (s, q) = (&self.w.s, &mut self.w.sq[i]);
        let f = s.seed_food[p];
        let h = &mut q.homes[j];
        craft::refresh(s, &q.place, h);
        h.know.retain(|k| !matches!(k.way, Way::Prep(x, _) if x as usize == f));
        for b in 1..8u8 { if craft::prepared(s, &q.place, h, f, b).map_or(false, |x| x.0 > s.raw[f]) {
            let mut k = Known::new(Way::Prep(f as u8, b), 0.0, s.now);
            k.good = 1.0; k.n = 5;
            h.know.push(k);
        } }
        craft::refresh(s, &q.place, h);
    }
    /// They farm: they know the plant that grows best here, how to keep the ground, and have a field that feeds so many homes.
    fn farmer(&mut self, i: usize, j: usize, feeds: f32) {
        let (p, kcal) = best_plant(&self.w, i);
        let now = self.w.s.now;
        let ha = {
            let (s, h) = (&self.w.s, &self.w.sq[i].homes[j]);
            let f = s.seed_food[p];
            feeds * 4.0 * together::need(h, now) / (kcal * h.kcal[f] / s.kinds.food(s.foods[f]).cooked.max(1.0)).max(1.0) * 1.2
        };
        let how = people::ground::LOOSEN | people::ground::CLEAN | people::ground::CLOSE;
        // Sown and tended last season, if this is the time for it.
        let mut x = patch(&self.w, i, p, ha, self.w.sq[i].homes[j].id as u32);
        let wait = (people::ground::ripe_in(&self.w.s, p) - now).rem_euclid(4);
        if wait < 2 { x = Patch { sown: self.w.s.kinds.plants[p].seed * ha, sown_month: 0, ready: 0.8, weeded: 0.8, fenced: 0.8, ..x }; }
        let q = &mut self.w.sq[i];
        q.patches.push(x);
        let at = q.patches.len() as u32 - 1;
        let h = &mut q.homes[j];
        h.know.retain(|k| !matches!(k.way, Way::Field(_)));
        let mut k = Known::new(Way::Field(p as u8), 1500.0, now);
        k.good = 1.0; k.n = 5; k.how = how;
        h.know.push(k);
        h.plots.push(Plot { at, plant: p as u8, acts: how, before: how, ha, hours: 0.0, seed: 0.0, got: 0.0, rate: 1000.0, n: 3 });
        h.skill[Task::Dig as usize] = 1500.0;
    }
    /// Things that many homes of the grown world use, one for each kind of work, best first, that can be made here; with every step from the start.
    fn crafts(&self, i: usize, most: usize) -> Vec<(usize, DesignId, Vec<Known>)> {
        let s = &self.w.s;
        let mut v: BTreeMap<(usize, DesignId), (usize, f32)> = Default::default();
        for h in &self.pool { for u in 0..USES { let d = h.best[u]; if u != PLEASE && d != NONE && !s.nature.t.is_bulk(d) && h.speed[u] > without(u) * 1.3 { let e = v.entry((u, d)).or_default(); e.0 += 1; e.1 += h.speed[u]; } } }
        let mut out: Vec<(f32, usize, DesignId, Vec<Known>)> = vec![];
        for u in 0..USES {
            // What at least twenty homes had, and of that what serves best and can be made with what lies about here.
            let mut c: Vec<(f32, DesignId)> = v.iter().filter(|x| x.0 .0 == u && x.1 .0 >= 20).map(|x| (x.1 .1 / x.1 .0 as f32, x.0 .1)).collect();
            c.sort_by(|a, b| b.0.total_cmp(&a.0));
            for (y, d) in c {
                if let Some(k) = self.steps(i, d) { out.push(((y / without(u).max(1e-3)).ln(), u, d, k)); break; }
            }
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut seen = BTreeSet::new();
        out.into_iter().filter(|x| seen.insert(x.2)).take(most).map(|x| (x.1, x.2, x.3)).collect()
    }
    /// Every step to this thing, as some home knows them, if all it takes lies about here.
    fn steps(&self, i: usize, d: DesignId) -> Option<Vec<Known>> {
        let raws: BTreeSet<DesignId> = self.w.sq[i].place.raws.iter().map(|r| r.0).collect();
        'home: for h in &self.pool {
            let (mut todo, mut out): (Vec<DesignId>, Vec<Known>) = (vec![d], vec![]);
            while let Some(x) = todo.pop() {
                if raws.contains(&x) || out.iter().any(|k| k.gives == x) { continue; }
                let Some(k) = h.know.iter().find(|k| k.gives == x && matches!(k.way, Way::Make(_))) else { continue 'home };
                if out.len() > 24 { continue 'home; }
                let Way::Make(t) = k.way else { unreachable!() };
                for y in [t.on, t.also, t.with, t.fuel] { if y != NONE { todo.push(y); } }
                out.push(*k);
            }
            return Some(out);
        }
        None
    }
    fn gives(&mut self, i: usize, j: usize, u: usize, d: DesignId, n: f32) {
        let now = self.w.s.now;
        let h = &mut self.w.sq[i].homes[j];
        h.add_item(d, n);
        if h.knows(&Way::Use(u as u8, d)).is_none() {
            let v = nature::senses::yields(&self.w.s.nature.m, self.w.s.nature.t.get(d).shape, &self.w.s.nature.t.get(d).can, &self.w.s.nature.t.get(d).speed, u);
            let mut k = Known::new(Way::Use(u as u8, d), v, now);
            k.good = 1.0; k.n = 5;
            h.know.push(k);
        }
        h.stale = true;
    }
    fn knows(&mut self, i: usize, j: usize, steps: &[Known], hours: f32) {
        let now = self.w.s.now;
        let h = &mut self.w.sq[i].homes[j];
        for k in steps {
            h.know.retain(|x| x.gives != k.gives);
            h.know.push(Known { good: 1.5, n: 20, from: 0, since: now - 40, last: now, hours, ..*k });
        }
    }
    /// How many of this a home here uses up in a year: by lying about, and by work.
    fn uses_up(&self, u: usize, d: DesignId) -> f32 {
        let t = &self.w.s.nature.t;
        // Hours a season in this kind of work, as in the grown world.
        let hours = if u < TASKS { 4.0 * self.pool.iter().map(|h| h.work[u]).sum::<f32>() / self.pool.len().max(1) as f32 } else { 0.0 };
        (12.0 / t.months(d).max(1.0) + hours / t.get(d).can.life.max(1.0)) * if u == nature::senses::WEAR { 4.0 } else { 1.0 }
    }
    /// Hours to make one, every step of it, as those who do it in the grown world say.
    fn takes(&self, steps: &[Known]) -> f32 {
        steps.iter().map(|x| {
            let v: Vec<f32> = self.pool.iter().flat_map(|h| h.know.iter()).filter(|k| k.gives == x.gives && matches!(k.way, Way::Make(_)) && k.v[0] < 1e4).map(|k| k.v[0]).collect();
            if v.is_empty() { 10.0 } else { v.iter().sum::<f32>() / v.len() as f32 }
        }).sum()
    }
    /// Of all these crafts those that help most, as many as so many makers can supply so many homes with (2,500 hours a year for a home of makers).
    fn can_supply(&self, crafts: Vec<(usize, DesignId, Vec<Known>)>, homes: usize, makers: usize) -> Vec<(usize, DesignId, Vec<Known>)> {
        let mut left = 2500.0 * makers as f32 / homes as f32;
        crafts.into_iter().filter(|c| { let x = self.uses_up(c.0, c.1) * self.takes(&c.2); if x <= left { left -= x; true } else { false } }).collect()
    }
    /// Everybody has one of each thing (clothes for everybody) and knows what it is good for. How to make these best things only the makers know;
    /// simpler ones everybody can make. There are as many makers of each thing as it takes hours to make what the place uses up in a year.
    fn town(&mut self, i: usize, crafts: &[(usize, DesignId, Vec<Known>)], maker: &dyn Fn(usize) -> bool) {
        let n = self.w.sq[i].homes.len();
        let makers: Vec<usize> = (0..n).filter(|&j| maker(j)).collect();
        let need: Vec<(f32, f32)> = crafts.iter().map(|(u, d, steps)| { let k = self.uses_up(*u, *d); (k, k * self.takes(steps)) }).collect();
        let all: f32 = need.iter().map(|x| x.1).sum::<f32>().max(1e-3);
        if std::env::var("WHY").is_ok() { for ((u, d, _), x) in crafts.iter().zip(&need) { println!("  {:<18} {}: a home uses up {:.1} a year, {:.1} hours for all of them", nature::senses::USE_NAMES[*u], self.w.s.nature.name(*d), x.0, x.1); } println!("  {} makers, each {:.0} hours a year", makers.len(), all * n as f32 / makers.len().max(1) as f32); }
        for j in 0..n {
            self.w.sq[i].homes[j].know.retain(|k| !matches!(k.way, Way::Make(_)) || !crafts.iter().any(|c| c.1 == k.gives));
            for (u, d, _) in crafts {
                let n = if *u == nature::senses::WEAR { self.w.sq[i].homes[j].who.len() as f32 } else { 1.0 };
                self.gives(i, j, *u, *d, n);
            }
        }
        // Whoever is next goes to the craft that is furthest from having enough hands. Each craft gets at least one.
        let mut hands = vec![0.0f32; crafts.len()];
        let mut of: Vec<usize> = vec![];
        for k in 0..makers.len() {
            let c = if k < crafts.len() { k } else { (0..crafts.len()).max_by(|&a, &b| (need[a].1 / hands[a]).total_cmp(&(need[b].1 / hands[b]))).unwrap() };
            hands[c] += 1.0;
            of.push(c);
        }
        for (j, c) in makers.into_iter().zip(of) {
            let (_, d, steps) = &crafts[c];
            self.knows(i, j, steps, 2000.0);
            // Half a year's need of the whole place lies ready.
            self.w.sq[i].homes[j].add_item(*d, (0.5 * need[c].0 * n as f32 / hands[c]).max(1.0).round());
        }
        self.acquainted(i);
    }
    /// They have known each other for years: each has got on well with eight others.
    fn acquainted(&mut self, i: usize) {
        let now = self.w.s.now;
        let ids: Vec<(u64, u64)> = self.w.sq[i].homes.iter().map(|h| (h.id, together::face(h, now))).collect();
        if ids.len() < 2 { return; }
        for j in 0..ids.len() { for _ in 0..8 { let x = ids[self.l.below(ids.len())]; if x.0 != ids[j].0 { let h = self.l.between(5.0, 40.0); self.w.sq[i].homes[j].social.feel(x.0, x.1, h, now); } } }
    }
    /// All of these live by the same sentences, and have so far kept them.
    fn agreed(&mut self, at: &[usize], says: &[Say]) -> u64 {
        let now = self.w.s.now;
        let id = self.l.next() | 1;
        let by = self.w.sq[at[0]].homes[0].who[0].id;
        self.w.s.groups.insert(id, Group { id, says: says.iter().map(|&say| Said { say, by, since: now, kept: 0.9, used: 50, from: 0, why: None }).collect(), of: vec![], since: now - 80, ..Default::default() });
        for &i in at { for h in &mut self.w.sq[i].homes { h.social.of.push(id); for &x in says { h.social.keep_in_mind(x, 20.0); } h.social.heed = 0.4; } }
        id
    }
    /// The best place among those with most good land around them.
    fn place(&self, r: i32) -> usize {
        let good = self.site.iter().take(60).map(|&i| self.around(i, r).len()).max().unwrap();
        *self.site.iter().find(|&&i| self.around(i, r).len() >= good).unwrap()
    }
    /// Squares around it where something can be grown, nearest first.
    fn around(&self, i: usize, r: i32) -> Vec<usize> {
        let (w, h) = (self.w.s.land.w as i32, self.w.s.land.h as i32);
        let (x, y) = (i as i32 % w, i as i32 / w);
        let mut v: Vec<(i32, usize)> = (-r..=r).flat_map(|b| (-r..=r).map(move |a| (a, b))).filter(|&(a, b)| (a, b) != (0, 0) && x + a >= 0 && x + a < w && y + b >= 0 && y + b < h).map(|(a, b)| (a * a + b * b, ((y + b) * w + x + a) as usize)).filter(|x| self.w.s.land.sq[x.1].land && best_plant(&self.w, x.1).1 > 3e5).collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }
}

fn say(when: What, who: Who, act: Act, toward: Who, much: u8) -> Say { Say { when, by: 0, to: 0, who, who_is: 0, act, toward, toward_is: 0, much } }
/// "When somebody brings in a lot, the one who did it gives a quarter of it to the common heap. When somebody goes hungry, the common heap
/// gives as much to them. When somebody takes from somebody, all of us hit the one who did it."
fn heap() -> [Say; 3] {
    [say(What::Got, Who::Doer, Act::Give, Who::Heap, 1), say(What::Hungry, Who::Heap, Act::Give, Who::Other, 3), say(What::Took, Who::All, Act::Hit, Who::Doer, 3)]
}

/// What the test looks at, by stage: the places that matter, what was known at the start.
pub struct Start { pub places: Vec<usize>, pub homes: Vec<usize>, pub people: usize, pub group: u64, pub only: Vec<Vec<DesignId>>, pub lost: BTreeSet<DesignId>, pub machines: Vec<DesignId>, goods: Vec<(DesignId, usize)>, best: [f32; USES], kinds: BTreeSet<(usize, u32)>, says: BTreeSet<About> }

/// `books`: with the marks (or, for comparison, without).
pub fn build(kind: usize, file: &str, map: u64, opts: Opts, books: bool) -> (World, Start) {
    let mut g = ground(file, map, opts);
    let mut t = Start { places: vec![], homes: vec![], people: 0, group: 0, only: vec![], lost: Default::default(), machines: vec![], goods: vec![], best: [0.0; USES], kinds: Default::default(), says: Default::default() };
    // Whatever anybody in the grown world had agreed on is not new.
    let known: BTreeSet<About> = g.w.s.groups.values().flat_map(|x| x.says.iter().map(|y| about(&y.say))).collect();
    match kind {
        0 => {
            let i = g.place(1);
            for (q, f) in g.w.sq.iter_mut().zip(&mut g.fresh) { *q = std::mem::take(f); }
            g.w.s.groups.clear();
            let mut l = Luck::new(map, 0, 0, 91);
            for a in [vec![i], g.around(i, 1).into_iter().take(3).collect()].concat() { for _ in 0..3 { g.w.new_home(a, &mut l); } t.places.push(a); }
        }
        1 => {
            let i = g.place(1);
            g.clear(&[i], 2);
            for _ in 0..60 { let j = g.family(i); g.farmer(i, j, 1.0); }
            g.acquainted(i);
            t.places = vec![i];
        }
        2 => {
            let i = g.place(1);
            g.clear(&[i], 2);
            for k in 0..400 { let j = g.family(i); if k % 4 != 0 { g.farmer(i, j, 1.4); } }
            let c = g.can_supply(g.crafts(i, 25), 400, 100);
            t.goods = c.iter().map(|x| (x.1, x.0)).collect();
            g.town(i, &c, &|j| j % 4 == 0);
            t.places = vec![i];
        }
        3 => {
            let i = g.place(1);
            let around = g.around(i, 1);
            g.clear(&[vec![i], around.clone()].concat(), 1);
            let c = g.can_supply(g.crafts(i, 25), 2000, 800);
            for k in 0..2000 { let j = g.family(i); if k % 5 < 3 { g.farmer(i, j, 1.8); } }
            g.town(i, &c, &|j| j % 5 >= 3);
            for &a in &around { for _ in 0..100 { let j = g.family(a); g.farmer(a, j, 1.4); } g.acquainted(a); }
            t.places = [vec![i], around].concat();
            t.group = g.agreed(&t.places.clone(), &heap());
        }
        4 => {
            let i = g.place(1);
            let b = g.around(i, 1)[0];
            g.clear(&[i, b], 2);
            let (ca, cb) = (g.crafts(i, 25), g.crafts(b, 25));
            // Every second craft is known in the one city only, the others in the other one only.
            let all = g.can_supply(ca.iter().filter(|x| cb.iter().any(|y| y.1 == x.1)).cloned().collect(), 800, 200);
            let part = |k: usize| all.iter().enumerate().filter(|x| x.0 % 2 == k).map(|x| x.1.clone()).collect::<Vec<_>>();
            for (k, a) in [i, b].into_iter().enumerate() {
                for n in 0..400 { let j = g.family(a); if n % 4 != 0 { g.farmer(a, j, 1.4); } }
                // Everybody has everything; each city can make only its own half. What it makes of that is enough for both.
                let own = part(k);
                t.only.push(own.iter().map(|x| x.1).collect());
                for j in 0..400 {
                    g.w.sq[a].homes[j].know.retain(|x| !matches!(x.way, Way::Make(_)) || !all.iter().any(|c| c.1 == x.gives));
                    for (u, d, _) in &all { let n = if *u == nature::senses::WEAR { g.w.sq[a].homes[j].who.len() as f32 } else { 1.0 }; g.gives(a, j, *u, *d, n); }
                }
                g.town(a, &own, &|j| j % 4 == 0);
                g.w.sq[a].works[people::works::PATH] = 20.0 * people::works::size(&g.w.s, &g.w.sq[a], a, people::works::PATH);
            }
            t.places = vec![i, b];
        }
        5 => {
            let i = g.place(3);
            let around: Vec<usize> = g.around(i, 3).into_iter().take(20).collect();
            g.clear(&[vec![i], around.clone()].concat(), 1);
            let c = g.can_supply(g.crafts(i, 25), 1000, 200);
            for _ in 0..200 { g.family(i); }
            g.town(i, &c, &|_| true);
            for &a in &around { for _ in 0..40 { let j = g.family(a); g.farmer(a, j, 1.4); } g.acquainted(a); }
            t.places = [vec![i], around].concat();
            t.group = g.agreed(&t.places.clone(), &heap());
        }
        6 => {
            let i = g.place(1);
            g.clear(&[i], 2);
            for _ in 0..200 { let j = g.family(i); g.farmer(i, j, 1.0); }
            let c = g.crafts(i, 24);
            // One row of marks for each step of each craft. Everybody knows what each mark stands for.
            let mut part_of: Vec<people::marks::Part> = vec![];
            let mut rows: Vec<([u16; people::marks::LONG], DesignId)> = vec![];
            let mut all: Vec<(Way, DesignId)> = vec![];
            for (u, d, steps) in &c { for k in steps { if !all.iter().any(|x| x.1 == k.gives) { all.push((k.way, k.gives)); } } all.push((Way::Use(*u as u8, *d), NONE)); }
            for (way, d) in &all {
                let m = people::marks::parts(way, 0).map(|p| p.map_or(0, |p| 1 + part_of.iter().position(|x| *x == p).unwrap_or_else(|| { part_of.push(p); part_of.len() - 1 }) as u16));
                rows.push((m, *d));
            }
            t.lost = all.iter().filter(|x| x.1 != NONE).map(|x| x.1).collect();
            let now = g.w.s.now;
            // Nor does anybody around know.
            for q in &mut g.w.sq { for h in &mut q.homes { h.know.retain(|k| !matches!(k.way, Way::Make(_))); h.rows.clear(); h.links.clear(); } }
            for j in 0..200 {
                let h = &mut g.w.sq[i].homes[j];
                h.links = part_of.iter().enumerate().map(|(m, p)| people::marks::Link { mark: m as u16 + 1, part: *p, n: 20, last: now }).collect();
                h.marking = 0.5;
                if books && j < 20 {
                    // The things that last longest carry them.
                    let on = h.items.iter().max_by(|a, b| g.w.s.nature.t.months(a.d).total_cmp(&g.w.s.nature.t.months(b.d))).map(|x| x.d);
                    let Some(on) = on else { continue };
                    for k in 0..20 { let r = &rows[(j * 20 + k) % rows.len()]; if !h.rows.iter().any(|x| x.marks == r.0) { h.rows.push(people::marks::Row { on, marks: r.0, by: 1, when: now }); } }
                }
            }
            g.acquainted(i);
            t.places = vec![i];
        }
        _ => {
            // Where water runs fastest, of the places where something grows and there is all a mill takes.
            let mut v: Vec<usize> = (0..g.w.sq.len()).filter(|&i| g.w.s.land.sq[i].land && best_plant(&g.w, i).1 > 1.5e6).collect();
            v.sort_by(|a, b| g.w.s.land.flows(*b).0.total_cmp(&g.w.s.land.flows(*a).0));
            let i = v.iter().copied().take(20).find(|&i| machine(&mut g, i, true).is_some()).unwrap_or(v[0]);
            g.clear(&[i], 2);
            for k in 0..100 { let j = g.family(i); if k % 10 < 3 { g.farmer(i, j, 4.0); } }
            let c = g.can_supply(g.crafts(i, 25), 100, 50);
            g.town(i, &c, &|j| j % 10 >= 3);
            let ox = g.w.s.kinds.beasts.iter().position(|b| b.pull >= 1.0).unwrap();
            let now = g.w.s.now;
            let mill = machine(&mut g, i, true);
            let plough = drawn_by_oxen(&g, i).or_else(|| by_a_cord(&mut g, i));
            for j in 0..100 {
                if j % 10 < 3 {
                    let h = &mut g.w.sq[i].homes[j];
                    h.herd = vec![Herd { kind: ox as u8, n: 4.0, tame: 1.0 }];
                    if h.knows(&Way::Keep(ox as u8)).is_none() { let mut k = Known::new(Way::Keep(ox as u8), 0.0, now); k.good = 1.0; h.know.push(k); }
                    if let Some((d, steps)) = &plough { g.gives(i, j, Task::Dig as usize, *d, 1.0); g.knows(i, j, steps, 200.0); }
                }
                if let Some((d, steps)) = &mill { g.gives(i, j, Task::Grind as usize, *d, 1.0); if j % 10 == 5 { g.knows(i, j, steps, 200.0); } }
            }
            t.machines = [&plough, &mill].iter().filter_map(|x| x.as_ref().map(|x| x.0)).collect();
            t.places = vec![i];
        }
    }
    let World { s, sq, .. } = &mut g.w;
    // Nobody has to forget on the first day what was put into their heads: they lose what is of least use, as always, but not what was just given.
    for q in sq.iter_mut() { for h in &mut q.homes { h.forget(s.now, s.opts.hands); craft::refresh(s, &q.place, h); } }
    together::count(&mut g.w.s.groups, &mut g.w.sq, g.w.s.now);
    t.homes = t.places.iter().map(|&i| g.w.sq[i].homes.len()).collect();
    t.people = if kind == 0 { g.w.people() } else { t.places.iter().map(|&i| g.w.sq[i].homes.iter().map(|h| h.who.len()).sum::<usize>()).sum() };
    for h in g.w.homes() { for u in 0..USES { if u != PLEASE { t.best[u] = t.best[u].max(h.speed[u]); } } }
    t.kinds = kinds(&g.w, None, &|_, _| true).into_keys().collect();
    t.says = known;
    for x in g.w.s.groups.values() { for y in &x.says { t.says.insert(about(&y.say)); } }
    (g.w, t)
}
/// What digs best when oxen draw it, of all that somebody in the grown world knows how to make, if it can be made here.
fn drawn_by_oxen(g: &Ground, i: usize) -> Option<(DesignId, Vec<Known>)> {
    let n = &g.w.s.nature;
    let power = Power { beasts: 4.0, ..g.w.sq[i].place.power };
    let all: BTreeSet<DesignId> = g.pool.iter().flat_map(|h| h.know.iter().filter_map(|k| match k.way { Way::Use(u, d) if u as usize == Task::Dig as usize => Some(d), _ => None })).collect();
    let mut v: Vec<(f32, DesignId)> = all.into_iter().map(|d| { let c = n.t.get(d).can; (speeds(&c, &power, driven(&c, &power))[Task::Dig as usize] * (n.t.months(d) / 12.0).min(1.0), d) }).filter(|x| x.0 > 3.0).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.into_iter().take(200).find_map(|(y, d)| g.steps(i, d).map(|k| { if std::env::var("WHY").is_ok() { println!("  plough {}: {y:.1}, {} steps, lasts {:.0} months", n.name(d), k.len(), n.t.months(d)); } (d, k) }))
}
/// Nobody in the grown world has thought of it: what digs well, with a strong cord on it by which oxen pull.
fn by_a_cord(g: &mut Ground, i: usize) -> Option<(DesignId, Vec<Known>)> {
    use nature::acts::{Act as A, Try};
    let now = g.w.s.now;
    let all: BTreeSet<DesignId> = g.pool.iter().flat_map(|h| h.know.iter().map(|k| k.gives)).filter(|d| *d != NONE).collect();
    let n = &g.w.s.nature;
    let (mut cords, mut poles): (Vec<DesignId>, Vec<DesignId>) = (vec![], vec![]);
    for d in all { let x = n.t.get(d); if x.can.bind > 400.0 && x.can.bendy > 0.5 { cords.push(d); } else if x.can.reach > 0.8 && x.speed[Task::Dig as usize] > 0.15 { poles.push(d); } }
    cords.sort_by(|a, b| n.t.get(*b).can.bind.total_cmp(&n.t.get(*a).can.bind));
    poles.sort_by(|a, b| n.t.get(*b).speed[Task::Dig as usize].total_cmp(&n.t.get(*a).speed[Task::Dig as usize]));
    let cords: Vec<_> = cords.into_iter().take(60).filter_map(|d| g.steps(i, d).map(|k| (d, k))).take(4).collect();
    let poles: Vec<_> = poles.into_iter().take(60).filter_map(|d| g.steps(i, d).map(|k| (d, k))).take(4).collect();
    let power = Power { beasts: 4.0, ..g.w.sq[i].place.power };
    let mut best: Option<(f32, DesignId, Vec<Known>)> = None;
    for (c, a) in &cords { for (p, b) in &poles {
        let n = &mut g.w.s.nature;
        let t = n.plain(&Try { also: *c, joint: Joint::Tied, ..Try::new(A::Join, *p) });
        let Ok(o) = n.attempt(&t) else { continue };
        let d = o.made[0].0;
        let y = speeds(&n.t.get(d).can, &power, true)[Task::Dig as usize];
        if y > 3.0 && best.as_ref().map_or(true, |x| y > x.0) { let mut k = Known::new(Way::Make(t), 0.0, now); k.gives = d; best = Some((y, d, [a.clone(), b.clone(), vec![k]].concat())); }
    } }
    if std::env::var("WHY").is_ok() { println!("  {} cords, {} poles, plough {:?}", cords.len(), poles.len(), best.as_ref().map(|x| (x.0, g.w.s.nature.name(x.1), x.2.len()))); }
    best.map(|x| (x.1, x.2))
}
/// Every step to a mill turned by water, with what lies about here. None: something is missing.
fn machine(g: &mut Ground, i: usize, mill: bool) -> Option<(DesignId, Vec<Known>)> {
    use nature::acts::{Act as A, Try};
    let place = g.w.sq[i].place.clone();
    let now = g.w.s.now;
    let n = &mut g.w.s.nature;
    let wood = place.raws.iter().filter(|r| matches!(r.1, craft::Raw::Wood)).map(|r| r.0).next()?;
    let stones: Vec<DesignId> = place.raws.iter().filter(|r| matches!(r.1, craft::Raw::Stone { loose: false, .. })).map(|r| r.0).collect();
    let mut best: Option<(f32, DesignId, Vec<Known>)> = None;
    for &a in &stones { for &b in &stones {
        let mut steps: Vec<Known> = vec![];
        let mut go = |n: &mut nature::acts::Nature, t: Try| -> Option<DesignId> { let t = n.plain(&t); let d = match n.attempt(&t) { Ok(o) => o.made[0].0, Err(e) => { if std::env::var("WHY").is_ok() { println!("    {:?} {} with {}: {e:?}", t.act, n.name(t.on), if t.with == NONE { "hands".into() } else { n.name(t.with) }); } return None } }; if !steps.iter().any(|k| k.gives == d) { let mut k = Known::new(Way::Make(t), 0.0, now); k.gives = d; steps.push(k); } Some(d) };
        let d = (|| {
            let lump = go(n, Try { form: Form::Lump, size: 4, ..Try::new(A::Strike, a) })?;
            let flake = go(n, Try { with: lump, form: Form::Flake, size: 3, ..Try::new(A::Strike, a) })?;
            let handle = go(n, Try { with: flake, form: Form::Rod, size: 3, ..Try::new(A::Cut, wood) })?;
            let axe = go(n, Try { also: handle, with: flake, joint: Joint::Socket, ..Try::new(A::Join, flake) }).unwrap_or(flake);
            if mill {
                let pole = go(n, Try { with: axe, form: Form::Rod, size: 6, ..Try::new(A::Cut, wood) })?;
                let board = go(n, Try { with: axe, form: Form::Sheet, size: 4, ..Try::new(A::Cut, wood) })?;
                let boards = go(n, Try { size: 3, ..Try::new(A::Lay, board) })?;
                let disc = go(n, Try { with: axe, form: Form::Disc, size: 6, ..Try::new(A::Cut, wood) })?;
                let wheel = go(n, Try { also: boards, with: axe, joint: Joint::Socket, ..Try::new(A::Join, disc) })?;
                let turning = go(n, Try { also: pole, with: axe, joint: Joint::Pivot, ..Try::new(A::Join, wheel) })?;
                let stone = [A::Strike, A::Rub].into_iter().find_map(|x| go(n, Try { with: lump, form: Form::Disc, size: 7, ..Try::new(x, b) }))?;
                go(n, Try { also: stone, with: axe, joint: Joint::Socket, ..Try::new(A::Join, turning) })
            } else {
                let pole = go(n, Try { with: axe, form: Form::Rod, size: 6, ..Try::new(A::Cut, wood) })?;
                let blade = go(n, Try { with: lump, form: Form::Flake, size: 4, ..Try::new(A::Strike, b) })?;
                go(n, Try { also: pole, with: axe, joint: Joint::Socket, ..Try::new(A::Join, blade) })
            }
        })();
        let Some(d) = d else { continue };
        let power = Power { beasts: 2.0, ..place.power };
        let y = speeds(&n.t.get(d).can, &power, true)[if mill { Task::Grind } else { Task::Dig } as usize];
        if best.as_ref().map_or(true, |x| y > x.0) { best = Some((y, d, steps)); }
    } }
    let (y, d, steps) = best.filter(|x| x.0 > 5.0)?;
    if std::env::var("WHY").is_ok() { let c = n.t.get(d).can; println!("  {}: {y:.2}, {} steps, beam {:.1} mill {:.3} catch {:.2} holds {:.2} fine {:.1}, lasts {:.0} months; by hand {:.2}", n.name(d), steps.len(), c.beam, c.mill, c.catch, c.holds, c.fine, n.t.months(d), speeds(&c, &Power::default(), false)[if mill { Task::Grind } else { Task::Dig } as usize]); }
    Some((d, steps))
}
fn homes<'a>(w: &'a World, at: Option<&'a [usize]>) -> Box<dyn Iterator<Item = &'a Home> + 'a> { match at { Some(v) => Box::new(v.iter().flat_map(|&i| w.sq[i].homes.iter())), None => Box::new(w.homes()) } }
fn kinds(w: &World, at: Option<&[usize]>, keep: &dyn Fn(usize, f32) -> bool) -> BTreeMap<(usize, u32), usize> {
    let mut c = BTreeMap::new();
    for h in homes(w, at) { for u in 0..USES { if u != PLEASE && h.best[u] != NONE && h.speed[u] > without(u) * 1.05 && keep(u, h.speed[u]) { *c.entry((u, w.s.nature.t.look(h.best[u]))).or_default() += 1; } } }
    c
}
/// What an agreement is about: at what event who does what to whom. How much, and only the old or the strong, is not counted as something new.
type About = (u8, u8, u8, u8);
/// Agreements that at least twenty homes here live by.
fn says(w: &World, at: Option<&[usize]>) -> BTreeMap<About, String> {
    let mut n: BTreeMap<u64, usize> = Default::default();
    for h in homes(w, at) { for g in &h.social.of { *n.entry(*g).or_default() += 1; } }
    w.s.groups.values().filter(|g| n.get(&g.id).map_or(false, |x| *x >= 20)).flat_map(|g| g.says.iter().filter(|x| x.used > 3 && x.kept > 0.3).map(|x| (about(&x.say), x.say.text()))).collect()
}
fn about(x: &Say) -> About { (x.when as u8, x.who as u8, x.act as u8, x.toward as u8) }

/// The harvest fails, three quarters of all stores are gone, and one in four dies.
pub fn blow(w: &mut World) {
    let mut l = Luck::new(w.s.seed, w.s.now as u32, 0, 92);
    for q in &mut w.sq {
        for p in &mut q.patches { p.sown = 0.0; p.ripe = 0.0; }
        for (_, p) in &mut q.heaps { for x in p { x.1 *= 0.25; } }
        for h in &mut q.homes {
            for f in &mut h.food { *f *= 0.25; }
            let gone: Vec<u64> = h.who.iter().filter(|_| l.chance(0.25)).map(|p| p.id).collect();
            h.who.retain(|p| !gone.contains(&p.id));
            for p in &mut h.who { if gone.contains(&p.with) { p.with = 0; } }
            h.stale = true;
        }
        q.homes.retain(|h| !h.who.is_empty());
    }
}

/// One look: people, homes in the first place (against the start), and what the stage is about.
fn look(kind: usize, w: &World, t: &Start, field: f32) -> (bool, String) {
    let now = w.s.now;
    let need = |h: &Home| together::need(h, now).max(1.0);
    let at = |i: usize| &w.sq[t.places[i]].homes;
    let stay = |i: usize| at(i).len() as f32 / t.homes[i].max(1) as f32;
    let share = |v: &[Home], f: &dyn Fn(&Home) -> bool| v.iter().filter(|h| f(h)).count() as f32 / v.len().max(1) as f32;
    let live = |h: &Home| (h.social.long[0] - h.social.long[1]) / need(h) >= 0.5;
    let here: usize = t.places.iter().map(|&i| w.sq[i].homes.iter().map(|h| h.who.len()).sum::<usize>()).sum();
    let mut out = format!("people {here} of {} fed {:.2} here {}", w.people(), w.homes().map(|h| h.fed).sum::<f32>() / w.homes().count().max(1) as f32, at(0).len());
    let ok = match kind {
        0 => { out = out.replacen(&format!("people {here}"), &format!("people {}", w.people()), 1); w.people() as f32 >= 0.8 * t.people as f32 }
        1 => { out += &format!(" fields {field:.2} farm {:.2}", share(at(0), &|h| !h.plots.is_empty())); stay(0) >= 0.8 && field >= 0.3 }
        2 => { let c = share(at(0), &live); out += &format!(" live by a craft {c:.3} fields {field:.2} farm {:.2}", share(at(0), &|h| !h.plots.is_empty())); stay(0) >= 0.8 && c >= 0.1 }
        3 => { let c = share(at(0), &|h| h.plots.is_empty() && h.fed >= 0.9); out += &format!(" fed without a field {c:.2} live by a craft {:.3} fields {field:.2}", share(at(0), &live)); stay(0) >= 0.8 && c >= 0.2 }
        4 => {
            let u: Vec<f32> = (0..2).map(|k| share(at(k), &|h| h.items.iter().any(|x| t.only[1 - k].contains(&x.d)))).collect();
            out += &format!(" and {} use what only the others made {:.2} {:.2} live by a craft {:.3}", at(1).len(), u[0], u[1], share(at(0), &live));
            stay(0) >= 0.8 && stay(1) >= 0.8 && u.iter().all(|x| *x >= 0.25)
        }
        5 => {
            let g = w.s.groups.get(&t.group);
            let c = g.map_or(0.0, |g| if g.says.iter().any(|x| x.kept > 0.3) { w.homes().filter(|h| h.social.of.contains(&t.group)).count() as f32 / w.homes().count().max(1) as f32 } else { 0.0 });
            out += &format!(" valleys lived in {} live by the agreement {c:.2} fields {field:.2} kept {:?}", (1..t.places.len()).filter(|&i| at(i).len() >= 10).count(), g.map_or(vec![], |g| g.says.iter().map(|x| (x.kept * 100.0).round() / 100.0).collect::<Vec<_>>()));
            stay(0) >= 0.8 && c >= 0.5
        }
        6 => {
            let mut c: BTreeMap<DesignId, usize> = Default::default();
            for h in w.homes() { for k in &h.know { if matches!(k.way, Way::Make(_)) && t.lost.contains(&k.gives) { *c.entry(k.gives).or_default() += 1; } } }
            let k = c.values().filter(|x| **x >= 5).count();
            out += &format!(" known again {k} of {} rows {} links {:.0} read {}", t.lost.len(), w.homes().map(|h| h.rows.len()).sum::<usize>(), w.homes().map(|h| h.links.len()).sum::<usize>() as f32 / w.homes().count().max(1) as f32, w.log.read);
            k * 2 >= t.lost.len()
        }
        _ => {
            // More than three times what the best tool gives by hand: beasts or water do it.
            let by = |h: &Home, u: Task| h.speed[u as usize] > if u as usize == Task::Dig as usize { 3.0 } else { 5.0 };
            let m = |u: Task| share(at(0), &|h| by(h, u));
            let any = share(at(0), &|h| by(h, Task::Dig) || by(h, Task::Grind));
            let f = share(at(0), &|h| !h.plots.is_empty());
            out += &format!(" plough {:.2} mill {:.2} farm {f:.2} fields {field:.2} live by a craft {:.3}", m(Task::Dig), m(Task::Grind), share(at(0), &live));
            stay(0) >= 0.8 && any >= 0.5 && f <= 0.5
        }
    };
    (ok, out)
}

/// `run stages --kind 0 --map 163 --load FILE [--years 100] [--blow 30] [--books 0] [--every 10]`
pub fn run(kind: usize, file: &str, map: u64, opts: Opts, years: i32, hit: i32, books: bool, every: i32, most: f32) {
    let c = std::time::Instant::now();
    let (mut w, t) = build(kind, file, map, opts, books);
    let from = w.s.now / 4;
    println!("{} map {map}: {} people, {} homes on the land, first place {:?}{}", NAMES[kind], t.people, w.homes().count(), t.homes.first(), if t.machines.is_empty() { String::new() } else { format!(", {}", t.machines.iter().map(|d| w.s.nature.name(*d)).collect::<Vec<_>>().join("; ")) });
    println!("Y 0 {}", look(kind, &w, &t, 0.0).1);
    let show = std::env::var("WHY").is_ok();
    if show { why(&w, &t, 0); }
    let (mut ok, mut field, mut stuck) = (false, 0.0f32, 0);
    let mut d = Diary::default();
    let mut got: HashMap<u64, f32> = HashMap::new();
    let (mut grown, mut eaten) = (0.0f32, 0.0f32);
    for y in 1..=years {
        if y == hit { blow(&mut w); }
        let was = who_where(&w, &t);
        let homes_was = homes_here(&w, &t);
        for q in 0..4 {
            w.season();
            if show && (y <= 3 || y % 10 == 0 && q == 3) { why(&w, &t, y * 10 + q); }
            // What came home from their own fields this season.
            for h in t.places.iter().flat_map(|&i| &w.sq[i].homes) {
                let g = h.plots.iter().map(|p| p.got).sum::<f32>();
                let old = got.insert(h.id, g).unwrap_or(0.0);
                grown += if g >= old { g - old } else { g };
                eaten += together::need(h, w.s.now);
            }
        }
        // Over the last few years.
        field = if y == 1 { grown / eaten.max(1.0) } else { 0.7 * field + 0.3 * grown / eaten.max(1.0) };
        (grown, eaten) = (0.0, 0.0);
        d.year(&w, &t, &was, &homes_was);
        if y % every == 0 || y == 1 || y == 3 || y == 5 || y == years {
            let (o, x) = look(kind, &w, &t, field);
            ok = o;
            println!("Y {y} {x}");
            println!("  D {}", d.text(&w, &t));
            d = Diary::default();
        }
        if w.people() == 0 { break; }
        if c.elapsed().as_secs_f32() > most { stuck = y; ok = look(kind, &w, &t, field).0; println!("STUCK in year {y}"); break; }
    }
    let homes = if kind == 0 { w.homes().count() } else { t.places.iter().map(|&i| w.sq[i].homes.len()).sum() };
    let least = (homes / 20).max(5);
    let new: Vec<_> = kinds(&w, if kind == 0 { None } else { Some(&t.places) }, &|u, y| y > t.best[u] * 1.05).into_iter().filter(|(k, n)| *n >= least && !t.kinds.contains(k)).collect();
    let agreed: Vec<String> = says(&w, if kind == 0 { None } else { Some(&t.places) }).into_iter().filter(|x| !t.says.contains(&x.0)).map(|x| x.1).collect();
    let people = if kind == 0 { w.people() } else { t.places.iter().map(|&i| w.sq[i].homes.iter().map(|h| h.who.len()).sum::<usize>()).sum() };
    for ((u, _), n) in &new { println!("NEW {} in {n} homes", nature::senses::USE_NAMES[*u]); }
    for a in agreed.iter().take(6) { println!("SAID {a}"); }
    println!("END {} map {map} from {from} blow {hit} books {} stuck {stuck} | lives_on {} people {} of {} new_things {} new_agreements {} secs {:.0}", NAMES[kind], books as u8, ok as u8, people, t.people, new.len(), agreed.len(), c.elapsed().as_secs_f32());
}
/// What happened to those who lived in the places of this stage: born, dead, gone elsewhere, come from elsewhere; and how those who went were off.
#[derive(Default)]
struct Diary { born: usize, died: usize, left: usize, came: usize, homes: f32, went: [f32; 4], stayed: [f32; 4], n: usize }
fn who_where(w: &World, t: &Start) -> std::collections::HashSet<u64> { t.places.iter().flat_map(|&i| &w.sq[i].homes).flat_map(|h| h.who.iter().map(|p| p.id)).collect() }
/// For each home here: hunger stilled, years of food, whether they have something to dig with, whether they have a field.
fn homes_here(w: &World, t: &Start) -> HashMap<u64, [f32; 4]> {
    t.places.iter().flat_map(|&i| &w.sq[i].homes).map(|h| (h.id, [h.fed, (h.store() / 4.0 / together::need(h, w.s.now).max(1.0)).min(9.0), (h.speed[Task::Dig as usize] > 0.05) as u8 as f32, !h.plots.is_empty() as u8 as f32])).collect()
}
impl Diary {
    fn year(&mut self, w: &World, t: &Start, was: &std::collections::HashSet<u64>, homes: &HashMap<u64, [f32; 4]>) {
        let here = who_where(w, t);
        let all: std::collections::HashSet<u64> = w.homes().flat_map(|h| h.who.iter().map(|p| p.id)).collect();
        self.died += was.iter().filter(|x| !all.contains(x)).count();
        self.left += was.iter().filter(|x| all.contains(x) && !here.contains(x)).count();
        let new = |h: &Home| h.who.iter().filter(|p| !was.contains(&p.id)).map(|p| (p.born > w.s.now - 5) as usize).fold((0, 0), |a, b| (a.0 + b, a.1 + 1 - b));
        for h in t.places.iter().flat_map(|&i| &w.sq[i].homes) { let (b, c) = new(h); self.born += b; self.came += c; }
        let there: std::collections::HashSet<u64> = t.places.iter().flat_map(|&i| &w.sq[i].homes).map(|h| h.id).collect();
        for (id, x) in homes { let to = if there.contains(id) { &mut self.stayed } else { self.homes += 1.0; &mut self.went }; for k in 0..4 { to[k] += x[k]; } self.n += there.contains(id) as usize; }
    }
    fn text(&self, w: &World, t: &Start) -> String {
        let f = |v: &[f32; 4], n: f32| format!("fed {:.2} store {:.2} dig {:.2} field {:.2}", v[0] / n.max(1.0), v[1] / n.max(1.0), v[2] / n.max(1.0), v[3] / n.max(1.0));
        let h: Vec<&Home> = t.places.iter().flat_map(|&i| &w.sq[i].homes).collect();
        let n = h.len().max(1) as f32;
        let has = |u: usize| h.iter().filter(|h| h.speed[u] > without(u).max(0.01) * 1.3).count() as f32 / n;
        format!("born {} died {} left {} came {} | homes gone {}: {} | stayed: {} | now with tools to dig {:.2} grind {:.2} cut {:.2} clothes {:.2} | makes known {:.1} | swaps {} given {:.0} took {} hours own {:.0} others {:.0}", self.born, self.died, self.left, self.came, self.homes, f(&self.went, self.homes), f(&self.stayed, self.n as f32),
            has(Task::Dig as usize), has(Task::Grind as usize), has(Task::CutSoft as usize), h.iter().map(|h| h.worn).sum::<f32>() / n, h.iter().map(|h| h.know.iter().filter(|k| matches!(k.way, Way::Make(_))).count()).sum::<usize>() as f32 / n, w.log.deals.swaps, w.log.deals.given / 1e6, w.log.deals.took, w.log.own, w.log.others)
    }
}
/// Single families, so that nobody has to guess from averages.
fn why(w: &World, t: &Start, y: i32) {
    // What of each craft lies with those who know how it is made, and how many of the others have one.
    for (d, u) in t.goods.iter().take(6) {
        let (mut stock, mut makers, mut have, mut others) = (0.0f32, 0, 0, 0);
        for h in &w.sq[t.places[0]].homes {
            let n = h.items.iter().find(|x| x.d == *d).map_or(0.0, |x| x.n);
            if h.know.iter().any(|k| k.gives == *d) { makers += 1; stock += n; } else { others += 1; have += (n >= 0.5) as usize; }
        }
        println!("  [{y}] {:<14} {}: {makers} makers have {stock:.0}, {have} of {others} others have one; lasts {:.0} months, {:.1} kg, life {:.0} h", nature::senses::USE_NAMES[*u], w.s.nature.name(*d), w.s.nature.t.months(*d), w.s.nature.t.get(*d).can.kg, w.s.nature.t.get(*d).can.life);
    }
    let i = t.places[0];
    let q = &w.sq[i];
    let now = w.s.now;
    println!("  [{y}] season {} place {i}: land {}, water {:.0} W wind {:.0} W, wild plants left {:.2}, game {:.2}, sown {:.0} ha, ripe {:.0} t", w.s.q, t.places.iter().map(|&i| format!("{:.0}kcal/ha", best_plant(w, i).1 / 1e3)).take(3).collect::<Vec<_>>().join(" "), q.place.power.water, q.place.power.wind,
        q.life.parts.iter().sum::<f32>(), q.life.beasts.iter().sum::<f32>(), q.patches.iter().filter(|p| p.sown > 0.0).map(|p| p.ha).sum::<f32>(), q.patches.iter().map(|p| p.ripe).sum::<f32>() / 1e3);
    for h in q.homes.iter().take(5) {
        println!("    {} people, fed {:.2}, store {:.2} years, margin {:.0}, dig {:.2}, grind {:.1}, knows {}, makes {}, plots {}", h.who.len(), h.fed, h.store() / 4.0 / together::need(h, now).max(1.0), h.margin, h.speed[Task::Dig as usize], h.speed[Task::Grind as usize], h.know.len(), h.know.iter().filter(|k| matches!(k.way, Way::Make(_))).count(),
            h.plots.iter().map(|p| format!("{} {:.2} ha acts {} hours {:.0} got {:.0} rate {:.0}", w.s.kinds.plants[p.plant as usize].name, p.ha, p.acts, p.hours, p.got, p.rate)).collect::<Vec<_>>().join("; "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small world that has grown for some time, as raw material. Then every stage has to hold at the start what the table says it holds.
    #[test]
    fn every_stage_holds_what_it_should() {
        let mut w = World::new(161, 12, 16, Default::default());
        for _ in 0..200 * 4 { w.season(); }
        let file = std::env::temp_dir().join(format!("stages-{}.bin", std::process::id()));
        w.save(file.to_str().unwrap()).unwrap();
        let get = |k: usize| build(k, file.to_str().unwrap(), 161, Opts::default(), true);
        let fields = |w: &World, i: usize| w.sq[i].homes.iter().filter(|h| !h.plots.is_empty()).count();
        // A year's food for everybody, whatever the stage.
        let fed = |w: &World, t: &Start| for &i in &t.places { for h in &w.sq[i].homes { assert!(h.store() >= 3.5 * together::need(h, w.s.now), "{} of {}", h.store(), 4.0 * together::need(h, w.s.now)); } };
        let (w, t) = get(0);
        assert_eq!((w.homes().count(), fields(&w, t.places[0])), (12, 0));
        let (w, t) = get(1);
        fed(&w, &t);
        assert_eq!((t.homes[0], fields(&w, t.places[0])), (60, 60));
        let (w, t) = get(2);
        fed(&w, &t);
        assert_eq!((t.homes[0], fields(&w, t.places[0])), (400, 300));
        // How the best things are made only the makers know, and all makers together have work for all of them.
        let maker = |h: &Home, d: DesignId| h.know.iter().any(|k| k.gives == d && matches!(k.way, Way::Make(_)));
        assert!(!t.goods.is_empty());
        let here = &w.sq[t.places[0]].homes;
        for (d, _) in &t.goods { let n = here.iter().filter(|h| maker(h, *d)).count(); assert!(n > 0 && n <= 100, "{n} makers"); }
        assert!(here.iter().filter(|h| t.goods.iter().any(|g| maker(h, g.0))).count() <= 100);
        let (w, t) = get(3);
        assert_eq!((t.homes[0], fields(&w, t.places[0])), (2000, 1200));
        assert!(w.sq[t.places[0]].homes.iter().all(|h| h.social.of.contains(&t.group)));
        let (w, t) = get(5);
        fed(&w, &t);
        assert!(t.places.len() > 8 && t.homes[0] == 200 && fields(&w, t.places[0]) == 0 && w.s.groups[&t.group].says.len() == 3);
        let (w, t) = get(6);
        assert!(!t.lost.is_empty() && w.homes().all(|h| h.know.iter().all(|k| !matches!(k.way, Way::Make(_)))), "somebody still knows");
        assert!(w.homes().filter(|h| !h.rows.is_empty()).count() == 20);
        let (w, t) = get(7);
        assert_eq!((t.homes[0], fields(&w, t.places[0])), (100, 30));
        std::fs::remove_file(file).unwrap();
    }
}
