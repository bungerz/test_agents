//! A head. It learns how life goes on from how things stand, and what a deed changes about how things stand. It knows nothing about nature: to it, how things stand is a row of numbers, and so is a deed.
//!
//! Nobody judges over a fixed time. How the next moment will feel is learned from the next moment. Two moments are one moment and what follows from there; four are two and two; so up to nearly three years.
//! Each of these spans counts as far as what was foreseen for it has come true.
use crate::given::*;
use earth::luck::Luck;
use std::collections::VecDeque;

pub const K: usize = 48;
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(align(16))]
pub struct Key(pub [i8; K]);
/// Kept in steps of one eightieth, which is finer than anything anybody can tell apart, and takes little room.
const STEP: f32 = 80.0;
fn small(x: f32) -> i8 { (x * STEP).round().clamp(-127.0, 127.0) as i8 }
impl Key { pub const NOTHING: Key = Key([0; K]); pub fn of(x: &[f32; K]) -> Key { Key(std::array::from_fn(|k| small(x[k]))) } pub fn at(&self, k: usize) -> f32 { self.0[k] as f32 / STEP } }
pub const GO: usize = 0;
pub const TAKE: usize = 1;
pub const PUT: usize = 2;
pub const PRESS: usize = 3;

/// How things stand with somebody: so many things one senses.
pub const SENSES: usize = 19;
pub type Stand = [f32; SENSES];
/// The spans: 1, 2, 4 ... moments.
pub const SPANS: usize = 10;
/// What somebody lived: so it stood, so it stood 1, 2, 4 ... moments later, and so bad it felt in the first moment, the second, the third and fourth, the fifth to eighth ... `upto`: so many spans of it have been lived. `end`: whoever lived it died in the last of them, feeling so bad.
#[derive(Clone, Debug)]
pub struct Story { pub who: u32, pub when: i32, from: [i8; SENSES], then: [[i8; SENSES]; SPANS], pub felt: [f32; SPANS], pub upto: u8, pub end: f32 }
/// And what a deed changed: so it looked beforehand, so it stood before, and so right after.
#[derive(Clone, Debug)]
pub struct Did { pub who: u32, pub when: i32, pub deed: u8, pub key: Key, pub before: Stand, pub after: Stand }

