//! Twelve arrangements people really built, each written as nothing but ways. Tests only: they never enter a world that grows.
//! Names stand here and only here; the engine sees numbers.
use ways::law::*;
use ways::way::{Deed::*, *};
use ways::world::*;

pub const NAMES: [&str; 12] = ["shared hunt", "sowing", "barter", "money", "tribute", "temple store", "workshop", "law with a judge", "school", "library", "company", "supermarket"];

pub struct Scene { pub w: World, pub measure: Box<dyn Fn(&World) -> Option<f64> + Send> }

fn who(near: Near) -> Who { Who { near, ..ME } }
fn holds(near: Near, k: Kind) -> Who { Who { near, holds: k, lacks: NONE } }
fn lacks(near: Near, k: Kind) -> Who { Who { near, holds: NONE, lacks: k } }
/// by whom (one letter each), deed, what, with, to whom, how many
fn st(by: &str, deed: Deed, what: Kind, with: Kind, to: char, n: u8) -> Step { Step { by: by.bytes().map(|b| 1 << (b - b'A')).sum(), deed, what, with, to: to as u8 - b'A', n, once: false } }
/// the same moment as the step before
fn also(by: &str, deed: Deed, what: Kind, with: Kind, to: char, n: u8) -> Step { Step { once: true, ..st(by, deed, what, with, to, n) } }
/// Taking up what somebody left behind: nobody is given what the dead held.
fn pick_up(k: Kind) -> Way { way(&[ME], &[st("A", Pick, k, NONE, 'A', 1)]) }
fn way(who: &[Who], steps: &[Step]) -> Way { Way { unless: NONE, who: who.to_vec(), steps: steps.to_vec() } }

struct Land { law: Law }
impl Land {
    fn new(seed: u64, spots: usize) -> Land { Land { law: Law::empty(seed, spots) } }
    /// something that lies around: what need it meets, how good, how it keeps, and how much an hour brings at each place
    fn raw(&mut self, need: u8, good: f32, eaten: bool, keep: f32, rate: &[f32]) -> Kind {
        let k = self.law.add(Thing { need, good, eaten, keep, ..PLAIN });
        self.law.raw = k as usize + 1;
        for (r, x) in self.law.rate.iter_mut().zip(rate) { r.push(*x); }
        k
    }
    fn made(&mut self, need: u8, good: f32, eaten: bool, keep: f32) -> Kind { self.law.add(Thing { need, good, eaten, keep, ..PLAIN }) }
    fn mark(&mut self) -> Kind { self.law.add(Thing { mark: true, keep: 1.0, ..PLAIN }) }
    fn work(&mut self, a: Kind, b: Kind, to: Kind, n: f32, hours: f32) { self.law.works.insert((a, b), Some(Made { kind: to, n, hours, uses_with: b != NONE })); }
}

/// `per` people in each camp, all grown up at different times.
fn people(law: Law, seed: u64, per: usize) -> World {
    let mut w = World::new(law, seed);
    for c in 0..w.camps.len() { for _ in 0..per { let i = w.add(c, ways::person::NOBODY); let b = w.l.below(120) as i32; w.p[i as usize].born = -b; w.p[i as usize].since = -b.min(20); } }
    w
}
fn teach(w: &mut World, camp: Option<usize>, ways: &[&Way]) {
    for c in 0..w.camps.len() { if camp.map_or(true, |x| x == c) { for i in w.camps[c].clone() { for x in ways { w.learn_way(i, (*x).clone()); } } } }
}
fn give_all(w: &mut World, k: Kind, n: f32, some: impl Fn(usize, usize) -> bool) {
    for c in 0..w.camps.len() { for (j, i) in w.camps[c].clone().into_iter().enumerate() { if some(c, j) { let (law, p) = (&w.law, &mut w.p); p[i as usize].put(law, k, n, [1.0, 0.0, 0.0, 0.0, 0.0]); } } }
}
fn worth_all(w: &mut World, k: Kind, x: f32) { for p in &mut w.p { let y = p.worth_mut(k); y.w = x; y.used = 2.0; } }
fn head(w: &World) -> f64 { w.alive().max(1) as f64 }
fn ate(w: &World, f: impl Fn(u32, Kind, &[f32; ways::person::FROM]) -> f32) -> f64 { w.seen.ate.iter().map(|(i, k, n, from)| (n * f(*i, *k, from)) as f64).sum() }

