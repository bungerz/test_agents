//! Only for measuring: what is there to learn at all, if everything everybody ever lived stood in one book, and causes were told from signs as well as can be?
//! Everybody goes by the same book. It changes how much each sort of deed draws in each sort of moment. Which deed is done is partly luck, so that doing and leaving can be compared; what came afterwards, against what was to be expected, moves the book (policy gradient with traces and a learned expectation).
use crate::head::{Key, Stand, K, SENSES};
use earth::luck::Luck;

pub const SORTS: usize = 64;
const W: usize = K + 1;
const X: usize = 1 + 2 * SENSES;
fn seen(s: &Stand) -> [f32; X] { let mut x = [1.0; X]; for k in 0..SENSES { x[1 + k] = s[k]; x[1 + SENSES + k] = s[k] * s[k]; } x }
/// Steps of a size that suits each number (Adam).
#[derive(Clone)]
pub struct Steps { m: Vec<f32>, v: Vec<f32>, t: i32 }
impl Steps { fn new(n: usize) -> Steps { Steps { m: vec![0.0; n], v: vec![0.0; n], t: 0 } }
    fn go(&mut self, w: &mut [f32], g: &[f32], size: f32) { self.t += 1; let (a, b) = (1.0 - 0.9f32.powi(self.t), 1.0 - 0.999f32.powi(self.t)); for k in 0..w.len() { self.m[k] = 0.9 * self.m[k] + 0.1 * g[k]; self.v[k] = 0.999 * self.v[k] + 0.001 * g[k] * g[k]; w[k] += size * self.m[k] / a / ((self.v[k] / b).sqrt() + 1e-6); } } }
/// `far`: so many moments count; `back`: so many moments back a deed is still held to have brought something about.
#[derive(Clone)]
pub struct Book { pub w: Vec<f32>, pub v: Vec<f32>, by: Steps, bv: Steps, pub luck: f32, pub far: f32, pub back: f32, pub size: f32, pub gw: Vec<f32>, pub gv: Vec<f32>, pub n: f32 }
/// What of one's deeds is still in the air.
#[derive(Clone)]
pub struct Trace { e: Vec<f32>, ev: [f32; X], last: Option<Stand> }
impl Default for Trace { fn default() -> Trace { Trace { e: vec![0.0; SORTS * W], ev: [0.0; X], last: None } } }
fn dot(a: &[f32], b: &[f32]) -> f32 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
impl Book {
    pub fn new(luck: f32, far: f32, back: f32, size: f32) -> Book { Book { w: vec![0.0; SORTS * W], v: vec![0.0; X], by: Steps::new(SORTS * W), bv: Steps::new(X), luck, far, back, size, gw: vec![0.0; SORTS * W], gv: vec![0.0; X], n: 0.0 } }
    pub fn draws(&self, deed: u8, key: &Key) -> f32 { let w = &self.w[deed as usize * W..][..W]; let mut s = w[0]; for k in 0..K { s += w[k + 1] * key.at(k); } s }
    /// Which one, by luck, the likelier the more it draws; None is doing nothing, which draws 0.
    pub fn picks(&self, l: &mut Luck, ideas: &[(u8, Key, f32)], e: Option<&mut Trace>) -> Option<usize> {
        let d: Vec<f32> = ideas.iter().map(|x| (x.2 + self.draws(x.0, &x.1)) / self.luck).collect(); let top = d.iter().copied().fold(0.0, f32::max); let p: Vec<f32> = d.iter().map(|x| (x - top).exp()).collect(); let all = p.iter().sum::<f32>() + (-top).exp(); let mut u = l.unit() * all; let mut which = None; for (k, x) in p.iter().enumerate() { u -= x; if u < 0.0 { which = Some(k); break; } }
        if let Some(e) = e { for (k, x) in ideas.iter().enumerate() { let g = (which == Some(k)) as u8 as f32 - p[k] / all; if g.abs() < 1e-4 { continue; } let e = &mut e.e[x.0 as usize * W..][..W]; e[0] += g; for j in 0..K { e[j + 1] += g * x.1.at(j); } } } which
    }
    /// A moment is over: so it stands, so bad it was. `end`: with this feeling it ended for ever.
    pub fn over(&mut self, e: &mut Trace, now: &Stand, bad: f32, end: Option<f32>) {
        let keep = 1.0 - 1.0 / self.far; let x = seen(now); if let Some(was) = e.last { let y = seen(&was); for (a, b) in e.ev.iter_mut().zip(&y) { *a = *a * keep * (1.0 - 1.0 / self.back) + b; } let next = end.map_or_else(|| dot(&self.v, &x), |b| -b); let gap = -bad / self.far + keep * next - dot(&self.v, &y); for (g, a) in self.gw.iter_mut().zip(&e.e) { *g += gap * a; } for (g, a) in self.gv.iter_mut().zip(&e.ev) { *g += gap * a; } self.n += 1.0; }
        for a in &mut e.e { *a *= keep * (1.0 - 1.0 / self.back); } e.last = Some(*now);
    }
    /// What several countries have lived goes into one book.
    pub fn takes(&mut self, from: &mut Book) { for (a, b) in self.gw.iter_mut().zip(&mut from.gw) { *a += *b; *b = 0.0; } for (a, b) in self.gv.iter_mut().zip(&mut from.gv) { *a += *b; *b = 0.0; } self.n += from.n; from.n = 0.0; }
    pub fn turns(&mut self) { if self.n < 1.0 { return; } let n = self.n; for g in self.gw.iter_mut().chain(&mut self.gv) { *g /= n; } let (gw, gv) = (std::mem::take(&mut self.gw), std::mem::take(&mut self.gv)); self.by.go(&mut self.w, &gw, self.size); self.bv.go(&mut self.v, &gv, 0.02); self.gw = vec![0.0; SORTS * W]; self.gv = vec![0.0; X]; self.n = 0.0; }
}