/// How far what was foreseen has come true: 0 not at all, or no more than luck would make it look; 1 just as foreseen, or more. Foreseeing nothing out of the usual is 0.
#[derive(Clone, Default, Debug)]
pub struct True { n: f32, pp: f32, py: f32, yy: f32 }
impl True {
    fn sees(&mut self, foreseen: f32, came: f32) { for x in [&mut self.n, &mut self.pp, &mut self.py, &mut self.yy] { *x *= 1.0 - PASSES; } self.n += 1.0; self.pp += foreseen * foreseen; self.py += foreseen * came; self.yy += came * came; }
    /// `same`: so many of them tell of the same moments, and are no more than one.
    pub fn counts(&self, same: f32) -> f32 { if self.n < 3.0 || self.pp <= 1e-12 || self.py <= 0.0 { return 0.0; } let b = self.py / self.pp; let luck = (self.yy - b * self.py).max(0.0) / (self.n - 1.0) / self.pp * LUCKY * same; b.min(1.0) * (1.0 - luck / (b * b)).max(0.0) }
}
/// What somebody makes of what they remember: "is there more of this than so much? Then look here, else there", and at the end stand those cases that are like this one. What it says is their middle, and as far as there are few of them, what the next larger group says. So it never says more than what has happened, and says little where little has happened.
/// Which things it asks about is luck, tried a few times: whatever tells the cases apart best is kept, if it does so better than luck would.
#[derive(Clone, Default)]
struct Sight { asks: Vec<(u8, i8, u16)>, says: Vec<f32>, mid: [f32; SPANS] }
/// `asks`: which thing, how much, where to go on if there is more (if less: the next one). At the end the thing is ENDS, and the number says which row of `says`.
const ENDS: u8 = 255;
impl Sight {
    fn at(&self, x: &[i8]) -> usize { let mut k = 0; loop { let a = self.asks[k]; if a.0 == ENDS { return a.2 as usize; } k = if x[a.0 as usize] > a.1 { a.2 as usize } else { k + 1 }; } }
    /// `rows`: what the cases looked like, `out`: what came of each, `w` numbers a case; `many`: a group is not parted into fewer than so many.
    fn makes(l: &mut Luck, rows: &[&[i8]], out: &[f32], w: usize, many: usize, up: &dyn Fn(&[u32], &[f32]) -> Vec<f32>, ends: &dyn Fn(Vec<f32>) -> Vec<f32>) -> Sight {
        let n = rows.len(); let mut one = vec![0.0f32; w]; for k in 0..w { let (mut a, mut b) = (0.0f32, 0.0f32); for r in 0..n { a += out[r * w + k]; b += out[r * w + k].powi(2); } a /= n as f32; one[k] = 1.0 / (b / n as f32 - a * a).max(1e-9); }
        let mut s = Sight::default(); let mut who: Vec<u32> = (0..n as u32).collect(); s.parts(l, rows, out, w, many, &one, &mut who, 0, &vec![0.0; w], up, ends); s
    }
    #[allow(clippy::too_many_arguments)]
    fn parts(&mut self, l: &mut Luck, rows: &[&[i8]], out: &[f32], w: usize, many: usize, one: &[f32], who: &mut [u32], deep: usize, above: &[f32], says: &dyn Fn(&[u32], &[f32]) -> Vec<f32>, ends: &dyn Fn(Vec<f32>) -> Vec<f32>) {
        let n = who.len(); let here = says(who, above); let mut best: Option<(f32, usize, i8)> = None;
        if n >= 2 * many && deep < 12 { let mut a = vec![0.0f32; w]; let mut all = vec![0.0f32; w]; for r in who.iter() { for k in 0..w { all[k] += out[*r as usize * w + k]; } }
            for _ in 0..TRIES { let f = l.below(rows[0].len()); let (x, y) = (rows[who[l.below(n)] as usize][f], rows[who[l.below(n)] as usize][f]); if x == y { continue; } let (x, y) = (x.min(y) as i32, x.max(y) as i32); let cut = (x + l.below((y - x) as usize) as i32) as i8;
                a.fill(0.0); let mut m = 0; for r in who.iter() { if rows[*r as usize][f] > cut { m += 1; for (p, q) in a.iter_mut().zip(&out[*r as usize * w..]) { *p += q; } } } if m < many || n - m < many { continue; } let (m, o) = (m as f32, (n - m) as f32); let good: f32 = (0..w).map(|k| one[k] * (a[k] / m - (all[k] - a[k]) / o).powi(2)).sum::<f32>() * m * o / n as f32; if good > best.map_or(LUCKY * w as f32, |b| b.0) { best = Some((good, f, cut)); } } }
        let at = self.asks.len(); let Some((_, f, cut)) = best else { let v = ends(here); self.asks.push((ENDS, 0, (self.says.len() / v.len()) as u16)); self.says.extend(v); return };
        let mut m = 0; for k in 0..n { if rows[who[k] as usize][f] <= cut { who.swap(k, m); m += 1; } } self.asks.push((f as u8, cut, 0)); let (less, more) = who.split_at_mut(m); self.parts(l, rows, out, w, many, one, less, deep + 1, &here, says, ends); self.asks[at].2 = self.asks.len() as u16; self.parts(l, rows, out, w, many, one, more, deep + 1, &here, says, ends);
    }
}

/// What one knows about one sort of deed: what it does to how life goes on.
#[derive(Clone)]
struct Sort { deed: u8, sees: Vec<Sight>, new: f32, all: f32, truth: True }

#[derive(Clone)]
pub struct Head {
    sees: Vec<Sight>, new: f32, all: f32, pub truth: [True; SPANS], sorts: Vec<Sort>,
    /// what one still has in mind of one's own life, moment by moment
    lived: VecDeque<(Stand, f32)>,
    /// what one remembers of one's own life and others': all one learns from, and all one can tell
    pub stories: Vec<Story>, pub dids: Vec<Did>,
    /// how many cases something new needs before it counts; how many spans one sees; one's own luck in what one comes to look at
    looks: f32, spans: usize, l: Luck }
impl Head {
    pub fn new(looks: f32, spans: usize, luck: u64) -> Head { Head { sees: vec![], new: 0.0, all: 0.0, truth: Default::default(), sorts: vec![], lived: VecDeque::new(), stories: vec![], dids: vec![], looks: looks.max(1.0), spans: spans.min(SPANS), l: Luck(luck) } }
    /// How bad each span will be, felt moment by felt moment added up, against how it usually is.
    fn spans_from(&self, x: &[i8; SENSES]) -> [f32; SPANS] { let mut g = [0.0; SPANS]; let n = self.sees.len().max(1) as f32; for s in &self.sees { let at = s.at(x) * (SPANS + 1); for k in 0..SPANS { g[k] += s.says[at + k] / n; } } g }
    /// All of them together, each counted as far as it has come true.
    fn ahead_of(&self, x: &[i8; SENSES]) -> f32 { self.sees.iter().map(|s| s.says[s.at(x) * (SPANS + 1) + SPANS]).sum::<f32>() / self.sees.len().max(1) as f32 }
    pub fn ahead(&self, s: &Stand) -> f32 { self.ahead_of(&s.map(small)) }
    /// What a deed does to how life goes on, as far as one knows: above 0 better.
    pub fn gain(&self, deed: u8, key: &Key) -> f32 { self.sorts.iter().find(|x| x.deed == deed).map_or(0.0, |x| x.truth.counts(1.0) * x.guess(key)) }
    pub fn knows(&self, deed: u8) -> f32 { self.sorts.iter().find(|x| x.deed == deed).map_or(0.0, |x| x.truth.counts(1.0)) }

