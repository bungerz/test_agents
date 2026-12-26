//! One person: what they hold, what they know, whom they know. All decisions are in `choose` (world.rs).
use crate::given::*;
use crate::law::{Law, NO_NEED};
use crate::mind::Idea;
use crate::way::*;

/// Whose hands something came from: their own, somebody of the camp, a relative elsewhere, a stranger; or taken against somebody's will.
pub const FROM: usize = 5;
#[derive(Clone, Copy, Debug)]
pub struct Held { pub k: Kind, pub n: f32, pub from: [f32; FROM] }

#[derive(Clone, Debug)]
pub struct Known {
    pub way: WayId,
    /// what followed later when they took part in this place, and when they did not
    pub res: [f32; PLACES],
    pub not: [f32; PLACES],
    /// good felt for an hour of it, lately
    pub val: f32,
    /// how much better it was than the next best they could have done instead, the older the less: what they would miss without it
    pub more: f32,
    /// how much it was said to bring in a season, when somebody showed it to them
    pub told: f32,
    /// how often it comes about when they ask
    pub yes: f32,
    pub n: u32,
    pub last: i32,
    /// with whom it went well last
    pub with: [u32; PLACES],
}
/// What a thing or a mark is worth to them because of what it led to, not because of what it does to a body.
#[derive(Clone, Copy, Debug)]
pub struct Worth { pub k: Kind, pub w: f32, pub used: f32, pub now_used: f32, pub earn: f32,
    /// hours one more of it cost them, and when they last got one by themselves
    pub cost: f32, pub at: i32 }
/// Somebody they know, and what they last did or did not do with them.
#[derive(Clone, Copy, Debug)]
pub struct Tie { pub who: u32, pub like: f32, pub trust: f32, pub way: WayId, pub place: u8, pub did: bool, pub at: i32 }
pub const NOBODY: u32 = u32::MAX;

#[derive(Clone, Debug)]
pub struct Person {
    pub alive: bool,
    pub camp: usize,
    pub since: i32,
    pub born: i32,
    pub mother: u32,
    pub hold: Vec<Held>,
    /// what they have of each need this season: eaten or still in their hands; and what is eaten already, and from whose hands
    pub level: [f32; NEEDS.len()],
    pub inside: [[f32; FROM]; NEEDS.len()],
    /// how much good one more would have done them, lately: why one keeps something for later
    pub wish: [f32; NEEDS.len()],
    pub hours: f32,
    /// what one more hour is worth to them, lately; and what the last one brought
    pub pace: f32,
    pub hour: f32,
    /// how they fare, lately; and what this season did to them besides
    pub felt: f32,
    pub hurt: f32,
    pub known: Vec<Known>,
    pub worth: Vec<Worth>,
    /// what they would need for something they would like to do: how much good one of it would do, and how many they need in all
    pub want: Vec<(Kind, f32, f32)>,
    pub looks: u8,
    /// hours spent on it, and how fast that makes them
    pub skill: Vec<(Kind, f32, f32)>,
    /// how much of what they had hoped for from what they were shown came true
    pub faith: f32,
    pub ideas: Vec<Idea>,
    pub bits: u64,
    pub ties: Vec<Tie>,
    /// born with: how much they mind that others are angry with them, and how curious they are
    pub minds: f32,
    pub curious: f32,
}

