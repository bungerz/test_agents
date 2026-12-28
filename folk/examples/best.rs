//! best <land> <years> <ideas>: for a few people: how good is their life in their head, and what would be the best one could think of with very many ideas?
use folk::{deed::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let mut w = World::new(a[0], 1, Way { tells: true, takes: true }); for _ in 0..a[1] { w.year(); } w.get_ready();
    let who: Vec<u32> = (0..w.p.len() as u32).filter(|i| w.p[*i as usize].on && w.p[*i as usize].grown).collect(); let mut l = w.l.clone();
    for i in who.iter().step_by((who.len() / 5).max(1)) { let i = *i; let p = &w.p[i as usize]; let (now, mut bad, eats) = w.relive_months(i, &p.life, p.cell, &[]); let mut best = now; let mut at = (p.life.clone(), p.cell); let mut track = vec![];
        for n in 0..a[2] { let (new, to, _) = w.idea(&mut l, i, &at.0, at.1, &bad); if new.is_empty() || new.len() > 14 { continue; } let (v, b, _) = w.relive_months(i, &new, to, &[]); if v > best + 0.02 { best = v; bad = b; at = (new, to); } if n == 31 || n == 127 || n == 1023 { track.push(best); } }
        println!("\n{i} at {} mouths {:.1} month {}: now {now:.1} (sees {:.1?}) ; after 32, 128, 1024 ideas {track:.1?}, after {} {best:.1} at {}", p.cell, w.mouths(i), w.month % 12, eats, a[2], at.1);
        for (n, life) in [("now", &p.life), ("best", &at.0)] { println!("  {n}"); for d in life { let f = if let Spot::Field(f) = d.to { if f != NEW { let x = &w.fields[f as usize]; format!("[{:.1} ha rich {:.0}]", x.ha, x.rich) } else { String::new() } } else { String::new() }; println!("    {:?} {} {:?} {:?}{f} m{} l{} {:.2} {:?} {}", d.verb, d.what, d.from, d.to, d.month, d.lasts, d.much, d.when, d.told); } } }
}
