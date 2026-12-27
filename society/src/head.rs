//! The one way to learn, for everything. Foretell what comes of a deed and how life goes on from it, see what comes, correct what was wrong.
//! What still surprises is held against what is remembered: two things one notices, joined in a way drawn by luck. What would have told
//! moments left out better than before becomes an idea, and is from then on one more thing one notices. Nothing in here knows what any
//! of the things noticed is, also not that some of them are about other people.
use crate::given::*;
use crate::luck::Luck;
use crate::nature::K;

/// What is noticed of a moment. First how one stands (and how one would stand after the deed), then what belongs to the deed.
pub const S: usize = 45;
pub const D: usize = S + IDEAS;
pub const FED: usize = 1; pub const HEALTH: usize = 2; pub const PAIN: usize = 3;
/// what one has: how much there is to eat, how much of it lasts, and what warms, heals, hurts, pleases most
pub const FOOD: usize = 4; pub const LASTS: usize = 5; pub const BEST: usize = 6;
pub const KIDS: usize = 10; pub const SUN: usize = 11; pub const CROWD: usize = 13; pub const MOOD: usize = 14; pub const WINTER: usize = 15; pub const STOCK: usize = 16; pub const AGE: usize = 17;
/// what is in the hand, what it is used on, and how much of that there is
pub const A: usize = 18; pub const B: usize = 23; pub const BM: usize = 28;
/// what one foresees to come of it, how much of that, and how much better one could then do what one does now
pub const C: usize = 29; pub const CM: usize = 34; pub const HOPE: usize = 35;
/// whoever it is about: 8 numbers. And how many are about to do the same
pub const ABOUT: usize = 36; pub const SAME: usize = 44;
pub const DEEDS: usize = 8;
pub const WILD: usize = 0;
pub const WORK: usize = 1;
pub const GROUND: usize = 2;

pub type Seen = [f32; S];
type All = [f32; D];

