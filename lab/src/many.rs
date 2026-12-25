//! Grows many worlds side by side, one on each core, and carries on where it was stopped.

use crate::{arg, word};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use watch::record::Snapshot;
use world::world::{Knobs, World};

/// Years between two saves: at most this much is lost when the computer is switched off.
const SAVE: i32 = 25;
const LOOK: i32 = 25;

static NAMES: OnceLock<Vec<&'static str>> = OnceLock::new();

struct Job {
    name: String,
    seed: u64,
    /// grown on from a saved world, with other luck
    from: Option<(String, u64)>,
}

/// "3", "1-12" or "1,4,9-11".
fn numbers(s: &str) -> Vec<u64> {
    s.split(',').flat_map(|p| {
        let (a, b) = p.split_once('-').unwrap_or((p, p));
        match (a.trim().parse(), b.trim().parse()) {
            (Ok(a), Ok(b)) => (a..=b).collect(),
            _ => vec![],
        }
    }).collect()
}

/// Written beside and then put in its place, so that a cut never leaves half a file.
fn save(w: &World, file: &Path) -> std::io::Result<()> {
    let new = file.with_extension("new");
    w.save(new.to_str().unwrap())?;
    std::fs::rename(new, file)
}

fn put(file: &Path, text: &str) -> std::io::Result<()> {
    let new = file.with_extension("part");
    std::fs::write(&new, text)?;
    std::fs::rename(new, file)
}

fn line(name: &str, s: &Snapshot) -> String {
    let h = &s.height;
    let all = NAMES.get().map_or(&[][..], |v| &v[..]);
    let names: Vec<&str> = s.names.iter().zip(all).filter(|(n, _)| n.0).map(|(_, x)| *x).collect();
    format!("{name:>8} {:>6} {:>7} {:>8} {:>5} {:>6} {:>7} {:>8} {:>7.0}   {}", h.year, h.people, h.storeys, h.tall, h.ways, h.layers, h.as_one, h.energy, names.join(", "))
}

fn table(all: &BTreeMap<String, Snapshot>, waiting: usize) -> String {
    let mut v: Vec<_> = all.iter().collect();
    v.sort_by_key(|(_, s)| std::cmp::Reverse((s.height.storeys, s.height.ways)));
    let head = format!("{:>8} {:>6} {:>7} {:>8} {:>5} {:>6} {:>7} {:>8} {:>7}   what fits today's words", "world", "year", "people", "storeys", "tall", "ways", "layers", "as one", "energy");
    let mut t = format!("{} worlds begun, {waiting} still waiting. Highest first.\n\n{head}\n", all.len());
    for (n, s) in v {
        t += &line(n, s);
        t += "\n";
    }
    t
}

fn grow(j: &Job, years: i32, size: usize, keep: i32, out: &Path, say: &dyn Fn(&str, &Snapshot)) -> Result<(), String> {
    let at = |end: &str| -> PathBuf { out.join(format!("{}{end}", j.name)) };
    let text = |e: std::io::Error| format!("{}: {e}", j.name);
    let mut shots: Vec<Snapshot> = vec![];
    let mut w = if at(".bin").exists() {
        let w = World::load(at(".bin").to_str().unwrap()).map_err(text)?;
        // What was seen after the last save will be seen again.
        shots = std::fs::read_to_string(at(".seen")).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).filter(|s: &Snapshot| s.height.year <= w.month / 12).collect();
        w
    } else if let Some((file, salt)) = &j.from {
        let mut w = World::load(file).map_err(text)?;
        w.salt = *salt;
        // What was seen before this future began belongs to its history.
        shots = std::fs::read_to_string(Path::new(file).with_extension("seen")).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).filter(|s: &Snapshot| s.height.year <= w.month / 12).collect();
        w
    } else {
        let mut w = World::new(j.seed, size, size, Knobs::default());
        w.settle(8);
        w
    };
    NAMES.get_or_init(|| watch::names(&mut w).iter().map(|n| n.name).collect());
    if let Some(s) = shots.last() {
        say(&j.name, s);
    }
    while w.month / 12 < years && w.alive().next().is_some() {
        for _ in 0..12 {
            w.step();
        }
        let y = w.month / 12;
        let end = y >= years || w.alive().next().is_none();
        if y % LOOK == 0 || end {
            let s = watch::record::snapshot(&mut w);
            say(&j.name, &s);
            shots.push(s);
        }
        if y % SAVE == 0 || end {
            put(&at(".seen"), &shots.iter().map(|s| serde_json::to_string(s).unwrap()).collect::<Vec<_>>().join("\n")).map_err(text)?;
            save(&w, &at(".bin")).map_err(text)?;
        }
        if keep > 0 && y % keep == 0 {
            save(&w, &at(&format!("-{y}.bin"))).map_err(text)?;
        }
        if y % 100 == 0 || end {
            let r = watch::record::finish(&mut w, shots.clone());
            put(&at(".json"), &serde_json::to_string(&r).unwrap()).map_err(text)?;
        }
    }
    Ok(())
}

