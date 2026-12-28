//! unknown <from> <to> <years> <ideas>: when people starve, and what of their life they had never seen. Only looks.
use folk::{deed::*, relive::NEVER, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let years = a[2] as usize;
    let r: Vec<(Vec<[f64; 7]>, [[f64; 2]; 14])> = (a[0]..=a[1]).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a[3] as usize, tells: true, others: true }); let mut by = vec![[0.0; 7]; years]; let mut seen = [[0.0; 2]; 14];
        for m in 0..years * 12 { let was: Vec<Option<(bool, usize)>> = (0..w.p.len()).map(|i| { let p = &w.p[i]; if !p.on || !p.grown { return None; } let wild: Vec<Spot> = p.life.iter().filter(|d| matches!(d.from, Spot::Wild(_))).map(|d| d.from).collect(); let n = if wild.is_empty() { 13 } else { (0..12).filter(|m| p.knows.went.iter().any(|k| wild.contains(&k.from) && k.when[*m] != NEVER)).count() }; Some((p.goes.known, n)) }).collect(); w.month_goes(); let b = &mut by[m / 12];
            for (i, x) in was.iter().enumerate() { let Some((known, n)) = x else { continue }; let p = &w.p[i]; let dead = !p.on && p.hungry > 1.0; b[0] += 1.0; b[1] += dead as u8 as f64; if !known { b[2] += 1.0; b[3] += dead as u8 as f64; } seen[*n][0] += 1.0; seen[*n][1] += dead as u8 as f64; } b[4] += w.count.changes as f64; b[5] += w.count.moved as f64; b[6] += w.count.thinks as f64; w.count = Count::default(); if w.people() == 0 { break; } } (by, seen) }).collect();
    let t = |y: std::ops::Range<usize>, k: usize| y.map(|y| r.iter().map(|x| x.0[y][k]).sum::<f64>()).sum::<f64>();
    for y in [0..1, 1..2, 2..3, 3..5, 5..10, 10..20, 20..40] { if y.end > years { continue; } let n = t(y.clone(), 0).max(1.0); println!("years {:2} to {:2}: {:6.0} months, {:3.0} starved ({:.2} of 100), not all known {:.2} of the months, {:3.0} of the starved | changes {:.2} moved {:.2} thinks {:.2} a year", y.start, y.end, n, t(y.clone(), 1), 100.0 * t(y.clone(), 1) / n, t(y.clone(), 2) / n, t(y.clone(), 3), 12.0 * t(y.clone(), 4) / n, 12.0 * t(y.clone(), 5) / n, 12.0 * t(y.clone(), 6) / n); }
    print!("months of the year seen where one gathers:"); for k in 0..14 { let n = r.iter().map(|x| x.1[k][0]).sum::<f64>(); print!(" {k}: {:.2}% of {:.0}", 100.0 * r.iter().map(|x| x.1[k][1]).sum::<f64>() / n.max(1.0), n); } println!();
}
