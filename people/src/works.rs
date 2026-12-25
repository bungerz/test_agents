//! Works that stay in a place: water led to the fields, a bank round the homes, trodden and cleared paths, a long fence
//! that leads game and fish, a pit that goes down to better rock. Nature decides how many hours each of them takes here,
//! what it does when it is half done (little) and how fast it falls apart.
//!
//! Nobody is told that any of this is worth it. People see how many hours went into it and what they themselves got from
//! it, and learn from that what an hour put in brings to one home. Now and then a curious one just begins.

use crate::home::*;
use crate::mind::*;
use crate::world::{Shared, Square};
use nature::luck::Luck;
use nature::things::{Task, HANDS};

pub const WORKS: usize = 5;
pub const LEAD: usize = 0;
pub const BANK: usize = 1;
pub const PATH: usize = 2;
pub const FENCE: usize = 3;
pub const PIT: usize = 4;
pub const DOING: [&str; WORKS] = ["leading water to the fields", "a bank round the homes", "clearing paths", "a long fence for game and fish", "a deep pit in the rock"];
/// What they learned about works is filed under this number and the next ones.
pub const OF: u8 = 110;
/// Hours that "as much" means where something is to be worked at.
pub const SHIFT: f32 = 32.0;
/// Share that falls apart in a season.
const FALLS: [f32; WORKS] = [0.02, 0.01, 0.04, 0.05, 0.015];

/// Hours until it is half as good as it can get here. It depends on the lie of the land, so some places are easy.
pub fn size(s: &Shared, sq: &Square, i: usize, k: usize) -> f32 {
    let g = &s.land.sq[i];
    let bell = Luck::new(s.seed, 0, i as u64, 60 + k as u64).bell();
    let steep = 1.0 + g.steep / 250.0;
    match k {
        // A river has to be there, and the way from it to good ground may be short or long: about 3 km of ditch of 2 m2,
        // at 0.5 m3 an hour (2.5 to 5 m3 a day: Vieri and others 2026).
        LEAD => if g.river < 0.05 { 1e9 } else { 12_000.0 * (0.9 * bell).exp() * steep },
        BANK => 5000.0 * (0.4 * bell).exp() * (0.5 + sq.homes.len() as f32 / 20.0).sqrt(),
        PATH => 2500.0 * (0.4 * bell).exp() * steep * (1.5 - g.open),
        FENCE => 1500.0 * (0.8 * bell).exp(),
        _ => if sq.stones.iter().any(|x| x.deep > 1e5) { 4000.0 * (0.6 * bell).exp() } else { 1e9 },
    }
}
/// At the start of a season: what stands, and how good it is.
pub fn stand(s: &Shared, sq: &mut Square, i: usize) {
    for k in 0..WORKS {
        sq.works[k] *= if s.opts.cut.works >> k & 1 == 1 { 0.0 } else { 1.0 - FALLS[k] };
        if sq.works[k] < 1.0 { sq.works[k] = 0.0; sq.done[k] = 0.0; continue; }
        let x = sq.works[k] / size(s, sq, i, k);
        sq.done[k] = x * x / (1.0 + x * x);
    }
    // A river has only so much water, and each ha takes small ditches too (60 m3 on each).
    let g = &s.land.sq[i];
    sq.water_brought = sq.done[LEAD] * ((g.river * 1500.0).min(sq.works[LEAD] / 120.0) / sq.ha.max(1.0)).min(1.0);
    if s.q == 0 { for k in 0..WORKS { sq.put[k] *= 0.8; } sq.robbed *= 0.7; }
}
/// How much more an hour of work does with the tools they have.
fn helped(h: &Home, k: usize) -> f32 {
    let t = match k { LEAD | BANK => Task::Dig, PATH | FENCE => Task::Chop, _ => Task::Mine } as usize;
    (h.speed[t] / HANDS[t].max(1e-4)).max(1.0).powf(0.5).min(5.0)
}
/// Somebody works at it for so many hours.
pub fn toil(put: &mut [f32; WORKS], works: &mut [f32; WORKS], h: &mut Home, k: usize, hours: f32) {
    h.social.toil_good += hours * brings(h, k);
    works[k] += hours * helped(h, k);
    put[k] += hours;
    h.social.toil += hours;
}
/// What can be seen of the place, for one kind of work.
pub fn signs(s: &Shared, sq: &Square, h: &Home, homes: usize, k: usize) -> u64 {
    let g = &s.land.sq[h.sq as usize];
    let mut b = 1u64 << 14;
    for (yes, bit) in [
        (sq.place.water, 0), (g.steep > 200.0, 1), (g.open < 0.5, 2), (g.rain < 450.0, 3), (homes > 6, 4), (homes > 20, 5), (homes > 60, 6), (!h.plots.is_empty(), 7), (!h.herd.is_empty(), 8),
        (sq.ha > 20.0, 9), (sq.robbed > 1.0, 10), (!sq.stones.is_empty(), 11), (sq.done[k] > 0.1, 12), (sq.done[k] > 0.5, 13),
    ] {
        if yes { b |= 1 << bit; }
    }
    b
}
/// Hours that one home expects to get for each hour that anybody puts in.
pub fn brings(h: &Home, k: usize) -> f32 {
    guess(&h.ideas, OF + k as u8, h.social.place[k]).clamp(0.0, 5.0).sinh() / 20.0
}
/// Once a year they look back: what was put in, and what did we get from it?
pub fn learn_from(s: &Shared, sq: &Square, h: &mut Home, homes: usize, l: &mut Luck) {
    for k in 0..WORKS { h.social.place[k] = signs(s, sq, h, homes, k); }
    if (s.now + h.id as i32).rem_euclid(4) != 0 { return; }
    for k in 0..WORKS {
        let got = h.social.thanks[k];
        h.social.thanks[k] *= 0.8;
        if sq.put[k] < 10.0 || s.now - h.since < 8 || !s.opts.ideas { continue; }
        // Nobody can tell exactly.
        let y = got / sq.put[k] * l.between(0.6, 1.4);
        let bits = h.social.place[k];
        let like = crate::mind::last_time(&mut h.lately, OF + k as u8, bits);
        learn(&mut h.ideas, OF + k as u8, bits, like, (20.0 * y).asinh().min(5.0), s.now, s.opts.words, l);
    }
}
/// With time left: work at something for oneself, because it pays, or just to see. `pay`: hours that others give for an hour of it.
pub fn on_ones_own(s: &Shared, put: &mut [f32; WORKS], works: &mut [f32; WORKS], h: &mut Home, pay: f32, l: &mut Luck) {
    if h.social.time < 40.0 { return; }
    let k = l.below(WORKS);
    if s.opts.cut.works >> k & 1 == 1 { return; }
    let try_it = l.chance(0.04 * h.curious(s.now));
    if !try_it && brings(h, k) + pay < 1.1 { return; }
    let hours = l.between(10.0, 40.0).min(h.social.time * 0.3);
    h.social.time -= hours;
    toil(put, works, h, k, hours);
}