    /// Another moment lived. Returns a story out of one's own life.
    pub fn lives(&mut self, l: &mut Luck, who: u32, when: i32, s: Stand, felt: f32) -> Option<Story> { if self.lived.len() > 1 << (SPANS - 1) { self.lived.pop_front(); } self.lived.push_back((s, felt)); let most = (self.lived.len() - 1).checked_ilog2()? as usize; let k = l.below(most + 1); Some(self.tells(who, when, k + 1, 0.0)) }
    /// The last 2^(upto-1) moments as a story. With `end`, whoever lived it has just died.
    fn tells(&self, who: u32, when: i32, upto: usize, end: f32) -> Story {
        let n = self.lived.len(); let start = n - 1 - (1 << (upto - 1)); let at = |k: usize| -> [i8; SENSES] { self.lived[start + k].0.map(small) }; let mut x = Story { who, when, from: at(0), then: [[0; SENSES]; SPANS], felt: [0.0; SPANS], upto: upto as u8, end };
        for k in 0..upto { x.then[k] = at(1 << k); let from = if k == 0 { 0 } else { 1 << (k - 1) }; x.felt[k] = (from + 1..=1 << k).map(|j| self.lived[start + j].1).sum(); } x
    }
    /// How it ended, for those who saw it.
    pub fn ends(&self, l: &mut Luck, who: u32, when: i32) -> Option<Story> { let most = (self.lived.len().checked_sub(1)?).checked_ilog2()? as usize; let end = self.lived.back()?.1; Some(self.tells(who, when, l.below(most + 1) + 1, end)) }
    /// One hears it, or has lived it. What one knows already says nothing new. First: did I foresee how it went in the end? (How it began one may know from another story.) Then it is kept in mind, and something else goes.
    pub fn hears(&mut self, s: Story) {
        if self.stories.iter().any(|x| x.when == s.when && x.who == s.who) { return; }
        if !self.sees.is_empty() { let g = self.spans_from(&s.from); let last = s.upto as usize; let mut far = 0.0; for k in 0..if s.end > 0.0 { self.spans } else { last.min(self.spans) } { let by = self.usual(k) - if k > 0 { self.usual(k - 1) } else { 0.0 }; let came = if k < last { s.felt[k] } else { s.end * (1u32 << k) as f32 / 2.0 }; if k + 1 >= last { self.truth[k].sees(g[k] - far, came - by); } far = g[k]; } }
        if self.stories.len() < STORIES { self.stories.push(s); } else { let k = self.l.below(STORIES); self.stories[k] = s; } self.new += 1.0; self.all += 1.0;
        if self.stories.len() as f32 > 2.0 * self.looks && self.new * SIGHTS as f32 > self.stories.len() as f32 { self.new = 0.0; self.thinks(); }
    }
    /// Looks at everything one remembers in one new way; the oldest way of seeing it goes.
    fn thinks(&mut self) {
        let n = self.stories.len(); let spans = self.spans; let mut out = vec![f32::NAN; n * SPANS]; let none = Sight::default(); let old = !self.sees.is_empty(); let by = if old { &self.sees[self.l.below(self.sees.len())] } else { &none }; let mut mid = [(0.0f32, 0.0f32); SPANS];
        // the first moment as it felt; from then on, the first half and what follows from where it led
        for (r, s) in self.stories.iter().enumerate() { let last = s.upto as usize; let dead = s.end > 0.0; let mut half = 0.0; for k in 0..if dead { spans } else { last.min(spans) } {
                let y = if k == 0 { s.felt[0] } else if dead && k >= last { half + s.end * (1u32 << k) as f32 / 2.0 } else if old { half + by.says[by.at(&s.then[k - 1]) * (SPANS + 1) + k - 1] + by.mid[k - 1] } else { f32::NAN };
                half += if k < last { s.felt[k] } else { s.end * (1u32 << k) as f32 / 2.0 }; if y.is_finite() { out[r * SPANS + k] = y; mid[k].0 += y; mid[k].1 += 1.0; } } }
        // what one can't say of a story counts as usual; against the usual everything is seen
        let mid = mid.map(|m| if m.1 > 0.0 { m.0 / m.1 } else { 0.0 }); for r in out.chunks_exact_mut(SPANS) { for (x, m) in r.iter_mut().zip(&mid) { *x = if x.is_finite() { *x - m } else { f32::NAN }; } }
        let known: Vec<bool> = out.iter().map(|x| x.is_finite()).collect(); for x in &mut out { if !x.is_finite() { *x = 0.0; } }
        let looks = self.looks; let truth = self.far(); let rows: Vec<&[i8]> = self.stories.iter().map(|s| &s.from[..]).collect(); let mut l = self.l.clone();
        let mut s = Sight::makes(&mut l, &rows, &out, SPANS, looks as usize, &|who, up| (0..SPANS).map(|k| { let (mut a, mut m) = (looks * up[k], looks); for r in who { let at = *r as usize * SPANS + k; if known[at] { a += out[at]; m += 1.0; } } a / m }).collect(), &|mut v| { let all: f32 = (0..SPANS).map(|k| truth[k] * (v[k] - if k > 0 { v[k - 1] } else { 0.0 })).sum(); v.push(all); v });
        self.l = l; s.mid = mid; if self.sees.len() >= SIGHTS { self.sees.remove(0); } self.sees.push(s);
    }
    /// How bad a span usually is.
    fn usual(&self, k: usize) -> f32 { self.sees.iter().map(|s| s.mid[k]).sum::<f32>() / self.sees.len().max(1) as f32 }
    /// One did it, or hears what came of it. Of what one remembers of deeds, one of the sort one remembers most of goes.
    pub fn learns(&mut self, d: Did) {
        if self.dids.iter().any(|x| x.when == d.when && x.who == d.who) { return; }
        let y = self.ahead(&d.before) - self.ahead(&d.after); let at = self.sorts.iter().position(|s| s.deed == d.deed).unwrap_or_else(|| { self.sorts.push(Sort { deed: d.deed, sees: vec![], new: 0.0, all: 0.0, truth: True::default() }); self.sorts.len() - 1 }); let deed = d.deed; let s = &mut self.sorts[at]; if !s.sees.is_empty() { let g = s.guess(&d.key); s.truth.sees(g, y); }
        s.new += 1.0; if self.dids.len() < STORIES { self.dids.push(d); s.all += 1.0; } else { let most = (0..self.sorts.len()).max_by(|a, b| self.sorts[*a].all.total_cmp(&self.sorts[*b].all)).unwrap(); let goes = self.sorts[most].deed; let k = loop { let k = self.l.below(STORIES); if self.dids[k].deed == goes { break k; } }; self.sorts[most].all -= 1.0; self.sorts[at].all += 1.0; self.dids[k] = d; }
        let looks = self.looks; let s = &self.sorts[at]; if s.all < 2.0 * looks || s.new * (SIGHTS as f32) < s.all || self.sees.is_empty() { return; }
        let of: Vec<&Did> = self.dids.iter().filter(|x| x.deed == deed).collect(); let rows: Vec<&[i8]> = of.iter().map(|x| &x.key.0[..]).collect(); let by = &self.sees[self.l.below(self.sees.len())]; let ahead = |s: &Stand| by.says[by.at(&s.map(small)) * (SPANS + 1) + SPANS]; let out: Vec<f32> = of.iter().map(|x| ahead(&x.before) - ahead(&x.after)).collect(); let mut l = self.l.clone();
        let v = Sight::makes(&mut l, &rows, &out, 1, looks as usize, &|who, up| vec![(who.iter().map(|r| out[*r as usize]).sum::<f32>() + looks * up[0]) / (who.len() as f32 + looks)], &|v| v); self.l = l; let s = &mut self.sorts[at]; s.new = 0.0; if s.sees.len() >= SIGHTS { s.sees.remove(0); } s.sees.push(v);
    }
    pub fn far(&self) -> [f32; SPANS] { std::array::from_fn(|k| self.truth[k].counts(((1u32 << k) as f32 / 2.0 / SPANS as f32).max(1.0))) }
}
impl Sort { fn guess(&self, key: &Key) -> f32 { self.sees.iter().map(|s| s.says[s.at(&key.0)]).sum::<f32>() / self.sees.len().max(1) as f32 } }
