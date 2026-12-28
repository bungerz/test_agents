//! alone <land> <luck> <years>: everybody but one gone; does the year in the head match the year that comes?
use folk::{deed::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let mut w = World::new(a[0], a[1], Way { tells: true, takes: true });
    let n = w.p.len(); for i in 1..n { w.dies(i as u32, 0); } w.settling = true; let i = 0usize;
    for y in 0..a[2] { w.year(); let p = &w.p[i]; println!("{y}: hoped {:.1} came {:.1} | hours {:.1} hungry {:.2} worth {:.3} deeds {} cell {}", p.hopes, p.felt, p.hours / 365.0, p.hungry, p.worth, p.life.len(), p.cell);
        if (p.hopes - p.felt).abs() > 8.0 && y > 1 { for d in &p.life { println!("    {:?} {} {:?} {:?} m{} l{} {:.1} {:?}", d.verb, d.what, d.from, d.to, d.month, d.lasts, d.much, d.when); } for f in &p.flow { println!("    heap {} in {:.0?} out {:.0?} level {:.0?} rots {:.2}", f.0, f.1, f.2, w.heaps[f.0 as usize].level, w.heaps[f.0 as usize].rots); } let _ = Verb::Move; } }
}
