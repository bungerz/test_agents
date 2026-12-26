//! What people do to and with each other.
//!
//! Given: people see who is hungry, who has much, who is strong. They can give, take, hit and turn away. They keep in
//! mind what others did to them and what they did to others (one balance for each: below zero they are angry, above it
//! grateful). They remember what happened. And they can say "when this happens, let those do that".
//!
//! Not given: any such sentence, or what one is worth. Whoever thinks of one goes through what they remember and asks:
//! what would I have gained or lost if we had always done so? What somebody else would do, they guess by putting
//! themselves in that place. Only food, hours and harm count.

use crate::home::*;
use crate::mind::*;
use crate::works;
use crate::craft::WEARS_OFF;
use nature::senses::{COOK, PLEASE};
use nature::things::{DesignId, TASKS};
use crate::world::Shared;
use nature::luck::Luck;
use nature::things::{Task, HANDS};
use serde::{Deserialize, Serialize};

pub type Gid = u64;

/// What can be seen of a home or is known about it. The same for everybody who looks.
pub const HUNGRY: u32 = 1;
pub const PLENTY: u32 = 1 << 1;
pub const STRONG: u32 = 1 << 2;
pub const WEAK: u32 = 1 << 3;
pub const MANY: u32 = 1 << 4;
pub const OLD: u32 = 1 << 5;
pub const NEW: u32 = 1 << 6;
pub const HEARD: u32 = 1 << 7;
pub const TOOK: u32 = 1 << 8;
pub const DID_HIT: u32 = 1 << 9;
pub const GAVE: u32 = 1 << 10;
pub const BROKE: u32 = 1 << 11;
pub const SKILLED: u32 = 1 << 12;
pub const FIELDS: u32 = 1 << 13;
pub const HERDS: u32 = 1 << 14;
/// These depend on who looks.
pub const US: u32 = 1 << 15;
pub const THEM: u32 = 1 << 16;
pub const KIN: u32 = 1 << 17;
pub const STRONGER: u32 = 1 << 18;
pub const DEAR: u32 = 1 << 19;
pub const HATED: u32 = 1 << 20;
pub const LOOKS: [&str; 21] = [
    "hungry", "with plenty", "strong", "weak", "with many people", "old", "new here", "whom many owe something", "who took before", "who hit before", "who gave before", "who broke their word",
    "with many things", "with fields", "with animals", "of us", "not of us", "of my kin", "stronger than me", "I owe something", "I am angry with",
];
const PUBLIC: u32 = (1 << 17) - 1;
/// How many signs look the same to everybody.
const COMMON: usize = 15;
const SIDES: u32 = US | THEM;

/// What can happen.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum What { Hungry, Got, Took, Hit, Gave, Came, Died, Broke, Year, Toiled }

/// What one home can do to another.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum Act { Give, Take, Hit, Away, Toil }
pub const ACTS: [Act; 5] = [Act::Give, Act::Take, Act::Hit, Act::Away, Act::Toil];
/// Under this number and the next ones they file what they learned to expect from dealing with others.
pub const OF: u8 = 100;

/// Who does it, or to whom.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
#[repr(u8)]
pub enum Who { Doer, Other, All, Those, Heap }
const WHO: [Who; 5] = [Who::Doer, Who::Other, Who::All, Who::Those, Who::Heap];

/// "When this happens, let those do that to them."
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Say {
    pub when: What,
    /// words that must fit the one who did it and the one it was done to
    pub by: u32,
    pub to: u32,
    pub who: Who,
    pub who_is: u32,
    pub act: Act,
    pub toward: Who,
    pub toward_is: u32,
    /// how much, compared with what happened: 1/8, 1/4, 1/2, 1, 2
    pub much: u8,
}
const MUCH: [f32; 5] = [0.125, 0.25, 0.5, 1.0, 2.0];

impl Say {
    pub fn text(&self) -> String {
        let one = |m: u32| {
            let v: Vec<&str> = (0..21).filter(|i| m >> i & 1 == 1).map(|i| LOOKS[i]).collect();
            if v.is_empty() { "somebody".to_string() } else { format!("somebody {}", v.join(" and ")) }
        };
        let when = match self.when {
            What::Hungry => format!("{} goes hungry", one(self.to)),
            What::Got => format!("{} brings in a lot", one(self.by)),
            What::Took => format!("{} takes from {}", one(self.by), one(self.to)),
            What::Hit => format!("{} hits {}", one(self.by), one(self.to)),
            What::Gave => format!("{} gives to {}", one(self.by), one(self.to)),
            What::Came => format!("{} comes here to live", one(self.by)),
            What::Died => format!("somebody dies in the home of {}", one(self.to)),
            What::Broke => format!("{} does not do what was agreed", one(self.by)),
            What::Year => "a year is over".to_string(),
            What::Toiled => format!("{} works at something that stays here", one(self.by)),
        };
        let who = |w: Who, is: u32, subject: bool| match w {
            Who::Doer => if subject { "the one who did it".to_string() } else { "the one who did it".to_string() },
            Who::Other => "the one it happened to".to_string(),
            Who::All => "all of us".to_string(),
            Who::Those => { let v: Vec<&str> = (0..21).filter(|i| is >> i & 1 == 1).map(|i| LOOKS[i]).collect(); format!("those {}", v.join(" and ")) }
            Who::Heap => "the common heap".to_string(),
        };
        let much = ["an eighth of it", "a quarter of it", "half of it", "as much", "twice as much"][self.much as usize];
        let what = match self.act {
            Act::Give => format!("give {} to {}", much, who(self.toward, self.toward_is, false)),
            Act::Take => format!("take {} from {}", much, who(self.toward, self.toward_is, false)),
            Act::Hit => format!("hit {}", who(self.toward, self.toward_is, false)),
            Act::Away => format!("turn away from {}", who(self.toward, self.toward_is, false)),
            Act::Toil => format!("work {:.0} hours at {}", MUCH[self.much as usize] * works::SHIFT, works::DOING[self.kind()]),
        };
        format!("When {when}, {} {what}.", who(self.who, self.who_is, true))
    }
    /// Which of the works that stay in a place.
    pub fn kind(&self) -> usize { (self.toward_is.trailing_zeros() as usize).min(works::WORKS - 1) }
    /// How many words are in it.
    pub fn length(&self) -> u32 {
        self.by.count_ones() + self.to.count_ones() + self.who_is.count_ones() + self.toward_is.count_ones()
    }
}

/// A sentence that several live by.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Said {
    pub say: Say,
    /// the person who first said it, and when
    pub by: Id,
    pub since: i32,
    /// how often it was kept lately (0 to 1), and how often it was needed at all
    pub kept: f32,
    pub used: u32,
    /// from which group they have it (0: their own)
    pub from: Gid,
    /// the story that is told with it: what happened when it was first said
    pub why: Option<Seen>,
}
/// People who said yes to the same sentences.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Group {
    pub id: Gid,
    pub says: Vec<Said>,
    /// groups that this group belongs to
    pub of: Vec<Gid>,
    pub since: i32,
    /// homes, people and squares, counted every season
    pub homes: u32,
    pub people: u32,
    pub squares: u32,
    pub parts: u32,
}

