//! jam <from> <to> <years without ideas> <years with> <ideas>...: how many grown people starve when everybody begins to think, against nobody. Only looks.
use folk::world::*;
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let mut first = 0.0;
    for &ideas in &a[4..] { let r: Vec<[f64; 4]> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: 0, tells: true, others: true }); for _ in 0..a[2] { w.year(); } w.way.ideas = ideas; let mut o = [0.0; 4];
            for _ in 0..a[3] * 12 { let was: Vec<bool> = w.p.iter().map(|p| p.on && w.month - p.born >= 14 * 12).collect(); w.month_goes(); for (i, x) in was.iter().enumerate() { if !x { continue; } let p = &w.p[i]; o[0] += 1.0; if !p.on && p.hungry > 1.0 { o[1] += 1.0; } if p.on { o[2] += p.hungry as f64; } } if w.people() == 0 { break; } } o[3] = w.people() as f64; o }).collect();
        let t = |j: usize| r.iter().map(|x| x[j]).sum::<f64>(); let x = 1200.0 * t(1) / t(0); if ideas == 0 { first = x; } println!("{ideas:4} ideas: {:.0} years lived, {:.0} starved, {:.2} in 100 years ({:.2} times), hungry {:.3}, {:.0} people at the end", t(0) / 12.0, t(1), x, x / first, t(2) / t(0), t(3)); }
}
