//! Sickness: living things too small to see that pass from beasts to people and from one to the next.
//! Who gets over one is safe from that one. Nothing here knows of people's ways; it only follows who is near whom.
//!
//! Measured: one ill person passes it to 1 to 15 others where nobody is safe; 0.1 to 30 in 100 die; some last weeks, some years.
//! Dirt from many people in one place gets into the water and kills small children first.

use crate::facts::{has, F};
use crate::habits::{AWAY, CLEAN};
use crate::people::*;
use crate::world::World;
use serde::{Deserialize, Serialize};

/// Chance that one kept beast gives people a new sickness in a month.
/// Of the 15 great sicknesses of the temperate zones, 8 may have come from kept beasts, in 11,000 years (Wolfe, Dunavan, Diamond 2007,
/// Nature 447). With some 100 million beasts on average that is one in 10^11 for each beast and year. Taken here: a thousand times as many,
/// as most will have burnt out without leaving a trace. Nobody knows this number well.
const JUMPS: f64 = 1.5e-9;
/// How many kinds can go round at one time (one bit each in `Person::safe`).
const KINDS: usize = 64;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ill {
    pub alive: bool,
    pub id: u32,
    pub since: i32,
    /// kind of beast it jumped from (NOBODY: it changed from another one, `parent`)
    pub beast: u32,
    pub parent: u32,
    /// part of grown people who die of it, others one catches it from an ill one in a month, months it lasts
    pub deadly: f32,
    pub catching: f32,
    pub lasts: f32,
    pub now: u32,
    pub cases: u32,
    pub dead: u32,
    pub sq: u16,
    told: bool,
}

/// How much dirt gets into what people drink, from this many people on one square (0 for a few families, 1 for some thousands).
pub fn dirt(folk: f32, stream: f32) -> f32 {
    0.35 * (1.0 + folk / (200.0 * (1.0 + stream.min(3.0)))).ln()
}

impl World {
    /// How well this hearth keeps out of the way of the ill, and of dirt: 1 not at all, less is better.
    fn guard(h: &Hearth) -> f32 {
        if has(h.facts, F::CrowdSick) { 1.0 / (1.0 + 0.7 * h.way_of(AWAY)) } else { 1.0 }
    }
    pub(crate) fn guard_dirt(h: &Hearth) -> f32 {
        if has(h.facts, F::FoulWater) { 1.0 / (1.0 + 1.2 * h.way_of(CLEAN)) } else { 1.0 }
    }
    /// Hours a month that clean water and a clean place take.
    pub(crate) fn clean_hours(h: &Hearth) -> f32 {
        if has(h.facts, F::FoulWater) { 0.8 * h.mouths * h.way_of(CLEAN) } else { 0.0 }
    }

