//! The law of a world: which things there are and what comes of a deed. Drawn at random, or written down for a test.
//! People never see any of this. They see what happens.

use crate::given::NEEDS;
use crate::luck::{fixed, fixed_bell, mix};
use crate::way::{Kind, WayId, NONE};
use std::collections::HashMap;

pub const NO_NEED: u8 = 255;

#[derive(Clone, Copy, Debug)]
pub struct Thing {
    /// which need of a body it meets, and how much one of it does
    pub need: u8,
    pub good: f32,
    /// is it gone when it is used?
    pub eaten: bool,
    /// how much of it is left after a season
    pub keep: f32,
    /// how well one can work or strike with it
    pub hard: f32,
    /// only a word about somebody
    pub mark: bool,
    /// how many hands it takes to get it
    pub hands: u8,
    /// laid into the ground it becomes this, so many times, after so many seasons
    pub grows: Option<(Kind, f32, u8)>,
    /// how something is done stands on it
    pub writ: Option<WayId>,
    pub deep: u8,
}
pub const PLAIN: Thing = Thing { need: NO_NEED, good: 0.0, eaten: true, keep: 0.9, hard: 0.0, mark: false, hands: 1, grows: None, writ: None, deep: 0 };

#[derive(Clone, Copy, Debug)]
pub struct Made { pub kind: Kind, pub n: f32, pub hours: f32, pub uses_with: bool }

pub struct Law {
    pub seed: u64,
    /// drawn at random, or only what was written down
    pub random: bool,
    pub things: Vec<Thing>,
    pub raw: usize,
    pub marks: std::ops::Range<Kind>,
    /// rate[spot][raw]: how much of it an hour brings
    pub rate: Vec<Vec<f32>>,
    /// how many hours of fetching a spot bears in a season before half is gone
    pub room: f32,
    pub works: HashMap<(Kind, Kind), Option<Made>>,
    pub tools: HashMap<(Kind, Kind), f32>,
    pub writs: HashMap<(Kind, WayId), Kind>,
    /// how much good and bad years differ
    pub rough: f32,
}

impl Law {
    pub fn empty(seed: u64, spots: usize) -> Law {
        Law { seed, random: false, things: vec![], raw: 0, marks: 0..0, rate: vec![vec![]; spots], room: 60.0, works: HashMap::new(), tools: HashMap::new(), writs: HashMap::new(), rough: 0.0 }
    }
    /// A world nobody has seen before.
    pub fn draw(seed: u64, spots: usize, raw: usize, marks: usize) -> Law {
        let mut l = Law::empty(seed, spots);
        l.random = true;
        l.rough = 0.25;
        for k in 0..raw as u64 {
            let f = |c| fixed(seed, k, c);
            // the first two feed; of the rest some are good for something as they are
            let need = if k < 2 { 0 } else if f(1) < 0.4 { (f(2) * NEEDS.len() as f32) as u8 } else { NO_NEED };
            l.things.push(Thing { need, good: 0.5 + f(3), eaten: need == 0 || f(4) < 0.4, keep: 0.5 + 0.49 * f(5), hard: if f(6) < 0.3 { f(7) } else { 0.0 }, hands: if f(8) < 0.12 { 3 } else { 1 }, ..PLAIN });
        }
        l.raw = raw;
        for k in 0..raw as u64 {
            // a few kinds come back many times over if they are laid into the ground
            if fixed(seed, k, 9) < 0.3 { l.things[k as usize].grows = Some((k as Kind, 2.0 + 4.0 * fixed(seed, k, 10), 1 + (3.0 * fixed(seed, k, 11)) as u8)); }
        }
        for (s, r) in l.rate.iter_mut().enumerate() {
            *r = (0..raw as u64).map(|k| {
                let there = k < 2 || fixed(seed ^ 77, s as u64, k) < 0.45;
                if there { 0.9 * (0.5 * fixed_bell(seed ^ 78, s as u64, k)).exp() } else { 0.0 }
            }).collect();
        }
        l.marks = l.things.len() as Kind..(l.things.len() + marks) as Kind;
        for _ in 0..marks { l.things.push(Thing { mark: true, keep: 0.98, ..PLAIN }); }
        l
    }
    pub fn thing(&self, k: Kind) -> &Thing { &self.things[k as usize] }
    pub fn add(&mut self, t: Thing) -> Kind { self.things.push(t); (self.things.len() - 1) as Kind }

    /// What comes of working on this with that.
    pub fn work(&mut self, a: Kind, b: Kind) -> Option<Made> {
        if let Some(m) = self.works.get(&(a, b)) { return *m; }
        let m = if !self.random || self.thing(a).mark || self.thing(a).writ.is_some() || (b != NONE && (self.thing(b).mark || self.thing(b).writ.is_some())) || self.things.len() > 60_000 { None } else {
            let s = mix(self.seed, a as u64, b as u64);
            let f = |c| fixed(s, 1, c);
            if f(1) > if b == NONE { 0.35 } else { 0.25 } { None } else {
                let (x, y) = (*self.thing(a), if b == NONE { PLAIN } else { *self.thing(b) });
                let uses_with = b != NONE && f(2) > y.hard;
                let from = [x, y];
                let p = if f(3) < 0.5 || b == NONE { 0 } else { 1 };
                let need = if f(4) < 0.45 && from[p].need != NO_NEED { from[p].need } else if f(4) < 0.85 { (f(5) * NEEDS.len() as f32) as u8 } else { NO_NEED };
                let base = x.good.max(y.good).max(0.4);
                let hard = if f(6) < 0.35 { x.hard.max(y.hard).max(0.3) * (0.15 + 0.4 * fixed_bell(s, 2, 1)).exp() } else { 0.0 };
                let t = Thing { need, good: if need == NO_NEED { 0.0 } else { base * (0.25 + 0.5 * fixed_bell(s, 2, 2)).exp() }, eaten: need == 0 || f(7) < 0.4, keep: 0.5 + 0.49 * f(8), hard, hands: 1, deep: 1 + x.deep.max(y.deep), ..PLAIN };
                let kind = self.add(t);
                Some(Made { kind, n: 1.0 + (2.0 * f(9)).floor(), hours: 0.15 + 0.7 * f(10), uses_with })
            }
        };
        self.works.insert((a, b), m);
        m
    }
    /// How many times faster this is with that in the hand.
    pub fn tool(&self, tool: Kind, on: Kind) -> f32 {
        if tool == NONE { return 1.0; }
        if let Some(x) = self.tools.get(&(tool, on)) { return *x; }
        let h = self.thing(tool).hard;
        if !self.random || h == 0.0 { return 1.0; }
        let f = fixed(self.seed ^ 99, tool as u64, on as u64);
        if f < 0.5 { 1.0 } else { 1.0 + h * 3.0 * (f - 0.5) }
    }
    pub fn writ(&mut self, on: Kind, w: WayId) -> Kind {
        if let Some(&k) = self.writs.get(&(on, w)) { return k; }
        let t = Thing { writ: Some(w), grows: None, need: NO_NEED, ..*self.thing(on) };
        let k = self.add(t);
        self.writs.insert((on, w), k);
        k
    }
    /// Good and bad years, the same for everybody in one place.
    pub fn year(&self, spot: usize, now: i32) -> f32 {
        if self.rough == 0.0 { return 1.0; }
        (self.rough * fixed_bell(self.seed ^ 5, spot as u64, (now / 4) as u64)).exp()
    }
}
