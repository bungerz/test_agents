//! feeds: how much better a grown person feels right after giving their own hungry child a meal, against eating it themselves when just as hungry: on a scale from 0 to 1, for a child so hungry, alone, with another child just as hungry, and after having lost one.
use raised::{given::*, land::*, world::*};
fn main() {
    println!("{:>8} {:>22} | {:>9} {:>9} | one's own hunger", "hunger", "", "child 2", "child 8");
    for hungry in [0.2f32, 0.4, 0.6, 0.8, 1.0, 1.3, 1.6] { for (name, more, lost) in [("one child", 0.0f32, false), ("another as hungry", 1.0, false), ("another hungrier", 1.3, false), ("one died last month", 0.0, true)] {
        let of = |months: i32, own: bool| -> f32 { let mut w = World::on(Country::new(4, 5, Sort::Any), 1, How::default()); let c = w.land.start; let m = w.grown_one(c, 300, true); let mut kids = vec![]; for _ in 0..3 { let k = w.is_born(m, NONE, c); let p = &mut w.p[k as usize]; p.born = -months * MOMENTS; p.size = folk::given::grows_to(months); p.carried = NONE; kids.push(k); } let base = w.p[m as usize].hungry; let _ = base; w.p[m as usize].hungry = if own { hungry } else { 0.1 };
            w.p[kids[0] as usize].hungry = if own { 0.0 } else { hungry }; w.p[kids[1] as usize].hungry = hungry * more; w.p[kids[2] as usize].hungry = if lost { 1.3 } else { 0.0 }; w.begins(); w.feels_now(); if lost { w.dies(kids[2], 1); let seen = 15.0; w.p[m as usize].grief = seen; } w.feels_now(); let was = w.good(m); let who = if own { m } else { kids[0] }; w.p[who as usize].hungry = (hungry - 2.0 / MOMENTS as f32).max(0.0); w.feels_now(); w.good(m) - was };
        println!("{hungry:>8} {name:>22} | {:>9.4} {:>9.4} | {:.4}", of(24, false), of(96, false), of(24, true)); } }
}
