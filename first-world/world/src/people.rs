//! Persons, and the hearths they live at.
//! A hearth is whoever sleeps around the same fire and eats from the same food. Who lives where is up to them.

use crate::acts::Try;
use crate::facts::Facts;
use crate::ideas::IdeaId;
use crate::things::*;
use crate::ways::Ready;
use serde::{Deserialize, Serialize};

pub const NOBODY: u32 = u32::MAX;
/// One head holds about this many ways of doing things. What is used least is forgotten first.
pub const HEAD: usize = 100;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Person {
    /// never used twice
    pub id: u32,
    pub alive: bool,
    pub born: i32,
    pub woman: bool,
    pub mother: u32,
    pub father: u32,
    /// slot of the partner (NOBODY: none)
    pub mate: u32,
    pub hearth: u32,
    pub facts: Facts,
    /// ways of doing things, and how fresh each is in the mind (255 = used all the time)
    pub ways: Vec<(IdeaId, u8)>,
    /// tempers, 0 to 1, a little like the parents'
    pub curious: f32,
    pub bold: f32,
    pub friendly: f32,
    pub health: f32,
    /// month when a child is due (-1: none), and month of the last birth
    pub due: i32,
    pub gave_birth: i32,
    /// which sicknesses cannot take hold again (one bit each), and the one he or she has now (0: none)
    /// the set of signs he or she uses (0: none), and how many of them
    pub hand: u32,
    pub signs: u16,
    pub safe: u64,
    pub ill: u8,
}

/// Things of one kind that a hearth has. `n` goes down with wear; below a third of one it is broken.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Item {
    pub d: DesignId,
    pub n: f32,
    /// share of these that came from others in return for something (only written down)
    pub got: f32,
}

/// What someone remembers of another hearth.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Tie {
    pub slot: u32,
    pub id: u32,
    /// -1 hate, 0 stranger, 1 as close as a brother
    pub fond: f32,
    pub trust: f32,
    /// hours I feel I owe them (less than 0: they owe me)
    pub owes: f32,
    pub last: i32,
}

/// Animals of one kind that live with a hearth.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Stock {
    pub kind: u8,
    pub n: f32,
    /// 0 = as wild as those outside, 1 = born and bred with people for a hundred generations
    pub tame: f32,
}

/// Something worth making or getting: how many, what it saves in hours a month, what it costs in hours.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Wish {
    pub d: DesignId,
    pub n: f32,
    pub gain: f32,
    pub cost: f32,
}

/// Where a year's food would best come from.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum From {
    Part(u8),
    Beast(u8),
    Field(u8),
    Kept(u8),
    /// what others give for one's own work and things
    Others,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Plan {
    pub month: i32,
    pub sq: u16,
    /// best tool for each kind of work among those the hearth could make, and hours for one unit of work with it
    pub tool: [DesignId; TASKS],
    pub each: [f32; TASKS],
    pub wish: Vec<Wish>,
    /// hours it takes this hearth to make each thing it knows how to make, and the way it would do it
    pub cost: Vec<Made>,
    /// hours for 1 kg of each raw stuff
    pub raw: Vec<(DesignId, f32)>,
    /// hours a month that a tool half as fast again would save, by kind of work
    pub hope: [f32; TASKS],
    /// hours a month that each want costs now, or the trouble of going without
    pub want: [f32; crate::plan::WANTS],
    /// for wishes that need something from others: the wish, the thing, and how much of it for one
    pub parts: Vec<(DesignId, DesignId, f32)>,
    /// kcal a year by source
    pub food: Vec<(From, f32)>,
    /// hours a month that food would take, and everything
    pub hours: f32,
    /// costly things: hours to make one, and hours a year it would save this hearth if it were there to use
    pub together: Vec<(f32, f32)>,
    /// the kinds of things they can make (see `Things::kin`); worked out again after loading
    #[serde(skip)]
    pub kinds: Vec<DesignId>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Made {
    pub d: DesignId,
    pub hours: f32,
    pub idea: IdeaId,
    pub way: Try,
}

pub const FOODS: usize = 20;
pub const SOWN: usize = 16;

/// A first try that takes longer than one month's free time.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Begun {
    pub steps: Vec<crate::acts::Try>,
    pub makes: DesignId,
    pub aim: Option<usize>,
    pub hoped: f32,
    pub cost: f32,
    pub done: f32,
    pub since: i32,
}

