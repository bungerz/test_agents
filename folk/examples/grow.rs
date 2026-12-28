//! grow <from> <to> <years> <ideas> <lucks>: people in each land over time, each land lived with several lucks. Prints the lands where somebody grew past the start (40), all lucks beside each other. Only looks.
use folk::world::*;
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let all: Vec<(u64, u64)> = (a[0] as u64..=a[1] as u64).flat_map(|s| (1..=a[4] as u64).map(move |l| (s, l))).collect();
    let r: Vec<Vec<usize>> = all.par_iter().map(|(s, l)| { let mut w = World::new(*s, *l, Way { ideas: a[3], tells: true, others: true }); (0..a[2]).map(|_| { if w.people() > 0 && w.people() < 400 { w.year(); } w.people() }).collect() }).collect();
    let ends: Vec<f64> = r.iter().map(|x| *x.last().unwrap() as f64).collect(); let n = a[4]; let lands = ends.len() / n; let mean = ends.iter().sum::<f64>() / ends.len() as f64; let var = ends.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / ends.len() as f64;
    let between = ends.chunks(n).map(|c| (c.iter().sum::<f64>() / n as f64 - mean).powi(2)).sum::<f64>() / lands as f64; println!("{} ideas, {} years, {} lands with {} lucks: {:.1} people at the end; grown past 40: {} of {}; at least 20: {}; of how much lands differ at the end, the land itself explains {:.2} (pure luck would give {:.2})", a[3], a[2], lands, n, mean, ends.iter().filter(|x| **x > 40.0).count(), ends.len(), ends.iter().filter(|x| **x >= 20.0).count(), between / var.max(1e-9), 1.0 / n as f64);
    for (k, c) in r.chunks(n).enumerate() { if c.iter().any(|x| *x.last().unwrap() > 40) { println!("  land {}:", a[0] + k); for x in c { println!("     {:?}", x.iter().step_by(10).chain(x.last()).collect::<Vec<_>>()); } } }
}
