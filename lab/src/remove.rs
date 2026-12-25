//! Did A really make B possible? Four sets of futures grow from the same saved moment, just before A:
//! as it was; with A wiped out of every head whenever someone has it; the same, but with as many people as in the
//! first set; and with something unrelated wiped out instead. Only heads and agreements are touched, never nature.
//!
//! `lab remove --load FILE --cut fact:SeedsGrow --watch farming --other fact:Springs --futures 20 --years 200`

use crate::{arg, word};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use world::facts::FACT_NAMES;
use world::pact::{Do, Who};
use world::people::Hearth;
use world::world::World;

/// How often (years) the watcher looks, and for how many looks in a row B has to be there.
const LOOK: i32 = 5;
const HOLDS: usize = 5;

/// Something people can have in their heads or agree on.
#[derive(Clone, Debug)]
enum Part {
    /// a regular fact of nature that they noticed
    Fact(u8),
    /// ways of making: what is done, and what kind of stuff comes of it ("" for any)
    Way(String, String),
    /// a sentence people agree on: what is done, and to whom ("" for any)
    Rule(String, String),
    /// giving one thing for another
    Swap,
    /// marks that stand for a thought
    Marks,
    /// groups made of groups; or every group there is
    Over,
    Groups,
}

fn part(s: &str) -> Part {
    let v: Vec<&str> = s.split(':').collect();
    let at = |i: usize| v.get(i).copied().unwrap_or("").to_string();
    match v[0] {
        "fact" => Part::Fact(FACT_NAMES.iter().position(|n| *n == at(1)).unwrap_or_else(|| panic!("no fact {}; there are {}", at(1), FACT_NAMES.join(", "))) as u8),
        "way" => Part::Way(at(1), at(2)),
        "rule" => Part::Rule(at(1), at(2)),
        "swap" => Part::Swap,
        "marks" => Part::Marks,
        "over" => Part::Over,
        "groups" => Part::Groups,
        _ => panic!("say fact:NAME, way:ACT[:KIND OF STUFF], rule:ACT[:WHOM], swap, marks, over or groups, not {s}"),
    }
}

fn is_way(w: &World, i: u32, act: &str, kind: &str) -> bool {
    let x = w.ideas.get(i);
    format!("{:?}", x.way.act) == act && (kind.is_empty() || w.n.t.stuff_of(x.made).map_or(false, |s| format!("{:?}", w.n.m.get(s).kind) == kind))
}

fn is_rule(act: Do, whom: Who, a: &str, b: &str) -> bool {
    format!("{act:?}") == a && (b.is_empty() || format!("{whom:?}") == b)
}

/// Wipes it out wherever it is. Gives back in how many heads or agreements it was.
fn wipe(w: &mut World, x: &Part) -> u32 {
    let mut n = 0;
    match x {
        Part::Fact(f) => {
            let bit = 1u64 << f;
            for p in w.people.iter_mut().filter(|p| p.alive && p.facts & bit != 0) {
                p.facts &= !bit;
                n += 1;
            }
            for h in w.hearths.iter_mut().filter(|h| h.alive) {
                h.facts &= !bit;
            }
        }
        Part::Way(act, kind) => {
            let bad: Vec<bool> = (0..w.ideas.list.len() as u32).map(|i| is_way(w, i, act, kind)).collect();
            for p in w.people.iter_mut().filter(|p| p.alive) {
                let before = p.ways.len();
                p.ways.retain(|x| !bad[x.0 as usize]);
                n += (p.ways.len() < before) as u32;
            }
            for h in w.hearths.iter_mut().filter(|h| h.alive) {
                h.ways.retain(|x| !bad[*x as usize]);
            }
        }
        Part::Rule(act, whom) => {
            for p in w.pacts.iter_mut().filter(|p| p.alive) {
                for i in (0..p.rules.len()).rev() {
                    if is_rule(p.rules[i].act, p.rules[i].whom, act, whom) {
                        p.rules.remove(i);
                        p.kept.remove(i);
                        n += 1;
                    }
                }
            }
        }
        Part::Swap => w.knobs.deals = false,
        Part::Over => n += w.disband_over(),
        Part::Groups => {
            n += w.pacts.iter().filter(|p| p.alive).count() as u32;
            w.disband();
        }
        Part::Marks => {
            for p in w.people.iter_mut().filter(|p| p.alive && p.hand != 0) {
                p.hand = 0;
                p.signs = 0;
                n += 1;
            }
        }
    }
    n
}

/// Share of hearths that have it in their heads or live by it.
fn share(w: &World, x: &Part) -> f32 {
    let all = w.alive().count().max(1) as f32;
    let some = |f: &dyn Fn(&Hearth) -> bool| w.alive().filter(|h| f(h)).count() as f32 / all;
    match x {
        Part::Fact(f) => some(&|h| h.facts >> f & 1 == 1),
        Part::Way(act, kind) => some(&|h| h.ways.iter().any(|&i| is_way(w, i, act, kind))),
        Part::Rule(act, whom) => {
            let mut s = std::collections::HashSet::new();
            for p in w.pacts.iter().filter(|p| p.alive && p.rules.iter().any(|r| is_rule(r.act, r.whom, act, whom))) {
                s.extend(p.folk.iter().copied());
            }
            s.len() as f32 / all
        }
        Part::Swap => 1.0,
        Part::Over => some(&|h| h.pacts.iter().any(|&g| !w.pacts[g as usize].above.is_empty())),
        Part::Groups => some(&|h| !h.pacts.is_empty()),
        Part::Marks => some(&|h| h.hand != 0),
    }
}

