//! council <luck>: in the placed town, per five years: how often did the one most listen to want something else than most, and get it?
#[path = "../tests/placed/mod.rs"]
#[allow(dead_code)]
mod placed;
use groups::{signs::*, watch::*, world::*};
fn main() {
    for luck in std::env::args().skip(1).map(|x| x.parse::<u64>().unwrap()) {
        let mut w = placed::town(luck, Can::default());
        print!("luck {luck}:");
        for y in 0..20 {
            w.seen = Seen::default();
            for _ in 0..20 { w.season(); }
            let h: f32 = (0..2).map(|c| { let who = &w.places[c].who; who.iter().map(|&i| w.p[i as usize].head.guess(ALONG | TOP)).sum::<f32>() / who.len() as f32 }).sum::<f32>() / 2.0;
            let d: Vec<String> = (0..2).map(|c| format!("{:.0}", shape(&w, c).deciders)).collect();
            print!(" y{} {}/{} joint {:.2} top {h:.1} decide {} |", y * 5 + 5, w.seen.office[1], w.seen.office[0], w.seen.joint / w.seen.people, d.join("+"));
        }
        println!();
    }
}