impl Group {
    /// Did they ever do together what they agreed on? A few times at least, and mostly.
    pub fn lives(&self) -> bool { self.says.iter().any(|x| x.used > 3 && x.kept > 0.3) }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Tie {
    pub home: Id,
    /// the person they had to do with
    pub face: Id,
    /// hours: what those did for them, less what they did for those
    pub owe: f32,
    pub last: i32,
}
/// Something that happened, as this home remembers it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Seen {
    pub what: What,
    pub by: Id,
    pub to: Id,
    pub by_looks: u32,
    pub to_looks: u32,
    /// how they themselves were then
    pub me: u32,
    /// kcal it was about, and what it meant in hours to the one who did it and the one it was done to
    pub n: f32,
    pub gain: f32,
    pub loss: f32,
    /// how many homes were about, and how many of them looked how
    pub here: f32,
    pub looked: [u8; COMMON],
    /// what a bit of food was worth then to the hungry, to those with plenty, and to the others
    pub eat: [f32; 3],
    pub when: i32,
    /// how much it mattered, once worked out (see `remember`)
    #[serde(skip)]
    pub mattered: Aside,
}
/// A number worked out from the others and kept only to save time: not part of the world, so it is neither saved nor shown.
#[derive(Clone, Copy, Default)]
pub struct Aside(f32);
impl std::fmt::Debug for Aside { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("-") } }
/// Something they did to somebody. In a year they will know what came of it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Did {
    pub act: Act,
    pub to: Id,
    /// the group of that home, if it was not theirs
    pub of: Gid,
    pub signs: u64,
    pub when: i32,
    pub back: f32,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Gets {
    pub d: DesignId,
    pub hours: f32,
    pub sure: f32,
    pub waits: i32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Social {
    pub looks: u32,
    pub face: Id,
    pub ties: Vec<Tie>,
    pub seen: Vec<Seen>,
    pub did: Vec<Did>,
    /// sentences they have in mind, and what they think each would be worth to them, hours a year
    pub says: Vec<(Say, f32)>,
    pub of: Vec<Gid>,
    /// when they last did such a thing in front of others
    pub took: i32,
    pub hit: i32,
    pub gave: i32,
    pub broke: i32,
    /// hours left this season for dealing with others
    pub time: f32,
    /// works that stay: hours put in this season, what they think each brought to one home, what can be seen of the
    /// place for each, and hours they themselves got from each (older years count less)
    pub toil: f32,
    pub toil_good: f32,
    pub place: [u64; works::WORKS],
    pub thanks: [f32; works::WORKS],
    /// things others would be glad of, hours each would save them, and how many of them asked
    pub wanted: Vec<(DesignId, f32, u8)>,
    /// kcal they got for things they gave away, a season, lately
    pub earned: f32,
    /// kcal they gave for things, the same way
    pub paid: f32,
    /// The same two over about ten years.
    pub long: [f32; 2],
    /// what they could get from others lately: for how many hours, how sure they are of it, and since when they have been waiting
    pub gets: Vec<Gets>,
    /// what somebody gave for such a thing lately, in hours
    pub passes: Vec<(DesignId, f32)>,
    /// Does it hold people back to know what follows? 0: they have no idea (one half). They learn it from themselves, and
    /// from seeing it done all the same.
    pub heed: f32,
    /// homes they have nothing to do with, and until when
    pub shunned: Vec<(Id, i32)>,
    /// kcal brought in this season, and people lost
    pub got: f32,
    pub lost: u8,
}
impl Social {
    pub fn size(&self) -> usize {
        self.ties.len() / 3 + self.says.len() + self.of.len()
    }
    /// Sentences heard from others.
    pub fn learn_from(&mut self, o: &Social, l: &mut Luck) {
        if let Some(x) = l.pick(&o.says) {
            if l.chance(0.4) { self.keep_in_mind(x.0, 0.0); }
        }
    }
    /// Somebody would be glad of such a thing.
    fn asked_for(&mut self, d: DesignId, hours: f32) {
        match self.wanted.iter_mut().find(|x| x.0 == d) {
            Some(x) => { x.1 += (hours - x.1) / (x.2 as f32 + 1.0); x.2 = x.2.saturating_add(1); }
            None => {
                if self.wanted.len() >= 6 {
                    let i = (0..6).min_by(|&a, &b| (self.wanted[a].1 * self.wanted[a].2 as f32).partial_cmp(&(self.wanted[b].1 * self.wanted[b].2 as f32)).unwrap()).unwrap();
                    if self.wanted[i].1 * self.wanted[i].2 as f32 > hours { return; }
                    self.wanted.swap_remove(i);
                }
                self.wanted.push((d, hours, 1));
            }
        }
    }
    pub fn keep_in_mind(&mut self, say: Say, worth: f32) {
        if let Some(x) = self.says.iter_mut().find(|x| x.0 == say) { x.1 = worth; return; }
        if self.says.len() >= 5 {
            let i = (0..self.says.len()).min_by(|&a, &b| self.says[a].1.partial_cmp(&self.says[b].1).unwrap()).unwrap();
            self.says.swap_remove(i);
        }
        self.says.push((say, worth));
    }
    pub fn shuns(&self, home: Id, now: i32) -> bool { self.shunned.iter().any(|x| x.0 == home && x.1 > now) }
    fn shun(&mut self, home: Id, until: i32) {
        self.shunned.retain(|x| x.0 != home && x.1 > until - 4);
        if self.shunned.len() >= 16 { self.shunned.remove(0); }
        self.shunned.push((home, until));
    }
    fn heeds(&mut self, yes: bool) { self.heed += 0.1 * (if yes { 0.5 } else { -0.5 } - self.heed); }
    pub fn owe(&self, home: Id) -> f32 {
        self.ties.iter().find(|t| t.home == home).map_or(0.0, |t| t.owe)
    }
    pub fn feel(&mut self, home: Id, face: Id, hours: f32, now: i32) {
        if let Some(t) = self.ties.iter_mut().find(|t| t.home == home) {
            t.owe = (t.owe + hours).clamp(-3000.0, 3000.0);
            t.last = now;
            return;
        }
        if hours.abs() < 0.5 { return; }
        if self.ties.len() >= 16 {
            let i = (0..self.ties.len()).min_by(|&a, &b| self.ties[a].owe.abs().partial_cmp(&self.ties[b].owe.abs()).unwrap()).unwrap();
            self.ties.swap_remove(i);
        }
        self.ties.push(Tie { home, face, owe: hours, last: now });
    }
    fn remember(&mut self, mut e: Seen) {
        assert!(e.gain.is_finite() && e.loss.is_finite() && e.n.is_finite(), "{e:?}");
        // The same hunger is one thing to remember, also when they tell others of it.
        if e.what == What::Hungry && self.seen.iter().any(|x| x.what == e.what && x.to == e.to && x.when == e.when) { return; }
        if self.seen.len() >= 18 {
            // The least important and the longest ago goes first.
            for x in &mut self.seen { if x.mattered.0 == 0.0 { x.mattered.0 = (x.gain.abs() + x.loss.abs() + 1.0).ln(); } }
            let w = |x: &Seen| x.mattered.0 / (1.0 + (e.when - x.when) as f32 * 0.15);
            let i = self.seen.iter().map(w).enumerate().min_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).unwrap().0;
            self.seen.swap_remove(i);
        }
        e.mattered.0 = (e.gain.abs() + e.loss.abs() + 1.0).ln();
        self.seen.push(e);
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// What things mean to a body, in hours.

/// How many hours of toil people would give for not dying (they are not very careful).
const LIFE: f32 = 20_000.0;

/// One bit of 128 for a name: where the bits differ, the names do.
fn glance(id: Id) -> u128 { 1 << (id.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 57) }

pub fn need(h: &Home, now: i32) -> f32 {
    h.mouths(now) * 198_000.0
}
fn hunger_harm(h: &Home, fed: f32) -> f32 {
    let x = (0.8 - fed).max(0.0);
    h.who.len() as f32 * (LIFE * (0.04 * x + 0.5 * x * x) + 600.0 * (1.0 - fed).max(0.0))
}
/// What this much food more (or less, if below zero) means to them now.
pub fn meal(h: &Home, now: i32, kcal: f32) -> f32 {
    let need = need(h, now).max(1.0);
    let v = h.margin.max(200.0);
    // What they will eat soon is worth the work to find it again. Of what is left over much rots before it is eaten.
    let u = |x: f32| need * (1.2 * (x / need).min(1.0) + 0.6 * (x / need - 1.0).clamp(0.0, 1.0) + 0.15 * (x / need - 2.0).max(0.0)) / v;
    let store = h.store();
    if kcal >= 0.0 {
        let eaten = kcal.min((1.0 - h.now_fed).max(0.0) * need);
        hunger_harm(h, h.now_fed) - hunger_harm(h, h.now_fed + eaten / need) + u(store + kcal - eaten) - u(store)
    } else {
        u((store + kcal).max(0.0)) - u(store)
    }
}
/// How hard they can hit: hands, and what is in them.
pub fn force(h: &Home, now: i32) -> f32 {
    let arm = (h.speed[Task::Near as usize].max(h.speed[Task::Far as usize] * 0.7) / HANDS[Task::Near as usize].max(0.02)).max(1.0).ln();
    (h.hands(now) * (1.0 + 0.4 * arm)).max(0.05)
}
/// How badly each side is hurt when these two forces meet (share of health lost by each grown person).
fn hurt(a: f32, b: f32) -> (f32, f32) {
    let pa = a / (a + b);
    (0.3 * (1.0 - pa) * b.min(a) / a, 0.3 * pa * (a / b).min(1.5))
}
/// Hours that such a wound costs a home: weeks of weakness, and now and then a life.
fn wound(h_adults: f32, share: f32) -> f32 {
    h_adults * share * (1500.0 + 0.1 * LIFE)
}
fn adults(h: &Home, now: i32) -> f32 {
    h.who.iter().filter(|p| p.age(now) > 14.0).count().max(1) as f32
}

// ---------------------------------------------------------------------------------------------------------------------
// Seeing each other.

pub fn face(h: &Home, now: i32) -> Id {
    h.who.iter().max_by(|a, b| { let f = |p: &Person| nature::body::strength(p.age(now)) * (0.5 + p.bold); f(a).partial_cmp(&f(b)).unwrap() }).map_or(0, |p| p.id)
}
/// What the others here feel for each home, and for an ordinary one.
pub fn regards(homes: &mut [Home]) {
    let n = homes.len();
    if n < 2 { for h in homes { h.up = [0.0, -1.0]; } return; }
    let mut at: Vec<(Id, usize)> = homes.iter().enumerate().map(|(i, h)| (h.id, i)).collect();
    at.sort_unstable();
    let mut up = vec![0.0f32; n];
    for h in homes.iter() { for t in &h.social.ties { if let Ok(k) = at.binary_search_by_key(&t.home, |x| x.0) { up[at[k].1] += t.owe; } } }
    let all: f32 = up.iter().map(|x| x.max(0.0)).sum();
    for (h, x) in homes.iter_mut().zip(up) { h.up = [x, (all - x.max(0.0)) / (n - 1) as f32]; }
}
fn look(s: &Shared, homes: &mut [Home]) {
    let now = s.now;
    let n = homes.len() as f32;
    let f: Vec<f32> = homes.iter().map(|h| force(h, now)).collect();
    let mean = f.iter().sum::<f32>() / n;
    let things = homes.iter().map(|h| h.items.len()).sum::<usize>() as f32 / n;
    let ids: Vec<Id> = homes.iter().map(|h| h.id).collect();
    let mut owed = vec![0u16; homes.len()];
    for h in homes.iter() {
        for t in &h.social.ties {
            if t.owe > 20.0 { if let Some(i) = ids.iter().position(|x| *x == t.home) { owed[i] += 1; } }
        }
    }
    for (i, h) in homes.iter_mut().enumerate() {
        let need = need(h, now).max(1.0);
        let so = &h.social;
        let ago = |x: i32| x != 0 && now - x <= 8;
        let old = h.who.iter().any(|p| p.id == so.face && p.age(now) > 48.0);
        let mut b = 0;
        for (yes, bit) in [
            (h.now_fed < 0.9, HUNGRY), (h.now_fed >= 0.95 && h.store() > need * 0.5, PLENTY), (f[i] > mean * 1.4, STRONG), (f[i] < mean * 0.6, WEAK), (h.who.len() > 6, MANY), (old, OLD),
            (now - h.since < 6, NEW), (owed[i] as f32 >= (n * 0.25).max(2.0), HEARD), (ago(so.took), TOOK), (ago(so.hit), DID_HIT), (ago(so.gave), GAVE), (ago(so.broke), BROKE),
            (h.items.len() as f32 > things * 1.4 + 1.0, SKILLED), (!h.plots.is_empty(), FIELDS), (!h.herd.is_empty(), HERDS),
        ] {
            if yes { b |= bit; }
        }
        h.social.looks = b;
        h.social.face = face(h, now);
    }
}
/// Names are random numbers already: nothing to stir.
#[derive(Default, Clone, Copy)]
pub struct Plain(u64);
impl std::hash::Hasher for Plain {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, b: &[u8]) { for x in b { self.0 = self.0.wrapping_mul(0x100_0000_01b3) ^ *x as u64; } }
    fn write_u64(&mut self, x: u64) { self.0 = x.wrapping_mul(0x9e37_79b9_7f4a_7c15); }
}
impl std::hash::BuildHasher for Plain { type Hasher = Plain; fn build_hasher(&self) -> Plain { Plain(0) } }

/// All groups a home belongs to, also those that its groups belong to.
fn up_from<'a>(h: &Home, mut find: impl FnMut(Gid) -> Option<&'a Group>) -> Vec<Gid> {
    let mut v = h.social.of.clone();
    let mut i = 0;
    while i < v.len() && v.len() < 24 {
        if let Some(g) = find(v[i]) { for &x in &g.of { if !v.contains(&x) { v.push(x); } } }
        i += 1;
    }
    v
}
fn kin(a: &Home, b: &Home) -> bool {
    let of = |h: &Home, x: Id| x != 0 && h.who.iter().any(|p| p.id == x);
    a.who.iter().any(|p| of(b, p.mother) || of(b, p.father)) || b.who.iter().any(|p| of(a, p.mother) || of(a, p.father))
        || a.who.iter().any(|p| p.mother != 0 && b.who.iter().any(|q| q.mother == p.mother))
}
/// How `me` sees `o`.
fn view(s: &Shared, me: &Home, o: &Home, ours: bool, owe: f32) -> u32 {
    let mut b = o.social.looks | if ours { US } else { THEM };
    if kin(me, o) { b |= KIN; }
    if force(o, s.now) > force(me, s.now) * 1.2 { b |= STRONGER; }
    if owe > 10.0 { b |= DEAR; }
    if owe < -10.0 { b |= HATED; }
    b
}

// ---------------------------------------------------------------------------------------------------------------------
// What a sentence would have been worth.

fn fits(word: u32, looks: u32) -> bool { word & looks == word }
/// Hungry, with plenty, or neither.
fn class(looks: u32) -> usize { if looks & HUNGRY > 0 { 0 } else if looks & PLENTY > 0 { 1 } else { 2 } }
/// Is such a sentence about this case, and how likely? `m_by`, `m_to`: how likely those involved are bound by the same words.
/// It is the business of those who agreed if one of them is in it, or if they said that it is about others.
fn about(x: &Say, e: &Seen, m_by: f32, m_to: f32) -> f32 {
    if e.what != x.when || !fits(x.by & !SIDES, e.by_looks) || !fits(x.to & !SIDES, e.to_looks) { return 0.0; }
    let part = |word: u32, id: Id, m: f32| if id == 0 { (word & SIDES == 0) as u8 as f32 } else if word & US > 0 { m } else if word & THEM > 0 { 1.0 - m } else { 1.0 };
    let w = part(x.by, e.by, m_by) * part(x.to, e.to, m_to);
    if (x.by | x.to) & SIDES > 0 || e.by == 0 && e.to == 0 { w } else { w * (1.0 - (1.0 - m_by) * (1.0 - m_to)) }
}
/// How likely those involved are bound by the same words, if `us` homes are. Of a stranger nobody can expect that.
fn bound(me: Id, e: &Seen, us: f32) -> (f32, f32) {
    let p = (us / e.here.max(us)).min(1.0);
    let one = |looks: u32, id: Id| if id == 0 { 0.0 } else if id == me || looks & US > 0 { 1.0 } else { p };
    (one(e.by_looks, e.by), one(e.to_looks, e.to))
}