/// Writes the record of saved worlds again: `lab record FOLDER`.
pub fn record() {
    for f in std::env::args().skip(2) {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&f).unwrap().filter_map(|x| x.ok()).map(|x| x.path()).filter(|p| p.extension().map_or(false, |e| e == "seen")).collect();
        v.sort();
        for p in v {
            let mut w = World::load(p.with_extension("bin").to_str().unwrap()).unwrap();
            let shots = std::fs::read_to_string(&p).unwrap().lines().filter_map(|l| serde_json::from_str(l).ok()).filter(|s: &Snapshot| s.height.year <= w.month / 12).collect();
            let r = watch::record::finish(&mut w, shots);
            put(&p.with_extension("json"), &serde_json::to_string(&r).unwrap()).unwrap();
            println!("{} up to year {}", p.with_extension("json").display(), w.month / 12);
        }
    }
}

/// Worlds begun with one version of the program are not carried on with another.
fn same_code(out: &Path) -> bool {
    std::fs::create_dir_all(out).unwrap();
    let code = out.join("code.txt");
    let old = std::fs::read_to_string(&code).unwrap_or_default();
    if !old.is_empty() && old.trim() != env!("WORLD_CODE") {
        println!("The worlds in {} were begun with an older version of the program. Choose another folder with --out, so that none is carried on with other rules.", out.display());
        return false;
    }
    std::fs::write(&code, env!("WORLD_CODE")).unwrap();
    true
}

/// Lets many futures grow from the same moment, follows the one that climbs highest, and does so again and again.
/// People get nothing from this: it only chooses which of their futures to follow, by height and never by what they came up with.
/// `lab climb --load FILE --futures 8 --block 100 --years 2000 --out FOLDER`
pub fn climb() {
    let out = PathBuf::from(word("--out").unwrap_or("climb".into()));
    if !same_code(&out) {
        return;
    }
    let mut from = word("--load").expect("--load FILE");
    let mut year = World::load(&from).unwrap().month / 12;
    let (until, block, n) = (arg("--years", 2000.0) as i32, arg("--block", 100.0) as i32, arg("--futures", 8.0) as u64);
    let cores = arg("--cores", std::thread::available_parallelism().map_or(1, |n| n.get()) as f64) as usize;
    let (mut round, mut tried) = (0u64, 0);
    while year < until {
        round += 1;
        year = (year + block).min(until);
        let dir = out.join(format!("to-{year}"));
        std::fs::create_dir_all(&dir).unwrap();
        // Carried on after a stop: rounds that are done stay done.
        if let Ok(f) = std::fs::read_to_string(dir.join("followed.txt")) {
            from = dir.join(format!("{}.bin", f.trim())).to_str().unwrap().into();
            tried += n;
            continue;
        }
        let next = AtomicUsize::new(0);
        std::thread::scope(|x| {
            for _ in 0..cores {
                std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(x, || loop {
                    let i = next.fetch_add(1, Ordering::Relaxed) as u64 + 1;
                    if i > n {
                        break;
                    }
                    let j = Job { name: format!("f{i}"), seed: 0, from: Some((from.clone(), round * 1000 + i)) };
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| grow(&j, year, 0, 0, &dir, &|_, _| {}))) {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => println!("could not carry on with {e}"),
                        Err(_) => println!("{} broke off with a mistake in the program", j.name),
                    }
                }).unwrap();
            }
        });
        // Five ways to measure height, over the last looks. Each future gets a place in each of them, and the places are added up.
        let ends: Vec<(String, Vec<Snapshot>)> = (1..=n).map(|i| format!("f{i}")).map(|f| {
            let v: Vec<Snapshot> = std::fs::read_to_string(dir.join(format!("{f}.seen"))).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
            (f, v[v.len().saturating_sub(3)..].to_vec())
        }).collect();
        let five = |v: &Vec<Snapshot>| -> [f32; 5] {
            let mean = |f: &dyn Fn(&Snapshot) -> f32| v.iter().map(f).sum::<f32>() / v.len().max(1) as f32;
            [mean(&|s| s.height.storeys as f32), mean(&|s| s.height.ways as f32), mean(&|s| s.height.layers as f32), mean(&|s| s.height.as_one as f32), mean(&|s| s.height.energy)]
        };
        let all: Vec<[f32; 5]> = ends.iter().map(|e| five(&e.1)).collect();
        let place = |i: usize| -> f32 { (0..5).map(|k| all.iter().map(|x| if x[k] < all[i][k] { 1.0 } else if x[k] == all[i][k] { 0.5 } else { 0.0 }).sum::<f32>()).sum() };
        let best = (0..all.len()).max_by(|&a, &b| place(a).total_cmp(&place(b))).unwrap();
        tried += n;
        let mut t = format!("round {round}, up to year {year}: {n} futures from {from}\n  future   people  storeys     ways   layers   as one   energy   places\n");
        for (i, (f, v)) in ends.iter().enumerate() {
            let x = all[i];
            t += &format!("{f:>8} {:>8} {:>8.1} {:>8.0} {:>8.1} {:>8.0} {:>8.0} {:>8.1}{}\n", v.last().map_or(0, |s| s.height.people), x[0], x[1], x[2], x[3], x[4], place(i), if i == best { "  <- followed" } else { "" });
        }
        t += &format!("{tried} futures tried so far\n\n");
        print!("{t}");
        let old = std::fs::read_to_string(out.join("climb.txt")).unwrap_or_default();
        put(&out.join("climb.txt"), &(old + &t)).unwrap();
        put(&dir.join("followed.txt"), &ends[best].0).unwrap();
        // The others are no longer needed: their numbers are in the table, and they can be grown again.
        for (i, (f, _)) in ends.iter().enumerate() {
            if i != best && !crate::flag("--keep-all") {
                let _ = std::fs::remove_file(dir.join(format!("{f}.bin")));
            }
        }
        from = dir.join(format!("{}.bin", ends[best].0)).to_str().unwrap().into();
    }
}