    pub(crate) fn sickness(&mut self) {
        let mut l = self.luck(0, 40);
        // Now and then something of a kept beast takes hold in people. Most of it dies out by itself.
        for i in 0..self.hearths.len() {
            let h = &self.hearths[i];
            if !h.alive || h.herd.is_empty() || h.who.is_empty() {
                continue;
            }
            let n: f32 = h.herd.iter().map(|s| s.n.min(20.0)).sum();
            if l.rare(JUMPS * n as f64) {
                let beast = h.herd[l.below(h.herd.len())].kind as u32;
                let who = h.who[l.below(h.who.len())];
                let x = Ill { deadly: l.between(-7.0, -1.2).exp(), catching: l.between(-0.7, 2.7).exp(), lasts: if l.chance(0.2) { l.between(8.0, 40.0) } else { 1.0 }, beast, parent: NOBODY, ..Default::default() };
                self.new_ill(x, who);
            }
        }
        if self.ills.iter().all(|x| !x.alive) {
            for h in &mut self.hearths {
                h.ill = 0.0;
            }
            return;
        }
        // How many are ill where, as the others meet them.
        let mut load: std::collections::BTreeMap<(u32, u8), f32> = Default::default();
        for h in &self.hearths {
            if !h.alive {
                continue;
            }
            let g = Self::guard(h);
            for &p in &h.who {
                let ill = self.people[p as usize].ill;
                if ill > 0 {
                    *load.entry((h.sq as u32, ill)).or_default() += g;
                }
            }
        }
        // A few always go to see people in the next valley.
        let mut near: std::collections::BTreeMap<u32, Vec<(u8, f32)>> = Default::default();
        for (&(sq, ill), &n) in &load {
            near.entry(sq).or_default().push((ill, n));
            for j in self.land.near(sq as usize) {
                if !self.here[j].is_empty() {
                    near.entry(j as u32).or_default().push((ill, 0.02 * n));
                }
            }
        }
        // Those who have it: over, or dead, or not yet.
        let ages = crate::body::ages();
        let (mut gone, mut fresh): (Vec<(u32, u8)>, Vec<(u32, u8)>) = (vec![], vec![]);
        for i in 0..self.hearths.len() {
            let h = &self.hearths[i];
            if !h.alive {
                continue;
            }
            let g = Self::guard(h);
            let round = near.get(&(h.sq as u32));
            let folk = self.mouths_at[h.sq as usize].max(h.mouths).max(1.0);
            let (mut lost, mut all) = (0.0f32, 0.0f32);
            let home: Vec<u8> = h.who.iter().map(|&p| self.people[p as usize].ill).filter(|&x| x > 0).collect();
            for &p in &h.who {
                let x = &self.people[p as usize];
                let age = (self.month - x.born).max(0) as usize;
                let s = ages.strength[age.min(ages.strength.len() - 1)];
                all += s;
                if x.ill > 0 {
                    let k = &self.ills[x.ill as usize - 1];
                    lost += s * if k.lasts > 3.0 { 0.25 } else { 0.5 };
                    if l.chance(1.0 / k.lasts.max(1.0)) {
                        let frail = if age < 60 { 2.0 } else if age > 600 { 1.8 } else { 1.0 } * (3.0 * (0.9 - x.health)).exp();
                        gone.push((p, l.chance((k.deadly * frail).min(0.95)) as u8));
                    }
                    continue;
                }
                let Some(round) = round else { continue };
                for &(ill, n) in round {
                    if x.safe >> (ill - 1) & 1 == 1 {
                        continue;
                    }
                    let k = &self.ills[ill as usize - 1];
                    // Where many live close, one meets more of them.
                    let close = 0.6 + 0.4 * (folk / 1000.0).min(1.5);
                    let at_home = home.iter().filter(|&&y| y == ill).count() as f32 * 0.25;
                    if l.chance(1.0 - (-(k.catching / k.lasts.max(1.0)) * (close * g * n / folk + at_home / k.lasts.max(1.0))).exp()) {
                        fresh.push((p, ill));
                        break;
                    }
                }
            }
            self.hearths[i].ill = lost / all.max(0.1);
        }
        for (p, dies) in gone {
            let x = &mut self.people[p as usize];
            let k = std::mem::take(&mut x.ill);
            x.safe |= 1 << (k - 1);
            let k = &mut self.ills[k as usize - 1];
            k.now -= 1;
            if dies > 0 {
                k.dead += 1;
                self.log.now.died += 1;
                self.log.now.died_ill += 1;
                self.gone(p);
            }
        }
        for (p, ill) in fresh {
            if !self.people[p as usize].alive {
                continue;
            }
            self.log.now.ill += 1;
            // Once in a great many times it changes, and those who were safe are not any more.
            if l.chance(1.5e-6) {
                let o = self.ills[ill as usize - 1].clone();
                let bit = |l: &mut crate::luck::Luck| (0.4 * l.bell()).exp();
                let x = Ill { deadly: (o.deadly * bit(&mut l)).min(0.5), catching: (o.catching * bit(&mut l)).min(16.0), lasts: o.lasts, beast: NOBODY, parent: o.id, ..Default::default() };
                self.new_ill(x, p);
                continue;
            }
            self.people[p as usize].ill = ill;
            let k = &mut self.ills[ill as usize - 1];
            k.now += 1;
            k.cases += 1;
            if k.cases >= 200 && !k.told {
                k.told = true;
                let k = k.clone();
                self.log.events.push((self.month, k.sq, crate::log::Event::Sickness { id: k.id, beast: k.beast, parent: k.parent, over: false, cases: k.cases, dead: k.dead }));
            }
        }
        // What nobody has any more is gone for good.
        for i in 0..self.ills.len() {
            if self.ills[i].alive && self.ills[i].now == 0 {
                self.ills[i].alive = false;
                let k = self.ills[i].clone();
                if k.told {
                    self.log.events.push((self.month, k.sq, crate::log::Event::Sickness { id: k.id, beast: k.beast, parent: k.parent, over: true, cases: k.cases, dead: k.dead }));
                }
                for p in &mut self.people {
                    p.safe &= !(1 << i);
                }
            }
        }
    }

    fn new_ill(&mut self, mut x: Ill, who: u32) {
        let i = match self.ills.iter().position(|x| !x.alive) {
            Some(i) => i,
            None if self.ills.len() < KINDS => {
                self.ills.push(Ill::default());
                self.ills.len() - 1
            }
            None => return,
        };
        if self.people[who as usize].ill > 0 {
            return;
        }
        self.next_ill += 1;
        x.alive = true;
        x.id = self.next_ill;
        x.since = self.month;
        x.now = 1;
        x.cases = 1;
        x.sq = self.hearths[self.people[who as usize].hearth as usize].sq;
        self.ills[i] = x;
        self.people[who as usize].ill = i as u8 + 1;
    }
}
