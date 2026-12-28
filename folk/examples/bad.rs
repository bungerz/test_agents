//! bad <from> <to> <years> <ideas>: months in which somebody gets less than 0.7 of their food: are they the same months every year, or do they come as a surprise? What happened just before? Only looks.
use folk::{given::*, world::*, deed::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    let r: Vec<[f64; 12]> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a[3], tells: true, others: true }); let mut o = [0.0; 12]; let mut past: Vec<Vec<f32>> = vec![]; let mut lives: Vec<Vec<(u16, Vec<Deed>, u32)>> = vec![];
        for _ in 0..a[2] * 12 { let ate: Vec<f32> = w.p.iter().map(|p| p.ate).collect(); let need: Vec<f32> = (0..w.p.len()).map(|i| if w.p[i].on { NEED * w.mouth(i as u32) } else { 0.0 }).collect(); w.month_goes(); if w.people() == 0 { break; } while past.len() < w.p.len() { past.push(vec![]); lives.push(vec![]); }
            for i in 0..ate.len() { let p = &w.p[i]; if need[i] < 1.0 { past[i].push(1.0); lives[i].push((p.cell, p.life.clone(), p.guide)); continue; } let c = (p.ate - ate[i]) / need[i]; let k = past[i].len(); let feeder = if p.acts && p.guide == NOBODY { i } else if p.guide != NOBODY { p.guide as usize } else { i };
                if k >= 12 && w.month - p.born >= 24 { o[0] += 1.0; let short = c < 0.7; let before = past[i][k - 12] < 0.7; let other = lives.get(feeder).map_or(false, |l| l.len() >= 2 && (1..=2).any(|b| { let x = &l[l.len().saturating_sub(b)]; x.0 != w.p[feeder].cell || x.1 != w.p[feeder].life }) ); let left = lives[i].last().map_or(false, |x| x.2 != p.guide);
                    o[1] += before as u8 as f64; if other { o[2] += 1.0; } if short { o[3] += 1.0; o[4] += before as u8 as f64; o[5] += other as u8 as f64; o[6] += left as u8 as f64; o[7] += (past[i][k - 1] < 0.7) as u8 as f64; o[8] += c as f64; } if left { o[9] += 1.0; } }
                past[i].push(c); lives[i].push((p.cell, p.life.clone(), p.guide)); } } o }).collect();
    let t = |j: usize| r.iter().map(|x| x[j]).sum::<f64>(); println!("{} ideas: {:.3} of the months are bad (then one gets {:.2} of the need). Of the bad ones the same month a year before was bad in {:.2} (of all months {:.2}); the month before was bad in {:.2}; whoever feeds one had changed their life within two months in {:.2} (of all months {:.2}); one had just begun to go after somebody else in {:.2} (of all {:.2})", a[3], t(3) / t(0), t(8) / t(3), t(4) / t(3), t(1) / t(0), t(7) / t(3), t(5) / t(3), t(2) / t(0), t(6) / t(3), t(9) / t(0));
}