/// What 1,000 kcal of a crop takes in hours, all work counted, how much of that is before the harvest, and kcal in 1 kg.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Crop {
    pub all: f32,
    pub sow: f32,
    pub kcal: f32,
}

/// Seen at someone's, and too much to take in at one go: they mean to go back until they can do it.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct After {
    pub d: DesignId,
    pub slot: u32,
    pub id: u32,
    pub since: i32,
    /// hours a month they think it would save them
    pub gain: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Hearth {
    pub id: u32,
    pub alive: bool,
    pub born: i32,
    pub sq: u16,
    /// month they came to this square
    pub since: i32,
    pub who: Vec<u32>,
    pub gear: Vec<Item>,
    /// kg of each food in store, and seed put aside for sowing by plant
    pub food: [f32; FOODS],
    pub seed: [f32; SOWN],
    /// hours a month of practice, slowly averaged: broad crafts, and the special ones
    pub craft: Vec<f32>,
    pub special: Vec<(u16, f32)>,
    /// how much longer (or shorter) each broad craft takes than for someone who does it 20 hours a month
    pub ease: Vec<f32>,
    /// hours a month each kind of tool is used
    pub load: [f32; TASKS],
    /// how fast each kind of work really goes with what they have
    pub speed: [f32; TASKS],
    pub ready: Vec<Ready>,
    /// hours that 1,000 kcal more would have cost, by month of the year, as remembered
    pub lean: [f32; 12],
    /// for each month of the year, the best place they know to be then, and what 1,000 kcal cost there
    pub round: [(u16, f32); 12],
    /// reserve in the bodies, in months of food
    pub fat: f32,
    pub fed: f32,
    /// share of the time that was left over
    pub spare: f32,
    /// how often they move, a month
    pub moves: f32,
    pub plan: Plan,
    pub stale: bool,
    /// something changed in what others offer
    pub news: bool,
    pub has_fire: bool,
    pub facts: Facts,
    pub ways: Vec<IdeaId>,
    pub ties: Vec<Tie>,
    /// what they think a hectare gives, by plant, and the share of it they really get
    pub yields: [f32; SOWN],
    /// the best thing they could sow here
    pub crop: Option<Crop>,
    /// how much better or worse real harvests were than a first guess, by plant (0: never saw one)
    pub grown: [f32; SOWN],
    pub safe: f32,
    /// how much, how soon, how readily they do things (see habits), as the logarithm of a factor
    pub habit: [f32; crate::habits::HABITS],
    /// part of their strength that lies ill this month
    pub ill: f32,
    /// month when a small child here last died of a bad belly
    pub belly: i32,
    /// signs known at home (see `marks`), the most met with others who use the same, and ways put down in them
    pub hand: u32,
    pub signs: f32,
    pub met_signs: f32,
    pub notes: Vec<crate::ideas::IdeaId>,
    /// something new they are still working on
    pub begun: Option<Begun>,
    /// something useful they saw and have set their mind on learning to make, and who can show it
    pub after: Option<After>,
    /// the habit they are trying otherwise this year, and by how much
    pub trying: Option<(u8, f32)>,
    pub seen: crate::habits::Seen,
    /// how the last year felt, and the one before
    pub well: f32,
    pub before: f32,
    /// kg of their standing crop that others took since the last count
    pub crop_lost: f32,
    /// share of what lies at home that is taken in a month, as they have come to expect
    pub robbed: f32,
    /// hours they expect to lose for each hour's worth that they take, if they are seen: who takes more makes others angrier
    pub fear: f32,
    /// what comes of going out to take by force, compared with what they hope
    pub raid: f32,
    /// fright, 1 = just now
    pub scare: f32,
    /// strength if it comes to blows
    pub might: f32,
    /// hours a year they expect to lose to others, and to win from others
    pub hurt: f32,
    pub loot: f32,
    /// strength of the bands that go about
    pub band: f32,
    /// share of the months in which they went hungry
    pub lack: f32,
    /// what usually lies in store, in their hours
    pub usual: f32,
    /// how much they mind breaking their word, 0 to 1
    pub honest: f32,
    /// hours others worked for them since last month
    pub helped: f32,
    /// what they have agreed to with others, and words they have heard from people who live well
    pub pacts: Vec<u32>,
    pub heard: Vec<crate::pact::Rule>,
    pub heard_from: u32,
    pub herd: Vec<Stock>,
    /// kg of dung and ash lying by the home
    pub dung: f32,
    /// how much bigger the seeds they keep are than wild ones, and how well the ears hold them, by plant
    pub big: [f32; SOWN],
    pub hold: [f32; SOWN],
    /// kg of hide, bone, sinew, horn, fat that animals gave them and that is still good
    pub game: [f32; 5],
    /// the thing they are busy with and the hours still to go
    pub doing: Option<(DesignId, f32)>,
    /// how fine others look, in kg x shine for each mouth
    pub seen_fine: f32,
    /// things their groups keep here for all: which group, and which thing; and hours a year they save by them
    pub shared: Vec<(u32, DesignId)>,
    pub from_shared: f32,
    pub mouths: f32,
    pub hands: f32,
    pub tries: f32,
    /// where this hearth is filed
    pub slot: u32,
    /// what 1 kg of each food is worth to them this month, in their hours
    pub dear: [f32; FOODS],
    /// hours left over this month
    pub free: f32,
    /// how fast work goes with their own things only
    pub own_speed: [f32; TASKS],
    pub offers: Vec<crate::deal::Offer>,
    pub passed: Vec<crate::deal::Passed>,
    /// how much more than their own trouble they ask, as a share
    pub margin: f32,
    /// kcal a year that went to others for something
    pub sold_food: f32,
    /// kcal that an hour of their own work brought from others, as they remember it, and how much came that way over about a year
    pub by_work: f32,
    /// part of their food that is gathered or hunted
    pub wild: f32,
    pub got_for: f32,
    /// kcal they got from others in return for something, over about a year
    pub got_food: f32,
    /// by food: share of what lies in store that grew on sown ground (only written down, never used by them)
    pub grew: Vec<f32>,
    /// kinds of work that others do for them
    pub hired: [bool; TASKS],
}