/// B: a name the watcher gives, "storeys>=9", "people>=20000", or something at least 1 hearth in 20 has in its head.
fn there(w: &mut World, b: &str) -> bool {
    if let Some((what, n)) = b.split_once(">=") {
        let n: f32 = n.parse().expect("a number after >=");
        let h = watch::height(w);
        return n <= match what { "storeys" => h.storeys as f32, "people" => h.people as f32, "ways" => h.ways as f32, "layers" => h.layers as f32, "together" => h.as_one as f32, "energy" => h.energy, _ => panic!("unknown measure {what}") };
    }
    if b.contains(':') || b == "marks" {
        return share(w, &part(b)) >= 0.05;
    }
    watch::names(w).iter().find(|n| n.name == b).unwrap_or_else(|| panic!("the watcher has no name \"{b}\"")).fits
}

fn heads(w: &World) -> f32 {
    w.alive().map(|h| h.who.len()).sum::<usize>() as f32
}

/// A gift from outside for homes about to starve, so that a world without A has as many people as one with it. Or a child fewer.
fn hold(w: &mut World, aim: f32) {
    let now = heads(w);
    if now < aim {
        for h in w.hearths.iter_mut().filter(|h| h.alive && h.months_of_food() < 1.0) {
            if let Some(f) = (0..h.ready.len()).max_by(|&a, &b| h.ready[a].kcal.total_cmp(&h.ready[b].kcal)).filter(|&f| h.ready[f].kcal > 100.0) {
                h.food[f] += 66_000.0 * h.mouths.max(0.5) / h.ready[f].kcal;
            }
        }
    } else if now > 1.03 * aim {
        let month = w.month;
        for p in w.people.iter_mut().filter(|p| p.alive && p.due > month + 7) {
            p.due = -1;
        }
    }
}

struct End {
    /// first year of the run of looks in which B held
    from: Option<i32>,
    last: bool,
    people: Vec<f32>,
    wiped: u32,
}

fn future(file: &str, salt: u64, years: i32, b: &str, cut: Option<&Part>, aim: Option<&[f32]>) -> End {
    let mut w = World::load(file).unwrap();
    w.salt = salt;
    let mut e = End { from: None, last: false, people: vec![], wiped: 0 };
    let mut row = 0;
    for y in 1..=years {
        for _ in 0..12 {
            if let Some(c) = cut {
                e.wiped += wipe(&mut w, c);
            }
            if let Some(a) = aim {
                hold(&mut w, a[y as usize - 1]);
            }
            w.step();
        }
        e.people.push(heads(&w));
        if y % LOOK == 0 && w.alive().next().is_some() {
            e.last = there(&mut w, b);
            row = if e.last { row + 1 } else { 0 };
            if row == HOLDS && e.from.is_none() {
                e.from = Some(w.month / 12 - LOOK * (HOLDS as i32 - 1));
            }
        }
    }
    e
}