pub fn scene(which: usize, seed: u64, without: bool) -> Scene {
    let s = 1000 + which as u64;
    match which {
        0 => {
            let mut l = Land::new(s, 2);
            let berry = l.raw(0, 1.0, true, 0.4, &[1.0, 1.0]);
            let meat = l.raw(1, 1.0, true, 0.2, &[1.5, 1.5]);
            l.law.things[meat as usize].hands = 3;
            let mut w = people(l.law, seed, 30);
            let c = who(Near::Camp);
            let mut hunt = vec![st("ABC", Get, meat, NONE, 'A', 6)];
            if !without { hunt.push(st("A", Give, meat, NONE, 'B', 2)); hunt.push(st("A", Give, meat, NONE, 'C', 2)); }
            teach(&mut w, None, &[&way(&[ME], &[st("A", Get, berry, NONE, 'A', 1)]), &way(&[ME, c, c], &hunt)]);
            Scene { w, measure: Box::new(move |w| Some(ate(w, |_, k, _| (k == meat) as u8 as f32) / head(w))) }
        }
        1 => {
            let mut l = Land::new(s, 2);
            let berry = l.raw(0, 1.0, true, 0.4, &[0.8, 0.8]);
            let grain = l.raw(0, 1.2, true, 0.9, &[0.15, 0.15]);
            l.law.things[grain as usize].grows = Some((grain, 6.0, 2));
            let mut w = people(l.law, seed, 30);
            let mut v = vec![way(&[ME], &[st("A", Get, berry, NONE, 'A', 1)]), way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]), way(&[ME], &[st("A", Pick, grain, NONE, 'A', 1)])];
            if !without { v.push(way(&[ME], &[st("A", Lay, grain, NONE, 'A', 1)])); }
            teach(&mut w, None, &v.iter().collect::<Vec<_>>());
            Scene { w, measure: Box::new(move |w| Some(ate(w, |_, k, _| (k == grain) as u8 as f32) / head(w))) }
        }
        2 => {
            let mut l = Land::new(s, 2);
            let berry = l.raw(0, 1.0, true, 0.4, &[1.0, 1.0]);
            let fish = l.raw(2, 2.0, true, 0.6, &[4.0, 0.0]);
            let grain = l.raw(3, 2.0, true, 0.8, &[0.0, 4.0]);
            let mut w = people(l.law, seed, 30);
            let swap = |a: Kind, b: Kind| { let mut v = vec![st("A", Give, a, NONE, 'B', 3)]; if !without { v.push(also("B", Give, b, NONE, 'A', 3)); } way(&[ME, if without { who(Near::Anyone) } else { holds(Near::Anyone, b) }], &v) };
            teach(&mut w, None, &[&way(&[ME], &[st("A", Get, berry, NONE, 'A', 1)]), &way(&[ME], &[st("A", Get, fish, NONE, 'A', 1)]), &way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]), &swap(fish, grain), &swap(grain, fish)]);
            Scene { w, measure: Box::new(move |w| {
                let mut m = std::collections::HashMap::<u32, [f32; 2]>::new();
                for (i, k, n, _) in &w.seen.ate { if *k == fish { m.entry(*i).or_default()[0] += n } if *k == grain { m.entry(*i).or_default()[1] += n } }
                Some(m.values().map(|x| (x[0].min(x[1]) / x[0].max(x[1]).max(0.01)) as f64).sum::<f64>() / head(w))
            }) }
        }
        3 => {
            let mut l = Land::new(s, 3);
            let berry = l.raw(0, 1.0, true, 0.4, &[1.0; 3]);
            // each place has two of three; what it lacks is made where nobody wants what it has
            let a = l.raw(2, 2.0, true, 0.6, &[4.0, 4.0, 0.0]);
            let b = l.raw(3, 2.0, true, 0.6, &[0.0, 4.0, 4.0]);
            let c = l.raw(4, 2.0, true, 0.6, &[4.0, 0.0, 4.0]);
            let shell = l.made(NO_NEED, 0.0, false, 1.0);
            let mut w = people(l.law, seed, 25);
            let mut v = vec![way(&[ME], &[st("A", Get, berry, NONE, 'A', 1)])];
            for x in [a, b, c] {
                v.push(way(&[ME], &[st("A", Get, x, NONE, 'A', 1)]));
                if !(without && x == b) { v.push(way(&[holds(Near::Anyone, shell), holds(Near::Anyone, x)], &[st("A", Give, shell, NONE, 'B', 1), also("B", Give, x, NONE, 'A', 3)])); }
            }
            v.push(pick_up(shell));
            teach(&mut w, None, &v.iter().collect::<Vec<_>>());
            give_all(&mut w, shell, 4.0, |_, _| true);
            worth_all(&mut w, shell, 0.6);
            Scene { w, measure: Box::new(move |w| Some(ate(w, |_, k, f| if [a, b, c].contains(&k) { f[1] + f[2] + f[3] } else { 0.0 }) / head(w))) }
        }
        4 => {
            let mut l = Land::new(s, 2);
            let grain = l.raw(0, 1.0, true, 0.8, &[1.2, 1.2]);
            let spear = l.made(NO_NEED, 0.0, false, 1.0);
            l.law.things[spear as usize].hard = 1.0;
            let mut w = people(l.law, seed, 36);
            let farm = way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]);
            let ask = way(&[holds(Near::Anyone, spear), Who { near: Near::Camp, holds: grain, lacks: spear }], &[st("B", Give, grain, NONE, 'A', 1)]);
            let hit = way(&[holds(Near::Anyone, spear), lacks(Near::Angry, spear)], &[st("A", Strike, ANY, NONE, 'B', 1)]);
            teach(&mut w, None, &[&ask, &pick_up(spear)]);
            if !without { teach(&mut w, None, &[&hit]); }
            for c in 0..2 { for i in w.camps[c].clone().into_iter().skip(6) { w.learn_way(i, farm.clone()); } }
            give_all(&mut w, spear, 1.0, |_, j| j < 6);
            Scene { w, measure: Box::new(move |w| { let n = w.camps.iter().flatten().filter(|&&i| w.p[i as usize].bears(spear)).count(); Some(ate(w, |i, k, f| if k == grain && w.p[i as usize].bears(spear) { 1.0 - f[0] } else { 0.0 }) / n.max(1) as f64) }) }
        }
        5 => {
            let mut l = Land::new(s, 2);
            // a larger place, where most of the others are not close
            l.law.room = 180.0;
            l.law.rough = 2.5;
            let grain = l.raw(0, 1.0, true, 0.5, &[1.2, 1.2]);
            // sealed in the temple's dry store grain keeps
            let sealed = l.made(0, 1.0, true, 0.98);
            l.work(grain, NONE, sealed, 1.0, 0.01);
            let (key, token) = (l.mark(), l.mark());
            let mut w = people(l.law, seed, 100);
            let farm = way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]);
            let bring = way(&[Who { near: Near::Anyone, holds: grain, lacks: token }, holds(Near::Camp, key)], &[st("A", Give, grain, NONE, 'B', 8), also("B", Mark, token, NONE, 'A', 1), st("B", Work, grain, NONE, 'B', 8)]);
            let out = way(&[holds(Near::Anyone, token), holds(Near::Camp, key)], &[st("B", Give, sealed, NONE, 'A', 8), also("B", Unmark, token, NONE, 'A', 1)]);
            let keep = Way { unless: key, ..way(&[ME], &[st("A", Mark, key, NONE, 'A', 1)]) };
            teach(&mut w, None, &[&farm, &bring, &keep]);
            if !without { teach(&mut w, None, &[&out]); }
            give_all(&mut w, key, 1.0, |_, j| j == 0);
            give_all(&mut w, sealed, 60.0, |_, j| j == 0);
            worth_all(&mut w, token, 1.0);
            worth_all(&mut w, key, 1.0);
            Scene { w, measure: Box::new(move |w| { let mut n = 0.0; let mut any = false; for c in 0..2 { if w.law.year(c, w.now - 1) < 0.4 { any = true; n += w.camps[c].len() as f64; } } any.then_some(n) }) }
        }
        6 => {
            let mut l = Land::new(s, 2);
            // a larger place, where most of the others are not close
            l.law.room = 180.0;
            let grain = l.raw(0, 1.0, true, 0.8, &[1.2, 1.2]);
            let clay = l.raw(NO_NEED, 0.0, true, 0.9, &[1.5, 1.5]);
            let raw = l.made(NO_NEED, 0.0, true, 0.6);
            let pot = l.made(1, 1.0, false, 0.85);
            l.work(clay, NONE, raw, 1.0, 0.5);
            l.work(raw, NONE, pot, 1.0, 0.5);
            let mut w = people(l.law, seed, 100);
            let farm = way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]);
            let mut v = vec![];
            if !without { v.push(st("A", Give, grain, NONE, 'B', 1)); }
            v.extend([st("B", Get, clay, NONE, 'B', 2), st("B", Work, clay, NONE, 'B', 2), st("B", Give, raw, NONE, 'A', 2), st("A", Work, raw, NONE, 'A', 2)]);
            let shop = way(&[ME, who(Near::Camp)], &v);
            let sell = way(&[holds(Near::Anyone, pot), holds(Near::Camp, grain)], &[st("A", Give, pot, NONE, 'B', 1), also("B", Give, grain, NONE, 'A', 2)]);
            teach(&mut w, None, &[&farm, &shop, &sell]);
            Scene { w, measure: Box::new(move |w| Some(ate(w, |_, k, _| (k == pot) as u8 as f32) / head(w))) }
        }
        7 => {
            let mut l = Land::new(s, 2);
            // a larger place, where most of the others are not close
            l.law.room = 180.0;
            let grain = l.raw(0, 1.0, true, 0.8, &[1.5, 1.5]);
            let wood = l.raw(NO_NEED, 0.0, true, 0.9, &[1.0, 1.0]);
            let chair = l.made(1, 1.0, false, 0.85);
            l.work(wood, NONE, chair, 1.0, 4.0);
            let (judge, guard, thief) = (l.mark(), l.mark(), l.mark());
            l.law.things[thief as usize].keep = 0.8;
            let spear = l.made(NO_NEED, 0.0, false, 1.0);
            l.law.things[spear as usize].hard = 1.0;
            let mail = l.made(NO_NEED, 0.0, false, 1.0);
            l.law.things[mail as usize].hard = 3.0;
            let mut w = people(l.law, seed, 100);
            let farm = way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]);
            let make = way(&[ME], &[st("A", Get, wood, NONE, 'A', 1), st("A", Work, wood, NONE, 'A', 1)]);
            let steal = way(&[ME, holds(Near::Camp, chair)], &[st("A", Take, chair, NONE, 'B', 1)]);
            // the robbed one gives the judge a little; the judge says who is a thief; guards strike whoever is called a thief
            let court = way(&[holds(Near::Anyone, wood), holds(Near::Camp, judge), who(Near::Angry)], &[st("A", Give, wood, NONE, 'B', 1), st("B", Mark, thief, NONE, 'C', 1)]);
            let punish = way(&[holds(Near::Anyone, guard), holds(Near::Camp, thief), who(Near::Camp)], &[st("A", Strike, NONE, NONE, 'B', 1), st("C", Give, grain, NONE, 'A', 1)]);
            let be = |k: Kind| Way { unless: k, ..way(&[ME], &[st("A", Mark, k, NONE, 'A', 1)]) };
            teach(&mut w, None, &[&farm, &make, &way(&[ME], &[st("A", Get, wood, NONE, 'A', 1)]), &steal, &be(guard), &court, &punish, &pick_up(spear), &pick_up(mail), &pick_up(chair)]);
            if !without { teach(&mut w, None, &[&be(judge)]); }
            give_all(&mut w, guard, 1.0, |_, j| j < 4);
            give_all(&mut w, spear, 1.0, |_, j| j < 34);
            give_all(&mut w, mail, 1.0, |_, j| j < 4);
            if !without { give_all(&mut w, judge, 1.0, |_, j| j == 4 || j == 5); }
            worth_all(&mut w, judge, 0.5);
            worth_all(&mut w, guard, 0.5);
            worth_all(&mut w, thief, -2.0);
            for p in &mut w.p { p.worth_mut(thief).used = 1.0; }
            Scene { w, measure: Box::new(move |w| { let all: f64 = w.camps.iter().flatten().map(|&i| w.p[i as usize].has(chair) as f64).sum(); let took: f64 = w.seen.took.iter().filter(|x| x.2 == chair).map(|x| x.3 as f64).sum(); Some((1.0 - took / all.max(0.1)).max(0.0) * all / head(w)) }) }
        }
        8 => {
            let mut l = Land::new(s, 2);
            // a larger place, where most of the others are not close
            l.law.room = 180.0;
            let grain = l.raw(0, 1.0, true, 0.8, &[1.5, 1.5]);
            let ore = l.raw(NO_NEED, 0.0, true, 0.9, &[1.5, 1.5]);
            let v: Vec<Kind> = (0..4).map(|_| l.made(NO_NEED, 0.0, true, 0.9)).collect();
            let blade = l.made(1, 4.0, false, 0.8);
            let mut chain = vec![ore]; chain.extend(&v); chain.push(blade);
            for x in chain.windows(2) { l.work(x[0], NONE, x[1], 1.0, 0.2); }
            let c = v[3];
            let mut w = people(l.law, seed, 100);
            let farm = way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]);
            let mut steps = vec![st("A", Get, ore, NONE, 'A', 1)];
            for x in &chain[..5] { steps.push(st("A", Work, *x, NONE, 'A', 1)); }
            let craft = way(&[ME], &steps);
            // the pupil's own mother or father brings the food: somebody close to the pupil
            let mut v = vec![];
            v.push(st("A", Get, grain, NONE, 'A', 4));
            if !without { v.push(st("A", Give, grain, NONE, 'B', 4)); }
            v.push(st("B", Show, ANY, NONE, 'C', 16));
            let school = way(&[ME, holds(Near::Camp, blade), lacks(Near::Close, blade)], &v);
            teach(&mut w, None, &[&farm, &school]);
            for c in 0..2 { for i in w.camps[c].clone().into_iter().take(34) { w.learn_way(i, craft.clone()); } }
            Scene { w, measure: Box::new(move |w| Some(w.camps.iter().flatten().filter(|&&i| w.p[i as usize].known.iter().any(|k| w.ways.all[k.way as usize].steps.iter().any(|s| s.deed == Work && s.what == c))).count() as f64 / head(w))) }
        }
        9 => {
            let mut l = Land::new(s, 2);
            l.law.rough = 0.6;
            let grain = l.raw(0, 1.0, true, 0.6, &[1.6, 1.6]);
            let root = l.raw(NO_NEED, 0.0, true, 0.5, &[2.0, 2.0]);
            let clay = l.raw(NO_NEED, 0.0, true, 0.9, &[2.0, 2.0]);
            let v: Vec<Kind> = (0..6).map(|_| l.made(NO_NEED, 0.0, true, 0.5)).collect();
            let bread = l.made(0, 1.2, true, 0.05);
            let mut chain = vec![root]; chain.extend(&v); chain.push(bread);
            for x in chain.windows(2) { l.work(x[0], NONE, x[1], 1.0, 0.4); }
            l.law.things[clay as usize].keep = 0.96;
            let keeper = l.mark();
            let mut law = l.law;
            // the writing has to be a thing before the scenes can name it
            let mut steps = vec![st("A", Get, root, NONE, 'A', 1)];
            for x in &chain[..7] { steps.push(st("A", Work, *x, NONE, 'A', 1)); }
            let craft = way(&[ME], &steps);
            let writ = law.writ(clay, 0);
            let mut w = people(law, seed, 36);
            assert_eq!(w.ways.id(craft.clone()), 0);
            let farm = way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]);
            let lend = way(&[holds(Near::Anyone, grain), holds(Near::Camp, writ)], &[st("A", Give, grain, NONE, 'B', 1), st("B", Give, writ, NONE, 'A', 1), st("A", Read, writ, NONE, 'A', 1), st("A", Give, writ, NONE, 'B', 1)]);
            let copy = way(&[holds(Near::Anyone, writ)], &[st("A", Get, clay, NONE, 'A', 1), st("A", Write, clay, writ, 'A', 1)]);
            let be = Way { unless: keeper, ..way(&[ME], &[st("A", Mark, keeper, NONE, 'A', 1)]) };
            teach(&mut w, None, &[&farm, &lend, &be, &pick_up(writ)]);
            if !without { teach(&mut w, None, &[&copy]); }
            for c in 0..2 { for i in w.camps[c].clone().into_iter().take(12) { w.learn_way(i, craft.clone()); } }
            give_all(&mut w, keeper, 1.0, |_, j| j == 0);
            give_all(&mut w, writ, 2.0, |_, j| j == 0);
            worth_all(&mut w, keeper, 0.5);
            worth_all(&mut w, writ, 1.0);
            Scene { w, measure: Box::new(move |w| { let (mut n, mut m) = (0.0, 0.0); for c in 0..2 { if w.law.year(c, w.now - 1) < 0.5 { for &i in &w.camps[c] { m += 1.0; if w.p[i as usize].knows(0).is_some() { n += 1.0; } } } } (m > 0.0).then(|| n / m) }) }
        }
        10 => {
            let mut l = Land::new(s, 2);
            let grain = l.raw(0, 1.0, true, 0.8, &[1.5, 1.5]);
            let wool = l.raw(NO_NEED, 0.0, true, 0.95, &[1.5, 1.5]);
            let cloth = l.made(1, 1.0, false, 0.8);
            let yarn = l.made(NO_NEED, 0.0, true, 0.95);
            l.work(wool, NONE, yarn, 1.0, 1.5);
            // only who owns a loom can weave; it is passed on
            let loom = l.made(NO_NEED, 0.0, false, 1.0);
            l.law.works.insert((yarn, loom), Some(Made { kind: cloth, n: 1.0, hours: 0.1, uses_with: false }));
            let shell = l.made(NO_NEED, 0.0, false, 1.0);
            let boss = loom;
            let mut w = people(l.law, seed, 40);
            let farm = way(&[ME], &[st("A", Get, grain, NONE, 'A', 1)]);
            let mut v = vec![st("B", Get, wool, NONE, 'B', 2), st("B", Work, wool, NONE, 'B', 2), st("B", Give, yarn, NONE, 'A', 2)];
            if !without { v.push(also("A", Give, shell, NONE, 'B', 1)); }
            let hire = way(&[holds(Near::Anyone, boss), lacks(Near::Camp, boss)], &v);
            let buy = |x: Kind, n: u8| way(&[holds(Near::Anyone, shell), holds(Near::Camp, x)], &[st("A", Give, shell, NONE, 'B', 1), also("B", Give, x, NONE, 'A', n)]);
            teach(&mut w, None, &[&farm, &way(&[holds(Near::Anyone, loom)], &[st("A", Work, yarn, loom, 'A', 2)]), &hire, &buy(cloth, 1), &buy(grain, 2), &pick_up(loom), &pick_up(shell)]);
            give_all(&mut w, boss, 1.0, |_, j| j < 2);
            give_all(&mut w, shell, 6.0, |_, _| true);
            worth_all(&mut w, shell, 0.8);
            worth_all(&mut w, boss, 0.5);
            worth_all(&mut w, wool, 0.5);
            Scene { w, measure: Box::new(move |w| Some(ate(w, |_, k, _| (k == cloth) as u8 as f32) / head(w))) }
        }
        11 => {
            let mut l = Land::new(s, 3);
            // place 0 grows food, places 1 and 2 are a town where almost nothing grows
            let grain = l.raw(0, 1.0, true, 0.85, &[2.5, 0.4, 0.4]);
            let wool = l.raw(NO_NEED, 0.0, true, 0.95, &[0.0, 1.5, 1.5]);
            let cloth = l.made(1, 1.0, false, 0.8);
            l.work(wool, NONE, cloth, 1.0, 0.4);
            let shell = l.made(NO_NEED, 0.0, false, 1.0);
            let (carrier, shop) = (l.mark(), l.mark());
            for k in [carrier, shop] { l.law.things[k as usize].keep = 0.8; }
            l.law.room = 200.0;
            let mut w = people(l.law, seed, 30);
            let farm = way(&[ME], &[st("A", Get, grain, NONE, 'A', 2)]);
            let make = way(&[ME], &[st("A", Get, wool, NONE, 'A', 1), st("A", Work, wool, NONE, 'A', 1)]);
            let cloth_for = way(&[holds(Near::Anyone, shell), holds(Near::Anyone, cloth)], &[st("A", Give, shell, NONE, 'B', 1), also("B", Give, cloth, NONE, 'A', 1)]);
            let fetch = way(&[Who { near: Near::Anyone, holds: shell, lacks: shop }, Who { near: Near::Anyone, holds: grain, lacks: shop }], &[st("A", Give, shell, NONE, 'B', 1), also("B", Give, grain, NONE, 'A', 6), st("A", Mark, carrier, NONE, 'A', 1)]);
            let deliver = way(&[Who { near: Near::Anyone, holds: shell, lacks: carrier }, holds(Near::Camp, carrier)], &[st("A", Give, shell, NONE, 'B', 1), also("B", Give, grain, NONE, 'A', 4), st("A", Mark, shop, NONE, 'A', 1)]);
            let buy = way(&[Who { near: Near::Anyone, holds: shell, lacks: shop }, holds(Near::Camp, shop)], &[st("A", Give, shell, NONE, 'B', 1), also("B", Give, grain, NONE, 'A', 3)]);
            teach(&mut w, Some(0), &[&farm, &cloth_for, &make, &deliver, &buy]);
            if !without { teach(&mut w, Some(0), &[&fetch]); }
            for c in 1..3 { teach(&mut w, Some(c), &[&make, &deliver, &buy, &cloth_for, &farm]); if !without { teach(&mut w, Some(c), &[&fetch]); } }
            teach(&mut w, None, &[&pick_up(shell)]);
            give_all(&mut w, carrier, 1.0, |c, j| c > 0 && j < 4);
            give_all(&mut w, shop, 1.0, |c, j| c > 0 && (4..6).contains(&j));
            give_all(&mut w, shell, 10.0, |_, _| true);
            give_all(&mut w, grain, 8.0, |_, _| true);
            worth_all(&mut w, shell, 0.8);
            worth_all(&mut w, carrier, 0.5);
            worth_all(&mut w, shop, 0.5);
            // the shop and the carrier know what grain brings
            worth_all(&mut w, grain, 0.5);
            Scene { w, measure: Box::new(move |w| Some(ate(w, |i, k, f| if k == grain && w.p[i as usize].camp > 0 { 1.0 - f[0] } else { 0.0 }) / 60.0)) }
        }
        _ => unreachable!(),
    }
}
/// Years 10 to 20 and years 80 to 100: what the arrangement did.
pub fn run(which: usize, seed: u64, without: bool, change: bool) -> (f64, f64, World) {
    let Scene { mut w, measure } = scene(which, seed, without);
    w.can.change = change;
    let mut a = [(0.0, 0u32); 2];
    for t in 0..400 {
        w.season();
        let j = if (40..80).contains(&t) { 0 } else if t >= 320 { 1 } else { continue };
        if let Some(x) = measure(&w) { a[j].0 += x; a[j].1 += 1; }
    }
    let m = |x: (f64, u32)| if x.1 == 0 { 0.0 } else { x.0 / x.1 as f64 };
    (m(a[0]), m(a[1]), w)
}
