//! The one way to learn: foretell what comes next, see what comes, correct what was wrong. No learning speed has to be chosen:
//! what one is unsure of moves most (least squares, corrected on the spot, forgetting what is long ago).
use crate::given::*;

#[derive(Clone)]
pub struct Foretell<const D: usize, const O: usize> { pub w: [[f32; D]; O], doubt: [[f32; D]; D], /// how far off one usually is
    pub off: [f32; O], seen: f32, /// nobody is more unsure than this, all in all
    most: f32 }
impl<const D: usize, const O: usize> Default for Foretell<D, O> {
    fn default() -> Self { let mut p = [[0.0; D]; D]; for i in 0..D { p[i][i] = OPEN; } Foretell { w: [[0.0; D]; O], doubt: p, off: [1.0; O], seen: 1.0, most: OPEN * D as f32 } }
}
impl<const D: usize, const O: usize> Foretell<D, O> {
    /// A head that takes in much at once is as open about the answer as any other, not about every single thing it sees.
    pub fn wide() -> Self { let mut f = Self::default(); for i in 0..D { f.doubt[i][i] = OPEN / D as f32; } f.most = OPEN; f }
}
#[inline]
pub fn dot<const D: usize>(a: &[f32; D], b: &[f32; D]) -> f32 {
    let mut s = [0.0f32; 8];
    for (x, y) in a.chunks_exact(8).zip(b.chunks_exact(8)) { for i in 0..8 { s[i] += x[i] * y[i]; } }
    let mut t: f32 = s.iter().sum();
    for i in D / 8 * 8..D { t += a[i] * b[i]; }
    t
}
impl<const D: usize, const O: usize> Foretell<D, O> {
    #[inline]
    pub fn say(&self, x: &[f32; D]) -> [f32; O] { let mut y = [0.0; O]; for o in 0..O { y[o] = dot(&self.w[o], x); } y }
    /// How unsure one is in such a case.
    pub fn unsure(&self, x: &[f32; D]) -> f32 { let mut s = 0.0; for i in 0..D { if x[i] != 0.0 { s += x[i] * dot(&self.doubt[i], x); } } s.max(0.0).sqrt() }
    /// `back`: so many seasons one remembers.
    pub fn learn(&mut self, x: &[f32; D], y: &[f32; O], back: f32) { self.take(x, y, back, 1.0) }
    /// `sure`: how much this counts against what one has seen oneself.
    pub fn take(&mut self, x: &[f32; D], y: &[f32; O], back: f32, sure: f32) {
        let keep = 1.0 - 1.0 / back.max(2.0);
        let mut px = [0.0f32; D];
        for i in 0..D { let r = &self.doubt[i]; let xi = x[i]; if xi != 0.0 { for j in 0..D { px[j] += xi * r[j]; } } }
        let d = keep / sure.max(1e-4) + dot(&px, x);
        if !(d.is_finite() && d > 1e-6) { let most = self.most; *self = if most == OPEN { Self::wide() } else { Self::default() }; return; }
        if sure == 1.0 { self.seen = self.seen * keep + 1.0; }
        for o in 0..O { let miss = y[o] - dot(&self.w[o], x); if sure == 1.0 { let was = self.off[o] * self.off[o]; self.off[o] = (was + (miss * miss / d.max(1.0) - was) / self.seen).max(0.0).sqrt(); } let e = miss / d; for j in 0..D { self.w[o][j] += e * px[j]; } }
        let mut open = 0.0;
        for i in 0..D { let k = px[i] / d; let r = &mut self.doubt[i]; for j in 0..D { r[j] = (r[j] - k * px[j]) / keep; } open += self.doubt[i][i]; }
        // nobody gets more unsure than a newcomer
        if open > self.most { let f = self.most / open; for r in &mut self.doubt { for v in r { *v *= f; } } }
    }
    pub fn less_sure(&mut self) { self.seen = (self.seen / TOLD).max(1.0); let mut open = 0.0; for i in 0..D { open += self.doubt[i][i]; } let f = TOLD.min(self.most / open.max(1e-9)); for r in &mut self.doubt { for v in r { *v *= f; } } }
}
