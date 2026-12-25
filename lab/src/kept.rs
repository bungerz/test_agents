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
const STRONG: Power = Power { water: 150.0, wind: 0.0, beasts: 2.0, fire: 0.0 };

struct Taught {
    task: usize,
    design: u32,
    last: u32,
    speed: f32,
    worth: f32,
}

/// Hours a month that these homes would save on each kind of work, on average, if they had this thing: each with the animals and the water it has.
fn saves(w: &mut World, homes: &[u32], d: u32) -> [f32; TASKS] {
    let mut sum = [0.0; TASKS];
    for &i in homes {
        let v = w.speeds_at(i, d);
        let h = &w.hearths[i as usize];
        for t in 0..TASKS {
            sum[t] += h.load[t] * (1.0 - h.speed[t] / v[t].max(1e-6)).max(0.0) / homes.len() as f32;
        }
    }
    sum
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
        // It has to save the usual home more than an hour a month, the work of making it taken off.
        let x = saves(w, &ask, d);
        let task = (0..TASKS).max_by(|&a, &b| x[a].total_cmp(&x[b]))?;
        let worth = x[task] - cost * 1.2 / w.n.t.months(d).clamp(1.0, 60.0);
        let v = speeds(&w.n.t.get(d).can, ALL_FACTS, &STRONG, true);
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
        if crate::flag("--trace") && y % 10 == 0 {
            let homes: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive).collect();
            let n = homes.len() as f32;
            let has = |h: &world::people::Hearth| h.gear.iter().any(|g| g.d == t.design && g.n >= 0.34);
            let know: Vec<u32> = homes.iter().copied().filter(|&i| w.hearths[i as usize].ways.binary_search(&t.last).is_ok()).collect();
            // For those who know the last step and have none: can they make it, at what cost, and what would it bring?
            let without: Vec<u32> = know.iter().copied().filter(|&i| !has(&w.hearths[i as usize])).collect();
            let cost: Vec<Option<f32>> = without.iter().map(|&i| w.hearths[i as usize].plan.cost.iter().find(|m| m.d == t.design).map(|m| m.hours)).collect();
            let can: Vec<f32> = cost.iter().flatten().copied().filter(|c| *c < 1e5).collect();
            let ask: Vec<u32> = homes.iter().step_by((homes.len() / 60).max(1)).copied().collect();
            let worth = ask.iter().map(|&i| w.worth_to(i, t.design, 100.0).max(0.0)).sum::<f32>() / ask.len() as f32;
            let have = homes.iter().filter(|&&i| has(&w.hearths[i as usize])).count() as f32;
            let load = homes.iter().map(|&i| w.hearths[i as usize].load[t.task]).sum::<f32>() / n;
            let speed = { let mut v: Vec<f32> = homes.iter().map(|&i| w.hearths[i as usize].speed[t.task]).collect(); v.sort_by(f32::total_cmp); v[v.len() / 2] };
            let oxen = homes.iter().filter(|&&i| world::plan::pulling(&w.k, &w.hearths[i as usize]) >= 1.0).count() as f32;
            let y = w.log.years.last().unwrap();
            println!("  year {:>4}: {:>4.0} homes | know the last step {:>3.0}%, have it {:>3.0}% | know but lack it {:>3}, of those can make it {:>3}, for {:>4.0} h | it would save {:>4.1} h a month | {:.0} h a month of this work at {:.2} an hour | oxen {:>3.0}% | sown {:.2} kept {:.2} stored {:.2}", y.year, n, 100.0 * know.len() as f32 / n, 100.0 * have / n, without.len(), can.len(), can.iter().sum::<f32>() / can.len().max(1) as f32, worth, load, speed, 100.0 * oxen / n, y.sown, y.kept, y.stored);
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