/// A moment somebody lived. `who` and `when` are for looking at from outside only: nobody in the world can see them.
#[derive(Clone)]
pub struct Moment { pub kind: u8, pub x: Seen, pub came: [f32; K], pub much: f32, pub life: f32, pub who: u32, pub when: u32, pub strange: f32 }
impl Moment {
    pub fn blurred(&self, by: f32, l: &mut Luck) -> Moment {
        let mut m = self.clone();
        for v in &mut m.x[1..] { if *v != 0.0 { *v += by * l.bell(); } }
        for v in &mut m.came { if *v != 0.0 { *v += by * l.bell(); } }
        m.much += by * l.bell(); m.life *= 1.0 + by * l.bell(); m
    }
}
/// Two things one notices, joined: a weighing of both and of their product, bent around some point. `deep`, `when`: only to look at from outside.
#[derive(Clone, Copy, Debug)]
pub struct Idea { pub u: u8, pub v: u8, w: [f32; 4], pub deep: u8, pub when: u32 }
impl Idea { #[inline] fn say(&self, x: &All) -> f32 { let (a, b) = (x[self.u as usize], x[self.v as usize]); bent(self.w[0] * a + self.w[1] * b + self.w[2] * a * b + self.w[3]) } }
#[inline]
fn bent(t: f32) -> f32 { t / (1.0 + t.abs()) }
#[inline]
pub fn dot(a: &All, b: &All) -> f32 { let mut s = [0.0f32; 16]; for (x, y) in a.chunks_exact(16).zip(b.chunks_exact(16)) { for i in 0..16 { s[i] += x[i] * y[i]; } } s.iter().sum() }
const _: () = assert!(D % 16 == 0);

/// Weighing up by least squares, corrected on the spot.
#[derive(Clone)]
pub struct Weigh<const O: usize> { w: [All; O], doubt: [All; D], /// how open a newcomer is
    open: f32, /// how far off one usually is
    pub off: [f32; O], seen: f32 }
impl<const O: usize> Weigh<O> {
    fn new(open: f32) -> Self { let mut p = [[0.0; D]; D]; for i in 0..D { p[i][i] = open / D as f32; } Weigh { w: [[0.0; D]; O], doubt: p, open, off: [1.0; O], seen: 1.0 } }
    #[inline]
    pub fn say(&self, x: &All) -> [f32; O] { std::array::from_fn(|o| dot(&self.w[o], x)) }
    pub fn unsure(&self, x: &All) -> f32 { let mut s = 0.0; for i in 0..D { if x[i] != 0.0 { s += x[i] * dot(&self.doubt[i], x); } } s.max(0.0).sqrt() }
    /// `sure`: how exactly this was seen; `back`: so many moments until it counts half
    fn learn(&mut self, x: &All, y: &[f32; O], sure: f32, back: f32) {
        let keep = 1.0 - 0.7 / back;
        let mut px: All = [0.0; D];
        for i in 0..D { let xi = x[i]; if xi != 0.0 { let r = &self.doubt[i]; for j in 0..D { px[j] += xi * r[j]; } } }
        let own = dot(&px, x);
        // rounding of the computer can spoil the doubts in the long run (nobody can be less than sure): then doubt anew, keep what one thinks
        if !(own >= 0.0 && own.is_finite()) { self.doubt = [[0.0; D]; D]; for i in 0..D { self.doubt[i][i] = 0.1 * self.open / D as f32; } if !self.w.iter().flatten().all(|v| v.is_finite()) { self.w = [[0.0; D]; O]; } return; }
        let d = keep / sure + own;
        self.seen = (self.seen + 1.0).min(back);
        for o in 0..O { let miss = y[o] - dot(&self.w[o], x); let was = self.off[o] * self.off[o]; self.off[o] = (was + (miss * miss - was) / self.seen.min(300.0)).max(1e-6).sqrt(); let e = miss / d; for j in 0..D { self.w[o][j] += e * px[j]; } }
        let mut open = 0.0;
        let (by, more) = (1.0 / d, 1.0 / keep);      // in this order it stays the same both ways round
        for i in 0..D { let k = px[i]; let r = &mut self.doubt[i]; for j in 0..D { r[j] = (r[j] - k * px[j] * by) * more; } open += r[i]; }
        if open > self.open { let f = self.open / open; for r in &mut self.doubt { for v in r { *v *= f; } } }       // nobody gets more unsure than a newcomer
    }
    /// Slot k now holds something else: nothing is known about it.
    fn clear(&mut self, k: usize) { for o in 0..O { self.w[o][k] = 0.0; } for i in 0..D { self.doubt[i][k] = 0.0; self.doubt[k][i] = 0.0; } self.doubt[k][k] = self.open / D as f32; }
    /// With a new idea in the head everything remembered is weighed up once more, starting from what one thought before.
    fn again(&mut self, xs: &[All], ys: &[[f32; O]], sure: f32) {
        let mut a = [[0.0f32; D]; D]; for i in 0..D { a[i][i] = D as f32 / self.open; }
        let mut r = vec![[0.0f32; D]; O];
        for (x, y) in xs.iter().zip(ys) {
            for i in 0..D { if x[i] != 0.0 { let c = sure * x[i]; let row = &mut a[i]; for j in 0..D { row[j] += c * x[j]; } } }
            for o in 0..O { let e = sure * (y[o] - dot(&self.w[o], x)); for j in 0..D { r[o][j] += e * x[j]; } }
        }
        if !turned(&mut a) { return; }
        for o in 0..O { for i in 0..D { self.w[o][i] += dot(&a[i], &r[o]); } }
        self.doubt = a;
    }
}
const PRIOR: f32 = OPEN / D as f32;
/// The inverse of a positive matrix, in place.
fn turned(a: &mut [All; D]) -> bool {
    let mut l = [[0.0f64; D]; D];
    for i in 0..D { for j in 0..=i { let mut s = a[i][j] as f64; for k in 0..j { s -= l[i][k] * l[j][k]; } if i == j { if s <= 1e-12 { return false; } l[i][i] = s.sqrt(); } else { l[i][j] = s / l[j][j]; } } }
    let mut m = [[0.0f64; D]; D];           // the inverse of l
    for j in 0..D { m[j][j] = 1.0 / l[j][j]; for i in j + 1..D { let mut s = 0.0; for k in j..i { s -= l[i][k] * m[k][j]; } m[i][j] = s / l[i][i]; } }
    for i in 0..D { for j in 0..=i { let mut s = 0.0; for k in i..D { s += m[k][i] * m[k][j]; } a[i][j] = s as f32; a[j][i] = s as f32; } }
    true
}

#[derive(Clone)]
pub struct Head {
    pub ideas: [Option<Idea>; IDEAS], order: Vec<u8>,
    /// how much one gets; what a thing becomes; how life goes on from how one stands;
    pub gets: Weigh<1>, pub becomes: Weigh<K>, /// and what such a deed adds to that
    pub goes: Weigh<1>, pub life: [Weigh<1>; DEEDS],
    pub held: [Vec<Moment>; DEEDS],
}
/// so exactly one sees what comes of one's own deeds, and how noisy life is
const OWN: f32 = 100.0;
/// so many joinings are tried in one sitting, and of the best so many are varied
const TRIES: usize = 128;
const TOP: usize = 4;
const VARIED: usize = 12;
/// so many remembered moments one holds an idea against at a time
const AT_ONCE: usize = 96;

impl Head {
    pub fn new() -> Box<Head> { Box::new(Head { ideas: [None; IDEAS], order: vec![], gets: Weigh::new(OPEN), becomes: Weigh::new(OPEN), goes: Weigh::new(OPEN), life: std::array::from_fn(|_| Weigh::new(ADDS)), held: Default::default() }) }
    /// Everything noticed, and what one's ideas say about it.
    #[inline]
    pub fn all(&self, x: &Seen) -> All { let mut a = [0.0; D]; a[..S].copy_from_slice(x); for &k in &self.order { a[S + k as usize] = self.ideas[k as usize].as_ref().unwrap().say(&a); } a }
    /// The same before one has foreseen anything.
    #[inline]
    pub fn before(&self, x: &Seen) -> All { let mut y = *x; y[FOOD..KIDS].fill(0.0); y[C..=HOPE].fill(0.0); self.all(&y) }

