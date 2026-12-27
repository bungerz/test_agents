//! How an invented world begins: small groups who know how to fetch food and trust their own word. Nothing else stands in their heads.
use crate::given::OLD;
use crate::land::*;
use crate::person::NOBODY;
use crate::signs::*;
use crate::world::*;

pub const PLACES: usize = 12;
pub fn begin(seed: u64, change: Change, can: Can) -> World {
    let mut w = World::new(Land::wide(seed, PLACES, change), seed);
    w.can = can;
    for c in 0..8 {
        for _ in 0..25 {
            let i = w.add(c, NOBODY) as usize;
            w.p[i].born = -(w.l.below(OLD as usize / 2) as i32);
            w.p[i].head.put(ALONG | SELF, 1.0, 0);
            w.p[i].usual = [1.0; TOGETHER];
        }
    }
    // three bands lie in every place, good for nothing, and in some worlds the big thing
    for p in &mut w.places { p.lies = 7 | if w.land.big > 0.0 { BIG_THING } else { 0 }; }
    w
}
