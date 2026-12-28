//! lost <from> <to> <years> <ideas>: where the hours of the day and the food go, by how many people live in the land. Only looks.
use folk::{given::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let r: Vec<[f64; 12]> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a[3], tells: true, others: true }); let mut o = [0.0; 12];
        for t in 0..a[2] * 12 { if t == 24 { w.count.spent = [0.0; 4]; w.count.food = [0.0; 5]; o = [0.0; 12]; } w.month_goes(); for p in w.p.iter().filter(|p| p.on) { if w.month - p.born >= GROWN { o[9] += 1.0; } else if p.acts { o[10] += 1.0; } else { o[11] += 1.0; } } if w.people() == 0 { break; } } o[..4].copy_from_slice(&w.count.spent); o[4..9].copy_from_slice(&w.count.food); o }).collect();
    let t = |j: usize| r.iter().map(|x| x[j]).sum::<f64>(); let g = t(9) * 30.4; println!("{} ideas. For each grown one and day (small ones who do something {:.2}, who don't {:.2}): hours for the house {:.2}, in the wild {:.2}, on fields {:.2}, carrying {:.2} | thousand kcal from the wild {:.2} ({:.2} an hour), eaten {:.2} of {:.2} needed, rotted {:.2}", a[3], t(10) / t(9), t(11) / t(9), t(0) / g, t(1) / g, t(2) / g, t(3) / g, t(4) / g, t(4) / t(1), t(6) / g, t(7) / g, t(8) / g);
}
