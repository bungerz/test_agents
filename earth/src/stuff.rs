//! What things are made of, and how one stuff becomes another. No stuff has a name. Every property stays between the lowest and the highest that exist on Earth;
//! only the ways to join them never end.
use crate::luck::*;

/// What shows in how a stuff behaves. The first thirteen, then how well it turns one flow into another.
pub const HEAVY: usize = 0;   // kg in a cubic metre
pub const HARD: usize = 1;    // what it withstands before it breaks, MPa; the same number is the work it takes to break up a cubic metre (MJ)
pub const TOUGH: usize = 2;   // how much a crack costs, kJ on a square metre: whether a thin edge lasts
pub const STANDS: usize = 3;  // hotter than this and it becomes something else, degrees
pub const BURNS: usize = 4;   // MJ in a kg
pub const WARMTH: usize = 5;  // how easily warmth passes, W/mK
pub const WATER: usize = 6;   // how far water gets through it in a day, m
pub const FEEDS: usize = 7;   // kcal in a kg, for a human body
pub const ROTS: usize = 8;    // part of it lost in a day, dry and at 15 degrees
pub const HARMS: usize = 9;   // how ill it makes
pub const SHINES: usize = 10; // how much light it throws back
pub const HUM: usize = 11;    // how easily the flow passes that nobody sees
pub const TENDS: usize = 12;  // what growing things need out of the ground, kg in a kg
pub const MAIN: usize = 13;
/// Flows that can be turned into each other.
pub const FORCE: usize = 0;
pub const HEAT: usize = 1;
pub const LIGHT: usize = 2;
pub const UNSEEN: usize = 3;
pub const FLOWS: usize = 4;
pub const P: usize = MAIN + FLOWS * (FLOWS - 1);
/// What a stuff is made of deep inside. It doesn't show in how it behaves, only in what it becomes; colour and smell give it away a little.
pub const DEEP: usize = 8;
pub const D: usize = P + DEEP;
/// What a body can tell of a thing at once: six things a hand and an eye feel, and four looks.
pub const FELT: [usize; 6] = [HEAVY, HARD, TOUGH, WARMTH, WATER, SHINES];
pub const LOOKS: usize = 4;
pub const SIGNS: usize = FELT.len() + LOOKS;

/// Lowest and highest on Earth, and whether steps are times (true) or plus (false).
const RANGE: [(f32, f32, bool); MAIN] = [(60.0, 20000.0, true), (0.01, 5000.0, true), (0.01, 200.0, true), (55.0, 3400.0, true), (0.0, 45.0, false), (0.025, 400.0, true),
    (1e-7, 10.0, true), (0.0, 8900.0, false), (1e-6, 0.5, true), (0.0, 1.0, false), (0.0, 1.0, false), (1e-9, 1.0, true), (1e-5, 0.8, true)];
/// The best that anything turns one flow into another, and the least.
const TURNS: (f32, f32) = (1e-6, 0.6);
fn squash(x: f32) -> f32 { 1.0 / (1.0 + (-x).exp()) }

/// Kept in a stretched form in which nothing can leave its range, however often it is changed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stuff { pub x: [f32; D] }

pub fn stretch(k: usize, v: f32) -> f32 {
    let (lo, hi, times) = RANGE[k];
    let s = if times { (v.max(lo * 1.0001) / lo).ln() / (hi / lo).ln() } else { (v - lo) / (hi - lo) }.clamp(0.002, 0.998);
    (s / (1.0 - s)).ln()
}
impl Stuff {
    pub fn get(&self, k: usize) -> f32 {
        let s = squash(self.x[k]); let (lo, hi, times) = RANGE[k];
        if times { lo * (hi / lo).powf(s) } else { lo + (hi - lo) * s }
    }
    /// How much of one flow comes out as another.
    pub fn turns(&self, from: usize, to: usize) -> f32 {
        if from == to { return 0.0; }
        let k = MAIN + from * (FLOWS - 1) + if to > from { to - 1 } else { to };
        TURNS.0 * (TURNS.1 / TURNS.0).powf(squash(self.x[k]))
    }
    /// Made from numbers as one would measure them; only for the raw stuffs of a land and for comparing with Earth.
    pub fn from(v: [f32; MAIN], deep: [f32; DEEP], turns: [f32; P - MAIN]) -> Stuff {
        let mut x = [0.0; D]; for k in 0..MAIN { x[k] = stretch(k, v[k]); }
        x[MAIN..P].copy_from_slice(&turns); x[P..].copy_from_slice(&deep); Stuff { x }
    }
}

/// What is done to it: heat (degrees), whether air gets to it, days in the wet, and pressure (MPa).
#[derive(Clone, Copy, Debug)]
pub struct Done { pub heat: f32, pub air: bool, pub wet: f32, pub press: f32 }

const WAVES: usize = 24;
const IN: usize = DEEP + 6;
/// How stuffs become other stuffs in this world. Smooth, so like becomes like and one can learn it; drawn by luck, so nobody knows it beforehand.
#[derive(Clone)]
pub struct Change { slope: [[f32; IN]; WAVES], shift: [f32; WAVES], out: [[f32; WAVES]; D], looks: [[f32; DEEP]; LOOKS] }