    /// Only how one would then stand, whatever one did.
    #[inline]
    pub fn stand(&self, x: &Seen) -> All { let mut y = *x; y[A..HOPE].fill(0.0); y[ABOUT..].fill(0.0); self.all(&y) }

    /// See what came of it.
    pub fn see(&mut self, m: &Moment, sure: f32) {
        let k = m.kind as usize;
        if k == WILD { let a = self.before(&m.x); self.gets.learn(&a, &[m.much], sure, 1e6); }
        if k == WORK || k == GROUND { let a = self.before(&m.x); self.becomes.learn(&a, &m.came, sure, 1e6); }
    }
    /// See how life went on. Gives how surprising that was, against how far off one usually is.
    pub fn lived(&mut self, m: &mut Moment, sure: f32, l: &mut Luck) -> f32 {
        let q = self.stand(&m.x); let a = self.all(&m.x); let goes = self.goes.say(&q)[0]; let w = &mut self.life[m.kind as usize];
        let miss = m.life - goes - w.say(&a)[0]; let strange = miss / w.off[0].max(0.1);
        w.learn(&a, &[m.life - goes], sure, BACK); self.goes.learn(&q, &[m.life], sure, BACK);
        m.strange = strange.abs();
        // remembered is what surprised, rather than what was as always
        let h = &mut self.held[m.kind as usize];
        if h.len() < HELD { h.push(m.clone()); } else { let (i, j) = (l.below(HELD), l.below(HELD)); let i = if h[i].strange < h[j].strange { i } else { j }; h[i] = m.clone(); }
        strange
    }
    pub fn own() -> f32 { OWN }
    pub fn life_after(&self, x: &Seen, kind: usize) -> f32 { self.goes.say(&self.stand(x))[0] + self.life[kind].say(&self.all(x))[0] }

