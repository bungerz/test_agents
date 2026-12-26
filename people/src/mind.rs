//! How people learn. Nothing here says what there is to learn.
//!
//! A mind expects something, sees what comes, and is surprised or not. When it is surprised it looks for what was
//! different, and remembers that. When two signs together keep explaining what neither explains alone, they become one
//! thought of their own: a word. A word can be part of the next word.

use nature::acts::Try;
use nature::luck::Luck;
use nature::things::DesignId;
use serde::{Deserialize, Serialize};

/// How many things a home can keep in mind.
pub const HEAD: usize = 160;

/// "What is like this gives more (or less) of that than one would think." `sign`: one bit is something seen or felt,
/// several bits are a word somebody made up.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Idea {
    /// what it is about: one of the uses of things, a plant on a field, or something people do
    pub of: u8,
    /// how many words lie below it: 0 for a plain sign
    pub deep: u8,
    pub n: u16,
    pub sign: u64,
    pub w: f32,
    /// when it last changed a guess
    pub last: i32,
}

/// The signs of the last time something was tried for this, and from now on those of this time.
pub fn last_time(lately: &mut Vec<(u8, u64)>, of: u8, bits: u64) -> u64 {
    match lately.iter_mut().find(|x| x.0 == of) {
        Some(x) => std::mem::replace(&mut x.1, bits),
        None => { lately.push((of, bits)); 0 }
    }
}
pub fn guess(ideas: &[Idea], of: u8, bits: u64) -> f32 {
    ideas.iter().filter(|i| i.of == of && i.sign & bits == i.sign).map(|i| i.w).sum()
}

/// How unsure they are of such a guess: much where they have seen little, or nothing like it at all.
pub fn unsure(ideas: &[Idea], of: u8, bits: u64) -> f32 {
    let (mut n, mut v) = (0, 0.0);
    for i in ideas.iter().filter(|i| i.of == of && i.sign & bits == i.sign) { n += 1; v += 1.0 / (1.0 + i.n as f32); }
    if n > 0 { v.sqrt() } else { 1.0 }
}

/// Saw `y` where something with these signs was tried. `like`: the signs of what they knew before, to compare with.
/// Until something surprises them they expect nothing in particular (0). Returns how surprising it was.
pub fn learn(ideas: &mut Vec<Idea>, of: u8, bits: u64, like: u64, y: f32, now: i32, words: bool, l: &mut Luck) -> f32 {
    let on = |i: &Idea| i.of == of && i.sign & bits == i.sign;
    let k = ideas.iter().filter(|i| on(i)).count();
    let e = y - guess(ideas, of, bits);
    if k == 0 && e.abs() < 0.4 { return e; }
    for i in ideas.iter_mut().filter(|i| i.of == of && i.sign & bits == i.sign) {
        i.w += 0.35 * e / k.max(1) as f32;
        i.n = i.n.saturating_add(1);
        i.last = now;
    }
    if e.abs() < 0.4 {
        return e;
    }
    // What was different this time? If nothing was that they can see, it was chance, or something they cannot see.
    if bits == like { return e; }
    let new = bits & !like;
    let from = if new != 0 && l.chance(0.8) { new } else { bits };
    let part = |l: &mut Luck, from: u64| -> u64 {
        let c = from.count_ones() as usize;
        if c == 0 { return 0; }
        let mut x = from;
        for _ in 0..l.below(c) {
            x &= x - 1;
        }
        x & x.wrapping_neg()
    };
    let (sign, deep) = if words && k >= 2 && l.chance(0.5) {
        // Two thoughts, or a thought and a sign, become one.
        let a: Vec<Idea> = ideas.iter().filter(|i| on(i) && i.sign != 0).copied().collect();
        match a.len() {
            0 => (part(l, from), 0),
            n => {
                let x = a[l.below(n)];
                let (s, d) = if n > 1 && l.chance(0.5) { let y = a[l.below(n)]; (y.sign, y.deep) } else { (part(l, from), 0) };
                (x.sign | s, if x.sign | s == x.sign { x.deep } else { x.deep.max(d) + 1 })
            }
        }
    } else {
        (part(l, from), 0)
    };
    if sign != 0 && !ideas.iter().any(|i| i.of == of && i.sign == sign) {
        ideas.push(Idea { of, deep, n: 1, sign, w: 0.35 * e, last: now });
    }
    e
}

/// Where food is taken from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Src {
    /// what a wild plant gives
    Part(u8),
    Beast(u8),
}

/// One thing somebody knows how to do.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Way {
    Get(Src),
    /// this thing is good for that
    Use(u8, DesignId),
    /// this act makes a thing (see `Known::gives`)
    Make(Try),
    /// this food, treated so (1 heat, 2 grind or pound, 4 leave in water)
    Prep(u8, u8),
    /// this plant's seeds on the ground, and what else is done to that ground (see `ground.rs`)
    Field(u8),
    /// animals of this kind stay when they are fed
    Keep(u8),
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Known {
    pub way: Way,
    pub gives: DesignId,
    /// What they learned to expect. For food: kcal an hour in each season. For uses: how much of it. For making: hours.
    pub v: [f32; 4],
    pub n: u16,
    /// from which home they have it (0: found out by themselves), and since when
    pub from: u64,
    pub since: i32,
    /// how much good it did lately, and when it was used last
    pub good: f32,
    pub last: i32,
    /// for a field: what else they do to that ground
    pub how: u8,
    /// for making: hours of their own hands in just this
    pub hours: f32,
}
impl Known {
    pub fn new(way: Way, v: f32, now: i32) -> Self {
        Known { way, gives: nature::things::NONE, v: [v; 4], n: 0, from: 0, since: now, good: 0.0, last: now, how: 0, hours: 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same thing twice, once good and once bad: what they see cannot be the reason.
    #[test]
    fn no_reason_where_nothing_was_different() {
        let mut l = Luck::new(5, 0, 0, 1);
        let (mut a, mut b) = (vec![], vec![]);
        for t in 0..40 {
            let y = if t % 2 == 0 { 2.0 } else { 0.0 };
            learn(&mut a, 1, 0b1011, if t == 0 { 0 } else { 0b1011 }, y, t, true, &mut l);
            learn(&mut b, 1, 0b1011, 0, y, t, true, &mut l);
        }
        assert!(a.len() == 1 && b.len() > 1, "{} {}", a.len(), b.len());
    }
}
