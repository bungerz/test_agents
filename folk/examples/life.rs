//! life <from> <to> <years> <0: without the pull, 1: with> <0: nobody has ideas, 1: as born>: what becomes of a child born here, and how many children a woman has. Only looks.
use folk::{given::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); type R = ([[f64; 3]; 90], [f64; 8]);
    let r: Vec<R> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { pull: a[3] as f32 * PULL, thinks: a[4] > 0, ..Way::default() }); let mut o: R = ([[0.0; 3]; 90], [0.0; 8]);
        for t in 0..a[2] * 12 { let was: Vec<Option<i32>> = w.p.iter().map(|p| if p.on { Some(w.month - p.born) } else { None }).collect(); w.month_goes(); if t < 36 { w.count = Count::default(); continue; } o.1[0] += w.count.born as f64; w.count = Count::default();
            for (i, x) in was.iter().enumerate() { let Some(age) = x else { continue }; let y = ((*age / 12) as usize).min(89); let p = &w.p[i]; o.0[y][0] += 1.0; if !p.on { let hungry = p.hungry > lasts(p.size); o.0[y][if hungry { 1 } else { 2 }] += 1.0; }
                if p.on && p.woman && bears(*age) > 0.0 { o.1[1] += 1.0; let waits = p.due > w.month || p.gives > 0.0 && milk(w.month - p.bore) > 0.5; let man = w.p.iter().enumerate().any(|(j, q)| q.on && !q.woman && w.month - q.born >= GROWN && folk::place::apart(q.cell, p.cell) <= KNOWS as f32 + 0.5 && !w.kin(i as u32, j as u32)); let hungry = p.hungry >= 0.4; o.1[if waits { 2 } else if !man { 3 } else if hungry { 4 } else { 5 }] += 1.0; } }
            if w.people() == 0 { break; } } o }).collect();
    let t = |y: usize, k: usize| r.iter().map(|x| x.0[y][k]).sum::<f64>(); let u = |k: usize| r.iter().map(|x| x.1[k]).sum::<f64>(); println!("pull {}, ideas {}", a[3], a[4]);
    let mut alive = 1.0; let mut hope = 0.0; let mut fert = 0.0; let rate = 12.0 * u(0) / u(1); for (from, to) in [(0, 1), (1, 5), (5, 14), (14, 17), (17, 46), (46, 60), (60, 89)] { let (n, s, d) = (from..to).fold((0.0, 0.0, 0.0), |c, y| (c.0 + t(y, 0), c.1 + t(y, 1), c.2 + t(y, 2))); let q = 12.0 * (s + d) / f64::max(n, 1.0); let before = alive; for _ in from..to { alive *= (-q).exp(); hope += alive; if from == 17 { fert += alive * rate; } } println!("  age {from:2} to {to:2}: of 100 born {:.0} reach it, {:.0} are left at the end; deaths in 100 years: hunger {:.1}, else {:.1}", 100.0 * before, 100.0 * alive, 1200.0 * s / f64::max(n, 1.0), 1200.0 * d / f64::max(n, 1.0)); }
    println!("  a life lasts {hope:.0} years on average; children a year for each woman of the age {rate:.3}, so {:.1} if she lives through it; daughters who follow one daughter: {:.2}", rate * 28.0, fert / 2.0);
    println!("  of a woman's months at that age: carries or nurses {:.2}, no man near {:.2}, too hungry {:.2}, could {:.2}", u(2) / u(1), u(3) / u(1), u(4) / u(1), u(5) / u(1));
}
