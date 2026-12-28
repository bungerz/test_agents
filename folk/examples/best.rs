//! best <from> <to>: the most this nature could give, if a camp of so many grown ones worked six hours a day each out there, always at the best spots, and moved to the best place every month.
//! thousand kcal a day for each of them. Small things only, no large animals. Looks into nature, so it is a yardstick and never a head. Only looks.
use folk::{given::*, place::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let camps = [1usize, 3, 6, 13, 26];
    let r: Vec<([[f64; 2]; 5], f64, f64)> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let w = World::new(s, 1, Way { ideas: 0, tells: true, others: true }); let cells = w.cells.len();
        let camp = |n: usize, at: usize, m: usize| -> f64 { let mut left = n as f32 * 6.0 * 30.4; let step = left / 40.0; let mut spots: Vec<(&Wild, f32, f32)> = vec![];
            for (c, x) in w.cells.iter().enumerate() { if apart(c as u16, at as u16) > KNOWS as f32 + 0.5 { continue; } let far = (1.0 - 2.0 * roams(c as u16, at as u16) / earth::body::WALKS / 8.0).max(0.0); for k in &x.wild { if k.open[m] && !k.large { spots.push((k, far, 0.0)); } } }
            let of = |k: &Wild, h: f32| if h <= 0.0 { 0.0 } else { k.an_hour(h, m) * h }; let mut got = 0.0; while left > 1e-3 && !spots.is_empty() { let (j, g) = spots.iter().enumerate().map(|(j, x)| (j, (of(x.0, x.2 + step) - of(x.0, x.2)) * x.1)).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap(); if g <= 0.0 { break; } got += g; spots[j].2 += step; left -= step; } got as f64 / n as f64 / 30.4 };
        let mut o = [[0.0f64; 2]; 5]; for (k, n) in camps.iter().enumerate() { let year = |at: usize| (0..12).map(|m| camp(*n, at, m)).sum::<f64>() / 12.0; let all: Vec<usize> = (0..cells).filter(|c| stretch_of(*c as u16) as usize == *c).collect();
            o[k][0] = all.iter().map(|c| year(*c)).fold(0.0, f64::max); o[k][1] = (0..12).map(|m| all.iter().map(|c| camp(*n, *c, m)).fold(0.0, f64::max)).sum::<f64>() / 12.0; }
        let grows: f64 = w.cells.iter().flat_map(|c| &c.wild).filter(|k| !k.large).map(|k| k.had as f64 * k.open.iter().filter(|x| **x).count() as f64).sum(); (o, grows / cells as f64, w.people() as f64) }).collect();
    let n = r.len() as f64; println!("grows wild that can be gathered: {:.1} thousand kcal a square km and year; people at the start {:.0} on {} square km", r.iter().map(|x| x.1).sum::<f64>() / n, r.iter().map(|x| x.2).sum::<f64>() / n, SIDE * SIDE);
    for (k, c) in camps.iter().enumerate() { let mut v: Vec<f64> = r.iter().map(|x| x.0[k][1]).collect(); v.sort_by(f64::total_cmp); println!("camp of {c:2}: stays in the best place {:.2} | moves to the best each month {:.2} (poorest quarter of the lands {:.2}, best quarter {:.2})", r.iter().map(|x| x.0[k][0]).sum::<f64>() / n, r.iter().map(|x| x.0[k][1]).sum::<f64>() / n, v[v.len() / 4], v[v.len() * 3 / 4]); }
}
