//! The whole world at one moment, and how it goes from month to month.

use crate::acts::Nature;
use crate::ideas::*;
use crate::land::{Land, KM2};
use crate::life::{Kinds, Life, Patch};
use crate::log::Log;
use crate::luck::{stir, Luck};
use crate::people::*;
use crate::place::Place;
use crate::plan::Notes;
use crate::things::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Numbers that nobody knows. Each has a range from which tests draw.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Knobs {
    /// how readily people notice what nature does
    pub notice: f32,
    /// how often they try something new, with time to spare
    pub wonder: f32,
    /// how readily they learn from each other, and how often they get it wrong
    pub learn: f32,
    pub slip: f32,
    /// how much crowding adds to sickness
    pub crowd: f32,
    /// how much people like to live near those they like
    pub closeness: f32,
    /// ways of the head switched off, for tests: nothing new is noticed or tried
    pub still: bool,
    /// people give things for other things
    pub deals: bool,
    /// people can take what others have
    pub strife: bool,
    /// people can agree on something
    pub words: bool,
    /// for tests: nobody asks others for food
    #[serde(skip)]
    pub proud: bool,
    /// for tests: nobody counts on what others give for work
    #[serde(skip)]
    pub homely: bool,
    /// for tests: everyone does what was said if they can
    #[serde(skip)]
    pub willing: bool,
    /// for tests: nobody ever catches anything
    #[serde(default)]
    pub hale: bool,
    /// for tests: nobody proposes anything
    #[serde(skip)]
    pub mute: bool,
    /// for tests: nobody can picture more than two parts put together
    #[serde(skip)]
    pub short: bool,
    /// for tests: habits never change
    #[serde(skip)]
    pub rigid: bool,
}
impl Default for Knobs {
    fn default() -> Self {
        Knobs { notice: 1.0, wonder: 1.0, learn: 1.0, slip: 0.04, crowd: 1.0, closeness: 1.0, still: false, deals: true, strife: true, words: true, proud: false, homely: false, mute: false, short: false, hale: false, willing: false, rigid: false }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct World {
    pub seed: u64,
    /// changes when another future is grown from a saved moment
    pub salt: u64,
    /// month 0 is a January
    pub month: i32,
    pub land: Land,
    pub life: Life,
    pub n: Nature,
    pub k: Arc<Kinds>,
    pub ideas: Ideas,
    pub people: Vec<Person>,
    pub free_people: Vec<u32>,
    pub next_person: u32,
    pub hearths: Vec<Hearth>,
    pub free_hearths: Vec<u32>,
    pub next_hearth: u32,
    pub patches: Vec<Patch>,
    pub free_patches: Vec<u32>,
    pub knobs: Knobs,
    pub log: Log,
    /// what people did to each other this month
    pub deeds: Vec<crate::force::Deed>,
    /// what people have seen around them: how often in a year a home comes to its end, and how often someone new comes to a group;
    /// and how often that was this year
    pub often: [f32; 2],
    pub came: (f32, f32),
    /// who told whom to give in or else, was told no, and means to go there: where filed, name, place, and what it would be worth to them
    pub threats: Vec<(u32, u32, u16, f32)>,
    /// what was taken this month from ground that others keep for themselves
    pub crossed: Vec<crate::force::Deed>,
    pub ills: Vec<crate::ills::Ill>,
    pub next_ill: u32,
    pub hands: Vec<crate::marks::Hand>,
    /// for each square: the groups that keep what grows wild there for themselves, and those that keep the ground
    pub claim: Vec<[Vec<u32>; 2]>,
    pub pacts: Vec<crate::pact::Pact>,
    pub free_pacts: Vec<u32>,
    pub next_pact: u32,
    pub group_slot: std::collections::BTreeMap<u32, u32>,
    /// hours of work that went into walls, roads and ditches, by square
    pub works: Vec<[f32; 3]>,
    /// rain this year compared with usual, by square
    pub wet: Vec<f32>,

    // Worked out again from the rest whenever needed.
    pub foods: Vec<u16>,
    pub food_of: Vec<u8>,
    pub here: Vec<Vec<u32>>,
    /// What someone would really have to give for each, heard in the talk that has just failed.
    #[serde(skip)]
    pub heard: f32,
    pub fields_at: Vec<Vec<u32>>,
    pub mouths_at: Vec<f32>,
    pub ha_at: Vec<f32>,
    pub grazed_at: Vec<f32>,
    pub places: Vec<Option<Arc<Place>>>,
    #[serde(skip)]
    pub notes: Notes,
    pub pick: Vec<f32>,
    pub hunt: Vec<f32>,
    pub looked: Vec<i32>,
    /// what is to be seen in each place: the thing, whether nobody there can make it, and at whose home
    #[serde(skip)]
    pub about: Vec<Vec<(DesignId, bool, u32)>>,
    /// how much is made of each fine thing, by part of the land
    pub rares: crate::heads::Rares,
    pub hard_wood: DesignId,
    pub soft_wood: DesignId,
    pub charcoal: DesignId,
    pub stone_coal: DesignId,
}

pub const PATCH_HA: f32 = 0.25;
/// The month of the year in which the first people arrive.
pub const START: usize = 5;

impl World {
    pub fn new(seed: u64, w: usize, h: usize, knobs: Knobs) -> Self {
        let mut n = Nature::new();
        let k = Kinds::new(&mut n.m);
        let land = Land::new(seed, w, h, &n.m);
        let mut life = Life::new(&k, &land, seed);
        // The world begins in early summer.
        for m in (0..12).chain(0..START) {
            life.month(&k, &land, m, &|_| 1.0);
        }
        let foods: Vec<u16> = (0..n.m.stuffs.len() as u16).filter(|&s| k.food(s).cooked > 0.0).collect();
        assert!(foods.len() <= FOODS && k.plants.len() <= SOWN);
        let mut food_of = vec![255u8; n.m.stuffs.len()];
        for (i, &f) in foods.iter().enumerate() {
            food_of[f as usize] = i as u8;
        }
        let c = land.sq.len();
        let bulk = ["hard wood", "soft wood", "charcoal", "coal"].map(|x| n.bulk(x));
        World {
            about: vec![],
            rares: Default::default(),
            seed, salt: 0, heard: 0.0, month: START as i32, life, n, k: Arc::new(k), ideas: Ideas::default(), people: vec![], free_people: vec![], next_person: 0, hearths: vec![], free_hearths: vec![], next_hearth: 0,
            patches: vec![], free_patches: vec![], knobs, log: Log::default(), deeds: vec![], often: [0.04, 0.5], came: (0.0, 0.0), threats: vec![], crossed: vec![], ills: vec![], next_ill: 0, hands: vec![], claim: vec![Default::default(); c], pacts: vec![], free_pacts: vec![], next_pact: 0, group_slot: Default::default(), works: vec![[0.0; 3]; c], wet: vec![1.0; c], foods, food_of, here: vec![vec![]; c], fields_at: vec![vec![]; c], mouths_at: vec![0.0; c],
            ha_at: vec![0.0; c], grazed_at: vec![0.0; c], places: vec![None; c], notes: Notes::default(), pick: vec![0.0; c * 32], hunt: vec![0.0; c * 16], looked: vec![-1; c],
            hard_wood: bulk[0], soft_wood: bulk[1], charcoal: bulk[2], stone_coal: bulk[3], land,
        }
    }

    /// The whole world in a file, and back.
    pub fn save(&self, file: &str) -> std::io::Result<()> {
        let f = std::io::BufWriter::new(std::fs::File::create(file)?);
        bincode::serialize_into(f, self).map_err(std::io::Error::other)
    }
    pub fn load(file: &str) -> std::io::Result<Self> {
        let f = std::io::BufReader::new(std::fs::File::open(file)?);
        let mut w: World = bincode::deserialize_from(f).map_err(std::io::Error::other)?;
        w.n.wake();
        w.log.time = Default::default();
        w.ideas.reindex(&w.n);
        for p in &mut w.pacts {
            p.note_members();
        }
        for h in &mut w.hearths {
            h.gear.sort_unstable_by_key(|i| i.d);
            crate::plan::kinds_made(&w.n.t, &h.plan.cost, &mut h.plan.kinds);
        }
        Ok(w)
    }
    /// A number that is the same only if everything that matters is the same.
    pub fn stamp(&self) -> u64 {
        let mut x = stir(self.month as u64);
        for h in self.alive() {
            for v in [h.id as u64, h.sq as u64, h.facts, h.ways.len() as u64, h.gear.len() as u64, h.fat.to_bits() as u64, h.lean[3].to_bits() as u64, h.food.iter().sum::<f32>().to_bits() as u64] {
                x = stir(x ^ v);
            }
        }
        for v in self.life.parts.iter().chain(&self.life.beasts) {
            x = stir(x ^ v.to_bits() as u64);
        }
        stir(x ^ self.ideas.list.len() as u64)
    }

    pub fn luck(&self, who: u64, stream: u64) -> Luck {
        Luck::new(self.seed ^ stir(self.salt), self.month as u32, who, stream)
    }

    /// What this square has to offer. Looked at anew every few years.
    pub fn place(&mut self, sq: u16) -> Arc<Place> {
        let i = sq as usize;
        if let Some(p) = &self.places[i] {
            if self.month - p.made < 48 {
                return p.clone();
            }
        }
        let p = Arc::new(Place::new(&mut self.n, &self.k, &self.land, &self.life, i, self.month));
        self.places[i] = Some(p.clone());
        p
    }
    /// km to firewood and timber. As the woods go, the walk gets longer.
    pub fn wood_km(&self, i: usize) -> f32 {
        let full = self.life.wood_full[i].max(1.0);
        1.0 + 5.0 * (1.0 - (self.life.wood[i] / full).min(1.0)).powi(2)
    }
    pub fn crowd_near(&self, i: usize) -> f32 {
        self.mouths_at[i] + self.land.near(i).map(|j| self.mouths_at[j]).sum::<f32>()
    }
    /// ha of this square that could be sown.
    pub fn arable(&self, i: usize) -> f32 {
        let s = &self.land.sq[i];
        KM2 * 100.0 * 0.3 * (1.0 - s.steep / 1200.0).max(0.05)
    }
    /// ha this hearth could still sow: what it works already and its part of what nobody works.
    /// Nobody counts on fields far beyond what they have worked so far: seed, cleared ground and practice are lacking.
    pub fn ground(&self, h: &Hearth) -> f32 {
        let i = h.sq as usize;
        let mine: f32 = self.fields_at[i].iter().filter(|&&p| self.patches[p as usize].by == h.id).map(|&p| self.patches[p as usize].ha).sum();
        (mine + (self.arable(i) - self.ha_at[i]).max(0.0) / self.here[i].len().max(1) as f32).min(0.75 + 2.0 * mine)
    }
    pub fn grass(&self, h: &Hearth) -> f32 {
        let i = h.sq as usize;
        (KM2 * 100.0 * (0.2 + 0.6 * self.land.sq[i].open) - self.ha_at[i]).max(0.0) * h.mouths / self.mouths_at[i].max(h.mouths)
    }

    pub fn new_person(&mut self, p: Person) -> u32 {
        let mut p = p;
        p.id = self.next_person;
        p.alive = true;
        self.next_person += 1;
        match self.free_people.pop() {
            Some(i) => {
                self.people[i as usize] = p;
                i
            }
            None => {
                self.people.push(p);
                self.people.len() as u32 - 1
            }
        }
    }
    pub fn new_hearth(&mut self, sq: u16, who: Vec<u32>) -> u32 {
        let h = Hearth {
            id: self.next_hearth, alive: true, born: self.month, sq, since: self.month, who, craft: vec![0.0; BROAD], ease: (0..BROAD).map(|c| crate::ways::eased(c, 0.0)).collect(), speed: HANDS, load: [2.0; TASKS],
            lean: [0.6; 12], round: [(sq, 9.0); 12], fat: 0.4, fed: 1.0, spare: 0.3, moves: 0.3, stale: true, yields: [0.0; SOWN], safe: 0.9, fear: 0.5, raid: 0.7, hurt: 20.0, band: 6.0, usual: 50.0, honest: 0.5, heard_from: NOBODY, margin: 0.3, own_speed: HANDS, well: -10.0, before: -10.0, ..Default::default()
        };
        self.next_hearth += 1;
        let slot = match self.free_hearths.pop() {
            Some(i) => {
                self.hearths[i as usize] = h;
                i
            }
            None => {
                self.hearths.push(h);
                self.hearths.len() as u32 - 1
            }
        };
        self.hearths[slot as usize].slot = slot;
        for i in self.hearths[slot as usize].who.clone() {
            self.people[i as usize].hearth = slot;
        }
        self.here[sq as usize].push(slot);
        slot
    }

    /// The best place for people with nothing but their hands: warm, with much to pick all year round.
    pub fn good_home(&mut self) -> usize {
        let mut best = (0.0, 0);
        for i in 0..self.land.sq.len() {
            let s = self.land.sq[i];
            if !s.land || self.land.near(i).count() < 5 {
                continue;
            }
            // What bare hands find there in each month. A place is only as good as its poor months.
            let mut v = 0.0;
            for m in 0..12 {
                let mut food = 0.0;
                for j in std::iter::once(i).chain(self.land.near(i)) {
                    for p in &self.k.parts {
                        let long = (p.m1 as i32 - p.m0 as i32).rem_euclid(12) + 1;
                        if self.k.food(p.stuff).raw > 0.0 && (m - p.m0 as i32).rem_euclid(12) < long {
                            food += self.life.plant_fit[j * self.life.npl + p.plant as usize].min(1.0) * p.per_km2 / long as f32 * self.k.food(p.stuff).raw * p.hand.min(4.0);
                        }
                    }
                }
                v += (food / 1.0e4).sqrt();
            }
            v *= (1.0 - 0.45 * crate::ways::cold(self.land.warmth(i, 0))).max(0.05);
            if v > best.0 {
                best = (v, i);
            }
        }
        best.1
    }

    /// A few families arrive with empty hands.
    pub fn settle(&mut self, families: usize) {
        let home = self.good_home();
        let mut l = self.luck(0, 50);
        let month = self.month;
        let start = crate::facts::bit(crate::facts::F::Heavy) | crate::facts::bit(crate::facts::F::HardSoft);
        let temper = |l: &mut Luck| (l.between(0.15, 0.85), l.between(0.15, 0.85), l.between(0.15, 0.85));
        for _ in 0..families {
            let mut who = vec![];
            for woman in [true, false] {
                let t = temper(&mut l);
                let p = Person { born: month - (l.between(20.0, 34.0) * 12.0) as i32, woman, mother: NOBODY, father: NOBODY, mate: NOBODY, facts: start, curious: t.0, bold: t.1, friendly: t.2, health: 1.0, due: -1, gave_birth: -999, hand: 0, signs: 0, safe: 0, ill: 0, ..Default::default() };
                who.push(self.new_person(p));
            }
            let (a, b) = (who[0], who[1]);
            self.people[a as usize].mate = b;
            self.people[b as usize].mate = a;
            for _ in 0..l.count(3.2) {
                let t = temper(&mut l);
                let (ma, pa) = (self.people[a as usize].id, self.people[b as usize].id);
                let p = Person { born: month - (l.between(0.5, 13.0) * 12.0) as i32, woman: l.chance(0.5), mother: ma, father: pa, mate: NOBODY, facts: start, curious: t.0, bold: t.1, friendly: t.2, health: 1.0, due: -1, gave_birth: -999, hand: 0, signs: 0, safe: 0, ill: 0, ..Default::default() };
                who.push(self.new_person(p));
            }
            let h = self.new_hearth(home as u16, who);
            // All their lives they have picked, dug and caught what they eat. They remember that winters are hard.
            let h = &mut self.hearths[h as usize];
            for (c, hours) in [(GATHER, 60.0), (ROOTS, 25.0), (HUNT, 10.0), (SNARING, 10.0), (CARRY, 40.0)] {
                h.craft[c] = hours;
            }
            for m in 0..12 {
                h.lean[m] = [2.0, 2.5, 2.5, 2.0, 1.5, 1.0, 0.8, 0.6, 0.5, 0.6, 1.0, 1.5][m];
            }
            h.fat = 0.6;
            // Nobody knows yet how much is right.
            for x in 0..crate::habits::HABITS {
                h.habit[x] = 0.4 * l.bell();
            }
        }
        for i in 0..self.hearths.len() {
            self.gather_heads(i as u32);
        }
        // They know each other.
        for i in 0..self.hearths.len() {
            for j in 0..self.hearths.len() {
                if i != j {
                    let id = self.hearths[j].id;
                    self.hearths[i].feel(j as u32, id, 0.25, 0.25, month);
                }
            }
        }
    }

    /// What everyone at this hearth knows together, and how many mouths and hands there are.
    pub fn gather_heads(&mut self, slot: u32) {
        let h = &mut self.hearths[slot as usize];
        h.facts = 0;
        h.ways.clear();
        for &p in &h.who {
            let p = &self.people[p as usize];
            h.facts |= p.facts;
            h.ways.extend(p.ways.iter().map(|w| w.0));
        }
        // Those who can read have more than their heads hold.
        self.know_signs_in(slot);
        let h = &mut self.hearths[slot as usize];
        if !h.notes.is_empty() && crate::marks::can_say(h.signs, h.facts)[2] >= 1.0 {
            h.ways.extend(h.notes.iter().copied());
        }
        h.ways.sort_unstable();
        h.ways.dedup();
        h.has_fire |= crate::facts::has(h.facts, crate::facts::F::RubFire);
        h.stale = true;
    }

    fn know_signs_in(&mut self, slot: u32) {
        let mut h = std::mem::take(&mut self.hearths[slot as usize]);
        self.know_signs(&mut h);
        self.hearths[slot as usize] = h;
    }

    pub fn alive(&self) -> impl Iterator<Item = &Hearth> {
        self.hearths.iter().filter(|h| h.alive)
    }
    pub fn count(&self) -> usize {
        self.alive().map(|h| h.who.len()).sum()
    }
}
