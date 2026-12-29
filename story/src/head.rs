//! The head. It remembers moments: what one did, how it looked, and what came of it. It knows nothing about nature; a moment is a row of numbers between about -1 and 1.
use crate::given::*;
use earth::luck::Luck;

pub const K: usize = 48;
#[derive(Clone, Copy, Debug)]
#[repr(align(16))]
pub struct Key(pub [i8; K]);
/// A key is kept in steps of one eightieth, which is finer than anything anybody can tell apart, and takes little room.
const STEP: f32 = 80.0;
impl Key { pub const NOTHING: Key = Key([0; K]); pub fn of(x: &[f32; K]) -> Key { let mut k = [0; K]; for (a, b) in k.iter_mut().zip(x) { *a = (b * STEP).round().clamp(-127.0, 127.0) as i8; } Key(k) } pub fn at(&self, k: usize) -> f32 { self.0[k] as f32 / STEP } }
/// The five deeds.
pub const GO: usize = 0;
pub const TAKE: usize = 1;
pub const PUT: usize = 2;
pub const PRESS: usize = 3;
pub const SAY: usize = 4;

/// One kind of moment. `looked`: what one felt beforehand would come at once; `more`: how much better or worse everything was that came of it; `at_once`, `then`, `next`: what came at once, after how long one went on with it, and with which deed.
/// `from`: who told me, as long as I haven't found out.
#[derive(Clone)]
pub struct Moment { pub key: Key, pub looked: f32, pub more: f32, pub at_once: f32, pub then: f32, pub times: f32, pub next: Option<(u8, u8)>, pub from: u32,
    /// how much what came differed from time to time (squared)
    pub spread: f32 }
