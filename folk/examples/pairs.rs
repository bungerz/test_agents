//! pairs <from> <to> <years> <ideas>: of the months in which a woman could have a child, for how many is there no man she isn't kin to within reach, by how many people the land still has. Only looks.
use folk::{given::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); type R = [[f64; 7]; 5];
    let r: Vec<R> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a[3], tells: true, others: true }); let mut o: R = Default::default();
        for t in 0..a[2] * 12 { w.month_goes(); let n = w.people(); if n == 0 { break; } if t < 36 { continue; } let k = [10, 20, 40, 80, 9999].iter().position(|x| n < *x).unwrap();
            for (i, p) in w.p.iter().enumerate() { let age = w.month - p.born; if !p.on || !p.woman || bears(age) <= 0.0 { continue; } let c = &mut o[k]; c[0] += 1.0; if p.due > w.month || p.gives > 0.0 && milk(w.month - p.bore) > 0.5 { c[1] += 1.0; continue; }
                let men = |far: f32| w.p.iter().filter(|q| q.on && w.month - q.born >= GROWN && !q.woman && folk::place::apart(q.cell, p.cell) <= far).count(); let free = |far: f32| w.p.iter().enumerate().filter(|(j, q)| q.on && w.month - q.born >= GROWN && !q.woman && !w.kin(i as u32, *j as u32) && folk::place::apart(q.cell, p.cell) <= far).count(); let near = KNOWS as f32 + 0.5;
                if free(near) > 0 { c[2] += 1.0; if p.hungry >= 0.4 { c[6] += 1.0; } } else if men(near) > 0 { c[3] += 1.0; } else if free(99.0) > 0 { c[4] += 1.0; } else { c[5] += 1.0; } } } o }).collect();
    println!("{} km, {} ideas", folk::place::SIDE, a[3]); for (k, n) in ["under 10", "10-19", "20-39", "40-79", "80+"].iter().enumerate() { let t = |j: usize| r.iter().map(|x| x[k][j]).sum::<f64>(); let all = t(0).max(1.0); println!("  land with {n:>8} people: {:7.0} months of women | carries or nurses {:.2}, a man is near {:.2} (she is too hungry {:.2}), only kin near {:.2}, all too far {:.2}, none in the land {:.2}", t(0), t(1) / all, t(2) / all, t(6) / all, t(3) / all, t(4) / all, t(5) / all); }
}
