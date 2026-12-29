//! back <country> <years> <try>: only for measuring: where are those who count on a harvest when it is ripe, and do they come back for it?
use finds::world::*; use folk::world::Country; use std::collections::HashMap;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut w = World::on(&Country::new(a[1].parse().unwrap()), 1, How { try_: a[3].parse().unwrap(), ..How::default() });
    // of every hope that is ripe: how far away its owner was at first, whether anything stood, whether they were ever there while something stood, how much was counted on
    let mut open: HashMap<(u32, u32, i32), (f32, bool, bool, f32)> = HashMap::new();
    for y in 1..=a[2].parse::<usize>().unwrap() {
        for _ in 0..192 { w.moment(); let now = w.month();
            for i in 0..w.p.len() as u32 { let p = &w.p[i as usize]; if !p.on { continue; } for h in p.hopes.iter().filter(|h| h.ripe <= now) { let f = &w.fields[h.f as usize]; let km = folk::place::apart(p.cell, f.cell); let e = open.entry((i, h.f, h.ripe)).or_insert((km, false, false, h.much)); if f.stands > 0.5 { e.1 = true; if km < 1.5 { e.2 = true; } } } } }
        if y % 5 == 0 { let v: Vec<_> = open.drain().map(|x| x.1).collect(); let n = v.len().max(1) as f32; let part = |t: &dyn Fn(&(f32, bool, bool, f32)) -> bool| 100.0 * v.iter().filter(|x| t(x)).count() as f32 / n; let mut km: Vec<f32> = v.iter().map(|x| x.0).collect(); km.sort_by(f32::total_cmp);
            println!("country {} year {y}: people {} | ripe hopes {} | there at first {:.0}% | something stood {:.0}% | there while it stood {:.0}% | km away: a quarter under {:.0}, half under {:.0}, three quarters under {:.0}", a[1], w.people(), v.len(), part(&|x| x.0 < 1.5), part(&|x| x.1), part(&|x| x.2), km.get(v.len() / 4).unwrap_or(&0.0), km.get(v.len() / 2).unwrap_or(&0.0), km.get(3 * v.len() / 4).unwrap_or(&0.0)); }
    }
}
