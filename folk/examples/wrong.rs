//! wrong <from> <to> <years> <ideas>: how each month went against how it had been gone through beforehand, by what somebody had changed. Only looks.
use folk::{deed::*, world::*};
use rayon::prelude::*;
const NAMES: [&str; 6] = ["went on as before", "moved", "new place to eat, same land", "other change", "went on, trying something", "not all of it known"];
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let r: Vec<[[f64; 8]; 6]> = (a[0]..=a[1]).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a[3] as usize, tells: true, others: true }); let mut sum = [[0.0; 8]; 6]; let mut kind: Vec<(u32, usize)> = vec![];
        for _ in 0..a[2] * 12 { let was: Vec<Option<(u32, u16, Vec<Deed>, Option<Spot>)>> = (0..w.p.len()).map(|i| { let p = &w.p[i]; if p.on && p.grown { Some((p.now.id, p.cell, p.life.clone(), w.fire(i as u32))) } else { None } }).collect(); w.month_goes(); kind.resize(w.p.len(), (0, 0));
            for (i, b) in was.iter().enumerate() { let Some((id, _, _, _)) = b else { continue }; let p = &w.p[i]; let k = kind[i]; if k.0 != *id { continue; } let dead = !p.on && p.hungry > 1.0; let s = &mut sum[k.1]; s[0] += 1.0; if dead { s[1] += 1.0; }
                if p.on { let t = p.now.months as usize; if p.now.id == *id && t >= 1 && t <= 12 { let e = p.goes.months[t - 1] as f64; s[2] += 1.0; s[3] += e.max(-20.0); s[4] += (p.feels as f64).max(-20.0); s[5] += p.hungry as f64; s[6] += p.hours as f64 / 30.4; } } }
            for (i, b) in was.iter().enumerate() { let Some((id, cell, life, fire)) = b else { continue }; let p = &w.p[i]; if !p.on || p.now.id == *id { continue; } let t = p.tries.len(); let same = p.life[t.min(p.life.len())..] == life[..]; kind[i] = (p.now.id, if !p.goes.known { 5 } else if p.cell != *cell { 1 } else if w.fire(i as u32) != *fire { 2 } else if same && t == 0 { 0 } else if same { 4 } else { 3 }); }
            if w.people() == 0 { break; } } sum }).collect();
    let t = |k: usize, j: usize| r.iter().map(|x| x[k][j]).sum::<f64>(); for (k, n) in NAMES.iter().enumerate() { let m = t(k, 2).max(1.0); println!("{n:>28}: {:7.0} months, starves in {:.2} of 100 | a month was gone through as {:6.2} and felt {:6.2} | hungry {:.2} hours {:.1}", t(k, 0), 100.0 * t(k, 1) / t(k, 0).max(1.0), t(k, 3) / m, t(k, 4) / m, t(k, 5) / m, t(k, 6) / m); }
}
