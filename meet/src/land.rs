//! Step 2, nature: a land, things and bodies. Everything here would be true if nobody had ever lived. Laws are drawn by luck for every
//! world; no property has a name, and nothing says what is good for what.
use crate::luck::*;

/// properties of every thing, of wild growth and of the ground
pub const K: usize = 5;
/// kinds of wild things in a world, and how many of them grow or lie in one place
pub const KINDS: usize = 8;
pub const GROWS: usize = 3;
pub const PLACES: usize = 12;
pub const LAWS: usize = 8;
/// what a thing does to a body: feeds, warms, heals, hurts, pleases the senses; and how fast it rots
pub const DOES: usize = 6;
pub const FEEDS: usize = 0;
pub const WARMS: usize = 1;
pub const HEALS: usize = 2;
pub const HURTS: usize = 3;
pub const PLEASES: usize = 4;
pub const ROTS: usize = 5;
/// numbers a trace consists of
pub const TRACE: usize = 4;
pub const SEASONS: u32 = 4;
/// What two hands can hold and a back can carry; how many things lie about in a place before they get lost.
pub const HOLD: usize = 8;
pub const CARRY: f32 = 12.0;
pub const LIE: usize = 16;
/// The ground is so much larger than a thing one works on.
pub const GROUND: f32 = 40.0;

pub type V = [f32; K];
#[derive(Clone, Copy, Debug)]
pub struct Thing { pub v: V, pub much: f32, pub trace: [f32; TRACE], /// longest chain of steps it took to make it (only to look at from outside)
    pub steps: u16 }
#[derive(Clone, Copy, Debug)]
pub struct Wild { pub kind: usize, pub stock: f32, pub room: f32 }
#[derive(Clone)]
pub struct Place { pub wild: [Wild; GROWS], pub ground: V, pub was: V, pub winter: f32, pub lying: Vec<Thing>, pub who: Vec<u32>, pub near: Vec<usize> }

#[derive(Clone)]
pub struct Nature {
    pub seed: u64, p: [usize; LAWS], q: [usize; LAWS], over: [f32; LAWS], change: [V; LAWS],
    pub raw: [V; KINDS], does: [[f32; K + 1]; DOES], grip: [V; KINDS], grows: [[f32; SEASONS as usize]; KINDS], soil: [f32; K + 1], ta: [V; TRACE], tb: [V; TRACE],
}
fn line(w: &[f32; K + 1], v: &V) -> f32 { let mut s = w[K]; for i in 0..K { s += w[i] * v[i]; } s }

