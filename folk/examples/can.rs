//! can <from> <to> <years> [ideas]: lives placed by hand. Only a measurement: is there any life in this nature that carries itself? Nothing of it is ever given to people.
use folk::{deed::*, place::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let kinds = ["as given", "and hunts", "store 3", "store 3, hunts", "store 6, hunts", "store 6, hunts, stays", "same, one fire for four", "same, hunts more"];
    for (k, name) in kinds.iter().enumerate() {
        let r: Vec<(usize, f32, f32, f32)> = (a[0]..=a[1]).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a.get(3).copied().unwrap_or(0) as usize, tells: true, others: true });
            let mut first = vec![0u32; SIDE * SIDE]; for i in 0..w.p.len() as u32 { let cell = w.p[i as usize].cell; let at = stretch_of(cell); let mut life = w.p[i as usize].life.clone(); if [2, 3].contains(&k) { for d in &mut life { if d.till.is_finite() { d.till = 3.0; } } } if k >= 4 { for d in &mut life { if d.till.is_finite() { d.till = 6.0; } } }
                let Some(Spot::Heap(h)) = w.fire(i) else { continue }; let mut h = h; if k >= 6 { if first[cell as usize] == 0 { first[cell as usize] = h + 1; } else { h = first[cell as usize] - 1; for d in &mut life { if matches!(d.from, Spot::Heap(_)) { d.from = Spot::Heap(h); } if matches!(d.to, Spot::Heap(_)) { d.to = Spot::Heap(h); } } } }
                if k == 1 || k >= 3 { let large: Vec<u8> = w.cells[at as usize].wild.iter().filter(|x| x.large).map(|x| x.kind).collect(); let n = large.len().max(1) as f32; for x in large { life.insert(0, Deed { till: life[0].till, ..Deed::new(Verb::Move, x, Spot::Wild(at), Spot::Heap(h), 0, 12, if k == 7 { 300.0 } else { 100.0 } / n) }); } }
                if k >= 5 { life.retain(|d| d.verb != Verb::Go); } w.lives(i, life, cell, None); }
            let (mut lived, mut starved, mut hours) = (0.0, 0.0, 0.0); for _ in 0..a[2] { w.year(); lived += w.count.lived; starved += w.count.died[1]; let g: Vec<&Person> = w.p.iter().filter(|p| p.on && p.grown).collect(); hours += g.iter().map(|p| p.hours / 30.4).sum::<f32>() / g.len().max(1) as f32; w.count = Count::default(); if w.people() == 0 { break; } } (w.people(), lived, starved, hours / a[2] as f32) }).collect();
        println!("{name:>26}: people {:5} starved {:5.1} in 100 years, hours {:4.1} | {:?}", r.iter().map(|x| x.0).sum::<usize>(), 100.0 * r.iter().map(|x| x.2).sum::<f32>() / r.iter().map(|x| x.1).sum::<f32>(), r.iter().map(|x| x.3).sum::<f32>() / r.len() as f32, r.iter().map(|x| x.0).collect::<Vec<_>>());
    }
}
