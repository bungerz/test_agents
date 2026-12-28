//! stuck <land> <years> <ideas>: whoever foresees a month with too little: how much better could it be, after how many ideas, and with what?
use folk::{deed::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let mut w = World::new(a[0], 1, Way { tells: true, takes: true }); let mut n = 0; let mut sum = [0.0f32; 6]; let mut hungry = [0.0f32; 6]; let mut l = w.l.clone();
    for _ in 0..a[1] * 12 { w.get_ready(); w.think_now(); w.get_ready();
        for i in 0..w.p.len() as u32 { let p = &w.p[i as usize]; if !p.on || !p.grown { continue; } let (now, bad, eats) = w.relive_months(i, &p.life, p.cell, &[]); let low = |e: &[f32; 12]| e.iter().map(|x| (1.0 - x).max(0.0)).sum::<f32>(); if low(&eats) < 1.0 || !l.chance(0.06) { continue; } n += 1; if n > a[3] { break; }
            let (mut best, mut b, mut e) = (now, bad, eats); let mut at = (p.life.clone(), p.cell); let mut k = 0; sum[0] += now.max(-300.0); hungry[0] += low(&e);
            for t in 0..a[2] { let (new, to, _) = w.idea(&mut l, i, &at.0, at.1, &b); if !new.is_empty() && new.len() <= 14 { let (v, b2, e2) = w.relive_months(i, &new, to, &[]); if v > best + 0.02 { best = v; b = b2; e = e2; at = (new, to); } } if [40, 160, 640, 2500, 10000].contains(&(t + 1)) { k += 1; sum[k] += best.max(-300.0); hungry[k] += low(&e); } }
            if n <= 4 { println!("\n{i} month {} at {} mouths {:.1} now {now:.0} eats {:.1?}\n   best {best:.0} at {} eats {:.1?}", w.month, p.cell, w.mouths(i), eats, at.1, e); for (t, v) in [("now", &p.life), ("best", &at.0)] { println!(" {t}"); for d in v { println!("    {:?} {} {:?} {:?} m{} l{} {:.1} till {:.0}", d.verb, d.what, d.from, d.to, d.month, d.lasts, d.much, d.till); } } } }
        let m = (w.month % 12) as usize; w.live_month(m); w.month += 1; if w.month % 12 == 0 { w.year_ends(); } }
    let n = n.min(a[3]) as f32; println!("\nof {n}: value after 0, 40, 160, 640, 2500 ideas {:?}; months missing {:?}", sum.map(|x| (x / n) as i32), hungry.map(|x| x / n));
}
