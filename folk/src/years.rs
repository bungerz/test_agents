//! A head that remembers whole years and goes by likeness: how did years like that go, for me and for others?
//! What nobody has lived anything like can't look wonderful: it counts as what usually came of things that were new.
use crate::{given::*, lived::*};

/// So many numbers say what a year was like: how one lived, how it looked, what the others did. A multiple of 8.
pub const YEAR: usize = LIFE + SEES + 1 + OTHERS;
const PARTS: [std::ops::Range<usize>; 3] = [0..LIFE, LIFE..LIFE + SEES + 1, LIFE + SEES + 1..YEAR];
pub type Year = [f32; YEAR];
pub fn year(life: &Life, sees: &[f32; SEES], others: &Others) -> Year { let mut x = [0.0; YEAR]; x[..LIFE].copy_from_slice(life); x[LIFE..LIFE + SEES].copy_from_slice(sees); x[LIFE + SEES + 1..].copy_from_slice(others); x }

#[derive(Clone)]
pub struct Years { x: Vec<Year>, y: Vec<f32>, sure: Vec<f32>, z: Vec<Year>, a: Vec<f32>, low: Vec<f32>, by: [f32; 3], stale: bool, usual: f32, new: f32, new_n: f32 }
impl Default for Years { fn default() -> Self { Years { x: vec![], y: vec![], sure: vec![], z: vec![], a: vec![], low: vec![], by: [1.0; 3], stale: true, usual: 0.0, new: 0.0, new_n: 0.0 } } }
#[inline]
fn far(a: &Year, b: &Year) -> f32 { let mut t = [0.0f32; 8]; for (x, y) in a.chunks_exact(8).zip(b.chunks_exact(8)) { for i in 0..8 { let d = x[i] - y[i]; t[i] += d * d; } } t.iter().sum() }
/// How much a year counts that is so far from this one.
#[inline]
fn near(d: f32) -> f32 { let x = 1.0 + d / 8.0; let x = x * x; let x = x * x; 1.0 / (x * x) }
impl Years {
    fn seen(&self, x: &Year) -> Year { let mut z = *x; for (p, by) in PARTS.iter().zip(self.by) { for v in &mut z[p.clone()] { *v *= by; } } z }
    /// Thinks over what it remembers. Two years are as unlike as such years usually are.
    pub fn settle(&mut self) {
        if !self.stale { return; } self.stale = false; let n = self.x.len(); if n == 0 { return; }
        let all: f32 = self.sure.iter().sum(); self.usual = self.y.iter().zip(&self.sure).map(|(y, s)| y * s).sum::<f32>() / all;
        for (k, p) in PARTS.iter().enumerate() { let mut s = 0.0; for i in p.clone() { let m = self.x.iter().map(|x| x[i]).sum::<f32>() / n as f32; s += self.x.iter().map(|x| (x[i] - m).powi(2)).sum::<f32>() / n as f32; } self.by[k] = (num(0) * (2.0 * s + if k == 0 { ONE_DEED } else { 0.1 })).sqrt().recip(); }
        self.z = self.x.iter().map(|x| self.seen(x)).collect(); let base = self.base();
        let l = &mut self.low; l.clear(); l.resize(n * n, 0.0); for i in 0..n { for j in 0..=i { let (a, b) = (i * n, j * n); let mut s = near(far(&self.z[i], &self.z[j])) + if i == j { num(1) / self.sure[i] } else { 0.0 }; s -= l[a..a + j].iter().zip(&l[b..b + j]).map(|(x, y)| x * y).sum::<f32>(); l[a + j] = if i == j { s.max(1e-6).sqrt() } else { s / l[b + j] }; } }
        let mut a: Vec<f32> = self.y.iter().map(|y| y - base).collect(); for i in 0..n { let mut s = a[i]; for k in 0..i { s -= l[i * n + k] * a[k]; } a[i] = s / l[i * n + i]; } for i in (0..n).rev() { a[i] /= l[i * n + i]; let v = a[i]; for k in 0..i { a[k] -= l[i * n + k] * v; } } self.a = a;
    }
    /// What comes of things that are like nothing one knows.
    fn base(&self) -> f32 { if self.new_n > 0.0 { self.new.min(self.usual) } else { self.usual } }
    /// How would a year like that feel?
    pub fn say(&self, x: &Year) -> f32 { let z = self.seen(x); self.base() + self.z.iter().zip(&self.a).map(|(v, a)| a * near(far(v, &z))).sum::<f32>() }
    /// How like is it to anything one knows, 0 to 1?
    pub fn known(&self, x: &Year) -> f32 { let z = self.seen(x); self.z.iter().map(|v| near(far(v, &z))).fold(0.0, f32::max) }
    /// Remember a year: what it was like, how it felt, and how much of a year it was.
    pub fn learn(&mut self, x: &Year, y: f32, sure: f32) {
        if !self.z.is_empty() { let k = (1.0 - self.known(x)).powi(2) * sure; self.new_n = self.new_n * (1.0 - k / BACK) + k; if self.new_n > 1e-6 { self.new += (y - self.new) * (k / self.new_n).min(1.0); } }
        if self.x.len() >= num(2) as usize { self.x.remove(0); self.y.remove(0); self.sure.remove(0); } self.x.push(*x); self.y.push(y); self.sure.push(sure.clamp(0.02, 1.0)); self.stale = true;
    }
    pub fn len(&self) -> usize { self.x.len() }
    pub fn is_empty(&self) -> bool { self.x.is_empty() }
}

/// For checking how much depends on the numbers given: ALIKE, NOISE, MIND in the environment multiply them.
fn num(k: usize) -> f32 { static N: std::sync::OnceLock<[f32; 3]> = std::sync::OnceLock::new(); N.get_or_init(|| { let by = |s: &str| std::env::var(s).ok().and_then(|v| v.parse().ok()).unwrap_or(1.0); [ALIKE_BY * by("ALIKE"), NOISE * by("NOISE"), KEEPS_IN_MIND as f32 * by("MIND")] })[k] }
