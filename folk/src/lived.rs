//! The head. It knows only years that somebody lived: how it looked, how one lived, what those around did, and how that year felt.
//! Everything it knows about anything stands in one row of learned numbers. It can't look into nature: this file uses nothing of it.
use crate::given::*;
use earth::luck::Luck;
use std::sync::OnceLock;

/// How it looks where one is; one deed as somebody sees it; a life; what those around do; all of it mixed, so that what only works together can be learned.
pub const SEES: usize = 15;
pub const DEED: usize = 40;
pub const LIFE: usize = 48;
pub const OTHERS: usize = 16;
const MIXED: usize = 32;
pub const ROW: usize = 1 + SEES + LIFE + OTHERS + MIXED;
const PLAIN: usize = ROW - MIXED;
pub type Row = [f32; ROW];
pub type OneDeed = [f32; DEED];
pub type Life = [f32; LIFE];
pub type Others = [f32; OTHERS];

/// How everybody's head is wired: by luck, the same for all, and never changed.
struct Wiring { life: [[f32; DEED]; LIFE], others: [[f32; DEED]; OTHERS], mixed: [[f32; PLAIN]; MIXED] }
fn wiring() -> &'static Wiring {
    static W: OnceLock<Box<Wiring>> = OnceLock::new();
    W.get_or_init(|| { let mut l = Luck(20261228); let mut by = |s: f32| s * l.bell(); Box::new(Wiring { life: std::array::from_fn(|_| std::array::from_fn(|_| by(0.6))), others: std::array::from_fn(|_| std::array::from_fn(|_| by(0.6))), mixed: std::array::from_fn(|_| std::array::from_fn(|_| by(0.25))) }) })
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
/// A year: how it looks, how I live, what the others do.
pub fn row(sees: &[f32; SEES], life: &Life, others: &Others) -> Row {
    let w = wiring(); let mut x = [0.0f32; ROW]; x[0] = 1.0; x[1..1 + SEES].copy_from_slice(sees);
    for k in 0..LIFE { x[1 + SEES + k] = 0.5 * life[k]; } x[1 + SEES + LIFE..PLAIN].copy_from_slice(others);
    let mut plain = [0.0f32; PLAIN]; plain.copy_from_slice(&x[..PLAIN]); for k in 0..MIXED { x[PLAIN + k] = soft(dot(&w.mixed[k], &plain)); } x
}

/// How doubt is weighed (settled in results/folk/README.md, "How doubt is weighed").
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Doubt { Plain, OwnNoise, Trust }

/// What somebody knows. `w`: what each number of a row adds to how a year feels; `open`: what one is still unsure of.
#[derive(Clone)]
pub struct Head { w: Row, open: Box<[Row; ROW]>, seen: f32, usual: f32, wide: f32, noise: f32, afar: f32, trust: [f32; 2], trust_open: [[f32; 2]; 2], pub by: Doubt }

/// How wide open a head is that knows nothing: as wide as what it has seen vary.
const START: f32 = 1.0 / 24.0;

