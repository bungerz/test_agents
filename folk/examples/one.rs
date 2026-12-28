//! one <land> <luck> <years> [every] : one world, a line now and then.
use folk::world::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let t = std::time::Instant::now(); let mut w = World::new(a[0], a[1], Way { tells: true, takes: true }); let every = a.get(3).copied().unwrap_or(10);
    for y in 0..a[2] { w.year(); if (y + 1) % every == 0 { println!("{} {:.1}s", w.line(), t.elapsed().as_secs_f32()); w.count = Count::default(); } if w.people() == 0 { println!("nobody left, year {y}"); break; } }
    for i in (0..w.p.len()).filter(|i| w.p[*i].on && w.p[*i].grown).take(3) { println!("{i} in {} age {} heart {:?} felt {:.1} worth {:.4}", w.p[i].cell, w.age(i as u32) / 12, w.p[i].heart, w.p[i].felt, w.p[i].worth); for d in &w.p[i].life { println!("   {d:?}"); } }
}