pub fn remove() {
    let file = word("--load").expect("--load FILE");
    let (a, b, c) = (word("--cut").expect("--cut A"), word("--watch").expect("--watch B"), word("--other").expect("--other SOMETHING UNRELATED"));
    let (n, years) = (arg("--futures", 20.0) as usize, arg("--years", 200.0) as i32);
    let cores = arg("--cores", std::thread::available_parallelism().map_or(1, |n| n.get()) as f64) as usize;
    let mut w = World::load(&file).unwrap();
    println!("from year {} of {file}: did \"{a}\" make \"{b}\" possible? {n} futures of {years} years in each set", w.month / 12);
    println!("at the start {:.1}% of homes have A, {:.1}% have the unrelated \"{c}\"; B is {}", 100.0 * share(&w, &part(&a)), 100.0 * share(&w, &part(&c)), if there(&mut w, &b) { "there already" } else { "not there" });
    drop(w);
    let set = |cut: Option<Part>, aim: Option<Vec<f32>>| -> Vec<End> {
        let next = AtomicUsize::new(0);
        let out: Mutex<Vec<(usize, End)>> = Mutex::new(vec![]);
        std::thread::scope(|x| {
            for _ in 0..cores.clamp(1, n) {
                std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(x, || loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    // The same luck in all four sets, as far as it goes.
                    let e = future(&file, 5000 + i as u64, years, &b, cut.as_ref(), aim.as_deref());
                    out.lock().unwrap().push((i, e));
                }).unwrap();
            }
        });
        let mut v = out.into_inner().unwrap();
        v.sort_by_key(|x| x.0);
        v.into_iter().map(|x| x.1).collect()
    };
    let mean = |v: &[End]| -> Vec<f32> { (0..years as usize).map(|y| v.iter().map(|e| e.people[y]).sum::<f32>() / v.len().max(1) as f32).collect() };
    let say = |name: &str, v: &[End]| -> usize {
        let came: Vec<i32> = v.iter().filter_map(|e| e.from).collect();
        let m = mean(v);
        let end = m.last().copied().unwrap_or(0.0);
        let wiped = v.iter().map(|e| e.wiped as u64).sum::<u64>() / v.len().max(1) as u64;
        println!("  {name:<34} B in {:>2} of {:>2}{}; {} still have it at the end; people at the end {end:.0}; A or the other thing wiped out {wiped} times in each future; {} worlds died out",
            came.len(), v.len(), if came.is_empty() { String::new() } else { format!(", from year {} to {}", came.iter().min().unwrap(), came.iter().max().unwrap()) }, v.iter().filter(|e| e.last).count(), v.iter().filter(|e| e.people.last() == Some(&0.0)).count());
        came.len()
    };
    let first = set(None, None);
    let aim = mean(&first);
    let x = say("as it was", &first);
    let y = say("without A", &set(Some(part(&a)), None));
    let z = say("without A, as many people", &set(Some(part(&a)), Some(aim)));
    let u = say("without something unrelated", &set(Some(part(&c)), None));
    // The marks were written down before any of this was run.
    let shown = 2 * x >= n && 4 * y <= x && 4 * z <= x && (u as f32) >= 0.7 * x as f32;
    println!("{}", if shown { "shown for this history: A made B possible" } else if 2 * x < n { "not shown: B comes too seldom even as it was" } else if 4 * y > x { "not shown: B comes without A too" } else if 4 * z > x { "not shown: enough people are all it takes" } else { "not shown: wiping out anything at all stops B" });
}

/// Does life get worse without A? The same moment grows on as it was, and with A wiped out wherever it comes up.
/// `lab without --load FILE --cut over --futures 6 --years 20`
pub fn without() {
    const SAID: [&str; 11] = ["people", "born for 1,000 a year", "died", "of hunger", "killed", "homes that eat too little %", "hours lost to others, each home", "ways", "storeys (tall)", "energy", "food in store (months)"];
    let file = word("--load").expect("--load FILE");
    let a = word("--cut").expect("--cut A");
    let (n, years) = (arg("--futures", 6.0) as usize, arg("--years", 20.0) as i32);
    let cores = arg("--cores", 4.0) as usize;
    let one = |i: usize, cut: Option<&Part>| -> [f32; 11] {
        let mut w = World::load(&file).unwrap();
        w.salt = 7000 + i as u64;
        let from = w.log.years.len();
        let mut lean = 0.0;
        for _ in 0..12 * years {
            if let Some(c) = cut {
                wipe(&mut w, c);
            }
            w.step();
            lean += w.alive().filter(|h| h.fed < 0.95).count() as f32 / w.alive().count().max(1) as f32;
        }
        let h = watch::height(&mut w);
        let y = &w.log.years[from..];
        let sum = |f: &dyn Fn(&world::log::Year) -> f32| y.iter().map(f).sum::<f32>();
        let (folk, homes) = (sum(&|y| y.people as f32).max(1.0) / 1000.0, sum(&|y| y.hearths as f32).max(1.0));
        let store = w.alive().map(|h| h.months_of_food()).sum::<f32>() / w.alive().count().max(1) as f32;
        [h.people as f32, sum(&|y| y.born as f32) / folk, sum(&|y| y.died as f32) / folk, sum(&|y| y.starved as f32) / folk, sum(&|y| y.killed as f32) / folk, 100.0 * lean / (12 * years) as f32, sum(&|y| y.taken_hours + y.raid_hours) / homes, h.ways as f32, h.tall as f32, h.energy, store]
    };
    let cut = part(&a);
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, [f32; 11])>> = Mutex::new(vec![]);
    std::thread::scope(|x| {
        for _ in 0..cores.clamp(1, 2 * n) {
            std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(x, || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= 2 * n {
                    break;
                }
                let e = one(i / 2, if i % 2 == 1 { Some(&cut) } else { None });
                out.lock().unwrap().push((i, e));
            }).unwrap();
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    println!("{file}, {n} futures of {years} years each way. The last column: in how many pairs with the same luck was it higher as it was?");
    println!("  {:<34}{:>12}{:>16}", "", "as it was", format!("without {a}"));
    for (k, name) in SAID.iter().enumerate() {
        let of = |w: usize| v.iter().filter(|x| x.0 % 2 == w).map(|x| x.1[k]).collect::<Vec<f32>>();
        let (p, q) = (of(0), of(1));
        println!("  {name:<34}{:>12.1}{:>16.1}{:>8} of {n}", p.iter().sum::<f32>() / n as f32, q.iter().sum::<f32>() / n as f32, p.iter().zip(&q).filter(|(a, b)| a > b).count());
    }
}