impl Head {
    pub fn new(by: Doubt) -> Head { let mut h = Head { w: [0.0; ROW], open: Box::new([[0.0; ROW]; ROW]), seen: 0.0, usual: 0.0, wide: 1.0, noise: 1.0, afar: 1.0, trust: [1.0, 0.0], trust_open: [[0.25, 0.0], [0.0, 0.25]], by }; let s = h.start(); for i in 0..ROW { h.open[i][i] = s; } h }
    fn start(&self) -> f32 { if self.by == Doubt::Plain { OPEN / ROW as f32 } else { START } }
    /// How a year like that would feel.
    pub fn say(&self, x: &Row) -> f32 { self.usual + dot(&self.w, x) }
    /// How unsure one is about the difference between two years.
    pub fn unsure(&self, a: &Row, b: &Row) -> f32 { let mut d = [0.0f32; ROW]; for i in 0..ROW { d[i] = a[i] - b[i]; } let mut s = 0.0; for i in 0..ROW { if d[i] != 0.0 { s += d[i] * dot(&self.open[i], &d); } } s.max(0.0).sqrt() * self.wide }
    /// How much better than going on as now does this look, going by how far one's hopes came true so far?
    pub fn hopes(&self, new: &Row, now: &Row) -> f32 { let g = self.say(new) - self.say(now); if self.by != Doubt::Trust { return g; } self.trust[0] * g + self.trust[1] * self.unsure(new, now) }
    /// What came of a hope one followed.
    pub fn trusts(&mut self, hoped: f32, unsure: f32, came: f32) {
        if self.by != Doubt::Trust { return; } let s = self.wide.max(1e-3); let x = [hoped / s, unsure / s]; let y = came / s; let p = &mut self.trust_open; let px = [p[0][0] * x[0] + p[0][1] * x[1], p[1][0] * x[0] + p[1][1] * x[1]];
        let d = self.noise.max(0.05) + px[0] * x[0] + px[1] * x[1]; let miss = y - self.trust[0] * x[0] - self.trust[1] * x[1]; for i in 0..2 { self.trust[i] += px[i] / d * miss; } for i in 0..2 { for j in 0..2 { p[i][j] -= px[i] * px[j] / d; } }
        let more = 1.0 / (1.0 - 1.0 / BACK); for i in 0..2 { for j in 0..2 { p[i][j] *= more; } if p[i][i] > 0.25 { let f = (0.25 / p[i][i]).sqrt(); for j in 0..2 { p[i][j] *= f; p[j][i] *= f; } } }
    }
    /// How far off one usually is with somebody else's year against one's own, so much less it counts.
    pub fn other(&self) -> f32 { (self.noise.max(0.02) / self.afar.max(0.02)).min(1.0) }
    /// Learn from a year: `x` as it looked beforehand, `y` how it felt; `sure`: how much it counts (part of a year), `mine`: lived it myself.
    pub fn learn(&mut self, x: &Row, y: f32, sure: f32, mine: bool) {
        // what is usual, and how much years differ
        self.seen = self.seen * (1.0 - 1.0 / BACK) + sure; let r = (sure / self.seen).min(1.0);
        if self.seen <= sure * 1.0001 { self.usual = y; self.wide = y.abs().max(1.0) * 0.3; }
        let far = y - self.usual; let was = self.usual; self.usual += r * far; self.w[0] -= self.usual - was; self.wide = (self.wide * self.wide * (1.0 - r) + r * far * far).sqrt().max(1e-2);
        let unit = if self.by == Doubt::Plain { 1.0 } else { self.wide };
        let miss = (y - self.say(x)) / unit; let mut px = [0.0f32; ROW]; for i in 0..ROW { if x[i] != 0.0 { let (o, xi) = (&self.open[i], x[i]); for j in 0..ROW { px[j] += xi * o[j]; } } }
        let doubt = dot(&px, x); let counts = sure * if mine { 1.0 } else { self.other() };
        let noise = if self.by == Doubt::Plain { 1.0 } else { self.noise.clamp(0.02, 1.0) };
        let here = (miss * miss - doubt).clamp(0.0, 4.0); if mine { self.noise += r * (here - self.noise); } else { self.afar += r * (here - self.afar); }
        let keep = 1.0 - sure / BACK; let d = keep * noise / counts.max(1e-3) + doubt; if !(d.is_finite() && d > 1e-6) { return; }
        let e = miss * unit / d; for j in 0..ROW { self.w[j] += e * px[j]; }
        let mut open = 0.0; for i in 0..ROW { let k = px[i] / d; let o = &mut self.open[i]; for j in 0..ROW { o[j] = (o[j] - k * px[j]) / keep; } open += o[i]; }
        // nobody gets more unsure than a newcomer
        let most = self.start() * ROW as f32; if open > most { let f = most / open; for o in self.open.iter_mut() { for v in o { *v *= f; } } }
    }
    /// What a child takes over from somebody: the same, but less sure of it.
    pub fn handed_on(&self) -> Head { let mut h = self.clone(); h.seen /= TOLD; let mut open = 0.0; for i in 0..ROW { open += h.open[i][i]; } let f = TOLD.min(self.start() * ROW as f32 / open.max(1e-9)); for o in h.open.iter_mut() { for v in o { *v *= f; } } for i in 0..2 { for j in 0..2 { h.trust_open[i][j] = (h.trust_open[i][j] * TOLD).min(0.25); } } h }
    pub fn far_off(&self) -> f32 { self.noise.max(0.0).sqrt() * if self.by == Doubt::Plain { 1.0 } else { self.wide } }
    pub fn trusted(&self) -> [f32; 2] { self.trust }
    pub fn differs(&self) -> f32 { self.wide }
}
