//! The early test *Kept*: a useful skill known to 1 home in 50 has to be there 300 years later in 8 of 10 worlds.
//! And something of no use that is taught in the same way has to be forgotten.

use crate::arg;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use world::acts::Try;
use world::facts::ALL_FACTS;
use world::things::*;
use world::world::{Knobs, World};

/// Things are compared as if two oxen and a small stream were there for everyone.
const STRONG: Power = Power { water: 150.0, wind: 0.0, beasts: 2.0 };

struct Taught {
    task: usize,
    design: u32,
    last: u32,
    speed: f32,
    worth: f32,
}

/// Hours a month that these homes would save on this work, on average, by working at this speed.
fn saves(w: &World, homes: &[u32], v: &[f32; TASKS], t: usize) -> f32 {
    homes.iter().map(|&i| &w.hearths[i as usize]).map(|h| h.load[t] * (1.0 - h.speed[t] / v[t].max(1e-6)).max(0.0)).sum::<f32>() / homes.len() as f32
}

/// What this world itself came up with, would help the usual home most, and is known to fewer than 1 home in 50.
fn something_rare(w: &mut World) -> Option<(Taught, Vec<u32>, u32)> {
    let homes: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive).collect();
    let (mut know, mut maker) = (HashMap::<u32, usize>::new(), HashMap::<u32, (f32, u32)>::new());
    for &i in &homes {
        let h = &w.hearths[i as usize];
        for &x in &h.ways {
            *know.entry(x).or_default() += 1;
        }
        // Who can make it with the least work?
        for m in h.plan.cost.iter().filter(|m| m.hours < 1000.0 && (m.idea as usize) < w.ideas.list.len()) {
            let e = maker.entry(m.d).or_insert((f32::MAX, i));
            if m.hours < e.0 {
                *e = (m.hours, i);
            }
        }
    }
    let ask: Vec<u32> = homes.iter().step_by((homes.len() / 40).max(1)).copied().collect();
    let mut all: Vec<(u32, (f32, u32))> = maker.into_iter().collect();
    all.sort_by_key(|x| x.0);
    let mut best = (1.0, None);
    for (d, (cost, by)) in all {
        let last = w.hearths[by as usize].plan.cost.iter().find(|m| m.d == d)?.idea;
        if know.get(&last).copied().unwrap_or(0) * 50 > homes.len() || w.n.t.is_bulk(d) {
            continue;
        }
        // It has to speed up some work by more than an hour a month for the usual home.
        let v = speeds(&w.n.t.get(d).can, ALL_FACTS, &STRONG, true);
        let task = (0..TASKS).max_by(|&a, &b| saves(w, &ask, &v, a).total_cmp(&saves(w, &ask, &v, b)))?;
        if saves(w, &ask, &v, task) < 1.0 {
            continue;
        }
        let worth = ask.iter().map(|&i| w.worth_to(i, d, cost * 1.2).max(0.0)).sum::<f32>() / ask.len() as f32;
        if worth > best.0 {
            best = (worth, Some((d, last, by, task, v[task])));
        }
    }
    let (worth, Some((d, last, by, task, speed))) = best else { return None };
    // Every step that its maker goes through.
    let (mut todo, mut seen, mut ids) = (vec![d], HashSet::new(), vec![]);
    while let Some(d) = todo.pop() {
        if d == u32::MAX || !seen.insert(d) {
            continue;
        }
        let Some(m) = w.hearths[by as usize].plan.cost.iter().find(|m| m.d == d).copied() else { continue };
        if (m.idea as usize) < w.ideas.list.len() {
            let x = w.ideas.get(m.idea).way;
            todo.extend([x.on, x.also, x.with, x.fuel]);
            ids.push(m.idea);
        }
    }
    let home = w.hearths[by as usize].sq;
    let taught = Taught { task, design: d, last, speed, worth };
    // Something that is no use to anyone: a pile of rods tied to a pile of rods.
    let wood = w.n.t.list.iter().position(|x| matches!(x.shape, Shape::Piece { form: Form::Rod, size: 1, .. }))? as u32;
    let x = w.n.attempt_once(&Try { size: 3, ..Try::new(world::acts::Act::Lay, wood) }).ok()?.made[0].0;
    let useless = w.ideas.add(&w.n, Try { size: 3, ..Try::new(world::acts::Act::Lay, wood) }, x, [u32::MAX; 2], 0, w.month, home, world::ideas::Origin::Tried);
    Some((taught, ids, useless))
}