impl Person {
    pub fn new(camp: usize, now: i32, mother: u32) -> Person {
        Person { alive: true, camp, since: now, born: now, mother, hold: vec![], level: [0.0; NEEDS.len()], inside: [[0.0; FROM]; NEEDS.len()], wish: NEEDS.map(|x| x / (1.0 + FULL)), hours: 0.0, pace: 0.1, hour: 0.0, felt: 0.0, hurt: 0.0,
            known: vec![], worth: vec![], want: vec![], looks: 0, skill: vec![], faith: 1.0, ideas: vec![], bits: 0, ties: vec![], minds: 0.5, curious: 1.0 }
    }
    pub fn has(&self, k: Kind) -> f32 { self.hold.iter().find(|h| h.k == k).map_or(0.0, |h| h.n) }
    pub fn bears(&self, k: Kind) -> bool { self.has(k) >= 0.3 }
    pub fn put(&mut self, law: &Law, k: Kind, n: f32, from: [f32; FROM]) {
        let t = law.thing(k);
        if t.need != NO_NEED { self.level[t.need as usize] += t.good * n; }
        match self.hold.iter_mut().find(|h| h.k == k) {
            Some(h) if t.mark => { h.n = 1.0; }
            Some(h) => {
                let m = h.n + n;
                for j in 0..FROM { h.from[j] = (h.from[j] * h.n + from[j] * n) / m; }
                h.n = m;
            }
            None => self.hold.push(Held { k, n: if t.mark { 1.0 } else { n }, from }),
        }
    }
    /// Takes that much out of their hands; how much there was, and where it came from.
    pub fn drop(&mut self, law: &Law, k: Kind, n: f32) -> (f32, [f32; FROM]) {
        let Some(j) = self.hold.iter().position(|h| h.k == k) else { return (0.0, [0.0; FROM]) };
        let m = n.min(self.hold[j].n);
        let from = self.hold[j].from;
        self.hold[j].n -= m;
        if self.hold[j].n < 0.02 { self.hold.swap_remove(j); }
        let t = law.thing(k);
        if t.need != NO_NEED { self.level[t.need as usize] = (self.level[t.need as usize] - t.good * m).max(0.0); }
        (m, from)
    }
    /// What it would mean to them to have this much more of it, or less.
    pub fn value(&self, law: &Law, k: Kind, n: f32, lose: bool) -> f32 {
        let t = law.thing(k);
        let w = self.worth.iter().find(|w| w.k == k);
        let want = if lose { 0.0 } else { self.want.iter().find(|x| x.0 == k).map_or(0.0, |x| x.1 * (x.2 - self.has(k)).clamp(0.0, n)) };
        if t.mark { return want + w.map_or(0.0, |w| w.w.clamp(-NEEDS[0], NEEDS[0])); }
        let body = self.body(law, k, n, lose);
        let led = w.map_or(0.0, |w| {
            let have = self.has(k) - if lose { n } else { 0.0 } + n / 2.0;
            // more than one uses while it keeps is worth less
            let used = w.used / (1.0 - t.keep * LATER);
            n * w.w.min(NEEDS[0]) * ((used + 1.0) / (have + 1.0)).min(1.0)
        });
        body.max(led) + want
    }
    /// What one can easily get again is not worth more than getting it again.
    pub fn trade(&self, law: &Law, k: Kind, n: f32, lose: bool, now: i32) -> f32 {
        let v = self.value(law, k, n, lose);
        match self.worth.iter().find(|w| w.k == k) {
            Some(w) if now - w.at <= 4 && n * w.cost <= self.hours => v.min(n * w.cost * self.pace),
            _ => v,
        }
    }
    pub fn body(&self, law: &Law, k: Kind, n: f32, lose: bool) -> f32 {
        let t = law.thing(k);
        if t.need == NO_NEED { return 0.0; }
        let (l, g, w) = (self.level[t.need as usize], t.good * n, NEEDS[t.need as usize]);
        // what lasts does its good again and again
        let long = 1.0 / (1.0 - t.keep * LATER);
        if !t.eaten { return long * w * if lose { (1.0 + l).ln() - (1.0 + (l - g).max(0.0)).ln() } else { (1.0 + l + g).ln() - (1.0 + l).ln() }; }
        // what is more than one can use now is for later, if it keeps
        let all = |x: f32| w * (1.0 + x.min(FULL)).ln() + self.wish[t.need as usize] * t.keep * LATER * FULL * (1.0 + (x - FULL).max(0.0) / FULL).ln();
        if lose { all(l) - all((l - g).max(0.0)) } else { all(l + g) - all(l) }
    }
    pub fn worth_mut(&mut self, k: Kind) -> &mut Worth {
        if let Some(j) = self.worth.iter().position(|w| w.k == k) { return &mut self.worth[j]; }
        if self.worth.len() >= 3 * HEAD { let j = (0..self.worth.len()).min_by(|&a, &b| self.worth[a].w.abs().total_cmp(&self.worth[b].w.abs())).unwrap(); self.worth.swap_remove(j); }
        self.worth.push(Worth { k, w: 0.0, used: 0.0, now_used: 0.0, earn: 0.0, cost: 0.0, at: -1000 });
        self.worth.last_mut().unwrap()
    }
    pub fn tie(&self, who: u32) -> Option<&Tie> { self.ties.iter().find(|t| t.who == who) }
    pub fn tie_mut(&mut self, who: u32, now: i32, trust: f32) -> &mut Tie {
        if let Some(j) = self.ties.iter().position(|t| t.who == who) { return &mut self.ties[j]; }
        if self.ties.len() >= FACES {
            let j = (0..self.ties.len()).min_by(|&a, &b| { let f = |t: &Tie| t.like.abs() - 0.02 * (now - t.at) as f32; f(&self.ties[a]).total_cmp(&f(&self.ties[b])) }).unwrap();
            self.ties.swap_remove(j);
        }
        self.ties.push(Tie { who, like: 0.0, trust, way: 0, place: 0, did: true, at: now - 100 });
        self.ties.last_mut().unwrap()
    }
    pub fn knows(&self, w: WayId) -> Option<usize> { self.known.iter().position(|k| k.way == w) }
    /// Takes a way into the head; a full head lets go of what did least good.
    pub fn keep(&mut self, w: WayId, val: f32, now: i32) -> usize {
        if let Some(j) = self.knows(w) { return j; }
        if self.known.len() >= HEAD {
            let j = (0..self.known.len()).min_by(|&a, &b| self.known[a].more.total_cmp(&self.known[b].more)).unwrap();
            self.known.swap_remove(j);
        }
        self.known.push(Known { way: w, res: [0.0; PLACES], not: [0.0; PLACES], val, more: val.clamp(0.0, 1.0), told: 0.0, yes: 1.0, n: 0, last: now, with: [NOBODY; PLACES] });
        self.known.len() - 1
    }
    pub fn got(&mut self, k: Kind, hours: f32, now: i32) { let w = self.worth_mut(k); w.cost = if w.at < now - 4 { hours } else { w.cost + LEARN * (hours - w.cost) }; w.at = now; }
    pub fn hand(&self, seed: u64, me: u32, k: Kind) -> f32 {
        if let Some(s) = self.skill.iter().find(|s| s.0 == k) { return s.2; }
        Self::fast(0.0, seed, me, k)
    }
    fn fast(h: f32, seed: u64, me: u32, k: Kind) -> f32 {
        (1.0 + SKILL * (1.0 - (-h / SKILL_AFTER).exp())) * (TALENT * crate::luck::fixed_bell(seed ^ 3, me as u64, k as u64)).exp()
    }
    pub fn practise(&mut self, seed: u64, me: u32, k: Kind, hours: f32) {
        match self.skill.iter_mut().find(|s| s.0 == k) { Some(s) => { s.1 += hours; s.2 = Self::fast(s.1, seed, me, k); } None => self.skill.push((k, hours, Self::fast(hours, seed, me, k))) }
    }
}
