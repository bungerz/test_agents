//! babies <from> <to> <years> <ideas>: do babies get milk, from whom, and how much of what they need? Only looks.
use folk::{given::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); type R = [[f64; 9]; 5];
    let r: Vec<R> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a[3], tells: true, others: true }); let mut o: R = Default::default();
        for _ in 0..a[2] * 12 { let was: Vec<bool> = w.p.iter().map(|p| p.on).collect(); w.month_goes(); for (i, x) in was.iter().enumerate() { let p = &w.p[i]; let age = w.month - p.born; if !x || p.from == NOBODY || age > 60 { continue; } let k = [3, 6, 12, 24, 99].iter().position(|m| age <= *m).unwrap(); let c = &mut o[k];
                c[0] += 1.0; if !p.on { if p.hungry > lasts(p.size) { c[1] += 1.0; } continue; } c[2] += 1.0; c[3] += (p.guide == p.from) as u8 as f64; c[4] += w.p[p.from as usize].on as u8 as f64; c[5] += (p.gets / needs(p.size)) as f64; c[6] += (p.hungry / lasts(p.size)) as f64; c[7] += (p.size / grows_to(age)) as f64; if w.p[p.from as usize].on { c[8] += w.p[p.from as usize].hungry as f64; } } if w.people() == 0 { break; } } o }).collect();
    for (k, n) in ["to 3 months", "to 6", "to 12", "to 24", "to 60"].iter().enumerate() { let t = |j: usize| r.iter().map(|x| x[k][j]).sum::<f64>(); println!("{n:>12}: {:6.0} months, starved {:4.0} ({:.1} in 100 years) | with the mother {:.2} (alive {:.2}), milk covers {:.2} of the need, hunger in parts of what it can bear {:.2}, size against a well-fed one {:.2}, the mother hungry {:.2}", t(0), t(1), 1200.0 * t(1) / t(0), t(3) / t(2), t(4) / t(2), t(5) / t(2), t(6) / t(2), t(7) / t(2), t(8) / t(4)); }
}
