//! hopes <land> <luck> <years>: how what was expected and what came compare; the worst cases in full.
use folk::world::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let mut w = World::new(a[0], a[1], Way { tells: true, takes: true });
    for y in 0..a[2] { let before: Vec<(usize, u16, usize)> = w.p.iter().enumerate().filter(|(_, p)| p.on && p.grown).map(|(i, p)| (i, p.cell, p.life.len())).collect(); w.year();
        let mut d: Vec<(f32, usize, bool)> = before.iter().filter(|b| w.p[b.0].on).map(|b| (w.p[b.0].felt - w.p[b.0].hopes, b.0, w.p[b.0].cell != b.1)).collect(); d.sort_by(|a, b| a.0.total_cmp(&b.0)); if d.is_empty() { break; }
        println!("year {y}: {} grown, came minus hoped: worst {:.0?}, middle {:.1}, best {:.1}; moved {}", d.len(), d.iter().take(4).map(|x| x.0).collect::<Vec<_>>(), d[d.len() / 2].0, d[d.len() - 1].0, d.iter().filter(|x| x.2).count());
        if y + 1 == a[2] { for x in d.iter().take(3) { let p = &w.p[x.1]; println!("{} hoped {:.1} came {:.1} hungry {:.2} hours {:.1} moved {} ate {:.0}", x.1, p.hopes, p.felt, p.hungry, p.hours / 365.0, x.2, p.ate); for d in &p.life { println!("    {:?} {} {:?} {:?} m{} l{} {:.1} {:?}", d.verb, d.what, d.from, d.to, d.month, d.lasts, d.much, d.when); } for f in &p.flow { println!("    heap {} in {:.0?} out {:.0?} level {:.0?} rots {:.2}", f.0, f.1, f.2, w.heaps[f.0 as usize].level, w.heaps[f.0 as usize].rots); } } }
    }
}
