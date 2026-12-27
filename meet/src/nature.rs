//! Situations drawn by luck. Five deeds; luck decides what each does for whoever does it, for all, for later, for somebody else.
//! Nobody in here knows what a deed is called, and neither does anybody outside.
use crate::luck::{fixed_bell, Luck};

pub const DEEDS: usize = 5;

#[derive(Clone, Debug, Default)]
pub struct Nature {
    /// what each deed brings to whoever does it
    pub own: [f32; DEEDS],
    /// what everybody has grows or shrinks by this (as a power of e) when all do it
    pub grow: [f32; DEEDS],
    /// this much falls to everybody when all do it
    pub falls: [f32; DEEDS],
    /// this part of what a deed brings is there only as far as others do the same
    pub same: f32,
    /// something that all live on: how fast it comes back (0: there is nothing like that), what each deed takes of it, and how much each deed needs it
    pub back: f32,
    pub takes: [f32; DEEDS],
    pub needs: [f32; DEEDS],
    /// so often somebody has bad luck in a season, and this is left to them then
    pub bad: f32,
    pub left: f32,
    /// this part of what I have goes to somebody by chance (below 0: that part of theirs comes to me)
    pub hands: [f32; DEEDS],
    /// how strongly what a deed brings wanders over time, and how slowly
    pub wander: f32,
    pub slow: f32,
    pub seed: u64,
}
/// What is different from place to place and from season to season.
#[derive(Clone, Debug)]
pub struct Spot { pub stock: f32, pub now: [f32; DEEDS], pub at: u64, pub time: u64 }

impl Nature {
    pub fn draw(seed: u64) -> Nature {
        let mut l = Luck(seed ^ 0x6d65_6574);
        let two = |l: &mut Luck, a: f32, b: f32| a * (b / a).powf(l.unit());
        let mut n = Nature { seed, ..Default::default() };
        for k in 0..DEEDS { n.own[k] = two(&mut l, 0.5, 4.0); }
        if l.chance(0.5) { for k in 0..DEEDS { if l.chance(0.5) { n.grow[k] = 3.0 * l.unit() - 1.5; } } }
        if l.chance(0.3) { for k in 0..DEEDS { if l.chance(0.4) { n.falls[k] = two(&mut l, 0.5, 4.0); } } }
        if l.chance(0.3) { n.same = 0.5 + 0.4 * l.unit(); }
        if l.chance(0.4) { n.back = two(&mut l, 0.2, 1.0); for k in 0..DEEDS { n.takes[k] = l.unit(); n.needs[k] = if l.chance(0.7) { 0.5 + 0.5 * l.unit() } else { 0.0 }; } }
        if l.chance(0.4) { n.bad = 0.1 + 0.3 * l.unit(); n.left = two(&mut l, 0.05, 0.4); }
        if l.chance(0.4) { for k in 0..DEEDS { if l.chance(0.4) { n.hands[k] = (0.1 + 0.5 * l.unit()) * if l.chance(0.5) { 1.0 } else { -1.0 }; } } }
        if l.chance(0.5) { n.wander = 0.6 * l.unit(); }
        n.slow = two(&mut l, 50.0, 400.0);
        n
    }
    /// The place as it is at this time. How things wander belongs to the place, whoever lives there: every life of the same situation sees the same.
    pub fn spot(&self, at: usize, time: usize) -> Spot {
        let mut s = Spot { stock: 0.8, now: [0.0; DEEDS], at: at as u64, time: 0 };
        for k in 0..DEEDS { s.now[k] = self.wander * fixed_bell(self.seed, (s.at << 8) + k as u64, u64::MAX); }
        for _ in 0..time { self.wander_on(&mut s); }
        s
    }
    fn wander_on(&self, s: &mut Spot) {
        s.time += 1;
        if self.wander > 0.0 { let a = 1.0 / self.slow; for k in 0..DEEDS { s.now[k] = s.now[k] * (1.0 - a) + self.wander * (2.0 * a).sqrt() * fixed_bell(self.seed, (s.at << 8) + k as u64, s.time); } }
    }
    /// Must all do the same here? First: a deed is worth at least twice as much to whoever does it when all do it, because it only works
    /// together. Second: the same, whatever the reason, also because of what the others' deeds do for me.
    pub fn together(&self, size: usize) -> (bool, bool) {
        let s = Spot { stock: 0.8, now: [0.0; DEEDS], at: 0, time: 0 };
        let one = 1.0 / size as f32;
        let any = (0..DEEDS).any(|k| { let (mut a, mut b) = ([0.0; DEEDS], [0.0; DEEDS]); a[k] = 1.0; b[k] = one; self.brings(&s, k, &a, 1.0) >= 2.0 * self.brings(&s, k, &b, 1.0) });
        (1.0 >= 2.0 * (1.0 - self.same + self.same * one), any)
    }
    /// How the place looks. If there is nothing that all live on, it always looks the same.
    pub fn looks(&self, s: &Spot) -> f32 { if self.back > 0.0 { s.stock } else { 0.5 } }
    /// What a deed brings before anything passes from hand to hand. `part`: how many of all do each deed.
    #[inline]
    pub fn brings(&self, s: &Spot, k: usize, part: &[f32; DEEDS], luck: f32) -> f32 {
        let own = self.own[k] * s.now[k].exp() * (1.0 - self.same + self.same * part[k]) * (1.0 - self.needs[k] + self.needs[k] * s.stock) * luck;
        let (mut g, mut f) = (0.0, 0.0);
        for o in 0..DEEDS { g += self.grow[o] * part[o]; f += self.falls[o] * part[o]; }
        own * g.exp() + f
    }
    /// The place after a season.
    pub fn after(&self, s: &mut Spot, part: &[f32; DEEDS]) {
        if self.back > 0.0 { s.stock = self.next(s.stock, part); }
        self.wander_on(s);
    }
    pub fn next(&self, stock: f32, part: &[f32; DEEDS]) -> f32 {
        let mut t = 0.0;
        for k in 0..DEEDS { t += self.takes[k] * part[k]; }
        (stock + self.back * stock * (1.0 - stock) - 0.5 * t * stock).clamp(0.02, 1.0)
    }
    /// One season for everybody in a place: what each has in the end. `deed`, `luck`: one per person.
    pub fn season(&self, s: &mut Spot, deed: &[u8], luck: &[f32], got: &mut Vec<f32>, l: &mut Luck) -> [f32; DEEDS] {
        let n = deed.len();
        let mut part = [0.0; DEEDS];
        for &k in deed { part[k as usize] += 1.0 / n as f32; }
        got.clear();
        for i in 0..n { got.push(self.brings(s, deed[i] as usize, &part, luck[i])); }
        for i in 0..n {
            let h = self.hands[deed[i] as usize];
            if h == 0.0 || n < 2 { continue; }
            let mut j = l.below(n - 1); if j >= i { j += 1; }
            let (from, to) = if h > 0.0 { (i, j) } else { (j, i) };
            let x = got[from] * h.abs(); got[from] -= x; got[to] += x;
        }
        self.after(s, &part);
        part
    }
}
/// What a body feels of what it has.
#[inline]
pub fn feels(got: f32) -> f32 { (1.0 + got).ln() }
