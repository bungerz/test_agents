//! What was tried and did not work: only that it was tried, and why not. In a large world there are many millions of these,
//! ten for each try that works, and each takes one number here instead of the whole description.

use crate::acts::{Try, Why};
use crate::luck::stir;
use serde::{Deserialize, Serialize};

/// Each number: 60 bits that stand for the try, 4 bits for the reason. 0: an empty place. With 100 million of them the
/// chance that a new try is taken for one of them is below one in ten thousand million.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(from = "Vec<u64>", into = "Vec<u64>")]
pub struct Nos { at: Vec<u64>, n: usize }

const WHY: u64 = 15;

fn sign(t: &Try) -> u64 {
    let rest = t.act as u64 | (t.form as u64) << 8 | (t.size as u64) << 16 | (t.joint as u64) << 24 | (t.air as u64) << 32 | (t.place as u64) << 40;
    let s = stir(stir(stir(t.on as u64 | (t.also as u64) << 32) ^ (t.with as u64 | (t.fuel as u64) << 32)) ^ rest) & !WHY;
    if s == 0 { 16 } else { s }
}

impl Nos {
    pub fn len(&self) -> usize { self.n }
    pub fn clear(&mut self) { *self = Nos::default(); }
    /// Where it stands, or the empty place where it would.
    #[inline]
    fn place(&self, s: u64) -> usize {
        let mut i = ((s as u128 * self.at.len() as u128) >> 64) as usize;
        while self.at[i] != 0 && self.at[i] & !WHY != s { i += 1; if i == self.at.len() { i = 0; } }
        i
    }
    #[inline]
    pub fn get(&self, t: &Try) -> Option<Why> {
        if self.at.is_empty() { return None; }
        match self.at[self.place(sign(t))] { 0 => None, x => Some(Why::ALL[(x & WHY) as usize]) }
    }
    pub fn add(&mut self, t: &Try, w: Why) { self.put(sign(t) | w as u64); }
    fn put(&mut self, x: u64) {
        // A little room always stays free, or looking takes long. It grows by a quarter only: twice would waste much.
        if self.n * 5 >= self.at.len() * 4 { self.fit(self.at.len() + self.at.len() / 4 + 64); }
        let i = self.place(x & !WHY);
        if self.at[i] == 0 { self.n += 1; }
        self.at[i] = x;
    }
    fn fit(&mut self, room: usize) {
        let old = std::mem::replace(&mut self.at, vec![0; room]);
        for x in old { if x != 0 { let i = self.place(x & !WHY); self.at[i] = x; } }
    }
    /// Forgets these again (for tries nobody kept).
    pub fn forget(&mut self, tries: &[Try]) {
        let gone: std::collections::HashSet<u64> = tries.iter().map(sign).collect();
        if gone.is_empty() || self.n == 0 { return; }
        let left: Vec<u64> = std::mem::take(self).into();
        *self = left.into_iter().filter(|x| !gone.contains(&(x & !WHY))).collect::<Vec<_>>().into();
    }
}
/// Saved in order, so the same world always gives the same file.
impl From<Nos> for Vec<u64> {
    fn from(n: Nos) -> Self { let mut v: Vec<u64> = n.at.into_iter().filter(|x| *x != 0).collect(); v.sort_unstable(); v }
}
impl From<Vec<u64>> for Nos {
    fn from(v: Vec<u64>) -> Self { let mut n = Nos { at: vec![], n: v.len() }; n.fit(v.len() * 4 / 3 + 64); for x in v { let i = n.place(x & !WHY); n.at[i] = x; } n }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::{Act, ACTS};
    #[test]
    fn every_failure_is_known_again_with_its_reason() {
        let t = |i: u32| Try { with: i % 977, fuel: i / 3, size: (i % 7) as u8, place: (i % 5) as u8, ..Try::new(ACTS[i as usize % ACTS.len()], i) };
        let mut n = Nos::default();
        assert_eq!(n.get(&t(1)), None);
        for i in 0..50_000 { n.add(&t(i), Why::ALL[i as usize % 16]); }
        n.add(&t(5), Why::ALL[5]);
        assert_eq!(n.len(), 50_000);
        let again: Nos = bincode_like(&n);
        for n in [&n, &again] {
            for i in 0..50_000 { assert_eq!(n.get(&t(i)), Some(Why::ALL[i as usize % 16])); }
            for i in 50_000..200_000 { assert_eq!(n.get(&t(i)), None); }
        }
        n.forget(&[t(7), t(60_000)]);
        assert_eq!((n.len(), n.get(&t(7)), n.get(&t(8))), (49_999, None, Some(Why::ALL[8])));
        let _ = Act::Cut;
    }
    fn bincode_like(n: &Nos) -> Nos { let v: Vec<u64> = n.clone().into(); v.into() }
}
