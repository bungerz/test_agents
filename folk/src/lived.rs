//! How a life and what others do become numbers in a head: blindly mixed, by a wiring drawn by luck, the same for everybody. This file can't look into nature.
use earth::luck::Luck;
use std::sync::OnceLock;

/// How it looks where one is; one deed as somebody sees it; a life; what those around do.
pub const SEES: usize = 15;
pub const DEED: usize = 56;
pub const LIFE: usize = 48;
pub const OTHERS: usize = 16;
pub type OneDeed = [f32; DEED];
pub type Life = [f32; LIFE];
pub type Others = [f32; OTHERS];

struct Wiring { life: [[f32; DEED]; LIFE], others: [[f32; DEED]; OTHERS] }
fn wiring() -> &'static Wiring {
    static W: OnceLock<Box<Wiring>> = OnceLock::new();
    W.get_or_init(|| { let mut l = Luck(20261228); let mut by = |s: f32| s * l.bell(); Box::new(Wiring { life: std::array::from_fn(|_| std::array::from_fn(|_| by(0.6))), others: std::array::from_fn(|_| std::array::from_fn(|_| by(0.6))) }) })
}
#[inline]
fn soft(x: f32) -> f32 { x / (1.0 + x.abs()) }
#[inline]
pub fn dot<const D: usize>(a: &[f32; D], b: &[f32; D]) -> f32 {
    let mut s = [0.0f32; 8];
    for (x, y) in a.chunks_exact(8).zip(b.chunks_exact(8)) { for i in 0..8 { s[i] += x[i] * y[i]; } }
    let mut t: f32 = s.iter().sum(); for i in D / 8 * 8..D { t += a[i] * b[i]; } t
}
/// One deed more in a life.
pub fn into_life(life: &mut Life, d: &OneDeed, much: f32) { let w = wiring(); for k in 0..LIFE { life[k] += much * soft(dot(&w.life[k], d)); } }
/// One deed more of those around.
pub fn into_others(o: &mut Others, d: &OneDeed, much: f32) { let w = wiring(); for k in 0..OTHERS { o[k] += much * soft(dot(&w.others[k], d)); } }
