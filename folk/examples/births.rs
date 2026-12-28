//! births <from> <to> <years> <ideas>: why they become more or fewer. Only looks.
use folk::{given::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let years = a[2] as usize;
    let r: Vec<Vec<[f64; 12]>> = (a[0]..=a[1]).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a[3] as usize, tells: true, others: true }); let mut by = vec![[0.0; 12]; years];
        for m in 0..years * 12 { let was: Vec<Option<(bool, i32)>> = w.p.iter().map(|p| if p.on { Some((p.grown, w.month - p.born)) } else { None }).collect(); w.month_goes(); let b = &mut by[m / 12];
            for (i, x) in was.iter().enumerate() { let Some((grown, age)) = x else { continue }; let p = &w.p[i]; b[0] += 1.0; b[1] += *grown as u8 as f64; if !p.on { let k = if p.hungry > 0.8 { if *grown { 2 } else if *age < 60 { 3 } else { 4 } } else if *grown { 5 } else { 6 }; b[k] += 1.0; }
                if p.on && p.woman && *age >= BEARS.0 && *age < BEARS.1 { b[7] += 1.0; let c = &w.cells[p.cell as usize].people; b[8] += c.iter().any(|j| { let q = &w.p[*j as usize]; q.grown && !q.woman }) as u8 as f64; let near = w.p.iter().enumerate().any(|(j, q)| q.on && q.grown && !q.woman && folk::place::apart(q.cell, p.cell) <= KNOWS as f32 + 0.5 && !w.kin(i as u32, j as u32)); b[10] += near as u8 as f64; b[11] += (near && w.month - p.bore >= BETWEEN && p.hungry < 0.4) as u8 as f64; } }
            b[9] += w.count.born as f64; w.count = Count::default(); if w.people() == 0 { break; } } by }).collect();
    for y in [0..1, 1..3, 3..5, 5..10, 10..20, 20..40, 40..80, 80..150] { if y.end > years { continue; } let t = |k: usize| y.clone().map(|y| r.iter().map(|x| x[y][k]).sum::<f64>()).sum::<f64>(); let l = t(0) / 1200.0;
        println!("years {:3} to {:3}: {:4.0} people | in 100 years lived: born {:.1}, starved grown {:.1}, under five {:.1}, others small {:.1}, died otherwise grown {:.1}, small {:.1} | women who could have a child {:.2} of all, of them with a man in the same place {:.2}, near enough {:.2}, near and fed and ready {:.2}, children a year each {:.3}", y.start, y.end, t(0) / 12.0 / (y.end - y.start) as f64, t(9) / l, t(2) / l, t(3) / l, t(4) / l, t(5) / l, t(6) / l, t(7) / t(0), t(8) / t(7).max(1.0), t(10) / t(7).max(1.0), t(11) / t(7).max(1.0), 12.0 * t(9) / t(7).max(1.0)); }
}