impl Change {
    pub fn new(l: &mut Luck) -> Change {
        // How alike things have to be to become alike: nobody has measured that, so it is drawn wide, from nearly straight to rather wavy.
        let bend = 0.25 * (4.0f32).powf(l.unit());
        let mut c = Change { slope: [[0.0; IN]; WAVES], shift: [0.0; WAVES], out: [[0.0; WAVES]; D], looks: [[0.0; DEEP]; LOOKS] };
        for w in 0..WAVES { for i in 0..IN { c.slope[w][i] = l.bell() * bend; } c.shift[w] = l.unit() * std::f32::consts::TAU; }
        for d in 0..D { for w in 0..WAVES { c.out[d][w] = l.bell() / (WAVES as f32 / 2.0).sqrt(); } }
        for s in c.looks.iter_mut() { for v in s.iter_mut() { *v = l.bell() / (DEEP as f32).sqrt(); } }
        c
    }

    /// What comes of `a`, alone or with some of `b` in it. The answer is always the same in the same world.
    pub fn become_(&self, a: &Stuff, b: Option<(&Stuff, f32)>, done: Done) -> Stuff {
        let mut m = *a; let mut share = 0.0;
        if let Some((b, part)) = b { share = part.clamp(0.0, 0.5); for d in 0..D { m.x[d] += share * (b.x[d] - a.x[d]); } }
        // A mixture gives way in less heat than its parts would.
        let stands = m.get(STANDS) * (1.0 - 0.5 * share);
        let hot = ((done.heat + 273.0) / (stands + 273.0)).ln();
        let by_heat = (hot / 0.45).clamp(0.0, 1.0);
        let by_wet = (1.0 - (-done.wet / 40.0).exp()) * (0.2 + 0.8 * squash(m.x[WATER])) * 0.5;
        let by_press = 0.35 * (done.press / m.get(HARD)).clamp(0.0, 1.0);
        let strong = by_heat.max(by_wet).max(by_press); let strong = strong * strong * (3.0 - 2.0 * strong);
        if strong <= 0.0 { return m; }

        let mut input = [0.0f32; IN]; input[..DEEP].copy_from_slice(&m.x[P..]);
        input[DEEP] = ((done.heat + 273.0) / 700.0).ln() * 2.0; input[DEEP + 1] = by_wet * 2.0; input[DEEP + 2] = by_press * 2.0;
        input[DEEP + 3] = share * 2.0; input[DEEP + 4] = m.x[HARD] * 0.5; input[DEEP + 5] = m.x[BURNS] * 0.5;
        let mut wave = [0.0f32; WAVES];
        for w in 0..WAVES { let mut s = self.shift[w]; for i in 0..IN { s += self.slope[w][i] * input[i]; } wave[w] = s.sin(); }

        let mut y = m;
        for d in 0..D {
            let mut new = 0.0; for w in 0..WAVES { new += self.out[d][w] * wave[w]; }
            // It takes after what it was, and the rest is new. Turning flows, feeding and burning are rare among all there could be.
            let (keeps, usual, wide) = match d { FEEDS => (0.7, -4.0, 0.8), BURNS => (0.8, -2.5, 0.8), HARMS => (0.6, -1.5, 1.0), HUM => (0.6, 0.0, 2.0), TENDS => (0.7, -0.5, 1.2), d if d >= P => (0.6, 0.0, 0.8), d if d >= MAIN => (0.6, -4.0, 1.7), _ => (0.6, 0.0, 1.5) };
            let to = usual + keeps * (m.x[d] - usual) + wide * new;
            y.x[d] = m.x[d] + strong * (to - m.x[d]);
        }
        // Three things that hold for every fire on Earth. What has gone through a heat mostly stands that heat:
        if by_heat > 0.0 { let to = stretch(STANDS, done.heat * (1.0 + 0.35 * wave[0])); y.x[STANDS] = m.x[STANDS].max(m.x[STANDS] + by_heat.sqrt() * (to - m.x[STANDS])); }
        // what can burn is burnt up where air gets to it, and grows richer where none does;
        if by_heat > 0.0 && m.get(BURNS) > 3.0 && done.heat > 200.0 { y.x[BURNS] = if done.air { m.x[BURNS] - 6.0 * by_heat } else { m.x[BURNS] + 0.9 * by_heat }; }
        // gentle heat makes food safer and strong heat destroys it.
        if m.get(FEEDS) > 50.0 { y.x[FEEDS] = m.x[FEEDS] - 8.0 * (by_heat - 0.4).max(0.0); y.x[HARMS] = m.x[HARMS] - 4.0 * by_heat.min(0.4); }
        y
    }

    /// What one sees and feels of it: weight, hardness, whether it bends or breaks, cold or warm to the touch, whether it is wet through, shine, and four looks.
    pub fn signs(&self, a: &Stuff) -> [f32; SIGNS] {
        std::array::from_fn(|k| if k < FELT.len() { squash(a.x[FELT[k]]) } else { squash(1.5 * self.looks[k - FELT.len()].iter().zip(&a.x[P..]).map(|(l, x)| l * x).sum::<f32>()) })
    }
}
/// The main properties, each between 0 and 1, as one would compare them.
pub fn scaled(a: &Stuff) -> [f32; MAIN] { std::array::from_fn(|k| squash(a.x[k])) }
