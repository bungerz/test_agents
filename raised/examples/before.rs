//! before: what living together could bring in the nature as it was, on countries 1 to 20. Food an hour in the best place, for one alone and for each of several who do the same together, month by month at what brings most.
use folk::{place::*, world::Country}; use rayon::prelude::*;
fn main() {
    let mut v: Vec<(u64, f32, f32, f32, f32)> = (1..=20u64).into_par_iter().map(|s| { let c = Country::new(s); let near: Vec<u16> = near_stretches(c.best).collect();
        // of small things: everybody takes from the same, so more people only make it less. Of large ones: so many go together, and each gets their part
        let small = |many: f32, m: usize| near.iter().flat_map(|s| c.cells[*s as usize].wild.iter().filter(|w| !w.large && w.open[m]).map(|w| w.an_hour(many * 200.0 / 5.0, m))).fold(0.0, f32::max);
        let large = |many: f32, arm: f32, m: usize| near.iter().flat_map(|s| c.cells[*s as usize].wild.iter().filter(|w| w.large && w.open[m]).map(|w| hunts(&c.n.kinds[w.kind as usize], w.had, many, arm))).fold(0.0, f32::max);
        let year = |f: &dyn Fn(usize) -> f32| 12.0 / (0..12).map(|m| 1.0 / f(m).max(1e-3)).sum::<f32>();
        let one = |arm: f32| year(&|m| small(1.0, m).max(large(1.0, arm, m))); let ten = |arm: f32| (1..=10).map(|n| year(&|m| small(n as f32, m).max(large(n as f32, arm, m)))).fold(0.0, f32::max);
        (s, one(1.0), ten(1.0), one(3.0), ten(3.0)) }).collect(); v.sort_by_key(|x| x.0);
    for (s, a, b, c, d) in &v { println!("country {s} alone {a:.2} together {b:.2} times {:.2} | with an edge alone {c:.2} together {d:.2} times {:.2}", b / a, d / c); }
    let mid = |f: &dyn Fn(&(u64, f32, f32, f32, f32)) -> f32| { let mut x: Vec<f32> = v.iter().map(f).collect(); x.sort_by(f32::total_cmp); x[10] }; println!("middle: {:.2} times, with an edge {:.2} times", mid(&|x| x.2 / x.1), mid(&|x| x.4 / x.3));
}
