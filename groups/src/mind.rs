//! How people learn. A head holds facts: "where I see these signs, this much good follows". Facts about things and about
//! people have the same form, and there is only this one way to learn them: expect, be surprised, look for what was different.
use crate::given::*;
use crate::luck::Luck;
use crate::signs::*;

#[derive(Clone)]
pub struct Shelf { pub n: usize, pub sign: [u64; HEAD], pub w: [f32; HEAD], pub last: [i32; HEAD], /// how unsure they are of it
    pub open: [f32; HEAD] }
/// The surest one gets: then a surprise moves it by LEARN. Something new is unsure by 1.
pub const SURE: f32 = LEARN / (1.0 - LEARN);
impl Default for Shelf { fn default() -> Self { Shelf { n: 0, sign: [0; HEAD], w: [0.0; HEAD], last: [0; HEAD], open: [SURE; HEAD] } } }

impl Shelf {
    #[inline]
    pub fn guess(&self, bits: u64) -> f32 {
        // eight at a time; past `n` every weight is 0
        let mut s = [0.0f32; 8];
        let no = !bits;
        for (g, w) in self.sign.chunks_exact(8).zip(self.w.chunks_exact(8)).take(self.n.div_ceil(8)) { for x in 0..8 { s[x] += if g[x] & no == 0 { w[x] } else { 0.0 }; } }
        (s[0] + s[4]) + (s[1] + s[5]) + ((s[2] + s[6]) + (s[3] + s[7]))
    }
    fn fits(&self, bits: u64) -> usize { (0..self.n).filter(|&i| self.sign[i] & !bits == 0).count() }
    pub fn put(&mut self, sign: u64, w: f32, now: i32) {
        if let Some(i) = (0..self.n).find(|&i| self.sign[i] == sign) { self.w[i] = w; self.last[i] = now; return; }
        // a full head lets go of what matters least and was not used for longest
        let i = if self.n < HEAD { self.n += 1; self.n - 1 } else { { let f = |i: usize| (self.w[i].abs() + if self.last[i] + SINCE > now { LEARN } else { 0.0 }) / (1.0 + (now - self.last[i]) as f32 / OLD); (0..HEAD).min_by(|&a, &b| f(a).total_cmp(&f(b))).unwrap() } };
        self.sign[i] = sign; self.w[i] = w; self.last[i] = now; self.open[i] = 1.0;
    }
    /// `tie`: what is special about this one person and how unsure that is, learned alongside. `by`: how much this counts (seen: less than lived).
    /// What one is less sure of moves more.
    pub fn learn(&mut self, bits: u64, y: f32, tie: Option<(&mut f32, &mut f32)>, by: f32, now: i32, l: &mut Luck) {
        let mut g = 0.0;
        let mut u = 1.0;
        for i in 0..self.n { if self.sign[i] & !bits == 0 { g += self.w[i]; u += self.open[i]; } }
        if let Some(t) = &tie { g += *t.0; u += *t.1; }
        let e = y - g;
        let d = by * e / u;
        for i in 0..self.n { if self.sign[i] & !bits == 0 {
            self.w[i] += d * self.open[i];
            self.open[i] = (self.open[i] * (1.0 - by * self.open[i] / u)).max(SURE);
            self.last[i] = now;
        } }
        if let Some(t) = tie { *t.0 += d * *t.1; *t.1 = (*t.1 * (1.0 - by * *t.1 / u)).max(SURE); }
        if e.abs() > SURPRISE && l.chance(by * e.abs().min(1.0)) { self.wonder(bits, LEARN * by * e, now, l); }
    }
    /// The same for many signs at once, each there to some part: `part` says how much, `rest` what else was expected, and `more` how unsure that is.
    /// Gives back how far off they were, per doubt.
    pub fn learn_parts(&mut self, part: &[f32; HEAD], y: f32, rest: f32, more: f32, now: i32) -> (f32, f32) {
        let (mut g, mut u) = (rest, 1.0 + more);
        for i in 0..self.n { g += self.w[i] * part[i]; u += self.open[i] * part[i] * part[i]; }
        let d = (y - g) / u;
        for i in 0..self.n { if part[i] != 0.0 {
            self.w[i] += d * self.open[i] * part[i];
            self.open[i] = (self.open[i] * (1.0 - self.open[i] * part[i] * part[i] / u)).max(SURE);
            self.last[i] = now;
        } }
        (y - g, d)
    }
    /// What was different here? One sign more than what they thought of so far; first of all the deed itself.
    pub fn wonder(&mut self, bits: u64, w: f32, now: i32, l: &mut Luck) {
        let deed = bits & DEEDS;
        let mut base = if deed != 0 { deed } else { bits };
        if (0..self.n).any(|i| self.sign[i] == base) {
            let on = self.fits(bits);
            if on > 0 && l.chance(0.5) { let x = l.below(on); base |= self.sign[(0..self.n).filter(|&i| self.sign[i] & !bits == 0).nth(x).unwrap()]; }
            let mut more = bits & !base;
            if more == 0 { return; }
            for _ in 0..l.below(more.count_ones() as usize) { more &= more - 1; }
            base |= more & more.wrapping_neg();
        }
        if !(0..self.n).any(|i| self.sign[i] == base) { self.put(base, w, now); }
    }
}

/// Whom to go by, and what brings what, stand on two shelves: opinions about people do not push out how to get food.
#[derive(Clone, Default)]
pub struct Head { pub words: Shelf, pub deeds: Shelf }
impl Head {
    #[inline]
    pub fn on(&self, bits: u64) -> &Shelf { if bits & (ALONG | JUDGE) != 0 { &self.words } else { &self.deeds } }
    #[inline]
    pub fn on_mut(&mut self, bits: u64) -> &mut Shelf { if bits & (ALONG | JUDGE) != 0 { &mut self.words } else { &mut self.deeds } }
    #[inline]
    pub fn guess(&self, bits: u64) -> f32 { self.on(bits).guess(bits) }
    pub fn put(&mut self, sign: u64, w: f32, now: i32) { self.on_mut(sign).put(sign, w, now) }
    pub fn learn(&mut self, bits: u64, y: f32, tie: Option<(&mut f32, &mut f32)>, by: f32, now: i32, l: &mut Luck) { self.on_mut(bits).learn(bits, y, tie, by, now, l) }
    pub fn wonder(&mut self, bits: u64, w: f32, now: i32, l: &mut Luck) { self.on_mut(bits).wonder(bits, w, now, l) }
    pub fn shelves(&self) -> [&Shelf; 2] { [&self.words, &self.deeds] }
    pub fn shelves_mut(&mut self) -> [&mut Shelf; 2] { [&mut self.words, &mut self.deeds] }
}