/// Hours a year that this home would have gained if `us` homes had always lived by these sentences, as far as it remembers.
pub fn replay(h: &Home, says: &[Say], us: f32, now: i32) -> f32 {
    let so = &h.social;
    if so.seen.is_empty() { return 0.0; }
    let from = so.seen.iter().map(|e| e.when).min().unwrap();
    let years = ((now - from + 1) as f32 / 4.0).max(1.0);
    let v = h.margin.max(200.0);
    // Every year ends once, also those they do not remember.
    let ends = so.seen.iter().filter(|e| e.what == What::Year).count().max(1) as f32;
    let often = |e: &Seen| if e.what == What::Year { years / ends } else { 1.0 };
    // What would be in the heap.
    let mut into = 0.0;
    let mut out = 0.0;
    if says.iter().any(|x| x.who == Who::Heap || x.toward == Who::Heap) {
        for x in says { for e in &so.seen {
            let (m_by, m_to) = bound(h.id, e, us);
            let w = about(x, e, m_by, m_to) * often(e);
            if w <= 0.0 { continue; }
            if x.toward == Who::Heap && x.act == Act::Give { into += w * MUCH[x.much as usize] * e.n * if e.by == h.id { us } else if e.by == 0 { 1.0 } else { 0.0 }; }
            if x.who == Who::Heap && x.act == Act::Give { out += w * MUCH[x.much as usize] * e.n; }
        } }
    }
    let heap = if out > 0.0 { (into / out).min(1.0) } else { 0.0 };
    so.seen.iter().map(|e| often(e) * case(h, says, e, us, heap, v)).sum::<f32>() / years
}
/// How many do it, and whether this home is one of them.
fn doers(h: &Home, w: Who, is: u32, e: &Seen, us: f32, not: Who) -> (f32, f32) {
    let me = h.id;
    match w {
        Who::Doer => (1.0, (e.by == me) as u8 as f32),
        Who::Other => (1.0, (e.to == me) as u8 as f32),
        Who::All => {
            let out = (matches!(not, Who::Doer) && e.by != 0 || matches!(not, Who::Other) && e.to != 0) as u8 as f32;
            let i = !(matches!(not, Who::Doer) && e.by == me || matches!(not, Who::Other) && e.to == me);
            ((us - out).max(1.0), i as u8 as f32)
        }
        Who::Those => {
            // As many as there were then who looked like that, among us or among the others here.
            let out = |id: Id, looks: u32| id != 0 && fits(is & !SIDES, looks);
            let gone = (matches!(not, Who::Doer) && out(e.by, e.by_looks) || matches!(not, Who::Other) && out(e.to, e.to_looks)) as u8 as f32;
            let there = (0..COMMON).filter(|b| is >> b & 1 == 1).map(|b| e.looked[b] as f32).fold(e.here, f32::min) - gone;
            let pool = if is & THEM > 0 { (e.here - us).max(0.0) } else { us };
            let i = is & THEM == 0 && fits(is & !SIDES, e.me) && !(matches!(not, Who::Doer) && e.by == me || matches!(not, Who::Other) && e.to == me);
            let i = i as u8 as f32;
            ((there.max(0.0) / e.here.max(us) * pool).max(i), i)
        }
        Who::Heap => (1.0, 0.0),
    }
}
/// What these sentences together would have changed for this home in one case that it remembers. Half of it is what they
/// themselves would have gained or lost then, half is what it does to any one of us: next time it may be them in the other place.
fn case(h: &Home, says: &[Say], e: &Seen, us: f32, heap: f32, v: f32) -> f32 {
    let Some((mine, mut each, on_doer, m_by, m_to)) = effects(h, says, e, us, heap, v) else { return 0.0 };
    // Would they have done it all the same, knowing this? And if it pays, would not everybody do it? They put themselves in that place.
    if matches!(e.what, What::Took | What::Hit | What::Gave | What::Broke | What::Toiled) {
        let sure = 0.5 + h.social.heed;
        // What somebody works at for all brings something to each of them.
        // Whoever did it of their own accord found it worth it: nobody has to be saved from that.
        let gain = e.gain.max(0.0);
        let without = if e.what == What::Toiled { e.loss * m_by } else { (-felt(-e.loss) * m_to - gain * m_by) / us.max(1.0) };
        if on_doer < 0.0 && e.gain + felt(on_doer) < 0.0 {
            // Then it may never have happened. But they cannot be sure of that, and otherwise they have to do what they said.
            let never = 0.5 * if e.to == h.id { -felt(-e.loss) } else if e.by == h.id { -gain } else { 0.0 } + 0.5 * without;
            return sure * never + (1.0 - sure) * (0.5 * mine + 0.5 * each);
        }
        if on_doer > 0.0 { each += sure * (on_doer / (e.gain.abs() + 20.0)).min(2.0) * (each - without); }
    }
    0.5 * mine + 0.5 * each
}
/// What is lost weighs about twice as much as what is gained: so it is with people everywhere, and with some monkeys.
fn felt(x: f32) -> f32 { if x < 0.0 { 2.0 * x } else { x } }
/// What it does to them, to any one of us, and to the one who did it; and whether those involved are bound by the same words.
fn effects(h: &Home, says: &[Say], e: &Seen, us: f32, heap: f32, v: f32) -> Option<(f32, f32, f32, f32, f32)> {
    let me = h.id;
    let (m_by, m_to) = bound(me, e, us);
    // What a kcal was worth to somebody who looked like that.
    let eats = |looks: u32| e.eat[class(looks)];
    let (mut mine, mut each, mut on_doer, mut filled) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut any = false;
    for x in says {
        let w = about(x, e, m_by, m_to);
        if w <= 0.0 || !sensible(x) { continue; }
        let (k, i_do) = doers(h, x.who, x.who_is, e, us, x.toward);
        let (r, i_get) = doers(h, x.toward, x.toward_is, e, us, x.who);
        let whom = match x.toward { Who::Doer => e.by_looks, Who::Other => e.to_looks, Who::Those => x.toward_is, _ => 0 };
        let whos = match x.who { Who::Doer => e.by_looks, Who::Other => e.to_looks, Who::Those => x.who_is, _ => 0 };
        // Whoever is hungry has nothing to give and nothing that could be taken.
        let has = |w: Who, is: u32, looks: u32| match w { Who::Doer | Who::Other => (looks & HUNGRY == 0) as u8 as f32, Who::All => 1.0 - (e.looked[0] as f32 / e.here.max(1.0)).min(1.0), Who::Those => if is & PLENTY > 0 { 1.0 } else if is & HUNGRY > 0 { 0.0 } else { 1.0 - (e.looked[0] as f32 / e.here.max(1.0)).min(1.0) }, Who::Heap => 1.0 };
        let (k, r) = match x.act { Act::Give => (k * has(x.who, x.who_is, whos), r), Act::Take => (k, r * has(x.toward, x.toward_is, whom)), _ => (k, r) };
        let (i_do, i_get) = match x.act { Act::Give if e.me & HUNGRY > 0 => (0.0, i_get), Act::Take if e.me & HUNGRY > 0 => (i_do, 0.0), _ => (i_do, i_get) };
        // If there is less than one such home here, there sometimes is one and sometimes not.
        let there = k.min(1.0) * r.min(1.0);
        if there < 0.01 { continue; }
        let (k, r) = (k.max(1.0), r.max(1.0));
        any = true;
        // Does it happen at all, and are those it is done to some of us?
        let done = w * there * match x.who { Who::Doer => m_by, Who::Other => m_to, _ => 1.0 };
        let ours = match x.toward { Who::Doer => m_by, Who::Other => m_to, Who::Those if x.toward_is & THEM > 0 => 0.0, _ => 1.0 };
        let mut food = MUCH[x.much as usize] * e.n * if x.who == Who::Heap { heap } else { 1.0 };
        let hand = h.hands(e.when).max(0.5);
        let x_toil = x.act == Act::Toil;
        // What it does to one of those who do it, and to one of those to whom it is done.
        let mut all = 0.0;
        let (does, gets) = match x.act {
            Act::Give => {
                let get = if e.what == What::Hungry && x.toward == Who::Other {
                    // Nobody eats more than their fill.
                    let part = (food / e.n.max(1.0)).min(1.0 - filled);
                    filled += part;
                    food = part * e.n;
                    e.loss * part
                } else { food / r / v * eats(if i_get > 0.0 { e.me } else { whom }) };
                (-(food / k) / v * eats(if i_do > 0.0 { e.me } else { whos }), if x.toward == Who::Heap { 0.0 } else { get })
            }
            Act::Take => {
                // Nobody lets things be taken by a weaker one.
                let ok = if k >= r { 1.0 } else { k / r };
                (food / k / v * eats(if i_do > 0.0 { e.me } else { whos }) * ok, -(food / r) / v * eats(if i_get > 0.0 { e.me } else { whom }) * ok)
            }
            Act::Hit => {
                let (a, b) = hurt(k * hand, r * hand);
                (-wound(2.0, a), -wound(2.0, b))
            }
            // Whoever nobody deals with loses what the others were worth: about as much as they ever got from them.
            Act::Toil => {
                let hours = MUCH[x.much as usize] * works::SHIFT;
                all = works::brings(h, x.kind()) * hours * k;
                (-hours, 0.0)
            }
            Act::Away => (0.0, -h.social.seen.iter().filter(|y| y.to == me && matches!(y.what, What::Gave | What::Hungry)).map(|y| y.loss.abs()).sum::<f32>() * 0.5),
        };
        // What strangers do in return they have to learn.
        let does = if ours == 0.0 && !matches!(x.act, Act::Away | Act::Toil) { does - (x.act == Act::Take) as u8 as f32 * 6.0 + 20.0 * guess(&h.ideas, OF + x.act as u8, ((x.toward_is | THEM) as u64) | 1 << 33).clamp(-6.0, 6.0).sinh() } else { does };
        // Work is not felt as a loss as theft is: they chose it.
        let bad = |x: f32| if x < 0.0 && x_toil { x } else { felt(x) };
        mine += done * (i_do * bad(does) + i_get * felt(gets) + all);
        each += done * ((if x.who == Who::Heap { 0.0 } else { k * bad(does) } + ours * r * felt(gets)) / us.max(1.0) + all);
        if x.toward == Who::Doer { on_doer += done * gets; } else if x.who == Who::Doer { on_doer += done * does; }
    }
    any.then_some((mine, each, on_doer, m_by, m_to))
}
/// Can it be done at all? A heap can only be given to and given from, nobody gives to themselves, and there has to be somebody who did it.
pub fn sensible(x: &Say) -> bool {
    let by = !matches!(x.when, What::Hungry | What::Died | What::Year);
    let to = !matches!(x.when, What::Got | What::Came | What::Year);
    let there = |w: Who| match w { Who::Doer => by, Who::Other => to, _ => true };
    // Nobody can promise what others will do, and nobody is one of us and one of the others.
    if x.who == Who::Those && x.who_is & THEM > 0 || x.who == Who::Doer && x.by & THEM > 0 || x.who == Who::Other && x.to & THEM > 0 { return false; }
    if [x.by, x.to, x.who_is, x.toward_is].iter().any(|w| w & SIDES == SIDES) { return false; }
    there(x.who) && there(x.toward) && (x.who != Who::Heap && x.toward != Who::Heap || x.act == Act::Give || x.act == Act::Toil && x.who != Who::Heap) && (x.act != Act::Toil || x.toward == Who::Heap && x.toward_is != 0) && !(x.who == x.toward && matches!(x.who, Who::Doer | Who::Other | Who::Heap))
}

// ---------------------------------------------------------------------------------------------------------------------
// One season of dealing with each other.

/// Something that happens now.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub what: What,
    /// places in the list of homes, NOBODY if there is none
    pub by: usize,
    pub to: usize,
    pub n: f32,
    pub gain: f32,
    pub loss: f32,
    pub deep: u8,
}
pub const NOBODY: usize = usize::MAX;
/// Another sign: it was a thing, not food.
const THING: u64 = 1 << 34;

/// What has to be told to the whole world, since groups can live in many squares.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum News {
    Found(Group, Vec<Id>),
    Add(Gid, Said),
    Join(Id, Gid),
    JoinGroup(Gid, Gid),
    Leave(Id, Gid),
    Drop(Gid, Say),
    /// a sentence of that group was needed: how many did it, how many did not
    Kept(Gid, Say, f32, f32),
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Tally {
    pub took: u32,
    pub hit: u32,
    pub gave: u32,
    pub killed: u32,
    pub kept: u32,
    pub broke: u32,
    pub said: u32,
    pub agreed: u32,
    /// kcal lacking and kcal of it given; takings, and those that were answered
    pub lack: f32,
    pub filled: f32,
    pub answered: u32,
    pub given: f32,
    pub taken: f32,
    /// swaps, things given, and hours put into works that stay
    pub swaps: u32,
    pub things: u32,
    pub toil: f32,
}

pub struct Table<'a> {
    pub s: &'a Shared,
    pub homes: &'a mut Vec<Home>,
    pub heaps: &'a mut Vec<(Gid, Pile)>,
    pub news: &'a mut Vec<News>,
    pub tally: &'a mut Tally,
    pub l: Luck,
    of: Vec<Vec<Gid>>,
    /// the same at a glance: where the bits of two differ, they have no group in common
    bits: Vec<u128>,
    /// the same the other way round: which homes belong to each group
    members: Vec<(Gid, Vec<usize>, Option<&'a Group>)>,
    /// the hours each home has left, side by side, because it is asked so often (the same as `social.time`)
    time: Vec<f32>,
    /// how strong each home is (see `force`)
    strong: Vec<f32>,
    looked: [u8; COMMON],
    /// which looks how many homes here have (only where people wish to count for something)
    common: Vec<(DesignId, f32)>,
    eat: [f32; 3],
    /// groups here that have agreed on something about others
    of_others: Vec<u32>,
    /// for each home where in `members` its groups stand, and for each of these about what it has agreements (one bit for each `What`)
    at: Vec<Vec<u32>>,
    about: Vec<u16>,
    /// what each home thinks an agreement is worth to it: thought through once a season, not each time
    worth: Vec<Vec<(Gid, Say, f32, f32)>>,
    /// hours put into the works of this place this season, and what these are worth with the tools they have
    /// who already said that they leave which group: in a large place the same would be said millions of times
    left: std::collections::HashSet<(Id, Gid), Plain>,
    pub put: [f32; works::WORKS],
    pub works: [f32; works::WORKS],
    /// the same for the second place, and the heaps there, when people of two places meet
    pub far: Brought,
    /// when people of two places meet: how many homes come from the first, how good the bank is round each, how often each was robbed
    split: usize,
    pub bank: [f32; 2],
    pub robbed: [f32; 2],
}

/// Food that lies in a common heap: which, how many kg, and what a kg gives as those who put it there prepare it.
pub type Pile = Vec<(usize, f32, f32)>;
pub fn kcal(p: &Pile) -> f32 { p.iter().map(|x| x.1 * x.2).sum() }
/// What people of one place put into heaps and works while they were with people of another place.
#[derive(Clone, Default)]
pub struct Brought { pub heaps: Vec<(Gid, Pile)>, pub put: [f32; works::WORKS], pub works: [f32; works::WORKS] }
/// Puts food into the heap of this group.
pub fn heap_up(heaps: &mut Vec<(Gid, Pile)>, g: Gid, v: impl IntoIterator<Item = (usize, f32, f32)>) {
    let p = heaps.iter().position(|x| x.0 == g).unwrap_or_else(|| { heaps.push((g, vec![])); heaps.len() - 1 });
    let pile = &mut heaps[p].1;
    for (f, kg, k) in v {
        match pile.iter_mut().find(|x| x.0 == f) { Some(x) => { x.2 = (x.1 * x.2 + kg * k) / (x.1 + kg).max(1e-6); x.1 += kg; } None => pile.push((f, kg, k)) }
    }
}
/// Takes that much food out of one home's stores.
fn take_food(h: &mut Home, kcal: f32) -> Vec<(usize, f32)> {
    let store = h.store();
    if store <= 0.0 { return vec![]; }
    let part = (kcal / store).min(1.0);
    let mut v = vec![];
    for f in 0..FOODS {
        if h.food[f] > 0.0 && h.kcal[f] > 0.0 { let kg = h.food[f] * part; h.food[f] -= kg; v.push((f, kg)); }
    }
    v
}
/// Hungry people eat at once. Returns the kcal.
fn put_food(h: &mut Home, now: i32, v: &[(usize, f32)]) -> f32 {
    let need = need(h, now).max(1.0);
    let mut lack = (1.0 - h.now_fed).max(0.0) * need;
    let before = lack;
    let mut all = 0.0;
    for &(f, kg) in v {
        let k = h.kcal[f].max(1.0);
        all += kg * k;
        let eat = kg.min(lack / k);
        lack -= eat * k;
        h.food[f] += kg - eat;
    }
    h.now_fed = (h.now_fed + (before - lack) / need).min(1.0);
    if h.now_fed >= 0.9 { h.social.looks &= !HUNGRY; }
    all
}