#[derive(Clone, Default)]
pub struct Head { pub of: [Vec<Moment>; 5] }
/// What comes to mind: how much better or worse than it looks, how often one has met the like, and the most alike moment.
#[derive(Clone, Copy)]
pub struct Recall { pub more: f32, pub times: f32, pub best: Option<(usize, f32, f32)> }
/// How a deed ended, for learning from it.
pub struct Lesson<'a> { pub verb: usize, pub key: &'a Key, pub looked: f32, pub came: f32, pub at_once: f32, pub next: Option<(usize, &'a Key, f32)> }

#[inline]
fn unlike(a: &Key, b: &Key) -> f32 { let mut s = 0i32; for k in 0..K { let d = a.0[k] as i16 - b.0[k] as i16; s += d as i32 * d as i32; } s as f32 / (STEP * STEP) }
#[inline]
fn alike(d: f32) -> f32 { let x = (1.0 - d / ALIKE).max(0.0); x * x }

impl Head {
    pub fn recall(&self, verb: usize, key: &Key) -> Recall {
        let (mut sum, mut all, mut best) = (0.0, 0.0, None::<(usize, f32, f32)>); let mut out = 0.0;
        for (k, m) in self.of[verb].iter().enumerate() { let a = alike(unlike(key, &m.key)); if a <= 0.0 { continue; } let w = a * m.times; sum += w * m.more; all += w; out += w * m.spread; if best.is_none_or(|b| a > b.1) { best = Some((k, a, w)); } }
        if all > 0.0 { let (m, s) = (sum / all, out / all); return Recall { more: m * m * m / (m * m + s / all.powf(SETTLES)).max(1e-12), times: all, best }; }
        Recall { more: 0.0, times: 0.0, best }
    }
    fn usual_spread(&self, verb: usize) -> f32 { let (a, b) = self.of[verb].iter().fold((0.0, 1e-6), |a, m| (a.0 + m.spread, a.1 + 1.0)); a / b }
    fn like(&self, verb: usize, key: &Key) -> Option<usize> { self.recall(verb, key).best.filter(|b| b.1 >= APART).map(|b| b.0) }
    /// Something came of a deed. `counts`: how much this one time counts, one's own way of learning included. Did it show how true somebody's words were? Then who, and how true (0 to 1).
    pub fn learn(&mut self, l: &mut Luck, x: &Lesson, counts: f32, patience: f32, links: f32) -> Option<(u32, f32)> {
        if counts <= 0.0 { return None; } let more = x.came - x.looked; let (then, next) = match x.next { Some((v, k, t)) => (t, self.like(v, k).map(|j| (v as u8, j as u8))), None => (0.0, None) }; let mut found = None;
        let at = match self.like(x.verb, x.key) {
            Some(k) => { let m = &mut self.of[x.verb][k]; if m.from != NONE { found = Some((m.from, (-2.0 * (m.more - more).abs() / (m.more.abs() + more.abs() + 1e-3)).exp())); m.from = NONE; }
                m.times += counts; let a = (counts / m.times.max(counts).max(1e-6).powf(SETTLES)).min(1.0); let was = m.more; m.more += a * (more - m.more); m.spread += a * ((more - was) * (more - m.more) - m.spread); m.looked += a * (x.looked - m.looked); m.at_once += a * (x.at_once - m.at_once); if x.next.is_some() { m.then += a * (then - m.then); } if next.is_some() { m.next = next; } k }
            None => self.keep(l, x.verb, Moment { key: *x.key, looked: x.looked, more, at_once: x.at_once, then, times: counts, next, from: NONE, spread: self.usual_spread(x.verb).max(more * more) }) };
        self.think(l, (x.verb as u8, at as u8), counts, patience, links); found
    }
    /// Goes back in one's head over what usually leads here, one link after another: if this is better or worse than I thought, so is what leads to it.
    fn think(&mut self, l: &mut Luck, mut at: (u8, u8), counts: f32, patience: f32, links: f32) {
        let mut left = links; while left > 0.0 { if left < 1.0 && !l.chance(left) { return; } left -= 1.0; let to = &self.of[at.0 as usize][at.1 as usize]; let worth = to.looked + to.more; let mut last = None;
            for v in 0..5u8 { for k in 0..self.of[v as usize].len() { let m = &mut self.of[v as usize][k]; if m.next != Some(at) || (v, k as u8) == at { continue; } let would = m.at_once + 0.5f32.powf(m.then / patience) * worth - m.looked; let a = (0.5 * counts / (m.times + 0.5 * counts).max(1e-6).powf(SETTLES)).min(1.0); m.more += a * (would - m.more); last = Some((v, k as u8)); } }
            let Some(x) = last else { return }; at = x; }
    }
    /// Somebody says: this, done to that, and then this comes. It is kept like something lived, as far as one believes it.
    pub fn hears(&mut self, l: &mut Luck, verb: usize, m: &Moment, counts: f32, who: u32) {
        if counts <= 0.0 { return; } match self.like(verb, &m.key) { Some(k) => { let x = &mut self.of[verb][k]; if x.times <= counts || x.from != NONE { x.from = who; } x.times += counts; x.more += (counts / x.times.powf(SETTLES)).min(1.0) * (m.more - x.more); } None => { self.keep(l, verb, Moment { times: counts, next: None, from: who, ..m.clone() }); } }
    }
    /// Keeps a new moment. If there is no room, two alike ones become one, of a few one happens to think of.
    fn keep(&mut self, l: &mut Luck, verb: usize, m: Moment) -> usize {
        if self.of[verb].len() < KEEPS { self.of[verb].push(m); return self.of[verb].len() - 1; }
        let of = &self.of[verb]; let mut best = (f32::MAX, 0, 1); for _ in 0..6 { let a = l.below(KEEPS); for b in 0..KEEPS { if a != b { let d = unlike(&of[a].key, &of[b].key) + (of[a].more - of[b].more).abs().min(1.0) * of[a].times.min(of[b].times).min(1.0); if d < best.0 { best = (d, a, b); } } } }
        let (a, b) = (best.1, best.2); let y = self.of[verb][b].clone(); let x = &mut self.of[verb][a]; let all = (x.times + y.times).max(1e-6); let p = y.times / all; for k in 0..K { x.key.0[k] = (x.key.0[k] as f32 + p * (y.key.0[k] as f32 - x.key.0[k] as f32)).round() as i8; } x.spread += p * (y.spread - x.spread) + p * (1.0 - p) * (y.more - x.more).powi(2); x.more += p * (y.more - x.more); x.looked += p * (y.looked - x.looked); x.at_once += p * (y.at_once - x.at_once); x.then += p * (y.then - x.then); x.times = all; if x.next.is_none() { x.next = y.next; }
        self.of[verb][b] = m; let (gone, into) = ((verb as u8, b as u8), (verb as u8, a as u8)); for v in &mut self.of { for m in v { if m.next == Some(gone) { m.next = Some(into); } } } b
    }
    pub fn len(&self) -> usize { self.of.iter().map(|v| v.len()).sum() }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
}
