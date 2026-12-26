//! worth <world> <years>: which works would pay off in this world, who came up with them, and who still knows them.
#[path = "../tests/worlds/mod.rs"]
mod worlds;
use std::collections::{HashMap, HashSet};
use worlds::*;
use ways::{given::*, law::*, way::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut w = begin(a[0], Start::Camps, 1);
    let raw = w.law.raw as Kind;
    let mut v = vec![];
    for x in 0..raw { for y in std::iter::once(NONE).chain(0..raw) {
        let r = |k: Kind| if k == NONE { 99.0 } else { w.law.rate.iter().map(|r| r[k as usize]).fold(0.0, f32::max) };
        let (rx, ry) = (r(x), r(y));
        if let Some(m) = w.law.work(x, y) {
            let t = *w.law.thing(m.kind);
            if t.need == NO_NEED { continue; }
            let h = (1.0 / rx + if m.uses_with { 1.0 / ry } else { 0.0 } + m.hours) / m.n;
            let long = if t.eaten { 1.0 } else { 1.0 / (1.0 - t.keep * LATER) };
            v.push((long * NEEDS[t.need as usize] * (1.0 + t.good).ln() / h, x, y, m, t));
        }
    } }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut ever: HashMap<(Kind, Kind), (i32, HashSet<u32>)> = HashMap::new();
    let mut most: HashMap<(Kind, Kind), usize> = HashMap::new();
    for t in 0..a[1] as i32 * 4 {
        w.season();
        let mut now: HashMap<(Kind, Kind), usize> = HashMap::new();
        for (id, (who, _)) in &w.seen.by { for s in &w.ways.all[*id as usize].steps { if s.deed == Deed::Work { ever.entry((s.what, s.with)).or_insert((t, HashSet::new())).1.extend(who); } } }
        for &i in w.camps.iter().flatten() { let mut k = HashSet::new(); for x in &w.p[i as usize].known { for s in &w.ways.all[x.way as usize].steps { if s.deed == Deed::Work { k.insert((s.what, s.with)); } } } for x in k { *now.entry(x).or_default() += 1; } }
        for (k, n) in now { let m = most.entry(k).or_default(); *m = (*m).max(n); }
        w.seen = Default::default();
    }
    for (g, x, y, m, t) in v.iter().take(14) {
        let know = |k: &ways::person::Known| w.ways.all[k.way as usize].steps.iter().any(|s| s.deed == Deed::Work && s.what == *x && s.with == *y);
        let ks: Vec<_> = w.camps.iter().flatten().filter_map(|&i| w.p[i as usize].known.iter().find(|k| know(k))).collect();
        let e = ever.get(&(*x, *y));
        println!("{g:5.2} an hour: t{x} with {} -> need {} good {:.1} {} keep {:.2} x{} | first done {} by {} people, known at most by {}, now by {} (val {:.2} more {:.2} times {:.1})", if *y == NONE { "-".into() } else { format!("t{y}{}", if m.uses_with { "" } else { "*" }) }, t.need, t.good, if t.eaten { "eaten" } else { "lasts" }, t.keep, m.n,
            e.map_or("never".into(), |e| format!("year {}", e.0 / 4)), e.map_or(0, |e| e.1.len()), most.get(&(*x, *y)).unwrap_or(&0), ks.len(), ks.iter().map(|k| k.val).sum::<f32>() / ks.len().max(1) as f32, ks.iter().map(|k| k.more).sum::<f32>() / ks.len().max(1) as f32, ks.iter().map(|k| k.n as f32).sum::<f32>() / ks.len().max(1) as f32);
    }
    println!("world {}: {} works tried in all, {} of the {} that give something; an hour is worth {:.2}", a[0], ever.len(), v.iter().filter(|x| ever.contains_key(&(x.1, x.2))).count(), v.len(), w.camps.iter().flatten().map(|&i| w.p[i as usize].pace).sum::<f32>() / w.alive() as f32);
}