pub fn many() {
    let out = PathBuf::from(word("--out").unwrap_or("worlds".into()));
    if !same_code(&out) {
        return;
    }
    let years = arg("--years", 2000.0) as i32;
    let size = arg("--size", 24.0) as usize;
    let keep = arg("--keep", 500.0) as i32;
    let jobs: Vec<Job> = match word("--from") {
        Some(f) => (1..=arg("--futures", 20.0) as u64).map(|i| Job { name: format!("f{i}"), seed: 0, from: Some((f.clone(), i)) }).collect(),
        None => numbers(&word("--seeds").unwrap_or("1-12".into())).into_iter().map(|s| Job { name: format!("s{s}"), seed: s, from: None }).collect(),
    };
    let free = std::thread::available_parallelism().map_or(1, |n| n.get());
    let cores = (arg("--cores", free as f64) as usize).clamp(1, jobs.len().max(1));
    println!("{} worlds up to year {years}, {cores} at a time. Results go to {}. Stop with Ctrl+C whenever you like: the same command carries on.\n", jobs.len(), out.display());
    let next = AtomicUsize::new(0);
    let all: Mutex<BTreeMap<String, Snapshot>> = Mutex::new(BTreeMap::new());
    let t = std::time::Instant::now();
    let say = |name: &str, s: &Snapshot| {
        let mut a = all.lock().unwrap();
        a.insert(name.to_string(), s.clone());
        let waiting = jobs.len().saturating_sub(next.load(Ordering::Relaxed));
        let _ = put(&out.join("summary.txt"), &table(&a, waiting));
        println!("{} | {:.0} min", line(name, s), t.elapsed().as_secs_f32() / 60.0);
    };
    std::thread::scope(|x| {
        for _ in 0..cores {
            std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(x, || loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(j) = jobs.get(i) else { break };
                // One world that breaks must not stop the others.
                match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| grow(j, years, size, keep, &out, &say))) {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => println!("could not carry on with {e}"),
                    Err(_) => println!("{} broke off with a mistake in the program; its last save is kept", j.name),
                }
            }).unwrap();
        }
    });
    println!("\n{}", table(&all.lock().unwrap_or_else(|e| e.into_inner()), 0));
}
