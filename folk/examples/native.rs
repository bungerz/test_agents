//! native <from> <to> <years> <ideas>: the same beginning twice: once with empty heads, once with what the people of the same land knew after ten years. What does living on hang on? Only looks: knowing is put in by hand.
use folk::{relive::Knows, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let way = |ideas| Way { ideas, tells: true, others: true };
    let r: Vec<Vec<[f64; 5]>> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut b = World::new(s, 2, way(a[3])); for _ in 0..10 { b.year(); } let mut k = Knows::default(); for p in &b.p { k.hears(&p.knows); } k.unlike = b.p.iter().find(|p| p.on && p.grown).map_or(k.unlike, |p| p.knows.unlike); for h in &mut k.hours { h.when -= 1200; } k.went.clear(); k.grew.clear();
        (0..4).map(|j| { let mut w = World::new(s, 1, way(if j < 2 { 0 } else { a[3] })); if j % 2 == 1 { for p in &mut w.p { p.knows = k.clone(); } } let mut o = [0.0; 5]; for y in 0..a[2] { w.year(); if y == 0 { o[0] = w.people() as f64; } if y == 9 { o[1] = w.people() as f64; } if y == 39 { o[2] = w.people() as f64; o[4] = (w.people() >= 40) as u8 as f64; } if w.people() == 0 { break; } } o[3] = w.people() as f64; o }).collect() }).collect();
    let n = a[1] - a[0] + 1; for (j, name) in ["no ideas, empty heads", "no ideas, know the land", "ideas, empty heads", "ideas, know the land"].iter().enumerate() { let t = |k: usize| r.iter().map(|x| x[j][k]).sum::<f64>(); println!("{name:>24}: of {} people alive after 1 year {:.0}, 10 years {:.0}, 40 years {:.0}, at the end {:.0}; 40 or more after 40 years in {:.0} of {n} lands", n * 40, t(0), t(1), t(2), t(3), t(4)); }
}