impl Nature {
    pub fn new(seed: u64) -> Nature {
        let mut l = Luck(mix(seed, 0x1A4D, 7));
        let mut n = Nature { seed, p: [0; LAWS], q: [0; LAWS], over: [0.0; LAWS], change: [[0.0; K]; LAWS], raw: [[0.0; K]; KINDS], does: [[0.0; K + 1]; DOES],
            grip: [[0.0; K]; KINDS], grows: [[0.0; 4]; KINDS], soil: [0.0; K + 1], ta: [[0.0; K]; TRACE], tb: [[0.0; K]; TRACE] };
        // if a has more of p than b has of q, by so much, b changes so: more of q, and something else besides
        for i in 0..LAWS {
            n.p[i] = l.below(K); n.q[i] = l.below(K); n.over[i] = 0.8 * l.unit() - 0.4;
            for k in 0..K { n.change[i][k] = -0.1 + 0.3 * l.bell(); }
            n.change[i][n.q[i]] = 0.3 + 0.6 * l.unit();
        }
        for r in &mut n.raw { for x in r.iter_mut() { *x = 0.5 * l.bell(); } }
        for d in 0..DOES { for k in 0..K { n.does[d][k] = -0.1 + 0.3 * l.bell(); } n.does[d][l.below(K)] += 0.7; }
        n.does[PLEASES][K] = -0.5; n.does[WARMS][K] = -0.2; n.does[HURTS][K] = 0.0; n.does[HEALS][K] = -0.3;
        // the first four kinds can be eaten as they are, the others hardly
        for k in 0..KINDS {
            let want = if k < 4 { 0.7 + 0.6 * l.unit() } else { -0.4 + 0.5 * l.unit() };
            let w = n.does[FEEDS]; let len: f32 = w[..K].iter().map(|x| x * x).sum();
            let by = (want - line(&w, &n.raw[k])) / len;
            for i in 0..K { n.raw[k][i] += by * w[i]; }
            for x in &mut n.grip[k] { *x = 0.6 * l.bell(); }
            let at = l.below(3);
            for s in 0..3 { n.grows[k][s] = if s == at { 2.0 } else { 0.7 }; }
        }
        n.does[ROTS][K] = 0.5 - (0..4).map(|k| { let mut w = n.does[ROTS]; w[K] = 0.0; line(&w, &n.raw[k]) }).sum::<f32>() / 4.0;
        for k in 0..K { n.soil[k] = 0.5 * l.bell(); }
        for t in 0..TRACE { for k in 0..K { n.ta[t][k] = 0.6 * l.bell(); n.tb[t][k] = 0.6 * l.bell(); } }
        n
    }
    pub fn places(&self) -> Vec<Place> {
        let mut l = Luck(mix(self.seed, 0x9A7C, 3));
        (0..PLACES).map(|c| {
            let (x, y) = (c % 4, c / 4);
            let mut near = vec![];
            if x > 0 { near.push(c - 1); } if x < 3 { near.push(c + 1); } if y > 0 { near.push(c - 4); } if y < 2 { near.push(c + 4); }
            let wild = std::array::from_fn(|w| { let kind = if w == 0 { l.below(4) } else { l.below(KINDS) }; let room = 600.0 * (0.5 * l.bell()).exp(); Wild { kind, stock: room * 0.8, room } });
            let ground: V = std::array::from_fn(|_| 0.5 * l.bell());
            Place { wild, ground, was: ground, winter: 1.2 * l.unit(), lying: vec![], who: vec![], near }
        }).collect()
    }
    /// What a thing does to a body. The senses tell whoever holds it.
    pub fn does(&self, v: &V) -> [f32; DOES] { let mut o: [f32; DOES] = std::array::from_fn(|d| line(&self.does[d], v)); o[ROTS] = 0.95 / (1.0 + (-3.0 * (o[ROTS] - 0.3)).exp()); o }
    /// The one way to change anything: use a on b. The laws decide what b becomes; the larger b, the less it changes.
    pub fn use_on(&self, a: &V, b: &V, large: f32) -> Option<V> {
        let mut c = *b; let mut any = false;
        for i in 0..LAWS { if a[self.p[i]] - b[self.q[i]] > self.over[i] { any = true; for k in 0..K { c[k] += self.change[i][k] / large; } } }
        any.then_some(c)
    }
    pub fn trace(&self, a: &V, b: &V) -> [f32; TRACE] { std::array::from_fn(|t| { let mut s = 0.0; for k in 0..K { s += self.ta[t][k] * a[k] + self.tb[t][k] * b[k]; } s.tanh() }) }
    /// How much one gets of something wild in one go: the rarer it is, the longer one searches; the more there is and the better what one uses fits, the more.
    pub fn takes(&self, a: Option<&V>, w: &Wild, season: u32) -> f32 {
        let fit = a.map_or(0.0, |a| { let mut s = 0.0; for k in 0..K { s += self.grip[w.kind][k] * a[k]; } s.max(0.0) });
        let hard = if season % SEASONS == 3 { 0.4 } else { 1.0 };
        (2.4 * hard * (w.stock / w.room).min(1.5) * (1.0 + fit)).min(w.stock * 0.2).max(0.0)
    }
    pub fn good_ground(&self, g: &V) -> f32 { line(&self.soil, g) }
    /// How much grows on ground like this, everywhere alike: poor ground little, good ground up to four times the usual. Between them it goes
    /// steeply, so a little work on a large ground hardly shows, and much work shows a lot.
    pub fn rich(&self, g: &V) -> f32 { 0.4 + 3.6 / (1.0 + (-3.0 * (self.good_ground(g) - 0.5)).exp()) }
    /// How good a year is for everything that grows; bad ones come in twos and threes.
    pub fn year(&self, y: u32, life: u64) -> f32 { let _ = life; (0.3 * (fixed_bell(self.seed, y as u64, 77) + fixed_bell(self.seed, y as u64 + 1, 77))).exp().min(1.6) }
    pub fn season(&self, p: &mut Place, now: u32) {
        let s = (now % SEASONS) as usize;
        let year = self.year(now / SEASONS, 0);
        let rich = self.rich(&p.ground);
        for w in &mut p.wild {
            let room = w.room * rich;
            let part = (w.stock / room).max(0.01);
            w.stock = (w.stock + 0.45 * self.grows[w.kind][s] * year * room * part * (1.0 - part)).max(0.01 * w.room);
        }
        for k in 0..K { p.ground[k] += 0.01 * (p.was[k] - p.ground[k]); }
        for t in &mut p.lying { self.rot(t); }
        p.lying.retain(|t| t.much > 0.05);
        while p.lying.len() > LIE { p.lying.remove(0); }
    }
    /// What can be eaten rots; what can't, wears away slowly.
    pub fn rot(&self, t: &mut Thing) { let d = self.does(&t.v); t.much *= if d[FEEDS] > 0.0 { 1.0 - d[ROTS] } else { 0.99 }; }
}