impl<'a> Table<'a> {
    pub fn new(s: &'a Shared, homes: &'a mut Vec<Home>, heaps: &'a mut Vec<(Gid, Pile)>, news: &'a mut Vec<News>, tally: &'a mut Tally, l: Luck) -> Self {
        look(s, homes);
        // Each group is looked up once for the whole place.
        let mut found: std::collections::HashMap<Gid, Option<&'a Group>, Plain> = Default::default();
        let of: Vec<Vec<Gid>> = homes.iter().map(|h| up_from(h, |g| *found.entry(g).or_insert_with(|| s.groups.get(&g)))).collect();
        for g in of.iter().flatten() { found.entry(*g).or_insert_with(|| s.groups.get(g)); }
        let bits = of.iter().map(|v| v.iter().fold(0, |m, g| m | glance(*g))).collect();
        let n = homes.len();
        let looked = std::array::from_fn(|b| homes.iter().filter(|h| h.social.looks >> b & 1 == 1).count().min(255) as u8);
        let mut eat = [(0.0f32, 0.0f32); 3];
        for h in homes.iter().filter(|h| !h.who.is_empty()) {
            let bit = 0.1 * need(h, s.now);
            let e = &mut eat[class(h.social.looks)];
            e.0 += meal(h, s.now, bit) / bit * h.margin.max(200.0);
            e.1 += 1.0;
        }
        let eat = std::array::from_fn(|i| if eat[i].1 > 0.0 { eat[i].0 / eat[i].1 } else { 1.2 });
        let mut of_others: Vec<Gid> = found.iter().filter(|(_, g)| g.map_or(false, |g| g.says.iter().any(|x| (x.say.by | x.say.to) & THEM > 0))).map(|x| *x.0).collect();
        of_others.sort();
        of_others.dedup();
        let mut pairs: Vec<(Gid, usize)> = of.iter().enumerate().flat_map(|(i, v)| v.iter().map(move |g| (*g, i))).collect();
        pairs.sort_unstable();
        pairs.dedup();
        let members: Vec<(Gid, Vec<usize>, Option<&'a Group>)> = pairs.chunk_by(|a, b| a.0 == b.0).map(|c| (c[0].0, c.iter().map(|x| x.1).collect(), found[&c[0].0])).collect();
        let place = |g: &Gid| members.binary_search_by_key(g, |x| x.0).unwrap() as u32;
        let at = of.iter().map(|v| v.iter().map(place).collect()).collect();
        let of_others = of_others.iter().map(place).collect();
        let about = members.iter().map(|m| m.2.map_or(0, |g| g.says.iter().fold(0u16, |b, x| b | 1 << x.say.when as u32))).collect();
        let time = homes.iter().map(|h| h.social.time).collect();
        let strong = homes.iter().map(|h| force(h, s.now)).collect();
        let common = if s.opts.regard { crate::craft::common(s, homes) } else { vec![] };
        Table { common, s, homes, heaps, news, tally, l, members, time, strong, of, bits, looked, eat, of_others, at, about, worth: vec![vec![]; n], left: Default::default(), put: [0.0; works::WORKS], works: [0.0; works::WORKS], far: Brought::default(), split: usize::MAX, bank: [0.0; 2], robbed: [0.0; 2] }
    }
    /// People of two squares meet: `n` homes from one, the rest from the other.
    /// `often`: how easily they come to each other.
    pub fn abroad(&mut self, n: usize, often: f32) {
        self.split = n;
        let all = self.homes.len();
        let now = self.s.now;
        for i in 0..all {
            let h = &self.homes[i];
            if h.now_fed < 0.9 && !h.social.of.is_empty() {
                let lack = (1.0 - h.now_fed) * need(h, now);
                let loss = hunger_harm(h, h.now_fed);
                self.happens(Now { what: What::Hungry, by: NOBODY, to: i, n: lack, gain: 0.0, loss, deep: 0 });
                self.tally.filled += (lack - (1.0 - self.homes[i].now_fed) * need(&self.homes[i], now)).max(0.0);
            }
            if self.l.chance((0.3 * often).min(0.9)) { self.of_their_own(i, if i < n { n..all } else { 0..n }); }
        }
        for i in 0..all { if self.l.chance(0.2) { self.think(i); } }
    }
    /// How much of an attack from another place the bank round the homes holds off.
    fn held(&self, i: usize, t: usize) -> f32 {
        if (i < self.split) == (t < self.split) { 0.0 } else { 0.85 * self.bank[(t >= self.split) as usize] }
    }
    /// The homes here that belong to this group.
    fn us(&self, g: Gid) -> &[usize] { self.members.binary_search_by_key(&g, |x| x.0).map_or(&[], |i| &self.members[i].1) }
    fn group(&self, g: Gid) -> Option<&'a Group> { self.members.binary_search_by_key(&g, |x| x.0).map_or_else(|_| self.s.groups.get(&g), |i| self.members[i].2) }
    /// These hours are gone.
    fn spend(&mut self, i: usize, hours: f32) { self.homes[i].social.time -= hours; self.time[i] = self.homes[i].social.time; }
    fn ours(&self, a: usize, b: usize) -> bool { self.bits[a] & self.bits[b] != 0 && self.of[a].iter().any(|g| self.of[b].contains(g)) }
    fn within(&self, i: usize, g: Gid) -> bool { self.bits[i] & glance(g) != 0 && self.of[i].contains(&g) }

    /// One season: what happened to people, what they do about it, what they do of their own accord, what they say.
    pub fn season(&mut self) {
        let now = self.s.now;
        let n = self.homes.len();
        for i in 0..n {
            let h = &self.homes[i];
            let need = need(h, now);
            if h.now_fed < 0.9 {
                let lack = (1.0 - h.now_fed) * need;
                self.tally.lack += lack;
                let loss = hunger_harm(h, h.now_fed);
                self.happens(Now { what: What::Hungry, by: NOBODY, to: i, n: lack, gain: 0.0, loss, deep: 0 });
            }
            let h = &self.homes[i];
            if h.social.got > need * 1.5 {
                let x = h.social.got - need;
                self.happens(Now { what: What::Got, by: i, to: NOBODY, n: x, gain: x / h.margin.max(200.0) * 0.5, loss: 0.0, deep: 0 });
            }
            let h = &self.homes[i];
            if now - h.since == 1 { self.happens(Now { what: What::Came, by: i, to: NOBODY, n: need, gain: 0.0, loss: 0.0, deep: 0 }); }
            if self.homes[i].social.lost > 0 { self.happens(Now { what: What::Died, by: NOBODY, to: i, n: need, gain: 0.0, loss: 300.0, deep: 0 }); }
            if self.s.q == 0 && i == 0 { self.happens(Now { what: What::Year, by: NOBODY, to: NOBODY, n: need, gain: 0.0, loss: 0.0, deep: 0 }); }
            self.homes[i].social.lost = 0;
        }
        for i in 0..n { self.of_their_own(i, 0..n); }
        for i in 0..n {
            // Work at something that stays: on their own, or as agreed. The others see it.
            let h = &self.homes[i];
            if h.who.is_empty() { continue; }
            let pay = self.known_answer(i, NOBODY, What::Toiled, works::SHIFT * h.margin.max(200.0));
            let free = h.who.len() > 0 && h.now_fed >= 0.9;
            if free { works::on_ones_own(self.s, &mut self.put, &mut self.works, &mut self.homes[i], pay / works::SHIFT, &mut self.l); self.time[i] = self.homes[i].social.time; }
            let h = &mut self.homes[i];
            let (hours, good) = (std::mem::take(&mut h.social.toil), std::mem::take(&mut h.social.toil_good));
            if hours > 5.0 { let n = hours * h.margin.max(200.0); self.happens(Now { what: What::Toiled, by: i, to: NOBODY, n, gain: -hours, loss: -good, deep: 0 }); }
            self.homes[i].social.toil = 0.0;
            self.homes[i].social.toil_good = 0.0;
        }
        let after: f32 = self.homes.iter().filter(|h| h.now_fed < 0.9).map(|h| (1.0 - h.now_fed) * need(h, now)).sum();
        self.tally.filled += (self.tally.lack - after).max(0.0);
        for i in 0..n { self.think(i); }
        for i in 0..n { self.look_back(i); }
    }

    /// They have parted from that group. Many may bring it up, but it is said once.
    fn part(&mut self, id: Id, g: Gid) { if self.left.insert((id, g)) { self.news.push(News::Leave(id, g)); } }

    /// Something happens. Whoever agreed on what to do about it does it, or does not. Those who are about remember it.
    pub fn happens(&mut self, e: Now) {
        let now = self.s.now;
        // Which groups does it concern?
        // (Only those that have agreed on anything about such a thing.)
        let mut gs: Vec<u32> = vec![];
        let add = |gs: &mut Vec<u32>, v: &[u32]| for &g in v { if self.about[g as usize] >> e.what as u32 & 1 == 1 && !gs.contains(&g) { gs.push(g); } };
        for i in [e.by, e.to] { if i != NOBODY { add(&mut gs, &self.at[i]); } }
        let involved = gs.len();
        add(&mut gs, &self.of_others);
        if e.what == What::Year { for v in &self.at { add(&mut gs, v); } }
        let mut warned: Vec<Gid> = vec![];
        for (a, g) in gs.into_iter().enumerate() {
            let (g, Some(group)) = (self.members[g as usize].0, self.members[g as usize].2) else { continue };
            for x in &group.says {
                if x.say.when != e.what || a >= involved && e.what != What::Year && (x.say.by | x.say.to) & THEM == 0 { continue; }
                let sees = |i: usize| if i == NOBODY { 0 } else { self.homes[i].social.looks | if self.within(i, g) { US } else { THEM } };
                if !fits(x.say.by, sees(e.by)) || !fits(x.say.to, sees(e.to)) { continue; }
                if x.say.toward == Who::Doer && x.say.act != Act::Give && x.used > 0 && matches!(e.what, What::Took | What::Hit) { warned.push(g); }
                self.answer(g, x, e);
            }
        }
        // Remember.
        let h = self.homes.len();
        let all = h as f32;
        let mut heard: Vec<usize> = vec![];
        if e.what == What::Year { self.l.chances(0.2, h, 0, &mut heard); } else {
            // Those it happened to always; of the others a few.
            let p = (6.0 / all).min(0.7) * ((e.gain.abs() + e.loss.abs()) / 50.0).min(1.0);
            let mut mine: Vec<usize> = [e.by, e.to].into_iter().filter(|&i| i != NOBODY).collect();
            mine.sort_unstable();
            mine.dedup();
            let mut from = 0;
            for i in mine { self.l.chances(p, i - from, from, &mut heard); heard.push(i); from = i + 1; }
            self.l.chances(p, h - from, from, &mut heard);
        }
        for i in heard {
            let sees = |j: usize| if j == NOBODY { 0 } else { self.homes[j].social.looks & PUBLIC | if self.ours(i, j) { US } else { THEM } };
            let seen = Seen {
                what: e.what, by: if e.by == NOBODY { 0 } else { self.homes[e.by].id }, to: if e.to == NOBODY { 0 } else { self.homes[e.to].id }, by_looks: sees(e.by), to_looks: sees(e.to),
                me: self.homes[i].social.looks, n: e.n, gain: e.gain, loss: e.loss, here: all, looked: self.looked, eat: self.eat, when: now, mattered: Aside(0.0),
            };
            self.homes[i].social.remember(seen);
            // They did it although they could know what follows.
            if warned.iter().any(|g| self.of[i].contains(g)) { self.homes[i].social.heeds(false); }
        }
    }

    fn pick(&self, w: Who, is: u32, g: Gid, e: &Now, not: usize) -> Vec<usize> {
        let looks = |i: usize| self.homes[i].social.looks | if self.within(i, g) { US } else { THEM };
        match w {
            Who::Doer => if e.by != NOBODY { vec![e.by] } else { vec![] },
            Who::Other => if e.to != NOBODY { vec![e.to] } else { vec![] },
            Who::All => self.us(g).iter().copied().filter(|&i| i != not).collect(),
            Who::Those if is & THEM > 0 => (0..self.homes.len()).filter(|&i| i != not && fits(is, looks(i))).collect(),
            Who::Those => self.us(g).iter().copied().filter(|&i| i != not && fits(is, self.homes[i].social.looks | US)).collect(),
            Who::Heap => vec![],
        }
    }

    /// The members decide, each for themselves, whether they do now what they agreed to do.
    fn answer(&mut self, g: Gid, x: &Said, e: Now) {
        let say = x.say;
        let now = self.s.now;
        if say.act == Act::Toil && self.s.opts.cut.works >> say.kind() & 1 == 1 { return; }
        let one = |w: Who| match w { Who::Doer => e.by, Who::Other => e.to, _ => NOBODY };
        let who = self.pick(say.who, say.who_is, g, &e, one(say.toward));
        let toward = self.pick(say.toward, say.toward_is, g, &e, one(say.who));
        if say.act != Act::Toil && say.toward != Who::Heap && toward.is_empty() || say.who != Who::Heap && who.is_empty() { return; }
        let m = MUCH[say.much as usize] * e.n;
        let us = self.us(g).len() as f32;
        if say.who == Who::Heap {
            if say.act != Act::Give { return; }
            let before = self.tally.given;
            for &t in &toward {
                // Where two places meet each has its heap, and people take from their own first.
                let (near, far) = (self.heaps.iter_mut().find(|x| x.0 == g), self.far.heaps.iter_mut().find(|x| x.0 == g));
                let (first, then) = if t < self.split { (near, far) } else { (far, near) };
                let Some(p) = [first, then].into_iter().flatten().map(|x| &mut x.1).find(|p| kcal(p) > 1.0) else { break };
                let part = (m / toward.len() as f32 / kcal(p)).min(1.0);
                let v: Vec<(usize, f32)> = p.iter_mut().map(|x| { let kg = x.1 * part; x.1 -= kg; (x.0, kg) }).collect();
                self.tally.given += put_food(&mut self.homes[t], now, &v);
            }
            // An empty heap gives nothing, and nobody is to blame.
            if self.tally.given - before > 1.0 { self.news.push(News::Kept(g, say, 1.0, 0.0)); }
            return;
        }
        let mut toward = toward;
        if matches!(say.act, Act::Take | Act::Hit) && toward.len() > 1 && !(say.act == Act::Take && toward.iter().all(|&t| self.within(t, g))) {
            // They go together, and to one place: where most is to be had.
            let t = *toward.iter().max_by(|&&a, &&b| self.homes[a].store().partial_cmp(&self.homes[b].store()).unwrap()).unwrap();
            toward = vec![t];
        }
        // What whoever does not do it has to expect.
        let group = self.group(g).unwrap();
        let (mut did, mut not) = (0.0, 0.0);
        let mut band = vec![];
        let mut raid = (0.0f32, 0.0f32, 0.0f32, NOBODY);
        let mut faces: Vec<u128> = vec![];
        // How strong they are together, and the others.
        let together = |strong: &[f32]| if matches!(say.act, Act::Take | Act::Hit) { (who.iter().map(|&j| strong[j]).sum::<f32>(), toward.iter().map(|&j| strong[j]).sum::<f32>()) } else { (0.0, 0.0) };
        let mut force = together(&self.strong);
        // It takes time.
        let time = match say.act { Act::Give => 1.0, Act::Take => 6.0, Act::Hit => 4.0, Act::Away => 0.0, Act::Toil => MUCH[say.much as usize] * works::SHIFT };
        for &i in &who {
            // Whoever has no time left cannot, and nobody blames them.
            debug_assert_eq!(self.time[i], self.homes[i].social.time);
            if self.time[i] < time || !self.within(i, g) { continue; }
            // Nor can anybody give what they do not have, take where nothing is, or turn away from people they already have nothing to do with.
            let k = who.len() as f32;
            let idle = match say.act {
                Act::Give => self.homes[i].store() < (0.1 * m / k).max(1.0) || say.toward != Who::Heap && toward.iter().all(|&t| t == i),
                Act::Take => toward.iter().all(|&t| t == i || self.homes[t].store() < 1.0),
                Act::Away => toward.iter().all(|&t| t == i || self.homes[i].social.shuns(self.homes[t].id, now)),
                _ => false,
            };
            if idle { continue; }
            let h = &self.homes[i];
            let cost = match say.act {
                Act::Give => -meal(h, now, -m / k),
                Act::Take => 6.0,
                Act::Hit => {
                    let a: f32 = force.0 * x.kept.max(0.3);
                    let b: f32 = force.1;
                    wound(adults(h, now), hurt(a, b).0)
                }
                Act::Away => 0.0,
                Act::Toil => time,
            };
            // What the others have agreed to do about it, as far as they know: it will hit one of them.
            let cost = cost - match toward.first() {
                Some(&t) if matches!(say.act, Act::Take | Act::Hit) && t != i && !self.within(t, g) => self.known_answer(i, t, if say.act == Act::Take { What::Took } else { What::Hit }, m) / k,
                _ => 0.0,
            };
            // What the agreement is worth to them, as far as they think the others keep it too.
            let (one, whole) = match self.worth[i].iter().find(|w| w.0 == g && w.1 == say) {
                Some(w) => (w.2, w.3),
                None => {
                    let whole = self.worth[i].iter().find(|w| w.0 == g).map(|w| w.3).unwrap_or_else(|| replay(h, &group.says.iter().map(|z| z.say).collect::<Vec<_>>(), us, now));
                    let one = replay(h, &[say], us, now);
                    self.worth[i].push((g, say, one, whole));
                    (one, whole)
                }
            };
            let worth = one.max(0.5 * whole).max(0.0) * x.kept;
            let fear: f32 = group.says.iter().filter(|y| y.say.when == What::Broke && y.say.toward == Who::Doer).map(|y| match y.say.act {
                Act::Hit => { let a = (us - 1.0) * self.strong[i]; wound(adults(h, now), hurt(a, self.strong[i]).1) * y.kept }
                Act::Take => MUCH[y.say.much as usize] * if say.act == Act::Toil { time } else { m / k / h.margin.max(200.0) } * y.kept,
                Act::Away => whole.max(0.0) * y.kept,
                Act::Give | Act::Toil => 0.0,
            }).sum();
            // Most of them they owe nothing: that is seen at a glance.
            let owe: f32 = if say.act == Act::Toil { 0.0 } else {
                let ties = h.social.ties.iter().filter(|t| t.owe != 0.0).fold(0u128, |m, t| m | glance(t.home));
                if faces.is_empty() { faces = toward.iter().map(|&t| self.homes[t].social.of.iter().fold(glance(self.homes[t].id), |m, g| m | glance(*g))).collect(); }
                toward.iter().zip(&faces).map(|(&t, f)| if ties & f == 0 { 0.0 } else { self.owes(i, t) }).sum::<f32>() / toward.len().max(1) as f32
            };
            let feel = match say.act { Act::Give => owe.min(cost.max(50.0)), Act::Toil => 0.0, _ => -owe } * 0.5;
            if cost <= worth + fear + feel || self.s.opts.obey {
                did += 1.0;
                self.spend(i, time);
                match say.act {
                    Act::Give => {
                        if say.toward == Who::Heap {
                            let v = take_food(&mut self.homes[i], m / k);
                            let heaps = if i < self.split { &mut *self.heaps } else { &mut self.far.heaps };
                            heap_up(heaps, g, v.into_iter().map(|(f, kg)| (f, kg, self.homes[i].kcal[f])));
                        } else {
                            for &t in &toward { if t != i { self.give(i, t, m / k / toward.len() as f32); } }
                        }
                    }
                    Act::Take => for &t in &toward {
                        if t == i || self.homes[t].who.is_empty() { continue; }
                        let bound = self.within(t, g);
                        if !bound { self.remember_deed(i, t, Act::Take); }
                        let all: f32 = if bound { 1.0 } else { force.0 * x.kept };
                        let (good, bad, n) = self.take(i, t, m / k / toward.len() as f32, all, bound);
                        if !bound { raid.0 += good; raid.1 += bad; raid.2 += n; if raid.3 == NOBODY { raid.3 = i; } }
                    },
                    Act::Hit => band.push(i),
                    Act::Toil => {
                        let (put, works) = if i < self.split { (&mut self.put, &mut self.works) } else { (&mut self.far.put, &mut self.far.works) };
                        works::toil(put, works, &mut self.homes[i], say.kind(), time);
                    }
                    // From now on they have nothing to do with them, for a year. From people of their own they part.
                    Act::Away => for &t in &toward {
                        if t == i { continue; }
                        let id = self.homes[t].id;
                        self.homes[i].social.shun(id, now + 4);
                        if did < 2.0 { for a in self.homes[t].social.of.clone() { if a == g || self.s.groups.get(&a).map_or(false, |x| x.of.contains(&g)) { self.part(id, a); } } }
                    },
                }
                self.tally.kept += 1;
            } else {
                not += 1.0;
                self.tally.broke += 1;
                self.homes[i].social.broke = now;
                if e.deep < 2 {
                    let t = toward.first().copied().unwrap_or(NOBODY);
                    let t = if t == i { NOBODY } else { t };
                    self.happens(Now { what: What::Broke, by: i, to: t, n: if say.act == Act::Toil { time * self.homes[i].margin.max(200.0) } else { m / k }, gain: cost, loss: if say.act == Act::Give { cost } else { 0.0 }, deep: e.deep + 1 });
                    force = together(&self.strong);
                }
            }
        }
        if raid.3 != NOBODY && raid.2 > 0.0 && e.deep < 2 { self.happens(Now { what: What::Took, by: raid.3, to: toward[0], n: raid.2, gain: raid.0, loss: raid.1, deep: e.deep + 1 }); }
        if !band.is_empty() {
            for &t in &toward { if !band.contains(&t) { self.fight(&band, t); } }
            if e.what == What::Took && say.toward == Who::Doer { self.tally.answered += 1; }
        } else if did > 0.0 && e.what == What::Took && (say.toward == Who::Doer && say.act != Act::Give || say.who == Who::Doer && say.act == Act::Give) { self.tally.answered += 1; }
        if did + not > 0.0 { self.news.push(News::Kept(g, say, did, not)); }
    }

    /// They will want to know what came of it.
    fn remember_deed(&mut self, i: usize, t: usize, act: Act) {
        let id = self.homes[t].id;
        if self.homes[i].social.did.len() >= 6 || self.homes[i].social.did.iter().any(|d| d.to == id) { return; }
        let signs = self.signs(i, t);
        let when = self.s.now;
        let of = self.stranger(i, t);
        self.homes[i].social.did.push(Did { act, to: id, of, signs, when, back: 0.0 });
    }
    /// The group they see the other home as part of, if it is not their own.
    fn stranger(&self, i: usize, t: usize) -> Gid { self.homes[t].social.of.iter().copied().find(|g| !self.of[i].contains(g)).unwrap_or(0) }
    /// What they owe that home, and the people it belongs to.
    fn owes(&self, i: usize, t: usize) -> f32 {
        let so = &self.homes[i].social;
        let g = if self.s.opts.blame { self.stranger(i, t) } else { 0 };
        so.owe(self.homes[t].id) + if g != 0 { so.owe(g) } else { 0.0 }
    }
    fn signs(&self, i: usize, t: usize) -> u64 {
        let h = &self.homes[i];
        view(self.s, h, &self.homes[t], self.ours(i, t), self.owes(i, t)) as u64 | ((h.social.looks & HUNGRY > 0) as u64) << 32 | 1 << 33
    }

    // What one home does to another.

    /// Returns what it meant to the one who gave and the one who got.
    pub fn give(&mut self, i: usize, t: usize, kcal: f32) -> (f32, f32) {
        let now = self.s.now;
        let cost = -meal(&self.homes[i], now, -kcal);
        let good = meal(&self.homes[t], now, kcal);
        let v = take_food(&mut self.homes[i], kcal);
        let real = put_food(&mut self.homes[t], now, &v);
        if real < 1.0 { return (0.0, 0.0); }
        self.tally.gave += 1;
        self.tally.given += real;
        self.felt(i, t, good);
        self.homes[i].social.gave = now;
        (cost, good)
    }
    /// `i` did something to `t` that meant this much to `t`. Both keep it in mind.
    fn felt(&mut self, i: usize, t: usize, hours: f32) {
        let now = self.s.now;
        let (a, fa, b, fb) = (self.homes[i].id, self.homes[i].social.face, self.homes[t].id, self.homes[t].social.face);
        self.homes[t].social.feel(a, fa, hours, now);
        if self.s.opts.regard {
            // They see it in the other's face, and learn what such a deed brings them with people.
            let h = &mut self.homes[i];
            let worth = crate::craft::counts(h, now, hours) * WEARS_OFF;
            for d in &mut h.social.did { if d.to == b && d.when == now { d.back += worth; } }
            h.up[0] += hours;
        }
        // Whoever belongs to other people is seen as one of them: some of it goes to all of them.
        let theirs = self.homes[i].social.of.iter().copied().find(|g| !self.of[t].contains(g)).filter(|_| self.s.opts.blame);
        if let Some(g) = theirs { self.homes[t].social.feel(g, 0, hours * 0.4, now); }
        self.homes[i].social.feel(b, fb, -hours * 0.7, now);
        // Whoever did something to them lately sees what comes back.
        for d in &mut self.homes[t].social.did { if d.to == a || d.of != 0 && theirs == Some(d.of) { d.back += hours; } }
    }
    /// `band`: with how many hands they come. `agreed`: the other has agreed that this is done. Returns what it meant to
    /// both, and how much it was that somebody saw going.
    pub fn take(&mut self, i: usize, t: usize, kcal: f32, band: f32, agreed: bool) -> (f32, f32, f32) {
        let now = self.s.now;
        let mut kcal = kcal.min(self.homes[t].store()).min(self.homes[i].hands(now) * 25.0 * 2000.0);
        if kcal < 100.0 { return (0.0, 0.0, 0.0); }
        // Mostly somebody sees it. Then they hold on to what is theirs, as well as they can.
        let sees = agreed || self.l.chance(0.75);
        if sees && !agreed { let b = self.strong[t]; kcal *= (band / (band + b)).min(1.0); }
        let held = self.held(i, t);
        if held > 0.0 && !agreed {
            self.homes[t].social.thanks[works::BANK] += kcal * held / self.homes[t].margin.max(200.0);
            kcal *= 1.0 - held;
        }
        if self.split != usize::MAX && !agreed && (i < self.split) != (t < self.split) { self.robbed[(t >= self.split) as usize] += 1.0; }
        let good = meal(&self.homes[i], now, kcal);
        let bad = -meal(&self.homes[t], now, -kcal);
        let v = take_food(&mut self.homes[t], kcal);
        put_food(&mut self.homes[i], now, &v);
        self.tally.taken += kcal;
        if !agreed { self.tally.took += 1; if sees { self.homes[i].social.took = now; } }
        if sees { self.felt(i, t, -bad); }
        (good, bad, if sees && !agreed { kcal } else { 0.0 })
    }
    /// Blows are exchanged. Wounds weaken, some die.
    pub fn fight(&mut self, band: &[usize], t: usize) -> (f32, f32) {
        let now = self.s.now;
        let a: f32 = band.iter().map(|&j| self.strong[j]).sum();
        let b = self.strong[t] * (1.0 + 2.0 * band.first().map_or(0.0, |&i| self.held(i, t)));
        let (ha, hb) = hurt(a, b);
        let mut cost = 0.0;
        self.tally.hit += 1;
        for (&j, x) in band.iter().map(|j| (j, ha)).chain([(&t, hb)]) {
            let x = x * self.l.between(0.4, 1.6);
            cost = wound(adults(&self.homes[j], now), x);
            let mut dead = 0;
            let l = &mut self.l;
            self.homes[j].who.retain_mut(|p| {
                if p.age(now) < 14.0 { return true; }
                p.health = (p.health - x).max(0.15);
                if l.chance(0.1 * x) { dead += 1; false } else { true }
            });
            if dead > 0 {
                self.homes[j].social.lost = self.homes[j].social.lost.saturating_add(dead);
                let ids: Vec<Id> = self.homes[j].who.iter().map(|p| p.id).collect();
                for p in &mut self.homes[j].who { if p.with != 0 && !ids.contains(&p.with) { p.with = 0; } }
                self.tally.killed += dead as u32;
            }
            self.strong[j] = force(&self.homes[j], now);
        }
        for &j in band {
            self.felt(j, t, -cost / band.len() as f32);
            self.homes[j].social.hit = now;
        }
        let mine = wound(2.0, ha);
        (mine, cost)
    }

    /// Without anybody having agreed on it: they feel like it, or think it will pay.
    pub fn of_their_own(&mut self, i: usize, others: std::ops::Range<usize>) {
        let now = self.s.now;
        // What came of what they did a year ago?
        let words = self.s.opts.words;
        let h = &mut self.homes[i];
        if h.who.is_empty() { return; }
        let mut j = 0;
        while j < h.social.did.len() {
            let d = h.social.did[j];
            if now - d.when >= 4 {
                h.social.did.swap_remove(j);
                let like = crate::mind::last_time(&mut h.lately, OF + d.act as u8, d.signs);
                learn(&mut h.ideas, OF + d.act as u8, d.signs, like, (d.back / 20.0).asinh().clamp(-5.0, 5.0), now, words, &mut self.l);
            } else { j += 1; }
        }
        let h = &self.homes[i];
        if !self.s.opts.cut.swaps && !self.s.opts.cut.things && h.social.time > 4.0 && others.len() > others.contains(&i) as usize && self.l.chance(0.5) {
            // As long as it pays they go on to somebody else.
            let mut no = 0;
            while self.homes[i].social.time > 4.0 {
                let t = others.start + self.l.below(others.len());
                if t == i || !self.swap(i, t) {
                    // One no is not the end of it: they ask on, half an hour each time.
                    no += 1;
                    if !self.s.opts.seek || no > 20 { break; }
                    if t != i { self.spend(i, 0.5); }
                }
            }
        }
        let h = &self.homes[i];
        let busy = 0.35 + 0.5 * (h.social.looks & HUNGRY > 0) as u8 as f32;
        if others.len() < 1 + others.contains(&i) as usize || h.social.time < 8.0 || !self.l.chance(busy) { return; }
        let bold = h.bold(now);
        // Somebody they owe or are angry with comes to mind first, then whoever is about.
        let mut who: Vec<usize> = vec![];
        if let Some(t) = h.social.ties.iter().max_by(|a, b| a.owe.abs().partial_cmp(&b.owe.abs()).unwrap()) {
            if let Some(k) = others.clone().find(|&k| self.homes[k].id == t.home) { who.push(k); }
        }
        for _ in 0..3 { let k = others.start + self.l.below(others.len()); if k != i && !who.contains(&k) { who.push(k); } }
        let mut best: Option<(f32, Act, usize, f32, u64)> = None;
        let mut thing: Option<(f32, usize, DesignId, f32, f32, u64)> = None;
        let mut wanted: Option<(DesignId, f32)> = None;
        let mut held_back = false;
        for t in who {
            if t == i || self.homes[t].who.is_empty() { continue; }
            let (h, o) = (&self.homes[i], &self.homes[t]);
            let signs = self.signs(i, t);
            let owe = self.owes(i, t);
            // A thing that would help them more than it is missed here?
            let apart = self.apart(i, t);
            if self.l.chance(0.3) && !apart && !self.s.opts.cut.things {
                let signs = signs | THING;
                let love = if signs as u32 & KIN > 0 { 0.4 } else { 0.0 };
                let back = 20.0 * guess(&h.ideas, OF + Act::Give as u8, signs).clamp(-6.0, 6.0).sinh();
                let (give, want) = self.thing_for(h, o);
                if let Some((d, good, cost)) = give {
                    let y = love * good + owe.max(0.0).min(good) * 0.5 + owe.min(0.0) + back - cost + 8.0 * self.l.bell() + self.known_answer(i, t, What::Gave, good * h.margin.max(200.0));
                    if y > 0.0 && thing.map_or(true, |b| y > b.0) { thing = Some((y, t, d, good, cost, signs)); }
                }
                if let Some((d, good)) = want { if (love + 0.1) * good + owe.max(0.0).min(good) * 0.5 + owe.min(0.0) + back > 0.0 && wanted.map_or(true, |x| good > x.1) { wanted = Some((d, ((love + 0.1) * good + owe.max(0.0).min(good) * 0.5 + back).min(good))); } }
            }
            for act in [Act::Give, Act::Take, Act::Hit] {
                // What they have learned to expect, and what they know was agreed.
                let guess = 20.0 * guess(&h.ideas, OF + act as u8, signs).clamp(-6.0, 6.0).sinh();
                let (now_worth, feel, n) = match act {
                    Act::Give => {
                        let n = (h.store() - need(h, now) * 0.5).max(0.0).min((1.0 - o.now_fed) * need(o, now) + 30_000.0) * 0.5;
                        if n < 3000.0 { continue; }
                        // The body loves its kin: half of what it does for them it feels as done for itself.
                        let love = if signs as u32 & KIN > 0 { 0.4 * meal(o, now, n) } else { 0.0 };
                        (meal(h, now, -n), love + owe.max(0.0).min(meal(o, now, n)) * 0.5 + owe.min(0.0), n)
                    }
                    Act::Take => {
                        let n = (o.store() * 0.4).min(h.hands(now) * 25.0 * 2000.0) * (1.0 - self.held(i, t));
                        if n < 5000.0 { continue; }
                        let love = if signs as u32 & KIN > 0 { -0.5 * -meal(o, now, -n) } else { 0.0 };
                        (meal(h, now, n) - 6.0, love - owe * 0.5, n)
                    }
                    _ => {
                        let (a, _) = hurt(self.strong[i], self.strong[t]);
                        (-wound(adults(h, now), a), -owe * (0.3 + bold), 0.0)
                    }
                };
                let known = self.known_answer(i, t, match act { Act::Give => What::Gave, Act::Take => What::Took, _ => What::Hit }, n);
                let y = now_worth + feel + guess + known + 8.0 * self.l.bell();
                if apart && act == Act::Give { continue; }
                if y > 0.0 && best.map_or(true, |b| y > b.0) { best = Some((y, act, t, n, signs)); }
                if y <= 0.0 && y - known > 0.0 { held_back = true; }
            }
        }
        if held_back { self.homes[i].social.heeds(true); }
        if let Some((d, good)) = wanted { self.homes[i].social.asked_for(d, good); }
        if let Some((y, t, d, good, cost, signs)) = thing {
            if best.map_or(true, |b| y > b.0) {
                let id = self.homes[t].id;
                let of = self.stranger(i, t);
                self.hand_over(i, t, d);
                self.spend(i, 1.0);
                let h = &mut self.homes[i];
                if h.social.did.len() < 6 { h.social.did.push(Did { act: Act::Give, to: id, of, signs, when: now, back: 0.0 }); }
                h.social.gave = now;
                let n = good * self.homes[t].margin.max(200.0);
                self.felt(i, t, good);
                self.tally.gave += 1;
                self.tally.things += 1;
                self.happens(Now { what: What::Gave, by: i, to: t, n, gain: -cost, loss: -good, deep: 0 });
                return;
            }
        }
        let Some((_, act, t, n, signs)) = best else { return };
        let id = self.homes[t].id;
        self.spend(i, match act { Act::Give => 1.0, Act::Take => 6.0, _ => 4.0 });
        let of = self.stranger(i, t);
        if self.homes[i].social.did.len() < 6 { self.homes[i].social.did.push(Did { act, to: id, of, signs, when: now, back: 0.0 }); }
        match act {
            Act::Give => {
                let (cost, good) = self.give(i, t, n);
                if good > 0.0 { self.happens(Now { what: What::Gave, by: i, to: t, n, gain: -cost, loss: -good, deep: 0 }); }
            }
            Act::Take => {
                let band = self.strong[i];
                let (good, bad, n) = self.take(i, t, n, band, false);
                if n > 0.0 { self.happens(Now { what: What::Took, by: i, to: t, n, gain: good - 6.0, loss: bad, deep: 0 }); }
            }
            _ => {
                let owe = self.homes[i].social.owe(id);
                let (a, b) = self.fight(&[i], t);
                if owe < -10.0 { self.tally.answered += 1; }
                self.happens(Now { what: What::Hit, by: i, to: t, n: need(&self.homes[t], now), gain: -a - owe.min(0.0) * 0.5, loss: b, deep: 0 });
            }
        }
    }
    /// One of the two wants nothing to do with the other.
    fn apart(&self, i: usize, t: usize) -> bool { let now = self.s.now; self.homes[i].social.shuns(self.homes[t].id, now) || self.homes[t].social.shuns(self.homes[i].id, now) }
    /// "I give you this if you give me that." It is done if both would rather have it so.
    fn swap(&mut self, i: usize, t: usize) -> bool {
        let now = self.s.now;
        if self.apart(i, t) || self.homes[t].who.is_empty() || self.homes[t].social.time < 2.0 || self.owes(i, t) < -30.0 || self.owes(t, i) < -30.0 { return false; }
        let ((mine, want), (theirs, their_want)) = (self.thing_for(&self.homes[i], &self.homes[t]), self.thing_for(&self.homes[t], &self.homes[i]));
        // Next time they could bring what these people lack.
        for (a, w) in [(i, want), (t, their_want)] { if let Some((d, good)) = w { self.homes[a].social.asked_for(d, good * 0.5); } }
        // A thing for a thing.
        if let (Some((d, good, cost)), Some((e, good2, cost2))) = (mine, theirs) {
            if d != e && good2 > cost + 1.0 && good > cost2 + 1.0 {
                self.hand_over(i, t, d);
                self.hand_over(t, i, e);
                self.passed(d, cost.max(good2), i, t);
                self.passed(e, cost2.max(good), i, t);
                self.got(t, d, cost2);
                self.got(i, e, cost);
                self.after_swap(i, t, good2 - cost, good - cost2);
                return true;
            }
        }
        // A thing for food: whoever has the thing asks for something between what it cost them and what it is worth to the other.
        for (a, b, x) in [(i, t, mine), (t, i, theirs)] {
            let Some((d, good, cost)) = x else { continue };
            let (h, o) = (&self.homes[a], &self.homes[b]);
            let spare = (o.store() - need(o, now) * 0.3).max(0.0);
            let mut best: Option<(f32, f32, f32, f32)> = None;
            for ask in [0.3, 0.6, 1.0, 1.7] {
                let n = (ask * (good + cost) * 0.5 * h.margin.max(200.0)).min(spare).min(h.hands(now) * 25.0 * 2000.0);
                if n < 1000.0 { continue; }
                let (ga, gb) = (meal(h, now, n) - cost, good + meal(o, now, -n));
                if ga > 1.0 && gb > 1.0 && best.map_or(true, |y| ga.min(gb) > y.1.min(y.2)) { best = Some((n, ga, gb, meal(h, now, n))); }
            }
            if let Some((n, ga, gb, back)) = best {
                self.hand_over(a, b, d);
                let v = take_food(&mut self.homes[b], n);
                put_food(&mut self.homes[a], now, &v);
                self.homes[a].social.earned += 0.25 * n;
                self.homes[a].social.long[0] += 0.025 * n;
                self.homes[b].social.long[1] += 0.025 * n;
                self.homes[b].social.paid += 0.25 * n;
                self.got(b, d, meal(&self.homes[b], now, n).max(0.0));
                self.passed(d, back, a, b);
                self.after_swap(a, b, ga, gb);
                return true;
            }
        }
        false
    }
    /// They came by this through somebody else, for so many hours of their own: next time they count on it a little more.
    fn got(&mut self, j: usize, d: DesignId, hours: f32) {
        if !self.s.opts.seek { return; }
        let v = &mut self.homes[j].social.gets;
        match v.iter_mut().find(|x| x.d == d) {
            Some(x) => { x.hours += 0.5 * (hours - x.hours); x.sure += 0.4 * (1.0 - x.sure); x.waits = 0; }
            None => { if v.len() >= 8 { v.remove(0); } v.push(Gets { d, hours, sure: 0.4, waits: 0 }); }
        }
    }
    /// Both keep in mind what was given for it.
    fn passed(&mut self, d: DesignId, hours: f32, i: usize, t: usize) {
        for j in [i, t] {
            let v = &mut self.homes[j].social.passes;
            match v.iter_mut().find(|x| x.0 == d) {
                Some(x) => x.1 = 0.7 * x.1 + 0.3 * hours,
                None => { if v.len() >= 8 { v.remove(0); } v.push((d, hours)); }
            }
        }
    }
    fn after_swap(&mut self, i: usize, t: usize, a: f32, b: f32) {
        self.tally.swaps += 1;
        for (x, y, good) in [(i, t, a), (t, i, b)] {
            self.spend(x, 2.0);
            let (id, face) = (self.homes[y].id, self.homes[y].social.face);
            // A good deal leaves a good feeling, not a debt.
            self.homes[x].social.feel(id, face, (0.1 * good).min(5.0), self.s.now);
        }
    }
    /// One thing changes hands. Whoever gets it is shown what it is good for.
    fn hand_over(&mut self, i: usize, t: usize, d: DesignId) {
        let now = self.s.now;
        let (h, o) = if i < t { let (a, b) = self.homes.split_at_mut(t); (&mut a[i], &mut b[0]) } else { let (a, b) = self.homes.split_at_mut(i); (&mut b[0], &mut a[t]) };
        let Some(x) = h.items.iter_mut().find(|x| x.d == d) else { return };
        let left = x.left;
        x.n -= 1.0;
        h.items.retain(|x| x.n >= 0.5);
        // The marks on it go with it.
        if !h.items.iter().any(|x| x.d == d) { let (go, stay) = std::mem::take(&mut h.rows).into_iter().partition(|r| r.on == d); h.rows = stay; o.rows.extend::<Vec<_>>(go); }
        h.stale = true;
        // It is as worn as it was, also beside others of its kind.
        match o.items.iter_mut().find(|x| x.d == d) { Some(x) => { x.left = (x.left * x.n + left) / (x.n + 1.0); x.n += 1.0; } None => o.items.push(Item { d, n: 1.0, left }) }
        o.stale = true;
        for k in &h.know { if matches!(k.way, Way::Use(_, x) if x == d) && o.knows(&k.way).is_none() { o.know.push(Known { from: h.id, since: now, last: now, n: 0, hours: 0.0, ..*k }); } }
        o.forget(now, self.s.opts.hands);
    }
    /// A thing they have to spare and how many hours it would save the others and cost themselves; and one they only know how to make.
    fn thing_for(&self, h: &Home, o: &Home) -> (Option<(DesignId, f32, f32)>, Option<(DesignId, f32)>) {
        let (mut give, mut want): (Option<(DesignId, f32, f32)>, Option<(DesignId, f32)>) = (None, None);
        let t = &self.s.nature.t;
        let lift = 25.0 * h.hands(self.s.now).min(o.hands(self.s.now));
        let mut on = None;
        for k in &h.know {
            let Way::Use(u, d) = k.way else { continue };
            let u = u as usize;
            let y = k.v[0];
            if u > COOK && u != PLEASE { continue; }
            // They have no use for it, and never swapped it: no need to look closer.
            let idle = u < TASKS && (o.work[u] < 2.0 || y < o.speed[u] * 1.15);
            if idle && o.social.passes.is_empty() { continue; }
            // Too heavy to be brought over.
            if t.get(d).can.kg > lift { continue; }
            let lasts = (t.months(d) / 3.0).min(if u < TASKS { t.get(d).can.life / o.work[u].max(1.0) } else { 40.0 }).clamp(0.3, 16.0);
            let used = if u == PLEASE { o.easier2(self.s, u, d, y, &mut on) * lasts.min(WEARS_OFF) } else if u >= TASKS { o.easier2(self.s, u, d, y, &mut on) * lasts } else if idle || o.has(d) { 0.0 } else { o.work[u] * (1.0 - o.speed[u] / y) * lasts };
            let used = if self.s.opts.regard && used > 0.0 { used + crate::craft::shown(self.s, &self.common, o, d, used / lasts) * lasts.min(WEARS_OFF) } else { used };
            // Whoever once swapped it for much takes it to pass it on.
            let known = |x: &Home| x.social.passes.iter().find(|x| x.0 == d).map_or(0.0, |x| x.1);
            let good = used.max(0.5 * known(o));
            if good < 3.0 { continue; }
            // Nobody gives more for it than making one themselves would cost.
            let own = o.know.iter().find(|x| x.gives == d).map_or(f32::MAX, |x| 1.2 * x.v[0] + 1.0);
            let good = good.min(own);
            if good < 3.0 { continue; }
            let again = h.know.iter().find(|x| x.gives == d).map_or(1e4, |x| x.v[0]);
            let n = h.items.iter().find(|x| x.d == d).map_or(0.0, |x| x.n);
            if n >= 1.0 {
                let used = h.best.iter().enumerate().filter(|(v, x)| **x == d && (*v >= TASKS || h.work[*v] > 1.0)).map(|(v, _)| crate::craft::enough(h, self.s.now, v)).fold(0.0, f32::max);
                let cost = if n >= used + 1.0 { (0.1 * again.min(50.0)).max(0.4 * known(h)) } else { again };
                if give.map_or(true, |g| good - cost > g.1 - g.2) { give = Some((d, good, cost)); }
            } else if again < good && want.map_or(true, |w| good > w.1) { want = Some((d, good)); }
        }
        (give, want)
    }
    /// What the agreements they know of say will be done to them for this, as far as these are kept.
    fn known_answer(&self, i: usize, t: usize, what: What, n: f32) -> f32 {
        let none: Vec<Gid> = vec![];
        let theirs = if t == NOBODY { &none } else { &self.of[t] };
        let mut sum = 0.0;
        for g in self.of[i].iter().chain(theirs.iter().filter(|g| !self.of[i].contains(g))) {
            let Some(group) = self.group(*g) else { continue };
            for x in &group.says {
                if x.say.when != what || x.used < 1 { continue; }
                let sees = |j: usize| if j == NOBODY { 0 } else { self.homes[j].social.looks | if self.of[j].contains(g) { US } else { THEM } };
                if !fits(x.say.by, sees(i)) || !fits(x.say.to, sees(t)) { continue; }
                let us = self.us(*g).len() as f32;
                let h = &self.homes[i];
                let e = Seen { what, by: h.id, to: if t == NOBODY { 0 } else { self.homes[t].id }, by_looks: sees(i), to_looks: sees(t), me: h.social.looks, n, gain: 1e9, loss: 0.0, here: us, looked: self.looked, eat: self.eat, when: self.s.now, mattered: Aside(0.0) };
                sum += effects(h, &[x.say], &e, (us * x.kept).max(1.0), 1.0, h.margin.max(200.0)).map_or(0.0, |x| felt(x.2)) * x.kept * 0.75;
            }
        }
        sum
    }

    /// Somebody thinks about what happened, and says: when this happens, let us do that.
    fn think(&mut self, i: usize) {
        let now = self.s.now;
        let h = &self.homes[i];
        if h.who.is_empty() || h.social.seen.is_empty() || !self.s.opts.says { return; }
        // What hurt most lately stirs them. Otherwise only the curious think of such things.
        let stir: f32 = h.social.seen.iter().filter(|e| e.when == now).map(|e| if e.to == h.id { e.loss.abs() } else if e.by == h.id { e.gain.abs() * 0.3 } else { e.loss.abs() * 0.05 }).sum();
        if !self.l.chance(0.03 + 0.25 * h.curious(now) * (stir / 100.0).min(1.0)) { return; }
        let us = self.homes.len() as f32;
        // Words for people that they already use when they think about others, or a plain sign.
        let mut best: Option<(f32, Vec<Say>)> = None;
        for turn in 0..self.s.opts.thoughts {
            let e = h.social.seen[self.l.below(h.social.seen.len())];
            let mut x = if turn % 3 == 0 && !h.social.says.is_empty() { h.social.says[self.l.below(h.social.says.len())].0 } else { self.sentence(h, &e) };
            if turn % 3 == 0 { x = self.change(h, x, &e); }
            let mut v = vec![x];
            if self.l.chance(0.3) { let e = h.social.seen[self.l.below(h.social.seen.len())]; v.push(self.sentence(h, &e)); }
            if v.iter().any(|x| !sensible(x)) { continue; }
            // Long sentences are hard to keep in mind.
            let w = replay(h, &v, us, now) - v.iter().map(|x| 2.0 + x.length() as f32).sum::<f32>();
            if best.as_ref().map_or(true, |b| w > b.0) { best = Some((w, v)); }
        }
        let Some((w, v)) = best else { return };
        self.tally.said += 1;
        if w < 3.0 { return; }
        for x in &v { self.homes[i].social.keep_in_mind(*x, w / v.len() as f32); }
        self.propose(i, &v);
    }
    fn word(&self, h: &Home, looks: u32, l: &mut Luck) -> u32 {
        // Mostly no word at all, sometimes one sign, sometimes a word of their own if they have one that fits.
        let own: Vec<u32> = h.ideas.iter().filter(|x| x.of >= OF && x.of < OF + 10 && x.deep > 0).map(|x| x.sign as u32 & PUBLIC).filter(|x| *x != 0).collect();
        if !own.is_empty() && l.chance(0.3) { let w = own[l.below(own.len())]; if looks == 0 || fits(w, looks) { return w; } }
        let from = if looks == 0 { PUBLIC } else { looks & PUBLIC };
        let c = from.count_ones() as usize;
        if c == 0 { return 0; }
        let mut x = from;
        for _ in 0..l.below(c) { x &= x - 1; }
        x & x.wrapping_neg()
    }
    fn sentence(&self, h: &Home, e: &Seen) -> Say {
        let mut l = Luck::new(self.s.luck, self.s.now as u32, h.id ^ self.l.peek(), 12);
        let who = WHO[l.below(5)];
        let toward = WHO[l.below(5)];
        let mut x = Say { when: e.what, by: 0, to: 0, who, who_is: 0, act: ACTS[l.below(5)], toward, toward_is: 0, much: l.below(5) as u8 };
        if x.act == Act::Toil { x.toward = Who::Heap; x.toward_is = 1 << l.below(works::WORKS); }
        if e.by != 0 && l.chance(0.4) { x.by = self.word(h, e.by_looks, &mut l); }
        if e.to != 0 && l.chance(0.4) { x.to = self.word(h, e.to_looks, &mut l); }
        if who == Who::Those { x.who_is = self.word(h, 0, &mut l); }
        if x.toward == Who::Those { x.toward_is = self.word(h, 0, &mut l); }
        x
    }
    fn change(&self, h: &Home, mut x: Say, e: &Seen) -> Say {
        let mut l = Luck::new(self.s.luck, self.s.now as u32, h.id ^ self.l.peek(), 13);
        let y = self.sentence(h, e);
        match l.below(7) {
            0 => { x.who = y.who; x.who_is = y.who_is; }
            1 => { x.toward = y.toward; x.toward_is = y.toward_is; }
            2 => { x.act = y.act; if y.act == Act::Toil || x.toward == Who::Heap { x.toward = y.toward; x.toward_is = y.toward_is; } }
            3 => x.much = y.much,
            4 => x.by = if x.by == 0 { y.by } else { 0 },
            5 => x.to = if x.to == 0 { y.to } else { 0 },
            _ => {}
        }
        x
    }

    /// Would this home live by these sentences together with so many others? They trust those they owe something.
    fn says_yes(&self, j: usize, i: usize, v: &[Say], us: f32) -> bool {
        let h = &self.homes[j];
        let owe = h.social.owe(self.homes[i].id);
        replay(h, v, us, self.s.now) + 0.05 * owe > 0.5
    }
    /// A home may found one group among its neighbours and another with people from elsewhere in the same season: these are two.
    fn new_group(&self, i: usize, n: u64) -> Gid {
        let id = self.s.id(self.homes[i].id, n);
        if self.split == usize::MAX { id } else { nature::luck::stir(id ^ self.l.peek()) | 1 }
    }
    fn propose(&mut self, i: usize, v: &[Say]) {
        let now = self.s.now;
        let n = self.homes.len();
        if n < 2 { return; }
        let speaker = self.homes[i].social.face;
        let me = &self.homes[i];
        let story = |x: &Say| me.social.seen.iter().filter(|e| e.what == x.when && fits(x.by, e.by_looks) && fits(x.to, e.to_looks)).max_by(|a, b| (a.loss.abs() + a.gain.abs()).partial_cmp(&(b.loss.abs() + b.gain.abs())).unwrap()).map(|e| Seen { by: (e.by != 0) as u64, to: (e.to != 0) as u64, me: 0, ..*e });
        let said = |x: &Say| Said { say: *x, by: speaker, since: now, kept: 0.7, used: 0, from: 0, why: story(x) };
        // First to those they already have something in common with, the closest first.
        let groups = self.of[i].clone();
        // Among themselves, or with everybody who is about: then people of several groups may agree on something together.
        let wide = !groups.is_empty() && self.l.chance(0.4);
        if !groups.is_empty() && !wide {
            let g = groups.iter().copied().find(|g| self.s.groups.get(g).map_or(false, |x| x.homes as usize <= self.us(*g).len())).unwrap_or(groups[0]);
            let Some(group) = self.s.groups.get(&g) else { return };
            let new: Vec<Say> = v.iter().filter(|x| !group.says.iter().any(|y| y.say == **x)).copied().collect();
            let us: Vec<usize> = self.us(g).to_vec();
            if new.is_empty() || us.len() < 2 { return; }
            let old: Vec<Say> = group.says.iter().map(|x| x.say).collect();
            let all: Vec<Say> = old.iter().chain(new.iter()).copied().collect();
            let many = us.len() as f32;
            // Who likes it? The others can say no. They only put up with it if being without these people would be worse.
            let like: Vec<usize> = us.iter().copied().filter(|&j| j == i || self.says_yes(j, i, &new, many)).collect();
            let left = many - like.len() as f32;
            let with: Vec<usize> = us.iter().copied().filter(|&j| like.contains(&j) || replay(&self.homes[j], &all, many, now) > replay(&self.homes[j], &old, left, now)).collect();
            let me = &self.homes[i];
            if with.len() < 2 || replay(me, &all, with.len() as f32, now) < replay(me, &old, many, now) + 3.0 { return; }
            self.tally.agreed += 1;
            if group.homes as usize > us.len() {
                // Only the people here agreed: a smaller group within the larger one.
                let id = self.new_group(i, 78);
                self.news.push(News::Found(Group { id, says: new.iter().map(said).collect(), of: vec![g], since: now, ..Default::default() }, with.iter().map(|&j| self.homes[j].id).collect()));
            } else if with.len() == us.len() && group.says.len() < 12 {
                for x in &new { self.news.push(News::Add(g, said(x))); }
            } else if with.len() < us.len() {
                // They part ways.
                let id = self.new_group(i, 79);
                let mut says = group.says.clone();
                for x in &mut says { x.from = g; }
                says.extend(new.iter().map(said));
                says.truncate(12);
                for &j in &with { self.news.push(News::Leave(self.homes[j].id, g)); }
                self.news.push(News::Found(Group { id, says, of: group.of.clone(), since: now, ..Default::default() }, with.iter().map(|&j| self.homes[j].id).collect()));
            }
            return;
        }
        let yes: Vec<usize> = (0..n).filter(|&j| j != i && self.homes[j].social.owe(self.homes[i].id) > -30.0 && !self.homes[j].who.is_empty() && self.says_yes(j, i, v, n as f32 * 0.7)).collect();
        if yes.is_empty() || wide && yes.iter().all(|&j| self.ours(i, j)) { return; }
        // Fewer said yes than they thought: is it still worth it?
        let us = yes.len() as f32 + 1.0;
        if replay(&self.homes[i], v, us, now) < 1.0 { return; }
        let id = self.new_group(i, 77);
        let mut members = vec![self.homes[i].id];
        let mut joined: Vec<Gid> = vec![];
        for &j in yes.iter().chain([&i]) {
            // A group whose people nearly all say yes comes in as one.
            let mut whole = false;
            for &g in &self.homes[j].social.of {
                let here: Vec<usize> = (0..n).filter(|&k| self.homes[k].social.of.contains(&g)).collect();
                if here.len() >= 3 && here.iter().filter(|k| yes.contains(k) || **k == i).count() as f32 >= here.len() as f32 * 0.8 { whole = true; if !joined.contains(&g) { joined.push(g); } }
            }
            if whole && j == i { members.remove(0); }
            if !whole && j != i { members.push(self.homes[j].id); }
        }
        if members.len() + joined.len() < 2 { return; }
        self.tally.agreed += 1;
        self.news.push(News::Found(Group { id, says: v.iter().map(said).collect(), of: vec![], since: now, ..Default::default() }, members));
        for g in joined { self.news.push(News::JoinGroup(g, id)); }
    }

    /// Once a year they ask themselves whether they are better off with these people, or with others.
    fn look_back(&mut self, i: usize) {
        let now = self.s.now;
        let h = &mut self.homes[i];
        // Old debts and old anger fade.
        for t in &mut h.social.ties { t.owe *= 0.96; }
        h.social.ties.retain(|t| t.owe.abs() > 1.0);
        h.social.seen.retain(|e| now - e.when < 40);
        if (now + h.id as i32).rem_euclid(4) != 0 || self.homes[i].who.is_empty() { return; }
        let h = &self.homes[i];
        for &g in &h.social.of {
            let Some(group) = self.s.groups.get(&g) else { continue };
            let us = self.us(g).len() as f32;
            let v: Vec<Say> = group.says.iter().filter(|x| x.kept > 0.15).map(|x| x.say).collect();
            if replay(h, &v, us, now) < -2.0 || us < 2.0 && group.homes < 2 { self.news.push(News::Leave(h.id, g)); }
        }
        // Is there one among their sentences that nobody here cares for any more? One lives as long as at least two want it.
        if let Some(&g) = self.l.pick(&h.social.of) {
            if let Some(group) = self.s.groups.get(&g) {
                let all: Vec<Say> = group.says.iter().map(|x| x.say).collect();
                let us: Vec<usize> = self.us(g).to_vec();
                if !all.is_empty() && us.len() >= group.homes as usize {
                    let x = all[self.l.below(all.len())];
                    let rest: Vec<Say> = all.iter().copied().filter(|y| *y != x).collect();
                    let k = us.len() as f32;
                    // They think of what they saw themselves, and of the story that goes with it.
                    let why = group.says.iter().find(|y| y.say == x).and_then(|y| y.why);
                    let misses = |j: usize| {
                        let h = &self.homes[j];
                        let v = h.margin.max(200.0);
                        replay(h, &all, k, now) - replay(h, &rest, k, now) + why.map_or(0.0, |e| 0.2 * (case(h, &all, &e, k, 0.5, v) - case(h, &rest, &e, k, 0.5, v)))
                    };
                    if misses(i) < 0.3 && us.iter().filter(|&&j| misses(j) > 0.3).count() < 2 { self.news.push(News::Drop(g, x)); }
                }
            }
        }
        // Others near by live by sentences that look good.
        if h.social.of.len() < 3 && self.homes.len() > 1 {
            let j = self.l.below(self.homes.len());
            if j == i { return; }
            let Some(&g) = self.l.pick(&self.homes[j].social.of) else { return };
            if self.within(i, g) { return; }
            let Some(group) = self.s.groups.get(&g) else { return };
            let us = self.us(g).len() as f32 + 1.0;
            let v: Vec<Say> = group.says.iter().map(|x| x.say).collect();
            if replay(&self.homes[i], &v, us, now) > 1.0 && self.homes[j].social.owe(self.homes[i].id) > -20.0 { self.news.push(News::Join(self.homes[i].id, g)); }
        }
    }
}

/// What the news changes. One after the other, for the whole world.
pub fn tell(groups: &mut std::collections::BTreeMap<Gid, Group>, news: Vec<News>, most: u32) -> (Vec<(Id, Gid)>, Vec<(Id, Gid)>) {
    let (mut join, mut leave) = (vec![], vec![]);
    let mut touched: Vec<Gid> = vec![];
    for n in news {
        if let News::Found(Group { id: g, .. }, _) | News::Add(g, _) | News::Kept(g, ..) = &n { touched.push(*g); }
        match n {
            News::Found(g, m) => { for x in m { join.push((x, g.id)); } groups.entry(g.id).or_insert(g); }
            News::Add(g, x) => if let Some(g) = groups.get_mut(&g) { if !g.says.iter().any(|y| y.say == x.say) && g.says.len() < 12 { g.says.push(x); } },
            News::Join(h, g) => join.push((h, g)),
            News::JoinGroup(a, b) => { if a != b && !above(groups, b, a) && groups.get(&a).map_or(false, |g| !g.of.contains(&b) && g.of.len() < 3) { let n = groups[&a].homes; if most == 0 || room(groups, b, n, most) { groups.get_mut(&a).unwrap().of.push(b); } } }
            News::Leave(h, g) => leave.push((h, g)),
            News::Drop(g, x) => if let Some(g) = groups.get_mut(&g) { g.says.retain(|y| y.say != x); },
            News::Kept(g, say, yes, no) => if let Some(g) = groups.get_mut(&g) { if let Some(x) = g.says.iter_mut().find(|x| x.say == say) { x.used += 1; x.kept += 0.15 * (yes / (yes + no) - x.kept); } },
        }
    }
    // What nobody keeps is forgotten.
    for g in touched { if let Some(g) = groups.get_mut(&g) { g.says.retain(|x| x.kept > 0.12); } }
    debug_assert!(groups.values().all(|g| g.says.iter().all(|x| x.kept > 0.12)));
    (join, leave)
}
/// Is there room for `n` more homes in this group and in all it belongs to, if none may have more than `most`? If so they are
/// counted at once, since others may join in the same season (see `count`, which counts anew).
pub fn room(groups: &mut std::collections::BTreeMap<Gid, Group>, g: Gid, n: u32, most: u32) -> bool {
    let mut up = vec![g];
    let mut i = 0;
    while i < up.len() { if let Some(g) = groups.get(&up[i]) { for x in &g.of { if !up.contains(x) { up.push(*x); } } } i += 1; }
    if up.iter().any(|g| groups.get(g).map_or(false, |g| g.homes + n > most)) { return false; }
    for g in up { if let Some(g) = groups.get_mut(&g) { g.homes += n; } }
    true
}
/// Does group `a` belong to group `b`, directly or through others?
fn above(groups: &std::collections::BTreeMap<Gid, Group>, a: Gid, b: Gid) -> bool {
    let mut todo = vec![a];
    let mut n = 0;
    while let Some(x) = todo.pop() {
        if x == b { return true; }
        n += 1;
        if n > 50 { return true; }
        if let Some(g) = groups.get(&x) { todo.extend(&g.of); }
    }
    false
}
/// How many live in each group, in how many squares; those with nobody left are gone.
pub fn count(groups: &mut std::collections::BTreeMap<Gid, Group>, sq: &mut [crate::world::Square], now: i32) {
    if groups.is_empty() { return; }
    // What was never needed in twenty years nobody remembers.
    for g in groups.values_mut() { g.says.retain(|x| x.used > 0 || now - x.since < 80); }
    for g in groups.values_mut() { g.homes = 0; g.people = 0; g.squares = 0; g.parts = 0; }
    let up: Vec<(Gid, Vec<Gid>)> = groups.iter().map(|(k, g)| (*k, g.of.clone())).collect();
    for (_, of) in &up { for x in of { if let Some(g) = groups.get_mut(x) { g.parts += 1; } } }
    let at: std::collections::HashMap<Gid, usize, Plain> = up.iter().enumerate().map(|(i, x)| (x.0, i)).collect();
    // All groups above each, and what is counted for each: homes, people, squares.
    let memo: Vec<Vec<Gid>> = up.iter().map(|(k, _)| {
        let mut v = vec![*k];
        let mut i = 0;
        while i < v.len() && v.len() < 24 { if let Some(&g) = at.get(&v[i]) { for x in &up[g].1 { if !v.contains(x) { v.push(*x); } } } i += 1; }
        v
    }).collect();
    let mut sums = vec![[0u32; 3]; up.len()];
    for s in sq.iter_mut() {
        let mut here: Vec<Gid> = vec![];
        for h in &mut s.homes {
            h.social.of.retain(|g| at.contains_key(g));
            let mut mine: Vec<Gid> = vec![];
            for g in &h.social.of { for x in &memo[at[g]] { if !mine.contains(x) { mine.push(*x); } } }
            for g in mine {
                let first = !here.contains(&g);
                if first { here.push(g); }
                if let Some(&g) = at.get(&g) { let n = &mut sums[g]; n[0] += 1; n[1] += h.who.len() as u32; n[2] += first as u32; }
            }
        }
        s.heaps.retain(|x| kcal(&x.1) > 1000.0);
    }
    for (g, n) in groups.values_mut().zip(&sums) { [g.homes, g.people, g.squares] = *n; }
    groups.retain(|_, g| g.homes >= 2 && !g.says.is_empty() || now - g.since < 2);
    let left: std::collections::BTreeSet<Gid> = groups.keys().copied().collect();
    for g in groups.values_mut() { g.of.retain(|x| left.contains(x)); }
}
impl Tally {
    pub fn add(&mut self, o: &Tally) {
        self.took += o.took; self.hit += o.hit; self.gave += o.gave; self.killed += o.killed; self.kept += o.kept; self.broke += o.broke; self.said += o.said; self.agreed += o.agreed;
        self.lack += o.lack; self.filled += o.filled; self.answered += o.answered; self.given += o.given; self.taken += o.taken; self.things += o.things; self.swaps += o.swaps; self.toil += o.toil;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mind::{Known, Way};
    use nature::acts::Try;
    use nature::things::Form;

    /// Whoever can make a thing in an hour does not give a season's work for it.
    #[test]
    fn nobody_pays_more_than_making_it_would_cost() {
        let mut w = crate::world::World::new(7, 8, 1, Default::default());
        let n = &mut w.s.nature;
        let id = n.m.id("flint");
        let d = n.piece(id, Form::Flake, 3, 8, 0, 0);
        let mut homes: Vec<Home> = w.homes().take(2).cloned().collect();
        assert_eq!(homes.len(), 2);
        let now = w.s.now;
        homes[0].know.push(Known::new(Way::Use(0, d), 100.0, now));
        homes[0].add_item(d, 2.0);
        homes[1].work[0] = 200.0;
        let worth_of = |homes: &mut Vec<Home>| {
            let (mut heaps, mut news, mut tally) = (vec![], vec![], Tally::default());
            let t = Table::new(&w.s, homes, &mut heaps, &mut news, &mut tally, Luck::new(1, 1, 1, 1));
            t.thing_for(&t.homes[0], &t.homes[1]).0.map(|x| x.1)
        };
        assert!(worth_of(&mut homes).unwrap() > 50.0);
        let mut k = Known::new(Way::Make(Try::new(nature::acts::Act::Strike, d)), 4.0, now);
        k.gives = d;
        homes[1].know.push(k);
        assert!(worth_of(&mut homes).unwrap() < 6.0);
    }
    /// Whoever freezes gives something for a coat, whoever is dressed does not, and all who asked for one are remembered.
    #[test]
    fn a_coat_is_worth_something_to_the_cold() {
        let mut w = crate::world::World::new(7, 8, 1, Default::default());
        let n = &mut w.s.nature;
        let id = n.m.id("hide");
        let d = n.piece(id, Form::Sheet, 6, 0, 0, 0);
        let mut homes: Vec<Home> = w.homes().take(2).cloned().collect();
        let now = w.s.now;
        for h in &mut homes { h.sky = [0.8, 1.5, 500.0]; }
        homes[0].know.push(Known::new(Way::Use(nature::senses::WEAR as u8, d), 1.5, now));
        homes[0].best[nature::senses::WEAR] = d;
        homes[0].add_item(d, 9.0);
        let worth_of = |homes: &mut Vec<Home>| {
            let (mut heaps, mut news, mut tally) = (vec![], vec![], Tally::default());
            let t = Table::new(&w.s, homes, &mut heaps, &mut news, &mut tally, Luck::new(1, 1, 1, 1));
            t.thing_for(&t.homes[0], &t.homes[1]).0.map(|x| x.1)
        };
        assert!(worth_of(&mut homes).unwrap() > 20.0);
        homes[1].worn = 5.0;
        assert!(worth_of(&mut homes).is_none());
        let mut s = Social::default();
        for _ in 0..3 { s.asked_for(d, 10.0); }
        s.asked_for(d + 1, 40.0);
        assert_eq!(s.wanted, vec![(d, 10.0, 3), (d + 1, 40.0, 1)]);
    }
    /// A worn thing is as worn after it changed hands, also for those who have one like it.
    #[test]
    fn nothing_is_mended_by_giving_it_away() {
        let mut w = crate::world::World::new(7, 8, 1, Default::default());
        let n = &mut w.s.nature;
        let id = n.m.id("flint");
        let d = n.piece(id, Form::Flake, 3, 8, 0, 0);
        let mut homes: Vec<Home> = w.homes().take(3).cloned().collect();
        for (h, left) in homes.iter_mut().zip([0.2, 0.4]) { h.items = vec![Item { d, n: 1.0, left }]; }
        homes[2].items.clear();
        let (mut heaps, mut news, mut tally) = (vec![], vec![], Tally::default());
        let mut t = Table::new(&w.s, &mut homes, &mut heaps, &mut news, &mut tally, Luck::new(1, 1, 1, 1));
        t.hand_over(0, 1, d);
        assert!(t.homes[0].items.is_empty() && t.homes[1].items[0].n == 2.0 && (t.homes[1].items[0].left - 0.3).abs() < 1e-5);
        t.hand_over(1, 2, d);
        assert!((t.homes[2].items[0].left - 0.3).abs() < 1e-5);
    }
    /// In a large place many bring up that somebody has left. Said millions of times, it once filled the whole computer.
    #[test]
    fn who_leaves_says_so_once() {
        let w = crate::world::World::new(7, 8, 1, Default::default());
        let mut homes: Vec<Home> = w.homes().take(2).cloned().collect();
        let (mut heaps, mut news, mut tally) = (vec![], vec![], Tally::default());
        let mut t = Table::new(&w.s, &mut homes, &mut heaps, &mut news, &mut tally, Luck::new(1, 1, 1, 1));
        for _ in 0..1000 { t.part(1, 5); t.part(1, 6); t.part(2, 5); }
        assert_eq!(news.len(), 3);
    }
    /// Two squares hear of the same new group. It is founded once, and what was agreed in between stays.
    #[test]
    fn a_group_is_founded_once() {
        let mut groups = Default::default();
        let g = || Group { id: 5, ..Default::default() };
        tell(&mut groups, vec![News::Found(g(), vec![1])], 0);
        groups.get_mut(&5).unwrap().of.push(9);
        tell(&mut groups, vec![News::Found(g(), vec![1])], 0);
        assert_eq!(groups[&5].of, vec![9]);
    }
}
