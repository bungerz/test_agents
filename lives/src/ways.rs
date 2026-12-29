//! Ways. A way is: in a moment like this, I do that, or I leave it, although my feelings alone would have it otherwise. It says nothing about why. This part knows nothing about nature; a moment is a row of numbers between about -1 and 1.
use crate::given::*;
use earth::luck::Luck;

pub const K: usize = 48;
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(align(16))]
pub struct Key(pub [i8; K]);
/// A key is kept in steps of one eightieth, which is finer than anything anybody can tell apart, and takes little room.
const STEP: f32 = 80.0;
impl Key { pub const NOTHING: Key = Key([0; K]); pub fn of(x: &[f32; K]) -> Key { let mut k = [0; K]; for (a, b) in k.iter_mut().zip(x) { *a = (b * STEP).round().clamp(-127.0, 127.0) as i8; } Key(k) } pub fn at(&self, k: usize) -> f32 { self.0[k] as f32 / STEP } }
pub const GO: usize = 0;
pub const TAKE: usize = 1;
pub const PUT: usize = 2;
pub const PRESS: usize = 3;
pub const SAY: usize = 4;

/// `deed`: which of the five, and to what sort of thing. `looks_at`: which parts of the moment count for it (-1) and which don't (0); `wide`: how unlike the moment may be.
/// `force`: how strongly it draws (above 0) or holds back (below), as a feeling; `firm`: how far one holds on to it, 0 to 1. `first`: who had it first, and the how manieth way of the world it is; `from`: from whom I have it.
#[derive(Clone, Debug)]
pub struct Way { pub deed: u8, pub key: Key, pub looks_at: [i8; K], pub wide: f32, pub force: f32, pub firm: f32, pub first: (u32, u32), pub from: u32, pub used: f32, pub said: bool,
    /// how often I went by it this month, and in a month of the last year, and the last moment in which I did; how bad the year had been when I took it up
    pub before: f32, pub lately: Key, pub then: f32,
    /// I don't know yet whether I'll stay with it. As long as there is such a one, I take up nothing else: otherwise I couldn't tell which of them it was.
    pub trial: bool,
    /// I let it be for a while, to see whether I miss it. What it cost me this month to go against what I felt.
    pub off: bool, pub costs: f32 }
