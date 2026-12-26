//! How people learn whom to expect what from. Taken over from `people/src/mind.rs`: surprise, "what was different?",
//! and two signs that keep explaining together become one word.
use crate::given::LEARN;
use crate::luck::Luck;

#[derive(Clone, Copy, Debug)]
pub struct Idea { pub sign: u64, pub w: f32, pub n: u16 }
const IDEAS: usize = 16;

pub fn guess(v: &[Idea], bits: u64) -> f32 { v.iter().filter(|i| i.sign & bits == i.sign).map(|i| i.w).sum() }
/// Saw `y` where these signs were. `like`: the signs of the time before, to compare with.
pub fn learn(v: &mut Vec<Idea>, bits: u64, like: u64, y: f32, l: &mut Luck) {
    let k = v.iter().filter(|i| i.sign & bits == i.sign).count();
    let e = y - guess(v, bits);
    for i in v.iter_mut().filter(|i| i.sign & bits == i.sign) { i.w += LEARN * e / k.max(1) as f32; i.n = i.n.saturating_add(1); }
    if e.abs() < 0.4 || bits == like { return; }
    let new = bits & !like;
    let from = if new != 0 && l.chance(0.8) { new } else { bits };
    let c = from.count_ones() as usize;
    if c == 0 { return; }
    let mut x = from;
    for _ in 0..l.below(c) { x &= x - 1; }
    let mut sign = x & x.wrapping_neg();
    if k >= 2 && l.chance(0.5) {
        let on: Vec<u64> = v.iter().filter(|i| i.sign & bits == i.sign).map(|i| i.sign).collect();
        sign |= on[l.below(on.len())];
    }
    if v.iter().any(|i| i.sign == sign) { return; }
    if v.len() >= IDEAS { let j = (0..v.len()).min_by(|&a, &b| (v[a].w.abs()).total_cmp(&v[b].w.abs())).unwrap(); v.swap_remove(j); }
    v.push(Idea { sign, w: LEARN * e, n: 1 });
}