    /// Sit and think: is there anything that would have told what surprised me? Gives true if an idea came of it.
    pub fn think(&mut self, now: u32, l: &mut Luck) -> bool {
        let of: Vec<usize> = (0..DEEDS).filter(|&k| self.held[k].len() >= 24).collect();
        if of.is_empty() { return false; }
        // about one kind of deed, or about life
        let k = if l.chance(1.0 / (1 + of.len()) as f32) { DEEDS } else { of[l.below(of.len())] };
        let things = (k == WILD || k == WORK || k == GROUND) && l.chance(0.5);
        let mut pick: Vec<(usize, usize)> = if k == DEEDS { of.iter().flat_map(|&k| (0..self.held[k].len()).map(move |i| (k, i))).collect() } else { (0..self.held[k].len()).map(|i| (k, i)).collect() }; l.mixup(&mut pick); pick.truncate(AT_ONCE);
        let n = pick.len();
        let pick: Vec<&Moment> = pick.iter().map(|&(k, i)| &self.held[k][i]).collect();
        let look = |h: &Head, m: &Moment| if things { h.before(&m.x) } else if k == DEEDS { h.stand(&m.x) } else { h.all(&m.x) };
        let xs: Vec<All> = pick.iter().map(|m| look(self, m)).collect();
        let life = |h: &Head, m: &Moment| if k == DEEDS { m.life } else { m.life - h.goes.say(&h.stand(&m.x))[0] };
        let outs = if !things || k == WILD { 1 } else { K };
        let clear = 1.0 / (1.0 / OWN + SEEN * SEEN);
        let mut ys = vec![vec![0.0f32; n]; outs];
        for (r, m) in pick.iter().enumerate() { for o in 0..outs { ys[o][r] = if !things { life(self, m) } else if k == WILD { m.much } else { m.came[o] }; } }
        let mut var = 0.0; for y in &mut ys { let mean = y.iter().sum::<f32>() / n as f32; for v in y.iter_mut() { *v -= mean; var += *v * *v / (n * outs) as f32; } }
        // how much of it one couldn't tell so far: that may be chance, so an idea has to do better than chance would
        let far: f32 = match (things, k) { (false, DEEDS) => self.goes.off[0].powi(2), (false, _) => self.life[k].off[0].powi(2), (_, WILD) => self.gets.off[0].powi(2), _ => self.becomes.off.iter().map(|o| o * o).sum::<f32>() / K as f32 };
        if var < 1e-5 { return false; } let noise = (far / var).clamp(0.02, 1.0); for y in &mut ys { for v in y.iter_mut() { *v /= var.sqrt(); } }
        // as if each moment had not been lived: how far off would I have been?
        let mut a = vec![0.0f32; n * n];
        for i in 0..n { for j in 0..=i { let v = PRIOR * dot(&xs[i], &xs[j]) + if i == j { noise } else { 0.0 }; a[i * n + j] = v; a[j * n + i] = v; } }
        if !turned_any(&mut a, n) { return false; }
        let al: Vec<Vec<f32>> = ys.iter().map(|y| (0..n).map(|i| dot_any(&a[i * n..(i + 1) * n], y)).collect()).collect();
        let dia: Vec<f32> = (0..n).map(|i| a[i * n + i]).collect();
        let base: f32 = al.iter().map(|q| q.iter().zip(&dia).map(|(x, d)| (x / d) * (x / d)).sum::<f32>()).sum();
        if base < 1e-3 * n as f32 { return false; }        // nothing surprises
        // only what is not always the same can be joined
        let live: Vec<usize> = (1..D).filter(|&f| { if f >= S && self.ideas[f - S].is_none() { return false; } let m = xs.iter().map(|x| x[f]).sum::<f32>() / n as f32; xs.iter().map(|x| (x[f] - m) * (x[f] - m)).sum::<f32>() > 1e-3 * n as f32 }).collect();
        if live.len() < 2 { return false; }
        let mut z = vec![0.0f32; n]; let mut p = vec![0.0f32; n];
        let mut told = |id: &Idea| -> f32 {
            for (z, x) in z.iter_mut().zip(&xs) { *z = id.say(x); }
            for i in 0..n { p[i] = dot_any(&a[i * n..(i + 1) * n], &z); }
            let den = 1.0 / PRIOR + dot_any(&z, &p); let mut s = 0.0;
            for q in &al { let b = dot_any(&z, q) / den; for i in 0..n { let e = (q[i] - p[i] * b) / (dia[i] - p[i] * p[i] / den).max(1e-6); s += e * e; } }
            s
        };
        let mut tried = 0; let mut best: Vec<(f32, Idea)> = vec![];
        let put = |id: Idea, s: f32, best: &mut Vec<(f32, Idea)>| { if s.is_finite() { let at = best.partition_point(|b| b.0 < s); if at < TOP { best.insert(at, (s, id)); best.truncate(TOP); } } };
        for _ in 0..TRIES {
            let (u, v) = (live[l.below(live.len())], live[l.below(live.len())]);
            let mut w = [0.0f32; 4]; for q in 0..3 { if l.chance(0.6) { w[q] = l.bell(); } } if w == [0.0; 4] { w[0] = 1.0; }
            let t: Vec<f32> = xs.iter().map(|x| w[0] * x[u] + w[1] * x[v] + w[2] * x[u] * x[v]).collect();
            let m = t.iter().sum::<f32>() / n as f32; let sd = (t.iter().map(|x| (x - m) * (x - m)).sum::<f32>() / n as f32).sqrt(); if sd < 1e-3 { continue; }
            let sharp = (2.5 * l.unit() - 0.5).exp() / sd; let at = t[l.below(n)];
            let id = Idea { u: u as u8, v: v as u8, w: [w[0] * sharp, w[1] * sharp, w[2] * sharp, -at * sharp], deep: 1 + self.deep(u).max(self.deep(v)), when: now };
            tried += 1; let s = told(&id); put(id, s, &mut best);
        }
        for by in [0.3f32, 0.1] { for (_, id) in best.clone() { for _ in 0..VARIED { let mut c = id; let size = (c.w[0] * c.w[0] + c.w[1] * c.w[1] + c.w[2] * c.w[2]).sqrt(); for q in 0..4 { c.w[q] += by * size * l.bell(); } tried += 1; let s = told(&c); put(c, s, &mut best); } } }
        let Some(&(s, id)) = best.first() else { return false };
        // among so many tries something always fits by luck. It has to fit better than that
        if 0.5 * n as f32 * (base / s.max(1e-12)).ln() < (tried as f32).ln() + 1.0 { return false; }
        let slot = match self.ideas.iter().position(|i| i.is_none()) { Some(s) => s, None => { let used = |k: usize| id.u as usize == S + k || id.v as usize == S + k || self.ideas.iter().flatten().any(|i| i.u as usize == S + k || i.v as usize == S + k); let Some(k) = (0..IDEAS).filter(|&k| !used(k)).min_by(|&x, &y| self.good(x).total_cmp(&self.good(y))) else { return false }; k } };
        if self.ideas[slot].is_some() { self.order.retain(|&o| o as usize != slot); }
        self.ideas[slot] = Some(id); self.order.push(slot as u8);
        self.gets.clear(S + slot); self.becomes.clear(S + slot); self.goes.clear(S + slot); for w in &mut self.life { w.clear(S + slot); }
        if things { let ks: &[usize] = if k == WILD { &[WILD] } else { &[WORK, GROUND] }; let ms: Vec<&Moment> = ks.iter().flat_map(|&k| &self.held[k]).collect(); let xs: Vec<All> = ms.iter().map(|m| self.before(&m.x)).collect();
            if k == WILD { let y: Vec<[f32; 1]> = ms.iter().map(|m| [m.much]).collect(); self.gets.again(&xs, &y, clear); } else { let y: Vec<[f32; K]> = ms.iter().map(|m| m.came).collect(); self.becomes.again(&xs, &y, clear); }
        } else { let ms: Vec<&Moment> = if k == DEEDS { self.held.iter().flatten().collect() } else { self.held[k].iter().collect() }; let xs: Vec<All> = ms.iter().map(|m| look(self, m)).collect(); let y: Vec<[f32; 1]> = ms.iter().map(|m| [life(self, m)]).collect(); if k == DEEDS { self.goes.again(&xs, &y, 1.0) } else { self.life[k].again(&xs, &y, 1.0) } }
        true
    }
    fn deep(&self, f: usize) -> u8 { if f < S { 0 } else { self.ideas[f - S].map_or(0, |i| i.deep) } }
    /// How much an idea changes what one foretells anywhere, against how far off one is there.
    fn good(&self, k: usize) -> f32 {
        let f = S + k; let mut g = (self.gets.w[0][f] / self.gets.off[0].max(0.03)).powi(2) + (0..K).map(|o| (self.becomes.w[o][f] / self.becomes.off[o].max(0.03)).powi(2)).sum::<f32>();
        for w in self.life.iter().chain([&self.goes]) { g += (w.w[0][f] / w.off[0].max(0.1)).powi(2); } g
    }
    /// A childhood: the moments somebody else remembers, seen blurred, one after the other. Every idea has to be found again.
    pub fn child(of: &Head, now: u32, l: &mut Luck) -> Box<Head> {
        let mut h = Head::new();
        let mut m: Vec<&Moment> = of.held.iter().flatten().collect(); l.mixup(&mut m);
        let each = m.len() / 20 + 1;
        for (i, m) in m.iter().enumerate() { let mut m = m.blurred(SEEN, l); h.see(&m, sure(SEEN)); h.lived(&mut m, 1.0, l); if i % each == each - 1 { h.think(now, l); } }
        h
    }
}
/// How much something counts that was seen so blurred.
pub fn sure(by: f32) -> f32 { 1.0 / (1.0 / OWN + by * by) }
fn dot_any(a: &[f32], b: &[f32]) -> f32 { let mut s = [0.0f32; 16]; let (x, y) = (a.chunks_exact(16), b.chunks_exact(16)); let t: f32 = x.remainder().iter().zip(y.remainder()).map(|(p, q)| p * q).sum(); for (x, y) in x.zip(y) { for i in 0..16 { s[i] += x[i] * y[i]; } } t + s.iter().sum::<f32>() }
fn turned_any(a: &mut [f32], n: usize) -> bool {
    let mut l = vec![0.0f32; n * n];        // rows of the lower triangle
    for i in 0..n { for j in 0..=i { let s = a[i * n + j] - dot_any(&l[i * n..i * n + j], &l[j * n..j * n + j]); if i == j { if s <= 1e-7 { return false; } l[i * n + i] = s.sqrt(); } else { l[i * n + j] = s / l[j * n + j]; } } }
    let mut m = vec![0.0f32; n * n];        // columns of its inverse, as rows
    for j in 0..n { m[j * n + j] = 1.0 / l[j * n + j]; for i in j + 1..n { let s = -dot_any(&l[i * n + j..i * n + i], &m[j * n + j..j * n + i]); m[j * n + i] = s / l[i * n + i]; } }
    for i in 0..n { for j in 0..=i { let s = dot_any(&m[i * n + i..(i + 1) * n], &m[j * n + i..(j + 1) * n]); a[i * n + j] = s; a[j * n + i] = s; } }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world(x: &Seen, kind: usize) -> f32 { match kind { 0 => 0.5 * x[19], 1 => 0.5 * x[19] + if x[18] > x[24] { 0.8 } else { 0.0 }, _ => 0.0 } }
    fn some(l: &mut Luck) -> Seen { let mut x = [0.0; S]; x[0] = 1.0; for v in &mut x[1..4] { *v = 0.7 * l.bell(); } for v in &mut x[10..29] { *v = 0.7 * l.bell(); } x }
    /// how much of what comes is foretold after so many moments
    fn told(kind: usize, n: usize, noise: f32, seed: u64) -> f32 {
        let mut l = Luck(seed); let mut h = Head::new();
        for i in 0..n { let x = some(&mut l); let y = world(&x, kind) + noise * l.bell(); let mut m = Moment { kind: WILD as u8, x, came: [0.0; K], much: y, life: y, who: 0, when: 0, strange: 0.0 }; h.see(&m, OWN); h.lived(&mut m, 1.0, &mut l); if i % 6 == 5 { h.think(0, &mut l); } }
        let (mut e, mut v) = (0.0, 0.0);
        for _ in 0..400 { let x = some(&mut l); let y = world(&x, kind); let p = h.gets.say(&h.before(&x))[0]; e += (y - p) * (y - p); v += (y - 0.4 * (kind == 1) as u8 as f32).powi(2); }
        1.0 - e / v
    }
    #[test]
    fn a_plain_law_is_found() { assert!(told(0, 150, 0.0, 1) > 0.95); }
    #[test]
    fn two_things_that_must_come_together_are_found() { let t = told(1, 400, 0.0, 2); assert!(t > 0.8, "{t}"); }
    #[test]
    fn what_is_not_there_is_not_found() {
        let mut l = Luck(5); let mut h = Head::new(); let mut had = 0;
        for i in 0..400 { let x = some(&mut l); let y = l.bell(); let mut m = Moment { kind: WILD as u8, x, came: [0.0; K], much: y, life: y, who: 0, when: 0, strange: 0.0 }; h.see(&m, 1.0); h.lived(&mut m, 1.0, &mut l); if i % 6 == 5 { had += h.think(0, &mut l) as u8; } }
        let mut far = 0.0; for _ in 0..200 { far += h.life_after(&some(&mut l), WILD).powi(2) / 200.0; }
        assert!(had <= 8, "{had} ideas about nothing"); assert!(far < 0.4, "{far}");
    }
    #[test]
    fn turning_a_matrix_works() { let mut l = Luck(3); let n = 40; let mut a = vec![0.0; n * n]; let b: Vec<f32> = (0..n * n).map(|_| l.bell()).collect(); for i in 0..n { for j in 0..n { a[i * n + j] = dot_any(&b[i * n..(i + 1) * n], &b[j * n..(j + 1) * n]) / n as f32 + if i == j { 0.5 } else { 0.0 }; } } let c = a.clone(); assert!(turned_any(&mut a, n)); for i in 0..n { for j in 0..n { let s: f32 = (0..n).map(|k| c[i * n + k] * a[k * n + j]).sum(); assert!((s - (i == j) as u8 as f32).abs() < 1e-2); } } }
}