impl Hearth {
    /// Can they make this themselves?
    /// Can they make such a thing, be it a little more or less exact?
    pub fn knows(&self, t: &Things, d: DesignId) -> bool {
        self.plan.kinds.binary_search(&t.kin(d)).is_ok()
    }
    /// The one of this kind that they themselves make: this very one, or else what costs them least.
    pub fn own(&self, t: &Things, d: DesignId) -> Option<DesignId> {
        if self.makes(d) {
            return Some(d);
        }
        if !self.knows(t, d) {
            return None;
        }
        let k = t.kin(d);
        self.plan.cost.iter().filter(|m| m.idea != crate::plan::BOUGHT && m.hours < crate::plan::FAR && t.kin(m.d) == k).min_by(|a, b| a.hours.total_cmp(&b.hours)).map(|m| m.d)
    }
    pub fn makes(&self, d: DesignId) -> bool {
        self.plan.cost.binary_search_by_key(&d, |m| m.d).map_or(false, |i| self.plan.cost[i].idea != crate::plan::BOUGHT && self.plan.cost[i].hours < crate::plan::FAR)
    }
    /// What one of these (or 1 kg) would cost this hearth, in hours.
    pub fn cost_of(&self, d: DesignId) -> f32 {
        if let Ok(i) = self.plan.cost.binary_search_by_key(&d, |m| m.d) {
            return self.plan.cost[i].hours;
        }
        self.plan.raw.iter().find(|r| r.0 == d).map_or(crate::plan::FAR, |r| r.1)
    }
    pub fn add_stock(&mut self, s: Stock) {
        match self.herd.iter_mut().find(|x| x.kind == s.kind) {
            Some(x) => {
                x.tame = (x.tame * x.n + s.tame * s.n) / (x.n + s.n);
                x.n += s.n;
            }
            None => self.herd.push(s),
        }
    }
    pub fn has(&self, d: DesignId) -> f32 {
        self.gear.binary_search_by_key(&d, |i| i.d).map_or(0.0, |i| self.gear[i].n)
    }
    pub fn give_gear(&mut self, d: DesignId, n: f32) {
        self.put_gear(d, n, 0.0);
    }
    pub fn put_gear(&mut self, d: DesignId, n: f32, got: f32) {
        match self.gear.binary_search_by_key(&d, |i| i.d) {
            Ok(i) => {
                let i = &mut self.gear[i];
                i.n += n;
                i.got += (got - i.got) * (n / i.n.max(1e-6)).clamp(0.0, 1.0);
            }
            Err(i) => self.gear.insert(i, Item { d, n, got }),
        }
    }
    pub fn got(&self, d: DesignId) -> f32 {
        self.gear.binary_search_by_key(&d, |i| i.d).map_or(0.0, |i| self.gear[i].got)
    }
    /// Lays food by, and writes down how much of it grew on sown ground.
    pub fn lay_by(&mut self, f: usize, kg: f32, grew: f32) {
        if self.grew.len() < self.food.len() {
            self.grew.resize(self.food.len(), 0.0);
        }
        let all = self.food[f].max(0.0) + kg;
        if kg > 0.0 && all > 0.0 {
            self.grew[f] += (grew - self.grew[f]) * kg / all;
        }
        self.food[f] += kg;
    }
    pub fn grew(&self, f: usize) -> f32 {
        self.grew.get(f).copied().unwrap_or(0.0)
    }
    pub fn take_gear(&mut self, d: DesignId, n: f32) {
        if let Ok(i) = self.gear.binary_search_by_key(&d, |i| i.d) {
            self.gear[i].n -= n;
        }
        self.gear.retain(|i| i.n > 0.05);
    }
    pub fn ease_carry(&self) -> f32 {
        self.ease[crate::ideas::CARRY]
    }
    pub fn owe(&mut self, slot: u32, id: u32, hours: f32, month: i32) {
        self.feel(slot, id, 0.0, 0.0, month);
        if let Some(t) = self.ties.iter_mut().find(|t| t.slot == slot) {
            t.owes += hours;
        }
    }
    pub fn tie(&self, slot: u32, id: u32) -> Option<&Tie> {
        self.ties.iter().find(|t| t.slot == slot && t.id == id)
    }
    /// Feelings for another hearth change by this much. Only about 40 are remembered.
    pub fn feel(&mut self, slot: u32, id: u32, fond: f32, trust: f32, month: i32) {
        let t = match self.ties.iter_mut().position(|t| t.slot == slot) {
            Some(i) => {
                if self.ties[i].id != id {
                    self.ties[i] = Tie { slot, id, ..Default::default() };
                }
                &mut self.ties[i]
            }
            None => {
                if self.ties.len() >= self.most_ties() {
                    let i = (0..self.ties.len()).min_by(|&a, &b| {
                        let w = |t: &Tie| t.fond.abs() + t.trust.abs() - (month - t.last) as f32 / 240.0;
                        w(&self.ties[a]).partial_cmp(&w(&self.ties[b])).unwrap()
                    });
                    self.ties.swap_remove(i.unwrap());
                }
                self.ties.push(Tie { slot, id, ..Default::default() });
                self.ties.last_mut().unwrap()
            }
        };
        t.fond = (t.fond + fond).clamp(-1.0, 1.0);
        t.trust = (t.trust + trust).clamp(-1.0, 1.0);
        t.last = month;
    }
}