impl Way {
    /// A new one, out of a single moment. What about this moment mattered is luck: from hardly anything to nearly everything.
    pub fn new(l: &mut Luck, deed: u8, key: Key, force: f32, first: (u32, u32), then: f32) -> Way {
        let much = l.unit().powi(2); let looks_at = std::array::from_fn(|_| if l.chance(much) { -1 } else { 0 }); Way { deed, key, looks_at, wide: 0.02 * 50.0f32.powf(l.unit()), force: force * 0.5 / NEW, firm: NEW, first, from: first.0, used: 0.0, said: false, before: 0.0, lately: key, then, trial: true, off: false, costs: 0.0 }
    }
    /// Whether it is part of how I live: a life shows over a year, and so does what one does.
    pub fn is_done(&self) -> bool { !self.off && self.before > 1.0 / 12.0 }
    /// How far this moment is one of those it is about, 0 to 1.
    pub fn fits(&self, key: &Key) -> f32 { let mut s = 0i32; for k in 0..K { let d = (key.0[k] as i16 - self.key.0[k] as i16) & self.looks_at[k] as i16; s += d as i32 * d as i32; } (2.0 - 2.0 * s as f32 / (STEP * STEP) / self.wide).clamp(0.0, 1.0) }
    pub fn draws(&self, key: &Key) -> f32 { if self.off { return 0.0; } 2.0 * self.firm * self.force * self.fits(key) }
}
/// How all one's ways together draw towards such a deed, and which of them most.
pub fn draw(ways: &[Way], deed: u8, key: &Key) -> (f32, Option<(usize, f32)>) {
    let mut all = 0.0; let mut most: Option<(usize, f32)> = None; for (n, w) in ways.iter().enumerate() { if w.deed != deed { continue; } let d = w.draws(key); if d == 0.0 { continue; } all += d; if most.is_none_or(|m| d.abs() > m.1.abs()) { most = Some((n, d)); } } (all, most)
}
/// Somebody else's way becomes one's own, with mistakes. `moment`: the moment in which one saw it. True if it is new to me.
pub fn takes_over(l: &mut Luck, mine: &mut Vec<Way>, w: &Way, moment: &Key, from: u32, said: bool, then: f32, trial: bool) -> bool {
    if let Some(o) = mine.iter_mut().find(|o| o.first == w.first) { if !o.trial { o.firm += AGAIN * (1.0 - o.firm); } return false; }
    let mut w = w.clone(); for k in 0..K { if l.chance(MIXED_UP) { w.looks_at[k] = !w.looks_at[k]; w.key.0[k] = moment.0[k]; } } w.wide *= (OUT * l.bell()).exp(); w.force *= (OUT * l.bell()).exp(); w.firm = if trial { NEW } else { 0.5 }; w.off = false; w.costs = 0.0; w.from = from; w.used = 0.0; w.before = 0.0; w.then = then; w.trial = trial; w.said = said; keeps(mine, w); true
}
/// One can only have so many; the loosest goes.
pub fn on_trial(mine: &[Way]) -> bool { mine.iter().any(|w| w.trial) }
pub fn keeps(mine: &mut Vec<Way>, w: Way) { if mine.len() >= KEEPS { let k = (0..mine.len()).min_by(|a, b| mine[*a].firm.total_cmp(&mine[*b].firm)).unwrap(); mine.swap_remove(k); } mine.push(w); }
/// A month is over. `better`: how much better one lives now than back then, -1 to 1. What is on trial gets firmer if life is better than when one took it up, less what it costs to go against what one feels, and looser if worse, until one keeps it or drops it. What one lets be comes back if life gets worse without it. Everything fades a little.
pub fn settles(mine: &mut Vec<Way>, better: impl Fn(f32, f32) -> f32, much: f32) { for w in mine.iter_mut() { if w.off { w.firm -= much * better(0.0, w.then); if w.firm >= KEPT { w.off = false; w.trial = false; w.firm = KEPT; } else if w.firm <= 1.0 - KEPT { w.firm = 0.0; } } else if w.trial { w.firm += if w.used > 0.0 { much * better(w.costs, w.then) } else { -UNUSED }; if w.firm >= KEPT { w.trial = false; w.firm = KEPT; } else if w.firm <= 1.0 - KEPT { w.firm = 0.0; } } else { w.firm *= 1.0 - LOOSENS; } w.before += (w.used - w.before) / 12.0; w.used = 0.0; w.costs = 0.0; } mine.retain(|w| w.firm > GONE); }

/// What I know of how somebody lives, seen myself or told: who, when that was, how bad their last year looked, and what they did against the pull.
#[derive(Clone, Debug)]
pub struct Life { pub who: u32, pub when: i32, pub bad: f32, pub does: Vec<(u32, u32)> }
/// Newer news about the same one replaces older; the oldest goes when there is too much.
pub fn learns_of(mine: &mut Vec<Life>, x: Life) { if let Some(o) = mine.iter_mut().find(|o| o.who == x.who) { if o.when < x.when { *o = x; } return; } if mine.len() >= HEARS_OF { let k = (0..mine.len()).min_by_key(|k| mine[*k].when).unwrap(); if mine[k].when >= x.when { return; } mine.swap_remove(k); } mine.push(x); }
/// Do those I know who go by this way live better than the others I know? How sure I am: above 0 better, below worse, in units of what luck alone would make. Everybody counts once, however often I see them.
pub fn goes_with<'a>(lives: impl Iterator<Item = &'a Life>, way: (u32, u32)) -> f32 {
    let (mut a, mut b) = ([0.0f32; 3], [0.0f32; 3]); for x in lives { let r = (x.bad + 0.1).ln(); let o = if x.does.contains(&way) { &mut a } else { &mut b }; o[0] += 1.0; o[1] += r; o[2] += r * r; }
    if a[0] < 2.0 || b[0] < 2.0 { return 0.0; } let of = |o: [f32; 3]| (o[1] / o[0], (o[2] - o[1] * o[1] / o[0]).max(0.0)); let ((ma, sa), (mb, sb)) = (of(a), of(b)); let spread = ((sa + sb) / (a[0] + b[0] - 2.0)).max(0.01); (mb - ma) / (spread * (1.0 / a[0] + 1.0 / b[0])).sqrt()
}
