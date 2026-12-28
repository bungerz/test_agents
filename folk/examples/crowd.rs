//! crowd <from> <to> <years without ideas> <years with> <ideas>: where people get in each other's way: out in the wild, or where they eat? And who are the small ones who starve? Only looks.
use folk::{deed::*, given::*, world::*};
use rayon::prelude::*;
const B: usize = 6;
fn bin(n: usize) -> usize { match n { 0 | 1 => 0, 2 => 1, 3 | 4 => 2, 5..=8 => 3, 9..=16 => 4, _ => 5 } }
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let r: Vec<([[f64; 8]; B], [[f64; 6]; B], [f64; 9])> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: 0, tells: true, others: true }); for _ in 0..a[2] { w.year(); } w.way.ideas = a[4];
        let mut out = [[0.0; 8]; B]; let mut eat = [[0.0; 6]; B]; let mut small = [0.0; 9];
        for _ in 0..a[3] * 12 { let m = w.month as usize % 12; let was: Vec<Option<(bool, i32, u32)>> = w.p.iter().map(|p| if p.on { Some((p.grown, w.month - p.born, p.guide)) } else { None }).collect(); let before: Vec<Vec<(Spot, u8, f32)>> = w.p.iter().map(|p| if p.on && p.grown { { let mut v: Vec<_> = p.knows.hours.iter().filter(|k| k.month() == m).collect(); v.sort_by_key(|k| -k.when); v.iter().map(|k| (Spot::Wild(k.at()), k.what(), k.came)).collect() } } else { vec![] }).collect(); let kin: Vec<Vec<u32>> = vec![];
            let _ = kin; w.month_goes();
            // out in the wild: how many gather the same thing at the same spot, and what an hour brought against what was seen there last
            let mut at: std::collections::HashMap<(u16, u8), usize> = Default::default(); for p in &w.p { if !p.on || !p.grown { continue; } for d in &p.life { if let Spot::Wild(c) = d.from { if d.at(m) { *at.entry((c, d.what)).or_default() += 1; } } } }
            for (i, x) in was.iter().enumerate() { let Some((grown, age, guide)) = x else { continue }; let p = &w.p[i]; let dead = !p.on && p.hungry > if *grown { 1.0 } else { 0.8 };
                if *grown { let mut most = 0; for d in &p.life { let Spot::Wild(c) = d.from else { continue }; if !d.at(m) { continue; } let n = at.get(&(c, d.what)).copied().unwrap_or(1); most = most.max(n); let b = &mut out[bin(n)]; let Some(k) = p.knows.hours.iter().find(|k| k.at() == c && k.what() == d.what && k.month() == m && k.when == w.month - 1) else { continue }; b[2] += 1.0; b[3] += k.came as f64; if let Some(o) = before[i].iter().find(|o| o.0 == d.from && o.1 == d.what) { b[4] += 1.0; b[5] += o.2 as f64; b[6] += k.came as f64; } }
                    let b = &mut out[bin(most)]; b[0] += 1.0; b[1] += dead as u8 as f64;
                    if let Some(Spot::Heap(h)) = w.fire(i as u32) { let b = &mut eat[bin(w.heaps[h as usize].fires as usize)]; b[0] += 1.0; b[1] += dead as u8 as f64; b[2] += p.hungry as f64; } }
                else if *age < 60 { small[0] += 1.0; if dead { small[1] += 1.0; let g = *guide; if g == NOBODY || !w.p[g as usize].on { small[2] += 1.0; } else { let q = &w.p[g as usize]; small[3] += 1.0; small[4] += q.hungry as f64; small[5] += (q.hungry < 0.2) as u8 as f64; small[6] += (q.cell == p.cell) as u8 as f64; small[7] += q.hours as f64 / 30.4; small[8] += *age as f64; } } } }
            if w.people() == 0 { break; } } (out, eat, small) }).collect();
    let names = ["alone", "2", "3-4", "5-8", "9-16", "17+"]; println!("{} ideas", a[4]);
    for b in 0..B { let t = |j: usize| r.iter().map(|x| x.0[b][j]).sum::<f64>(); println!("  gather where {:>5} do  {:6.0} months, an hour brings {:.2} | seen last {:.2}, came {:.2}", names[b], t(0), t(3) / t(2).max(1.0), t(5) / t(4).max(1.0), t(6) / t(4).max(1.0)); }
    for b in 0..B { let t = |j: usize| r.iter().map(|x| x.1[b][j]).sum::<f64>(); println!("  eat where {:>5} do  {:6.0} months, hungry {:.2}", names[b], t(0), t(2) / t(0).max(1.0)); }
    let t = |j: usize| r.iter().map(|x| x.2[j]).sum::<f64>(); println!("  under five: {:.0} months, starved {:.0}; with nobody to go after {:.0}; else: that one was hungry {:.2} (well fed {:.2}), worked {:.1} hours, the child was {:.0} months old", t(0), t(1), t(2), t(4) / t(3), t(5) / t(3), t(7) / t(3), t(8) / t(3)); let _ = GROWN;
}