/// None: the test could not take place in this world.
fn one(seed: u64, size: usize, begin: i32, years: i32) -> (Option<(bool, bool)>, String) {
    let mut w = World::new(seed, size, size, Knobs::default());
    w.settle(8);
    for _ in 0..begin * 12 {
        w.step();
    }
    if w.alive().count() < 20 {
        return (None, format!("world {seed}: only {} people left in year {begin}", w.count()));
    }
    let Some((t, ids, useless)) = something_rare(&mut w) else { return (None, format!("world {seed}: nothing useful that hardly anyone knows")) };
    let homes: Vec<usize> = (0..w.hearths.len()).filter(|&i| w.hearths[i].alive).collect();
    let mut taught = 0;
    for (j, &i) in homes.iter().enumerate() {
        if j % 50 != 10 {
            continue;
        }
        taught += 1;
        for &p in &w.hearths[i].who.clone() {
            for &x in ids.iter().chain([&useless]) {
                world::heads::learn_way(&mut w.people[p as usize], x);
            }
        }
        let h = &mut w.hearths[i];
        for &x in ids.iter().chain([&useless]) {
            if let Err(k) = h.ways.binary_search(&x) {
                h.ways.insert(k, x);
            }
        }
        h.stale = true;
    }
    let share = |w: &World, f: &dyn Fn(&world::people::Hearth) -> bool| 100.0 * w.alive().filter(|h| f(h)).count() as f32 / w.alive().count().max(1) as f32;
    let mut said = format!("world {seed}: {} homes in year {begin}, {taught} learn to make {} ({:?}, {:.2} an hour; would save {:.0} h a month)", homes.len(), w.n.name(t.design).chars().take(90).collect::<String>(), ALL_TASKS[t.task], t.speed, t.worth);
    let mut end = (0.0, 0.0, 0.0);
    for y in 1..=years {
        for _ in 0..12 {
            w.step();
        }
        if w.alive().next().is_none() {
            return (Some((false, false)), said + "; everyone died");
        }
        if y % 100 == 0 || y == years {
            let as_good = share(&w, &|h| h.gear.iter().any(|g| g.n >= 0.34 && speeds(&w.n.t.get(g.d).can, ALL_FACTS, &STRONG, true)[t.task] >= 0.9 * t.speed));
            end = (share(&w, &|h| h.ways.binary_search(&t.last).is_ok()), as_good, share(&w, &|h| h.ways.binary_search(&useless).is_ok()));
            said += &format!("\n    after {y} years ({} homes): {:.0}% know it, {:.0}% have something as good, {:.1}% still know the useless one", w.alive().count(), end.0, end.1, end.2);
        }
    }
    // Something as good that took its place counts too.
    (Some((end.0.max(end.1) >= 2.0, end.2 < 2.0)), said)
}

pub fn kept() {
    let n = arg("--worlds", 10.0) as usize;
    let (size, begin, years) = (arg("--size", 12.0) as usize, arg("--begin", 120.0) as i32, arg("--years", 300.0) as i32);
    let first = arg("--seed", 101.0) as u64;
    let next = AtomicUsize::new(0);
    let all = Mutex::new(vec![]);
    std::thread::scope(|x| {
        for _ in 0..arg("--cores", 4.0) as usize {
            std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(x, || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let r = one(first + i as u64, size, begin, years);
                println!("{}: {}", match r.0 { Some((true, _)) => "kept", Some(_) => "LOST", None => "not tested" }, r.1);
                all.lock().unwrap().extend(r.0);
            }).unwrap();
        }
    });
    let all = all.into_inner().unwrap();
    println!("\nthe useful skill was kept in {} of {} worlds (needed: 8 of 10), the useless one forgotten in {}; {} worlds could not be tested", all.iter().filter(|x| x.0).count(), all.len(), all.iter().filter(|x| x.1).count(), n - all.len());
}
