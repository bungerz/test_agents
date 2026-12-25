//! One month in the life of everyone.

use crate::body::{ages, HOURS, LOAD, OLDEST};
use crate::facts::{has, ALL_FACTS, F};
use crate::habits::{ASK, KEEP, OTHERS, SOW, STAY, STORE};
use crate::ideas::*;
use crate::life::{How, Line, Patch};
use crate::log::Year as Count;
use crate::matter::Kind;
use crate::luck::Luck;
use crate::people::*;
use crate::place::{Place, Raw};
use crate::plan::*;
use crate::things::*;
use crate::ways::cold;
use crate::world::{World, PATCH_HA};

/// One way to get something to eat this month.
#[derive(Clone, Copy, Debug)]
struct Bite {
    /// hours for 1,000 kcal, everything counted
    cost: f32,
    /// what it is worth to keep it for later, in the same measure
    keep: f32,
    kind: u8, // 0 plant part, 1 animal, 2 sown ground, 3 store
    idx: u32,
    sq: u16,
    food: u8,
    kg: f32,
    take: f32, // hours for 1 kg, bringing it home included
    ready: f32,
    kcal: f32,
}

/// Things that nobody holds any more (see `first_come`).
#[derive(Default)]
pub(crate) struct Loose {
    pub food: [f32; FOODS],
    pub gear: Vec<Item>,
    pub herd: Vec<Stock>,
    pub seed: [f32; SOWN],
    pub big: [f32; SOWN],
    pub hold: [f32; SOWN],
    pub hand: u32,
    pub notes: Vec<IdeaId>,
    pub from: u32,
}

/// What a month did to a hearth, for noticing and remembering.
pub struct Traces {
    pub used: [f32; TASKS],
    pub craft: [f32; BROAD],
    pub seeds: bool,
    pub meat: bool,
    pub stored: f32,
    pub made: bool,
}

impl Default for Traces {
    fn default() -> Self {
        Traces { used: [0.0; TASKS], craft: [0.0; BROAD], seeds: false, meat: false, stored: 0.0, made: false }
    }
}

impl Hearth {
    /// Remembers what was fetched from outside with more work than the same food from a field takes.
    fn count_dear(&mut self, b: &Bite, kg: f32) {
        if let Some(c) = self.crop {
            if b.kind < 2 && b.cost > 1.1 * c.all {
                self.seen.dear += kg * b.kcal / c.kcal;
            }
        }
    }
}

impl World {
    pub fn step(&mut self) {
        let clock = std::time::Instant::now();
        let m = self.month.rem_euclid(12) as usize;
        if m == 0 {
            self.weather();
        }
        let k = self.k.clone();
        let wet = std::mem::take(&mut self.wet);
        self.life.month(&k, &self.land, m, &|i| wet[i]);
        self.wet = wet;
        self.fields_grow(m);
        self.look_around();
        if m % 6 == 0 {
            self.count_what_is_seen();
        }
        self.log.time[0] += clock.elapsed().as_secs_f64();
        let mut order: Vec<u32> = (0..self.hearths.len() as u32).filter(|&i| self.hearths[i as usize].alive).collect();
        let mut l = self.luck(0, 3);
        for i in (1..order.len()).rev() {
            order.swap(i, l.below(i + 1));
        }
        if !self.knobs.hale {
            self.sickness();
        }
        if self.knobs.strife {
            let clock = std::time::Instant::now();
            self.strife(&order);
            self.log.time[9] += clock.elapsed().as_secs_f64();
        }
        for &i in &order {
            if !self.hearths[i as usize].alive {
                continue;
            }
            let mut h = std::mem::take(&mut self.hearths[i as usize]);
            self.live(i, &mut h, m);
            self.hearths[i as usize] = h;
        }
        let clock = std::time::Instant::now();
        for &i in &order {
            self.bodies(i, m);
        }
        self.log.time[1] += clock.elapsed().as_secs_f64();
        let clock = std::time::Instant::now();
        self.what_is_about();
        for &i in &order {
            if self.hearths[i as usize].alive {
                self.meet(i);
                if (self.hearths[i as usize].id % 12) as usize == m {
                    self.raise(i);
                    self.look_back(i);
                }
            }
        }
        self.log.time[2] += clock.elapsed().as_secs_f64();
        if self.knobs.words {
            let clock = std::time::Instant::now();
            self.groups(m);
            for &i in &order {
                if !self.knobs.mute && self.hearths[i as usize].alive && ((self.hearths[i as usize].id + 5) % 12) as usize == m {
                    self.speak(i);
                }
            }
            self.log.time[10] += clock.elapsed().as_secs_f64();
        }
        if m == 5 {
            self.pair_up();
        }
        if m == 11 {
            self.year_end();
        }
        self.month += 1;
    }

    fn weather(&mut self) {
        // Wet and dry years come over wide areas, with a memory from year to year.
        let year = self.month / 12;
        let mut l = self.luck(0, 4);
        let all = l.bell();
        let b = crate::land::Bumps::new(crate::luck::stir(self.seed ^ self.salt ^ (year as u64) << 20));
        let (w, h) = (self.land.w, self.land.h);
        for i in 0..w * h {
            let local = (b.get((i % w) as f32, (i / w) as f32, 14.0, 2) - 0.5) * 5.0;
            let dry = (700.0 / self.land.sq[i].rain.max(150.0)).sqrt();
            let x = (0.16 * dry * (0.6 * all + local)).exp();
            self.wet[i] = 0.75 * x + 0.25 * self.wet[i];
        }
    }

    /// Who is where, and how much of each square is in use.
    pub fn look_around(&mut self) {
        for v in &mut self.here {
            v.clear();
        }
        self.mouths_at.iter_mut().for_each(|x| *x = 0.0);
        self.grazed_at.iter_mut().for_each(|x| *x = 0.0);
        let mut nuts = vec![0.0f32; self.grazed_at.len()];
        for (i, h) in self.hearths.iter().enumerate() {
            if h.alive {
                self.here[h.sq as usize].push(i as u32);
                self.mouths_at[h.sq as usize] += h.mouths;
                for s in &h.herd {
                    let b = &self.k.beasts[s.kind as usize];
                    self.grazed_at[h.sq as usize] += s.n * graze(b);
                    nuts[h.sq as usize] += s.n * graze(b) * b.seeds;
                }
            }
        }
        for i in 0..self.here.len() {
            let all = crate::land::KM2 * 100.0;
            let grass = (all * (0.2 + 0.6 * self.land.sq[i].open) - self.ha_at[i]).max(1.0);
            self.life.wild[i] = [1.0 - self.ha_at[i] / all, (1.0 - self.grazed_at[i] / grass).max(0.1), (1.0 - 0.8 * nuts[i] / grass).max(0.2)];
        }
    }

    fn fields_grow(&mut self, m: usize) {
        for i in 0..self.patches.len() {
            let p = &mut self.patches[i];
            if p.ha <= 0.0 {
                continue;
            }
            let sq = p.sq as usize;
            if p.sown > 0.0 && m == ripe_month(&self.k, p.line.kind as usize) as usize {
                let s = &self.land.sq[sq];
                p.ripe = p.promise(&self.k, s.warm, s.rain * self.wet[sq]) * p.ha;
                p.stood = p.ripe;
                self.log.sow[5] += p.ha as f64;
                self.log.sow[6] += p.ripe as f64;
                p.sown = 0.0;
                p.weeded = 0.0;
                p.idle = 0;
            } else if p.ripe > 0.0 {
                // What nobody cuts falls to the ground or is eaten by birds.
                p.ripe *= 0.35 + 0.5 * p.line.hold;
                if p.ripe < 5.0 {
                    p.ripe = 0.0;
                }
            } else {
                p.idle += (p.sown <= 0.0) as u16;
            }
            p.ready *= 0.95;
            p.water *= 0.985;
            p.fenced *= if p.sown > 0.0 { 0.98 } else { 0.85 };
            if p.sown <= 0.0 {
                p.soil += 0.0016 * (1.0 - p.soil).max(0.0);
            }
            if p.idle > 480 {
                // The woods have closed over it.
                p.ha = 0.0;
                self.ha_at[sq] -= PATCH_HA;
                self.fields_at[sq].retain(|&x| x != i as u32);
                self.free_patches.push(i as u32);
            }
        }
    }

    /// How quickly each food is found in this square this month, before anyone's tools and skill.
    fn look_at_square(&mut self, sq: usize) {
        if self.looked[sq] == self.month {
            return;
        }
        self.looked[sq] = self.month;
        for (j, p) in self.k.parts.iter().enumerate() {
            let have = self.life.parts[sq * self.life.np + j];
            let v = if self.k.food(p.stuff).cooked <= 0.0 || have < 20.0 {
                0.0
            } else {
                let thick = p.per_km2 * crate::land::KM2 * if self.k.plants[p.plant as usize].wet { 0.03 } else { 0.6 };
                p.hand * (have / thick).min(1.3).powf(0.6)
            };
            self.pick[sq * 32 + j] = v;
        }
        for (j, b) in self.k.beasts.iter().enumerate() {
            let c = sq * self.life.nb + j;
            let common = b.per_km2 * crate::land::KM2 * if b.place == 2 { 0.5 } else { 0.8 };
            let x = self.life.beasts[c];
            self.hunt[sq * 16 + j] = if x < b.kg { 0.0 } else { b.hour * (x / common).min(1.5) * (1.0 - 0.75 * self.life.shy[c]) * 1.6 };
        }
    }

    /// How fast each kind of work goes with the things they have.
    pub fn grip(&mut self, h: &mut Hearth, p: &Place) {
        h.speed = HANDS;
        let power = Power { beasts: if has(h.facts, F::BeastsPull) { pulling(&self.k, h) } else { 0.0 }, fire: self.fuel_hours(h).0, ..p.power };
        for it in &h.gear {
            if it.n < 0.34 {
                continue;
            }
            let g = self.n.t.get(it.d);
            let machine = driven(&g.can, &power);
            let sp = if machine { speeds(&g.can, ALL_FACTS, &power, true) } else { g.speed };
            for t in 0..TASKS {
                h.speed[t] = h.speed[t].max(sp[t]);
            }
        }
        h.speed[Task::Haul as usize] *= crate::pact::road_help(self.works[h.sq as usize][1]);
        if power.beasts >= 1.0 {
            // Loads on the backs of quiet beasts.
            h.speed[Task::Haul as usize] = h.speed[Task::Haul as usize].max(120.0);
        }
        h.own_speed = h.speed;
        self.use_shared(h, &power);
        h.hired = [false; TASKS];
        for o in &h.offers {
            if let crate::deal::Good::Work(t) = o.what {
                let v = 1.0 / o.asks.max(1e-4);
                if v > h.speed[t as usize] * 1.2 {
                    h.speed[t as usize] = v;
                    h.hired[t as usize] = true;
                }
            }
        }
    }

    /// What their groups keep in this place for all to use.
    fn use_shared(&mut self, h: &mut Hearth, power: &Power) {
        h.shared.clear();
        h.from_shared = 0.0;
        if h.pacts.is_empty() || h.moves > 0.3 {
            return;
        }
        for g in self.all_pacts(h) {
            let p = &self.pacts[g as usize];
            if p.sq != h.sq || p.gear.is_empty() {
                continue;
            }
            for it in p.gear.iter().filter(|x| x.n >= 0.34) {
                let d = self.n.t.get(it.d);
                let sp = if driven(&d.can, power) { speeds(&d.can, ALL_FACTS, power, true) } else { d.speed };
                // Where many want it, there is waiting.
                let wait = (HOURS / it.used.max(1.0)).min(1.0);
                let mut helps = d.can.closed >= 0.5 && d.can.heat_ok >= 700.0;
                for t in 0..TASKS {
                    let v = sp[t] * wait * if t == Task::Haul as usize { crate::pact::road_help(self.works[h.sq as usize][1]) } else { 1.0 };
                    if v > h.speed[t] * 1.02 {
                        h.speed[t] = v;
                        helps = true;
                    }
                }
                if helps {
                    h.shared.push((g, it.d));
                }
            }
        }
        for t in 0..TASKS {
            if h.speed[t] > h.own_speed[t] {
                h.from_shared += 12.0 * h.load[t] * (h.speed[t] / h.own_speed[t].max(1e-3) - 1.0).min(6.0);
            }
        }
    }

    fn live(&mut self, slot: u32, h: &mut Hearth, m: usize) {
        let mut l = self.luck(h.id as u64, 1);
        // Hands and mouths.
        let (mut hands, mut mouths, mut crew) = (0.0f32, 0.0f32, 0.0f32);
        let a = ages();
        for &p in &h.who {
            let p = &self.people[p as usize];
            let age = ((self.month - p.born).max(0) as usize).min(OLDEST - 1);
            let with_child = p.due >= 0 || self.month - p.gave_birth < 18;
            let s = a.strength[age] * (0.3 + 0.7 * p.health) * if with_child { 0.8 } else { 1.0 } * if p.ill > 0 { 0.5 } else { 1.0 };
            hands += s;
            mouths += a.hunger[age] / 66_000.0 * if with_child { 1.15 } else { 1.0 };
            crew += (s > 0.5) as i32 as f32;
        }
        h.mouths = mouths;
        h.hands = hands;
        let place = self.place(h.sq);
        let since = self.month - h.plan.month;
        if h.stale && since >= 3 || h.news && since >= 6 || h.plan.sq != h.sq || since >= 12 || h.plan.raw.is_empty() {
            self.grip(h, &place);
            let clock = std::time::Instant::now();
            self.replan(h);
            self.log.time[3] += clock.elapsed().as_secs_f64();
            self.log.plans += 1;
        }
        // What they put off to work for others has to be done now.
        let total = (hands * HOURS + h.helped + h.free.min(0.0)).max(0.5 * hands * HOURS);
        h.helped = 0.0;
        let mut left = total;
        let mut tr = Traces::default();
        // First of all the few things that give back their trouble within weeks.
        self.make_another(h, &place);
        self.make_things(h, &place, &mut left, &mut tr, true);
        let first = total - left;

        let class = { let kcal: f32 = (0..self.foods.len()).map(|f| h.food[f] * h.ready.get(f).map_or(0.0, |r| r.kcal)).sum(); let x = kcal / (66_000.0 * mouths.max(0.5)); if x < 1.0 { 0 } else if x < 5.0 { 1 } else { 2 } };
        self.log.hours[class][11] += 1.0;
        self.log.hours[class][10] += total as f64;
        self.log.hours[class][4] += first as f64;
        // Water, wood, carrying; keeping warm.
        let want = wants(h, &place);
        let have: [f32; WANTS] = std::array::from_fn(|g| h.gear.iter().map(|i| self.n.t.good(i.d)[g] * i.n.min(1e6)).sum::<f32>());
        let roof = (have[1] / want[1].0).min(1.0);
        let walls = if roof > 0.0 { h.gear.iter().map(|i| &self.n.t.get(i.d).can).filter(|c| c.room > 2.0).map(|c| c.closed).fold(0.0, f32::max) * roof } else { 0.0 };
        let km = self.wood_km(h.sq as usize);
        let work = chores(h, &place, &h.speed, km, walls);
        // Those who gave themselves away for something this month have nothing left for it.
        left = left.max(0.0);
        let work = (work + Self::clean_hours(h)).min(left * 0.6);
        left -= work;
        self.log.hours[class][0] += work as f64;
        let mut before = left;
        // The last piece of a work may take a little longer than the time they have, but never much, and then nothing more gets done.
        let over = |left: f32, what: &str| {
            debug_assert!(left >= -0.35 * total - 1.0, "{what}: {left} hours left of {total}");
            left.max(0.0)
        };
        tr.used[Task::Haul as usize] += work;
        tr.craft[CARRY] += work;
        if h.has_fire {
            let kg = firewood(h, &place, walls);
            self.life.wood[h.sq as usize] -= kg.min(self.life.wood[h.sq as usize]);
            self.log.now.burned += kg;
        }
        let layers = have[0] / (1.6 * mouths.max(0.5));
        let bare = (cold(place.warmth[m]) - layers - if h.has_fire { 0.35 } else { 0.0 } - 0.5 * roof).max(0.0);

        // Food.
        let need = 66_000.0 * mouths * (1.0 + 0.12 * bare);
        if has(h.facts, F::SeedsGrow) {
            for &p in &self.fields_at[h.sq as usize] {
                let q = &self.patches[p as usize];
                if q.by == h.id && q.ripe > 0.0 && ripe_month(&self.k, q.line.kind as usize) as usize == m {
                    h.seen.ripe += q.stood;
                }
            }
        }
        if self.knobs.deals && !self.knobs.proud && has(h.facts, F::DryKeeps) && h.months_of_food() < 0.5 * h.way_of(ASK) && (h.lean[m] > 2.0 || h.fed < 0.98) {
            left -= self.ask_for_food(h, need, 0.7 * left, 0.8, m, &mut tr, &mut l);
        } else if self.knobs.deals && h.by_work > 0.0 {
            // What others give for an hour of their work may be more than an hour out there brings, now or in the lean months.
            let hours = 1150.0 / h.by_work / h.way_of(OTHERS);
            let ahead = if has(h.facts, F::DryKeeps) && has(h.facts, F::SeasonsReturn) { (1..11).filter(|j| h.lean[(m + j) % 12] * 0.95f32.powi(*j as i32) > 1.1 * hours).count() as f32 } else { 0.0 };
            let months = if hours < h.lean[m] { 1.5 } else { 0.0 } + (ahead * h.way_of(STORE)).min(11.0);
            if h.months_of_food() < months - 0.5 {
                left -= self.ask_for_food(h, need, 0.7 * left, months, m, &mut tr, &mut l);
            }
        }
        let clock = std::time::Instant::now();
            self.feed(h, &place, m, need, crew, &mut left, &mut tr, &mut l);
        self.log.time[4] += clock.elapsed().as_secs_f64();
        self.log.hours[class][1] += (before - left) as f64;
        left = over(left, "food");
        before = left;
        self.herd(h, m, &mut left, &mut tr, &mut l);
        self.log.hours[class][2] += (before - left) as f64;
        left = over(left, "herd");
        before = left;
        h.dung = h.dung * 0.95 + 15.0 * h.mouths;
        self.work_fields(h, &place, m, &mut left, &mut tr);
        self.log.hours[class][3] += (before - left) as f64;
        left = over(left, "fields");
        before = left;

        // Things.
        let clock = std::time::Instant::now();
            self.pay_hired(h, &mut left, &mut tr);
            self.make_things(h, &place, &mut left, &mut tr, false);
            if self.knobs.deals {
                let clock = std::time::Instant::now();
                self.make_to_pass_on(h, &mut left, &mut tr);
                self.log.time[9] += clock.elapsed().as_secs_f64();
            }
        self.log.time[5] += clock.elapsed().as_secs_f64();
        self.log.hours[class][4] += (before - left) as f64;
        left = over(left, "things");
        before = left;
        self.wear(h, &place, &mut tr, &mut left);
        self.log.hours[class][4] += (before - left) as f64;
        before = left;

        // Thoughts.
        if !self.knobs.still {
            let clock = std::time::Instant::now();
            self.notice(h, &place, m, &tr, &mut l);
        self.log.time[6] += clock.elapsed().as_secs_f64();
            let clock = std::time::Instant::now();
            self.wonder(h, &place, &mut left, &mut tr, &mut l);
            self.marks(h, &mut left, &mut l);
        self.log.time[7] += clock.elapsed().as_secs_f64();
        }

        self.log.hours[class][5] += (before - left) as f64;
        self.log.hours[class][6] += left as f64;
        h.free = left;
        h.robbed *= 0.96;
        h.hurt *= 1.0 - 0.3 / 12.0;
        h.loot *= 1.0 - 0.3 / 12.0;
        h.lack += ((h.fed < 0.97) as i32 as f32 - h.lack) / 60.0;
        let store: f32 = (0..self.foods.len()).map(|f| h.food[f] * h.dear[f]).sum();
        h.usual += (store - h.usual) / 12.0;
        h.honest = h.who.iter().map(|&p| self.people[p as usize].friendly).sum::<f32>() / h.who.len().max(1) as f32;
        h.scare *= 0.85;
        let health = h.who.iter().map(|&p| self.people[p as usize].health).sum::<f32>() / h.who.len().max(1) as f32;
        let comfort = want.iter().enumerate().map(|(g, x)| {
            let q = if g == FINE { self.finery(h) } else { have[g] } / x.0;
            lacking(g, x.1, 0.0) - lacking(g, x.1, q)
        }).sum::<f32>() * crate::plan::rest(h) / total.max(1.0);
        h.feels(health, left / total.max(1.0), comfort, m);
        // Work that beasts, water, wind and fire do for them, and for those they work for: for the record, and for what burns.
        if h.moves < 0.1 {
            let (power, _) = self.power_of(h, &place);
            let mut wood = 0.0;
            // Only what is driven by something else than hands counts here.
            let help: Vec<([f32; TASKS], &crate::things::Can)> = h.gear.iter().map(|g| g.d).chain(h.shared.iter().map(|x| x.1)).map(|d| &self.n.t.get(d).can).filter(|c| c.turn > 0.0 || c.bind > 0.0 || c.reach > 1.2 || c.roll > 0.0 || c.steam > 0.0)
                .map(|c| (speeds(c, ALL_FACTS, &power, true), c)).collect();
            for t in 0..TASKS {
                if h.load[t] < 1.0 {
                    continue;
                }
                let best = help.iter().map(|(v, c)| (v[t], outside(c, &power, t))).fold((0.0, (0.0, 0.0)), |a, b| if b.0 > a.0 { b } else { a });
                if best.0 >= h.speed[t] * 0.9 {
                    self.log.now.pulled += h.load[t] * best.1.0 * 0.86;
                    wood += h.load[t] * best.1.1;
                }
            }
            if wood > 0.0 {
                self.log.now.burned += wood;
                let with = self.fuel_hours(h).1;
                if with == self.stone_coal {
                    let burns = self.n.m.get(self.n.t.stuff_of(with).unwrap()).p.burn / 16.0;
                    self.dig_out(h.sq, with, wood / burns);
                } else {
                    let there = &mut self.life.wood[h.sq as usize];
                    *there -= wood.min(*there);
                }
            }
        }
        // What the month leaves in body and memory.
        for t in 0..TASKS {
            h.load[t] += 0.08 * (tr.used[t] - h.load[t]);
        }
        for c in 0..BROAD {
            debug_assert!(tr.craft[c] >= 0.0, "less than no practice in {c}");
            h.craft[c] += (tr.craft[c] - h.craft[c]) / 48.0;
        }
        for x in &mut h.special {
            x.1 *= 1.0 - 1.0 / 48.0;
        }
        h.special.retain(|x| x.1 > 0.05);
        h.spare += 0.1 * (left / total.max(1.0) - h.spare);
        for g in &mut h.game {
            *g *= 1.0 - 1.0 / 12.0;
        }
        // Health of everyone here.
        let crowd = self.mouths_at[h.sq as usize];
        let sick = 0.05 * self.knobs.crowd * (1.0 + crowd / 40.0).ln();
        let short = 1.0 - h.fed;
        for &p in &h.who {
            let p = &mut self.people[p as usize];
            let aim = (1.0 - 0.7 * short - 0.09 * bare - 0.04 * (1.0 - roof) * (self.land.sq[h.sq as usize].rain / 900.0).min(1.5) - sick).max(0.05);
            p.health += 0.2 * (aim - p.health) + 0.02 * l.bell();
            p.health = p.health.clamp(0.02, 1.0);
        }
        let clock = std::time::Instant::now();
            self.roam(slot, h, &place, m, &mut l);
        self.log.time[8] += clock.elapsed().as_secs_f64();
    }

    #[allow(clippy::too_many_arguments)]
    fn feed(&mut self, h: &mut Hearth, place: &Place, m: usize, need: f32, crew: f32, left: &mut f32, tr: &mut Traces, l: &mut Luck) {
        let k = self.k.clone();
        let carry = h.ease[CARRY] / h.speed[Task::Haul as usize];
        let by = [How::None, How::Soft, How::Dig, How::Chop].map(|b| by_tool(b, &h.speed));
        let arms: Vec<f32> = k.beasts.iter().map(|b| weapon(b, &h.speed) * crew.max(0.5) / (crew.max(0.5) + b.kg / 130.0)).collect();
        let plans_ahead = has(h.facts, F::DryKeeps) && has(h.facts, F::SeasonsReturn);
        let mut bites: Vec<Bite> = Vec::with_capacity(64);
        let fuel = 0.03 + carry * 0.8;
        // What a food is worth later in the year: the dearest month it could be kept for.
        let closed = h.gear.iter().map(|i| { let c = &self.n.t.get(i.d).can; if c.closed > 0.5 || c.dry > 0.0 && c.kg < 60.0 { c.dry * i.n } else { 0.0 } }).sum::<f32>();
        let mice = if closed > 50.0 * h.mouths { crate::deal::MICE_CLOSED } else { crate::deal::MICE };
        // What lies there already will serve in the dearest months. One more basket is for the dearest month that is left,
        // and who has enough until next year has no use for it.
        let served = h.months_of_food() as usize;
        let later = |keeps: f32, ready: f32, h: &Hearth| -> f32 {
            if !plans_ahead || served >= 11 {
                return 0.0;
            }
            let s = (-1.0 / keeps.max(0.1)).exp() * mice * (1.0 - h.robbed).max(0.3);
            let mut x = 1.0f32;
            let mut dear: [f32; 11] = std::array::from_fn(|j| {
                x *= s;
                h.lean[(m + 1 + j) % 12] * x
            });
            dear.sort_unstable_by(|a, b| b.total_cmp(a));
            (dear[served] - ready).max(0.0)
        };
        let bitten = |cost: f32| cost.is_finite() && cost < 12.0;
        // Where others keep what grows for themselves, it takes nerve to help oneself.
        let nerve: Vec<f32> = place.near.iter().map(|&sq| self.nerve(h, sq as usize, 0)).collect();
        let mut crossed: Vec<(u16, f32)> = vec![];
        let mut home = [0.0f32; 2];
        for (q, &sq) in place.near.iter().enumerate() {
            self.look_at_square(sq as usize);
            let far = if q == 0 { 1.5 } else { 5.5 };
            let walk = if q == 0 { 1.0 } else { 1.25 };
            for (j, p) in k.parts.iter().enumerate() {
                let v = self.pick[sq as usize * 32 + j];
                if v <= 0.0 {
                    continue;
                }
                let food = self.food_of[p.stuff as usize];
                let r = &h.ready[food as usize];
                let c = if p.by == How::Dig { ROOTS } else { GATHER };
                let take = h.ease[c] * walk / (v * by[p.by as usize]) + far * carry;
                let ready = r.hours + r.fuel * fuel;
                let cost = (take * nerve[q] + ready) * 1000.0 / r.kcal.max(1.0);
                if bitten(cost) {
                    bites.push(Bite { cost, keep: later(k.food(p.stuff).keeps, ready * 1000.0 / r.kcal, h), kind: 0, idx: j as u32, sq, food, kg: self.life.parts[sq as usize * self.life.np + j] * 0.9, take, ready, kcal: r.kcal });
                }
            }
            for (j, b) in k.beasts.iter().enumerate() {
                let v = self.hunt[sq as usize * 16 + j] * arms[j];
                if v <= 0.0 {
                    continue;
                }
                let food = self.food_of[if b.place == 2 { k.fish } else { k.meat } as usize];
                let r = &h.ready[food as usize];
                let c = if b.snare >= 1.0 { SNARING } else { HUNT };
                let kcal = b.meat * r.kcal + b.fat * 7500.0;
                let take = h.ease[c] * walk / v + far * carry * 0.8 + 0.05 / h.speed[0];
                let ready = b.meat * (r.hours + r.fuel * fuel);
                let cost = (take * nerve[q] + ready) * 1000.0 / kcal;
                if bitten(cost) {
                    bites.push(Bite { cost, keep: 0.0, kind: 1, idx: j as u32, sq, food, kg: self.life.beasts[sq as usize * self.life.nb + j] * 0.5, take, ready, kcal });
                }
            }
        }
        for &f in &self.fields_at[h.sq as usize] {
            let p = &self.patches[f as usize];
            // What was sown by people who are dead or gone stands there for whoever comes first.
            if p.ripe <= 0.0 || p.by != h.id && !self.nobodys(p) {
                continue;
            }
            let Some(pt) = k.parts.iter().find(|x| x.plant == p.line.kind && k.food(x.stuff).cooked > 0.0) else { continue };
            let food = self.food_of[pt.stuff as usize];
            let r = &h.ready[food as usize];
            let take = h.ease[REAP] / (pt.hand * by[pt.by as usize] * p.reaping(p.ripe / p.ha)) + 0.7 * carry;
            let ready = r.hours + r.fuel * fuel;
            bites.push(Bite { cost: (take + ready) * 1000.0 / r.kcal, keep: later(k.food(pt.stuff).keeps, ready * 1000.0 / r.kcal, h), kind: 2, idx: f, sq: h.sq, food, kg: p.ripe, take, ready, kcal: r.kcal });
        }
        let mut in_store = 0.0;
        for f in 0..self.foods.len() {
            if h.food[f] > 0.05 {
                let r = &h.ready[f];
                let ready = r.hours + r.fuel * fuel;
                let cost = ready * 1000.0 / r.kcal.max(1.0);
                in_store += h.food[f] * r.kcal;
                bites.push(Bite { cost, keep: later(k.food(self.foods[f]).keeps, cost, h), kind: 3, idx: f as u32, sq: h.sq, food: f as u8, kg: h.food[f], take: 0.0, ready, kcal: r.kcal });
            }
        }
        // Milk comes by itself.
        let mut got = 0.0;
        for s in &h.herd {
            let x = &k.beasts[s.kind as usize];
            got += s.n * x.milk * 100.0 / 12.0 * 650.0 * (x.kg / 40.0).powf(0.7) * quiet(x, s.tame).powi(2);
        }
        got = got.min(need * 0.8);
        self.log.eaten_kept += got as f64;
        if let Some(s) = h.herd.first() {
            self.log.bring(s.kind as usize, 3, got);
        }
        let rest = *left * 0.04;
        let month_hours = *left;
        let mut from_store = 0.0f32;
        let mut dearest = 0.0f32;
        let mut wanted = need * (1.0 + 0.15 * (1.0 - h.fat));
        let mut rounds = 0;
        let mut meat = 0.0f32;
        // First what is eaten now, then what is laid by.
        while rounds < 150 {
            rounds += 1;
            // A crumb short is not hungry: whoever went on looking for the last crumb never came to lay anything by.
            let hungry = wanted - got > 300.0;
            // Hours there are for each 1,000 kcal still missing: whoever cannot find enough out there in that time eats what is at home.
            let afford = (*left - rest).max(0.0) * 1000.0 / (wanted - got).max(1.0);
            let costs = |b: &Bite| if b.kind == 3 { b.cost + b.keep } else if b.cost > afford { b.cost + 100.0 } else { b.cost };
            let mut best: Option<usize> = None;
            for (i, b) in bites.iter().enumerate() {
                if b.kg <= 0.01 {
                    continue;
                }
                if hungry {
                    // Taking from the store costs what the food would have been worth later.
                    if best.map_or(true, |j: usize| costs(b) < costs(&bites[j])) {
                        best = Some(i);
                    }
                } else if b.kind != 3 && b.keep > (b.take * 1000.0 / b.kcal) * 1.05 {
                    if best.map_or(true, |j: usize| b.keep - b.take * 1000.0 / b.kcal > bites[j].keep - bites[j].take * 1000.0 / bites[j].kcal) {
                        best = Some(i);
                    }
                }
            }
            let Some(i) = best else {
                self.log.stop[m][0] += !hungry as i32 as f64;
                break;
            };
            let b = bites[i];
            if hungry {
                let per_kg = b.take + b.ready;
                let part = match b.kind { 0 => 0.5, 1 => 0.4, _ => 1.0 };
                let kg = ((wanted - got) / b.kcal).min(b.kg * part).min(((*left - rest) / per_kg).max(0.0));
                if kg <= 0.02 {
                    // Nothing more to be had here, or no time for it. On to the next.
                    if *left - rest <= per_kg * 0.02 {
                        break;
                    }
                    bites[i].kg = 0.0;
                    continue;
                }
                let taken = self.take_bite(h, &b, kg, l, tr);
                if b.kind != 3 {
                    home[(b.kind == 2) as usize] += taken * b.kcal;
                }
                if b.kind < 2 && self.kept_from(h, b.sq as usize, 0) != NOBODY {
                    crossed.push((b.sq as u16, kg * b.take));
                }
                h.count_dear(&b, taken);
                got += taken * b.kcal;
                if b.kind < 3 {
                    self.log.bring(if b.kind == 2 { self.patches[b.idx as usize].line.kind as usize } else { b.idx as usize }, b.kind as usize, taken * b.kcal);
                }
                *left -= kg * per_kg;
                self.log.hours[0][7 + (b.kind == 3) as usize] += (kg * b.ready) as f64;
                self.log.hours[1][7 + (b.kind == 2) as usize + 2 * (b.kind == 1) as usize] += (kg * b.take) as f64;
                tr.craft[COOK] += kg * b.ready * 0.4;
                tr.used[Task::Grind as usize] += kg * b.ready * 0.6;
                tr.craft[GRINDING] += kg * b.ready * 0.6;
                match b.kind {
                    1 => meat += taken * b.kcal,
                    2 => self.log.eaten_sown += (taken * b.kcal) as f64,
                    3 => {
                        from_store += taken * b.kcal;
                        self.log.eaten_stored += (taken * b.kcal) as f64;
                        self.log.eaten_sown += (taken * b.kcal * h.grew(b.food as usize)) as f64;
                    }
                    _ => {}
                }
                if b.kind != 3 {
                    dearest = dearest.max(b.cost);
                }
                self.dearer(&mut bites[i], kg, part);
            } else {
                // Laying by: as long as it will be worth more than the work now, and there is need of it.
                let sold = h.sold_food;
                let lean_need: f32 = sold + h.way_of(STORE) * (1..11).map(|j| if h.lean[(m + j) % 12] > b.cost * 1.1 { need } else { 0.0 }).sum::<f32>();
                let room = (closed * 0.7 + 25.0 * h.mouths) * b.kcal;
                let want = (lean_need * 1.1 - in_store).min(room - in_store);
                if want < 2000.0 {
                    self.log.stop[m][if room < lean_need * 1.1 { 2 } else { 1 }] += 1.0;
                    break;
                }
                let part = match b.kind { 0 => 0.5, _ => 1.0 };
                let kg = (want / b.kcal).min(b.kg * part).min(((*left - rest) / b.take).max(0.0));
                if kg <= 0.5 {
                    if *left - rest <= b.take * 0.5 {
                        self.log.stop[m][3] += 1.0;
                        break;
                    }
                    bites[i].kg = 0.0;
                    continue;
                }
                let taken = self.take_bite(h, &b, kg, l, tr);
                if b.kind != 3 {
                    home[(b.kind == 2) as usize] += taken * b.kcal;
                }
                if b.kind < 2 && self.kept_from(h, b.sq as usize, 0) != NOBODY {
                    crossed.push((b.sq as u16, kg * b.take));
                }
                h.count_dear(&b, taken);
                h.lay_by(b.food as usize, taken, (b.kind == 2) as i32 as f32);
                in_store += taken * b.kcal;
                self.log.bring(if b.kind == 2 { self.patches[b.idx as usize].line.kind as usize } else { b.idx as usize }, b.kind as usize, taken * b.kcal);
                tr.stored += taken;
                *left -= kg * b.take;
                self.log.hours[2][7 + (b.kind == 2) as usize] += (kg * b.take) as f64;
                self.dearer(&mut bites[i], kg, part);
            }
        }
        // Those who mean to sow go out for seed.
        if has(h.facts, F::SeedsGrow) {
            for i in 0..h.plan.food.len() {
                let (From::Field(j), kcal) = h.plan.food[i] else { continue };
                let want = self.patches_wanted(h, j as usize, kcal) * PATCH_HA * k.plants[j as usize].seed * 1.1 - h.seed[j as usize];
                if want <= 0.5 {
                    continue;
                }
                let Some(n) = bites.iter().position(|b| b.kind == 0 && b.kg > 1.0 && b.take < 4.0 && k.parts[b.idx as usize].plant == j && k.food(self.foods[b.food as usize]).seed_of == j) else { continue };
                let b = bites[n];
                let kg = want.min(b.kg * 0.4).min((*left - rest).max(0.0) * 0.5 / b.take);
                if kg > 0.5 {
                    let taken = self.take_wild(h, &b, kg, tr);
                    self.put_aside(h, j as usize, taken, 0.0, 0.0);
                    *left -= kg * b.take;
                    self.dearer(&mut bites[n], kg, 1.0);
                }
            }
        }
        self.log.eaten += got.min(wanted) as f64;
        self.log.flow[0] += got.min(wanted) as f64;
        if home[0] + home[1] > 0.0 {
            h.wild += (home[0] / (home[0] + home[1]) - h.wild) / 12.0;
        }
        if let Some(&(sq, _)) = crossed.first() {
            let hours = crossed.iter().map(|x| x.1).sum::<f32>();
            self.cross(h, sq as usize, 0, hours * 0.5, l);
        }
        // Meat that nobody here can eat before it spoils: some is dried if they know how.
        if got > wanted * 1.02 {
            let over = got - wanted;
            if has(h.facts, F::DryKeeps) || has(h.facts, F::SaltSmoke) {
                let f = self.food_of[k.meat as usize] as usize;
                h.food[f] += 0.5 * over.min(meat) / h.ready[f].kcal.max(500.0);
            }
            got = wanted;
        }
        // Reserves in the body.
        let full = got / need;
        if full >= 1.0 {
            h.fat = (h.fat + (full - 1.0) * 1.0).min(1.0);
            h.fed = 1.0;
        } else {
            let gap = 1.0 - full;
            let from_fat = gap.min(h.fat * 0.6);
            h.fat -= from_fat;
            h.fed = 1.0 - (gap - from_fat);
        }
        wanted = 0.0;
        let _ = wanted;
        // What would they have had to do this month without what lay at home?
        bites.retain(|b| b.kind != 3 && b.kg > 1.0);
        bites.sort_unstable_by(|a, b| a.cost.partial_cmp(&b.cost).unwrap());
        let (mut open, mut hours, mut next) = (from_store.max(0.02 * need), 0.0, 8.0f32);
        for b in &bites {
            let q = open.min(b.kg * b.kcal * 0.5);
            open -= q;
            hours += 1.2 * q * b.cost / 1000.0;
            if hours > 0.9 * month_hours {
                break;
            }
            if open <= 0.0 {
                next = b.cost * 1.1;
                break;
            }
        }
        let next = if full < 0.97 { 8.0 } else { next.max(dearest * 0.9) };
        h.lean[m] += 0.35 * (next.clamp(0.02, 8.0) - h.lean[m]);
        for f in 0..self.foods.len() {
            h.dear[f] = h.food_worth(f, k.food(self.foods[f]).keeps, m);
        }
        // Stores rot, damp gets in, mice come.
        for f in 0..self.foods.len() {
            if h.food[f] > 0.0 {
                let keeps = k.food(self.foods[f]).keeps * if has(h.facts, F::DryKeeps) { 1.0 } else { 0.3 };
                let was = h.food[f];
                h.food[f] *= (-1.0 / keeps.max(0.1)).exp() * mice;
                self.log.flow[1] += ((was - h.food[f]) * h.ready[f].kcal) as f64;
                if h.food[f] < 0.05 {
                    h.food[f] = 0.0;
                }
            }
        }
    }

    /// After some was taken, the rest is harder to find.
    fn dearer(&self, b: &mut Bite, kg: f32, part: f32) {
        let x = (kg / b.kg.max(0.01)).min(1.0);
        b.kg -= kg;
        if b.kind < 2 {
            let f = (1.0 - x * 0.9).max(0.05).powf(if b.kind == 0 { 0.6 } else { 1.0 });
            let old = b.take;
            b.take /= f;
            b.cost += (b.take - old) * 1000.0 / b.kcal;
        }
        let _ = part;
    }

    fn take_wild(&mut self, h: &Hearth, b: &Bite, kg: f32, tr: &mut Traces) -> f32 {
        let _ = h;
        let hours = kg * b.take;
        let k = self.k.clone();
        let p = &k.parts[b.idx as usize];
        match p.by {
            How::Dig => {
                tr.used[Task::Dig as usize] += hours;
                tr.craft[ROOTS] += hours;
            }
            _ => {
                tr.used[Task::CutSoft as usize] += hours * if p.by == How::Soft { 0.6 } else { 0.05 };
                tr.craft[GATHER] += hours;
            }
        }
        let seeds = k.food(p.stuff).seed_of;
        if seeds != crate::life::NO_KIND {
            tr.seeds = true;
        }
        self.life.take_part(b.sq as usize, b.idx as usize, kg)
    }

    /// Really takes it from nature. Returns the kg brought home.
    fn take_bite(&mut self, h: &mut Hearth, b: &Bite, kg: f32, l: &mut Luck, tr: &mut Traces) -> f32 {
        let hours = kg * b.take;
        self.log.flow[4 + b.kind as usize] += (kg * b.kcal) as f64;
        match b.kind {
            0 => {
                let _ = hours;
                let got = self.take_wild(h, b, kg, tr);
                self.keep_seed(h, b.food, got, 0.0, 0.0)
            }
            1 => {
                let k = self.k.clone();
                let x = &k.beasts[b.idx as usize];
                let near = x.near * h.speed[Task::Near as usize];
                let far = x.far * h.speed[Task::Far as usize];
                let snare = x.snare * h.speed[Task::Snare as usize];
                let t = if near >= far && near >= snare { Task::Near } else if far >= snare { Task::Far } else { Task::Snare };
                tr.used[t as usize] += hours;
                tr.used[Task::CutSoft as usize] += 0.05 * hours;
                tr.craft[if x.snare >= 1.0 { SNARING } else { HUNT }] += hours;
                tr.meat = true;
                // Big animals come one at a time: some months none, some months two.
                let mean = kg / x.kg;
                let got = if mean > 8.0 { kg * (1.0 + 0.3 * l.bell()).max(0.2) } else {
                    let (mut c, mut q, limit) = (0, l.unit().max(1e-9), (-mean).exp());
                    while q > limit && c < 40 {
                        c += 1;
                        q *= l.unit().max(1e-9);
                    }
                    c as f32 * x.kg
                };
                let got = self.life.take_beast(&k, b.sq as usize, b.idx as usize, got);
                for (g, part) in [x.hide, x.bone, x.sinew, x.horn, x.fat].into_iter().enumerate() {
                    h.game[g] += got * part * 0.6;
                }
                // Young ones are sometimes brought home alive, also to join the few that are there already.
                let there = h.herd.iter().find(|y| y.kind == b.idx as u8).map_or(0.0, |y| y.n);
                if has(h.facts, F::FedStay) && x.calm > 0.3 && got > 0.0 && there < 4.0 && l.chance(0.15 * x.calm) {
                    self.log.beasts[(x.pull < 1.0) as usize][7] += 2.0f32.min((got / x.kg).ceil()).max(1.0) as f64 + (there == 0.0) as i32 as f64;
                    h.add_stock(Stock { kind: b.idx as u8, n: 2.0f32.min((got / x.kg).ceil()).max(1.0) + (there == 0.0) as i32 as f32, tame: 0.0 });
                    h.stale |= there == 0.0;
                }
                got
            }
            2 => {
                tr.used[Task::CutSoft as usize] += hours * 0.8;
                tr.craft[REAP] += hours;
                tr.seeds = true;
                let cut = h.speed[Task::CutSoft as usize] > 0.5;
                let p = &mut self.patches[b.idx as usize];
                let got = kg.min(p.ripe);
                self.log.sow[7] += got as f64;
                h.seen.cut += got * (p.by == h.id) as i32 as f32;
                p.ripe -= got;
                if p.ripe < 2.0 {
                    p.ripe = 0.0;
                }
                let ha = p.ha;
                // The next seed comes from the best and from what still hung on the stalk.
                let mut line = p.line;
                crate::life::select(&mut line, cut, true);
                p.tire(&self.k, got / ha);
                self.keep_seed(h, b.food, got, line.big, line.hold)
            }
            _ => {
                h.food[b.food as usize] -= kg;
                kg
            }
        }
    }

    /// Those who mean to sow put seed aside first.
    fn keep_seed(&mut self, h: &mut Hearth, food: u8, got: f32, big: f32, hold: f32) -> f32 {
        if !has(h.facts, F::SeedsGrow) {
            return got;
        }
        let kind = self.k.food(self.foods[food as usize]).seed_of;
        if kind == crate::life::NO_KIND {
            return got;
        }
        let kcal = h.plan.food.iter().find(|f| f.0 == From::Field(kind)).map_or(0.0, |f| f.1);
        if kcal <= 0.0 {
            return got;
        }
        let want = self.patches_wanted(h, kind as usize, kcal) * PATCH_HA * self.k.plants[kind as usize].seed * 1.1;
        let aside = (want - h.seed[kind as usize]).clamp(0.0, got * 0.5);
        self.put_aside(h, kind as usize, aside, big, hold);
        self.log.flow[2] += (aside * h.ready[food as usize].kcal) as f64;
        got - aside
    }
    /// Seed of this sort goes to the rest of the seed.
    fn put_aside(&self, h: &mut Hearth, j: usize, kg: f32, big: f32, hold: f32) {
        if kg > 0.0 {
            let part = kg / (h.seed[j] + kg);
            h.big[j] += part * (big - h.big[j]);
            h.hold[j] += part * (hold - h.hold[j]);
            h.seed[j] += kg;
        }
    }

    /// How many patches of this plant would give what the plan asks of it?
    pub fn patches_wanted(&self, h: &Hearth, j: usize, kcal: f32) -> f32 {
        let stuff = self.k.parts.iter().find(|x| x.plant as usize == j && self.k.food(x.stuff).cooked > 0.0).unwrap().stuff;
        let r = &h.ready[self.food_of[stuff as usize] as usize];
        let net = (h.yields[j] * h.safe - self.k.plants[j].seed).max(20.0) * PATCH_HA;
        (h.way_of(SOW) * kcal / (net * r.kcal.max(100.0))).ceil().min(80.0)
    }

    fn work_fields(&mut self, h: &mut Hearth, place: &Place, m: usize, left: &mut f32, tr: &mut Traces) {
        if !has(h.facts, F::SeedsGrow) {
            return;
        }
        let k = self.k.clone();
        let plan: Vec<(usize, f32)> = h.plan.food.iter().filter_map(|f| if let From::Field(j) = f.0 { Some((j as usize, f.1)) } else { None }).collect();
        for (j, kcal) in plan {
            let ripe = ripe_month(&k, j) as usize;
            let wait = (ripe + 12 - m) % 12;
            let sow_time = if k.parts.iter().any(|x| x.plant as usize == j && x.by == How::Dig) { 5..=7 } else { 7..=9 };
            if sow_time.contains(&wait) {
                let want = self.patches_wanted(h, j, kcal) as usize;
                let mine: Vec<u32> = self.fields_at[h.sq as usize].iter().copied().filter(|&p| self.patches[p as usize].by == h.id).collect();
                let mut sown = mine.iter().filter(|&&p| self.patches[p as usize].sown > 0.0 && self.patches[p as usize].line.kind == j as u8).count();
                let mut tries = 0;
                self.log.sow[0] += want.saturating_sub(sown) as f64;
                while sown < want && *left > 8.0 && tries < 90 {
                    tries += 1;
                    let seed = k.plants[j].seed * PATCH_HA;
                    if h.seed[j] < seed {
                        // Grain from the store can be sown as well as eaten.
                        if let Some(f) = (0..self.foods.len()).find(|&f| k.food(self.foods[f]).seed_of == j as u8) {
                            let q = (seed - h.seed[j]).min(h.food[f] * 0.5);
                            h.food[f] -= q;
                            h.seed[j] += q;
                            self.log.flow[2] += (q * h.ready[f].kcal) as f64;
                        }
                    }
                    if h.seed[j] < seed * 0.6 {
                        self.log.sow[1] += 1.0;
                        break;
                    }
                    let Some((p, clear)) = self.find_ground(h, j) else {
                        self.log.sow[2] += 1.0;
                        break;
                    };
                    // Clearing, breaking the ground, sowing.
                    let dig = if has(h.facts, F::BareGrows) { 150.0 * PATCH_HA * (1.0 - 0.45 * self.patches[p as usize].ready) / h.speed[Task::Dig as usize] * h.ease[BREAK_GROUND] } else { 1.5 };
                    let fell = clear / h.speed[Task::Chop as usize] * h.ease[FELL];
                    let hours = dig + fell + 7.0 * PATCH_HA * h.ease[TEND];
                    if hours > *left * 1.3 {
                        self.log.sow[3] += 1.0;
                        if clear > 0.0 {
                            self.give_up_ground(p);
                        }
                        break;
                    }
                    *left -= hours;
                    tr.used[Task::Dig as usize] += dig;
                    tr.used[Task::Chop as usize] += fell;
                    tr.craft[BREAK_GROUND] += dig;
                    tr.craft[FELL] += fell;
                    let s = h.seed[j].min(seed);
                    h.seed[j] -= s;
                    let q = &mut self.patches[p as usize];
                    q.by = h.id;
                    q.by_slot = h.slot;
                    q.line = Line { kind: j as u8, big: h.big[j], hold: h.hold[j], ..Default::default() };
                    q.sown = s;
                    q.sown_month = m as u8;
                    q.ready = if has(h.facts, F::BareGrows) { 1.0 } else { 0.1 };
                    q.weeded = 0.0;
                    q.idle = 0;
                    sown += 1;
                    self.better_ground(h, j, p, left, tr);
                    self.log.sow[4] += 1.0;
                }
            }
            if wait == 3 && has(h.facts, F::BareGrows) {
                for p in self.fields_at[h.sq as usize].clone() {
                    let q = &mut self.patches[p as usize];
                    if q.by == h.id && q.sown > 0.0 && q.line.kind == j as u8 {
                        let hours = 100.0 * PATCH_HA * (0.3 / h.speed[Task::Dig as usize]).powf(0.5).min(2.0) * h.ease[TEND];
                        let part = (*left / hours).clamp(0.0, 1.0);
                        q.weeded = part;
                        *left -= hours * part;
                        tr.used[Task::Dig as usize] += hours * part * 0.5;
                        tr.craft[TEND] += hours * part;
                    }
                }
            }
            if wait == 0 {
                // How much came of it? (Reaping happens with the other food.)
                let (mut kg, mut ha) = (0.0, 0.0);
                for &p in &self.fields_at[h.sq as usize] {
                    let q = &self.patches[p as usize];
                    if q.by == h.id && q.line.kind == j as u8 && q.idle == 0 && q.sown == 0.0 {
                        kg += q.stood;
                        ha += q.ha;
                    }
                }
                if ha > 0.0 {
                    let real = kg / ha / self.first_guess(h, place, j).max(1.0);
                    self.count_crop(h, kg);
                    h.grown[j] = if h.grown[j] == 0.0 { real.clamp(0.1, 5.0) } else { h.grown[j] + 0.35 * (real - h.grown[j]) };
                }
            }
        }
    }

    /// Is nobody left here who worked this patch?
    fn nobodys(&self, q: &Patch) -> bool {
        self.hearths.get(q.by_slot as usize).map_or(true, |o| !o.alive || o.id != q.by || o.sq != q.sq)
    }

    /// Ground to sow: what they worked before, what nobody works any more, what others worked last, or new ground (kg of trees to fell).
    /// Nothing keeps anyone from digging where others dug last year. Those others may mind, and what comes of that
    /// people know only from how it went before.
    fn find_ground(&mut self, h: &Hearth, j: usize) -> Option<(u32, f32)> {
        let sq = h.sq as usize;
        let mut l = self.luck(h.id as u64, 31);
        // Everything is weighed in hours: what the harvest saves against clearing, digging and trouble.
        let kcal = self.k.parts.iter().find(|x| x.plant as usize == j && self.k.food(x.stuff).cooked > 0.0).map_or(0.0, |x| h.ready[self.food_of[x.stuff as usize] as usize].kcal);
        let worth = h.yields[j] * PATCH_HA * kcal / 1000.0 * h.lean.iter().sum::<f32>() / 12.0 * 0.7;
        let loose = has(h.facts, F::BareGrows);
        let dig = |ready: f32| if loose { 150.0 * PATCH_HA * (1.0 - 0.45 * ready) / h.speed[Task::Dig as usize] * h.ease[BREAK_GROUND] } else { 1.5 };
        let land = &self.land.sq[sq];
        let new_soil = (land.soil * 1.1).min(1.3);
        let trees = ((1.0 - land.open).max(0.0) * 60_000.0 * PATCH_HA * 0.02).max(1.0);
        let fell = trees / h.speed[Task::Chop as usize] * h.ease[FELL];
        let room = self.arable(sq) - self.ha_at[sq] > PATCH_HA;
        // Some say that all the ground here is for them.
        let kept = self.kept_from(h, sq, 1) != NOBODY;
        let risk = if kept { 40.0 * (self.nerve(h, sq, 1) - 1.0) } else { 0.0 };
        let new = if room { worth * new_soil - dig(0.0) - fell - risk } else { f32::MIN };
        // How good, which patch, and what its loss means to those who worked it last.
        let mut best: (f32, u32, f32) = (new, NOBODY, 0.0);
        let mut others = 0;
        let all = &self.fields_at[sq];
        let from = l.below(all.len().max(1));
        for &p in all[from..].iter().chain(&all[..from]) {
            let q = &self.patches[p as usize];
            if q.sown > 0.0 || q.ripe > 0.0 {
                continue;
            }
            let mut v = worth * q.soil - dig(q.ready);
            let mut lost = 0.0;
            if q.by != h.id {
                v -= risk;
                if !self.nobodys(q) {
                    // They look at a few of these, not at all.
                    others += 1;
                    if others > 6 || v <= best.0 {
                        continue;
                    }
                    // Other ground can be made ready, if there is any. And who has not been there for long counts on it less.
                    lost = if room { dig(0.0) + fell - dig(q.ready) } else { worth * q.soil }.max(0.0) / (1.0 + q.idle as f32 / 12.0);
                    v -= self.trouble(h, &self.hearths[q.by_slot as usize], lost);
                    if v <= 0.0 {
                        continue;
                    }
                }
            }
            if v > best.0 {
                best = (v, p, lost);
            }
        }
        if best.1 != NOBODY {
            let q = &self.patches[best.1 as usize];
            if best.2 > 0.0 {
                let (to, id) = (q.by_slot, q.by);
                self.crossed.push(crate::force::Deed { harm: crate::force::Harm::Ground, doer: (h.slot, h.id), to: (to, id), hours: best.2, seen: true, settled: 0.0 });
                self.log.now.dug += 1;
            }
            if kept && self.patches[best.1 as usize].by != h.id {
                self.cross(h, sq, 1, 20.0, &mut l);
            }
            return Some((best.1, 0.0));
        }
        if !room {
            return None;
        }
        let new = Patch {
            sq: h.sq, by: h.id, by_slot: h.slot, ha: PATCH_HA, line: Line { kind: j as u8, ..Default::default() }, sown: 0.0, sown_month: 0, ready: 0.0, soil: new_soil, water: 0.0, weeded: 0.0, fenced: 0.0, ripe: 0.0, stood: 0.0, idle: 0,
        };
        let i = match self.free_patches.pop() {
            Some(i) => {
                self.patches[i as usize] = new;
                i
            }
            None => {
                self.patches.push(new);
                self.patches.len() as u32 - 1
            }
        };
        self.fields_at[sq].push(i);
        self.ha_at[sq] += PATCH_HA;
        if kept {
            self.cross(h, sq, 1, 20.0, &mut l);
        }
        Some((i, trees))
    }
    /// Dung, water and thorns, where people know what they do and think them worth the work.
    fn better_ground(&mut self, h: &mut Hearth, j: usize, p: u32, left: &mut f32, tr: &mut Traces) {
        let sq = h.sq as usize;
        let k = self.k.clone();
        let q = self.patches[p as usize];
        let kcal = k.parts.iter().find(|x| x.plant as usize == j && k.food(x.stuff).cooked > 0.0).map_or(0.0, |x| h.ready[self.food_of[x.stuff as usize] as usize].kcal);
        // Hours of finding food that this harvest is expected to save.
        let dear = h.lean.iter().sum::<f32>() / 12.0;
        let worth = h.yields[j] * PATCH_HA * kcal / 1000.0 * dear * 0.7;
        let carry = h.ease[CARRY] / h.speed[Task::Haul as usize];
        if has(h.facts, F::FeedSoil) && h.dung > 100.0 && q.soil < 1.2 {
            let kg = h.dung.min(10_000.0 * PATCH_HA);
            let hours = kg * (0.5 * carry + 0.004);
            let more = 0.08 * kg / (10_000.0 * PATCH_HA);
            // It lasts for a few harvests.
            if hours < *left * 0.5 && worth * more / q.soil.max(0.2) * 4.0 > hours {
                h.dung -= kg;
                *left -= hours;
                tr.used[Task::Haul as usize] += hours;
                tr.craft[TEND] += hours;
                self.patches[p as usize].soil += more;
            }
        }
        if has(h.facts, F::WaterGrows) && q.water < 0.7 && self.land.sq[sq].river > 0.3 {
            let s = &self.land.sq[sq];
            let (now, then) = (crate::life::grows(&k.plants[j], s.warm, s.rain, q.water), crate::life::grows(&k.plants[j], s.warm, s.rain, 1.0));
            let hours = 120.0 * PATCH_HA * (1.0 - q.water) / h.speed[Task::Dig as usize] * h.ease[EARTH];
            let wet: f32 = self.fields_at[sq].iter().map(|&x| self.patches[x as usize].water * PATCH_HA).sum();
            if then > now * 1.1 && worth * (then / now.max(0.1) - 1.0) * 6.0 > hours && hours < *left && wet < s.river * 150.0 {
                *left -= hours;
                tr.used[Task::Dig as usize] += hours;
                tr.craft[EARTH] += hours;
                self.patches[p as usize].water = 1.0;
            }
        }
        if has(h.facts, F::ThornsStop) && q.fenced < 0.5 {
            let hours = 40.0 * PATCH_HA * (10.0 / h.speed[Task::Chop as usize]).sqrt().min(1.6) * h.ease[BUILD];
            if worth * 0.3 > hours && hours < *left {
                *left -= hours;
                tr.used[Task::Chop as usize] += hours * 0.5;
                tr.craft[BUILD] += hours;
                self.patches[p as usize].fenced = 1.0;
            }
        }
    }
    fn give_up_ground(&mut self, p: u32) {
        let sq = self.patches[p as usize].sq as usize;
        if self.patches[p as usize].idle == 0 && self.patches[p as usize].sown == 0.0 && self.patches[p as usize].ready == 0.0 {
            self.patches[p as usize].ha = 0.0;
            self.ha_at[sq] -= PATCH_HA;
            self.fields_at[sq].retain(|&x| x != p);
            self.free_patches.push(p);
        }
    }

    fn herd(&mut self, h: &mut Hearth, _m: usize, left: &mut f32, tr: &mut Traces, l: &mut Luck) {
        // Animals are counted in parts of one, as the young grow and the old weaken. Where less than one is left,
        // it is either there or not.
        for s in h.herd.iter_mut().filter(|s| s.n < 1.0) {
            let n = l.chance(s.n) as i32 as f32;
            self.log.beasts[(self.k.beasts[s.kind as usize].pull < 1.0) as usize][16] += (s.n - n) as f64;
            s.n = n;
        }
        h.herd.retain(|s| s.n >= 1.0);
        if h.herd.is_empty() {
            return;
        }
        let k = self.k.clone();
        let sq = h.sq as usize;
        let grass = (crate::land::KM2 * 100.0 * (0.2 + 0.6 * self.land.sq[sq].open) - self.ha_at[sq]).max(1.0);
        let fed = (grass * self.wet[sq] / self.grazed_at[sq].max(0.1)).min(1.0);
        let food = self.food_of[k.meat as usize] as usize;
        let mut herd = std::mem::take(&mut h.herd);
        for Stock { kind: b, n, tame } in &mut herd {
            let x = &k.beasts[*b as usize];
            let care = kept(x, *tame, h).1 / 12.0 * *n;
            let q = quiet(x, *tame);
            h.dung += *n * x.kg * 0.75;
            let part = (*left / care.max(0.01)).clamp(0.0, 1.0);
            *left -= care * part;
            tr.craft[HERDING] += care * part;
            // Wild ones run off when they can. A fence of thorns stops most of them.
            let off = if has(h.facts, F::ThornsStop) { 0.005 } else { 0.02 } * (1.0 - q);
            {
                let c = &mut self.log.beasts[(x.pull < 1.0) as usize];
                let n = *n as f64;
                c[0] += n * (breeds(x, *tame) / 12.0 * (2.0 * fed - 1.0) * part) as f64;
                c[1] += n * 0.004;
                c[2] += n * 0.05 * (1.0 - part) as f64;
                c[3] += n * off as f64;
                c[10] += n;
                c[11] += n * fed as f64;
                c[12] += n * part as f64;
            }
            *n += *n * (breeds(x, *tame) / 12.0 * (2.0 * fed - 1.0) * part - 0.004 - 0.05 * (1.0 - part) - off);
            // The ones that fight or flee are eaten first, so the young are a little quieter each time.
            let pick = if has(h.facts, F::LikeParents) { 0.03 } else { 0.01 };
            *tame += pick / 12.0 * (x.young / 0.3).min(1.5) * (1.0 - *tame);
            // As many as they have hands, grass and use for.
            let plan = h.plan.food.iter().find(|f| f.0 == From::Kept(*b)).map_or(0.0, |f| f.1);
            let aim = (plan / kept(x, *tame, h).0).max(3.0);
            let kill = if h.fed < 0.95 { (*n * 0.3).max(1.0).min(*n) } else if *n > aim * 1.15 + 1.0 { *n - aim } else if *n >= aim { *n * 0.2 * x.young / 12.0 } else { 0.0 };
            let kill = if kill < 1.0 { l.count(kill) as f32 } else { kill.floor() }.min(*n);
            if kill >= 1.0 {
                let c = &mut self.log.beasts[(x.pull < 1.0) as usize];
                c[if h.fed < 0.95 { 4 } else if *n > aim * 1.15 + 1.0 { 5 } else { 6 }] += kill as f64;
                if h.fed >= 0.95 && aim <= 3.0 {
                    c[13] += kill as f64;
                }
                *n -= kill;
                let kcal = kill * x.kg * (x.meat * h.ready[food].kcal + x.fat * 7500.0);
                self.log.eaten_kept += kcal as f64;
                self.log.bring(*b as usize, 3, kcal);
                h.food[food] += kcal / h.ready[food].kcal.max(500.0);
                for (g, part) in [x.hide, x.bone, x.sinew, x.horn, x.fat].into_iter().enumerate() {
                    h.game[g] += kill * x.kg * part;
                }
            }
        }
        h.herd = herd;
    }

    /// Makes what is worth its trouble, as far as there is time. `soon`: only what gives back its trouble within six weeks.
    fn make_things(&mut self, h: &mut Hearth, place: &Place, left: &mut f32, tr: &mut Traces, soon: bool) {
        let mut changed = false;
        // What nobody wants any more is left unfinished.
        if h.doing.map_or(false, |x| !h.plan.wish.iter().any(|w| w.d == x.0)) {
            h.doing = None;
        }
        for i in 0..h.plan.wish.len() {
            let w = h.plan.wish[i];
            if w.cost <= 0.0 {
                continue;
            }
            let have = h.has(w.d);
            let one = w.n <= 1.0;
            let mut missing = if one { if have >= 0.34 { 0.0 } else { 1.0 } } else { w.n - have };
            let mut what = |k: usize, hours: f32| if !soon { self.log.wishes[k][0] += 1.0; self.log.wishes[k][1] += hours as f64 };
            if missing <= 0.12 * w.n && missing < 1.0 {
                what(0, 0.0);
                continue;
            }
            // How far along is the one they work on? Many things are made one after the other.
            let share = match h.doing { Some((d, x)) if d == w.d && x < 1.0 => x, _ => 0.0 };
            let piece = w.cost / w.n * missing.min(1.0);
            let can = (*left * 0.8).max(0.0);
            if missing >= 2.0 && missing * piece - share * piece > can {
                missing = (can / piece + share).floor().clamp(1.0, missing);
            }
            let hours = w.cost * missing / w.n;
            let months = self.n.t.months(w.d).min(if self.n.t.get(w.d).can.kg > 6.0 { 1.0 / h.moves.max(0.01) } else { 60.0 }).min(60.0);
            if w.gain * months < hours || soon && (w.gain * 1.5 < hours || hours > 0.2 * *left) {
                what(1, hours);
                continue;
            }
            // Parts that come from others are fetched first.
            let mut hours = hours;
            let parts = if self.knobs.deals { self.leaves(h, w.d, (missing - share * missing.min(1.0)).max(0.0), false) } else { vec![] };
            if !parts.is_empty() {
                let mut ok = true;
                for (d, q) in parts {
                    let have = if d == w.d { 0.0 } else { h.has(d) };
                    if have >= q * 0.99 {
                        continue;
                    }
                    let q = if self.n.t.is_bulk(d) { q - have } else { (q - have).ceil() };
                    let guess = h.cost_of(d) * q;
                    // If not all of it can be had now, some of it: the rest next month.
                    let mut some = None;
                    for part in [1.0, 0.4, 0.1] {
                        // Is it still worth it at what they now know it takes?
                        if part < 1.0 && w.gain * months < hours - guess + h.offers.iter().find(|o| o.what == crate::deal::Good::Thing(d)).map_or(0.0, |o| o.asks) * q {
                            break;
                        }
                        let q = if self.n.t.is_bulk(d) { q * part } else { (q * part).floor() };
                        if q <= 0.0 {
                            break;
                        }
                        some = self.buy(h, crate::deal::Good::Thing(d), q, *left, tr).map(|now| (now, part));
                        if some.is_some() || !h.offers.iter().any(|o| o.what == crate::deal::Good::Thing(d)) {
                            break;
                        }
                    }
                    match some {
                        Some((now, part)) => {
                            *left -= now;
                            hours = (hours - guess * part).max(0.0);
                            ok = part == 1.0;
                        }
                        None => {
                            ok = false;
                            h.news = true;
                        }
                    }
                    if !ok {
                        break;
                    }
                }
                changed |= ok;
                // One part may have gone for another in the meantime.
                let bought = h.plan.cost.binary_search_by_key(&w.d, |x| x.d).map_or(true, |i| h.plan.cost[i].idea == BOUGHT);
                if ok && !bought {
                    let q = (missing - share * missing.min(1.0)).max(0.0);
                    ok = self.leaves(h, w.d, q, false).iter().all(|&(x, n)| h.has(x) >= 0.99 * n);
                }
                if !ok || h.cost_of(w.d) >= FAR || h.plan.cost.binary_search_by_key(&w.d, |x| x.d).map_or(true, |i| h.plan.cost[i].idea == BOUGHT) {
                    if !soon {
                        let k = if ok { 4 } else { 2 };
                        self.log.wishes[k][0] += 1.0;
                        self.log.wishes[k][1] += hours as f64;
                    }
                    continue;
                }
            }
            let can = (*left * 0.8).max(0.0);
            let need = (hours - share * piece).max(0.0);
            if !soon {
                let k = if need > can { 3 } else { 4 };
                self.log.wishes[k][0] += 1.0;
                self.log.wishes[k][1] += need as f64;
            }
            if need > can {
                // A long piece of work goes on next month, one at a time.
                if can > 5.0 && h.doing.map_or(true, |x| x.0 == w.d) {
                    let more = (can / piece.max(0.01)).min(1.0 - share);
                    h.doing = Some((w.d, share + more));
                    *left -= can;
                    self.made_by(h, w.d, missing.min(1.0) * more, tr);
                    break;
                }
                continue;
            }
            *left -= need;
            self.made_by(h, w.d, (missing - share * missing.min(1.0)).max(0.0), tr);
            if h.doing.map_or(false, |x| x.0 == w.d) {
                h.doing = None;
            }
            if one {
                h.gear.retain(|g| g.d != w.d);
            }
            h.give_gear(w.d, missing);
            changed = true;
        }
        if changed {
            tr.made = true;
            self.grip(h, place);
            self.ready_again(h);
        }
    }
    /// Work done with someone else's mill, plough or cart has to be made good.
    fn pay_hired(&mut self, h: &mut Hearth, left: &mut f32, tr: &mut Traces) {
        for t in 0..TASKS {
            if !h.hired[t] || tr.used[t] < 0.5 {
                continue;
            }
            let hours = tr.used[t];
            let units = hours * h.speed[t];
            tr.used[t] = 0.0;
            match self.buy(h, crate::deal::Good::Work(t as u8), units, *left + hours, tr) {
                // Their own hours went into what they gave for it.
                Some(now) => *left += hours - now,
                None => {
                    // Then it has to be done the slow way after all.
                    let slow = units / h.own_speed[t].max(1e-3);
                    *left = (*left - (slow - hours)).max(0.0);
                    tr.used[t] = slow.min(*left + hours);
                    h.speed[t] = h.own_speed[t];
                    h.hired[t] = false;
                }
            }
        }
    }
    pub(crate) fn ready_again(&mut self, h: &mut Hearth) {
        let fuel = 0.03 + 0.8 * h.ease[CARRY] / h.speed[Task::Haul as usize];
        h.ready = all_ready(&self.k, &self.foods, h.facts, h.has_fire, &h.speed, fuel);
    }

    /// Follows a thing back to what it was made of and with: practice for the hands, wear for the tools, stone from the ground.
    pub fn made_by(&mut self, h: &mut Hearth, d: DesignId, q: f32, tr: &mut Traces) {
        let mut todo = vec![(d, q)];
        let mut steps = 0;
        while let Some((d, q)) = todo.pop() {
            steps += 1;
            if steps > 60 || q < 1e-3 {
                continue;
            }
            // Leftovers and scrap first.
            let mut q = q;
            if steps > 1 && self.n.t.is_bulk(d) {
                let old = h.has(d).min(q);
                if old > 0.0 {
                    h.take_gear(d, old);
                    q -= old;
                    if q < 1e-3 {
                        continue;
                    }
                }
            }
            let Ok(i) = h.plan.cost.binary_search_by_key(&d, |m| m.d) else {
                if d == self.hard_wood || d == self.soft_wood {
                    let kg = q.min(self.life.wood[h.sq as usize]);
                    self.life.wood[h.sq as usize] -= kg;
                    tr.used[Task::Chop as usize] += q / h.speed[Task::Chop as usize];
                    tr.craft[FELL] += q / h.speed[Task::Chop as usize];
                } else {
                    if let Some(i) = self.from_beasts(d) {
                        h.game[i] = (h.game[i] - q).max(0.0);
                    } else {
                        self.dig_out(h.sq, d, q);
                    }
                }
                continue;
            };
            let x = h.plan.cost[i];
            if x.idea == BOUGHT {
                self.log.nothing += ((q - h.has(d)).max(0.0) * self.n.t.get(d).can.kg) as f64;
                h.take_gear(d, q);
                continue;
            }
            let Ok(o) = self.n.look(&x.way) else { continue };
            let o = self.n.outcome(o);
            let Some(made) = o.made.iter().find(|m| m.0 == d).or(o.made.first()) else { continue };
            let runs = q / made.1.max(0.001);
            let idea = self.ideas.get(x.idea);
            let hours = runs * o.hours;
            tr.craft[idea.craft as usize] += hours;
            let room = h.special.len() < 40;
            match h.special.iter_mut().find(|s| s.0 == idea.special) {
                Some(s) => s.1 += hours / 48.0,
                None if room => h.special.push((idea.special, hours / 48.0)),
                _ => {}
            }
            if idea.work != 255 {
                tr.used[idea.work as usize] += hours;
            }
            if x.way.fuel < ANY {
                self.log.now.burned += o.uses.iter().filter(|u| u.0 == x.way.fuel).map(|u| u.1 * runs).sum::<f32>();
            }
            for &(y, u) in &o.uses {
                todo.push((y, u * runs));
            }
        }
    }

    /// What is taken from the ground is gone: first what lies about, then what has to be dug.
    fn dig_out(&mut self, sq: u16, d: DesignId, kg: f32) {
        let Some(p) = self.places[sq as usize].clone() else { return };
        let Some(&(_, Raw::Stone { top, deep, at, .. })) = p.raws.iter().find(|r| r.0 == d) else { return };
        let Some(s) = self.n.t.stuff_of(d) else { return };
        let Some(raw) = self.n.m.raw.iter().position(|r| r.stuff == s) else { return };
        let Some(x) = self.land.stones[at as usize].iter_mut().find(|x| x.raw == raw as u16) else { return };
        let lying = crate::plan::pick_up(top) * 3.0 < 0.3 * (1.0 + 2e6 / deep.max(1.0));
        let (a, b) = if lying { (&mut x.top, &mut x.deep) } else { (&mut x.deep, &mut x.top) };
        let q = kg.min(*a);
        *a -= q;
        *b = (*b - (kg - q)).max(0.0);
        // Where little is left, people notice it soon.
        if x.top + x.deep < 2.0 * kg || (lying && x.top < 0.5 * top) {
            self.places[sq as usize] = None;
        }
    }

    /// Things wear out, tear and rot.
    fn wear(&mut self, h: &mut Hearth, place: &Place, tr: &mut Traces, left: &mut f32) {
        let mut broke = false;
        for i in 0..h.shared.len() {
            let (g, d) = h.shared[i];
            let sp = self.n.t.get(d).speed;
            let hours: f32 = (0..TASKS).filter(|&t| h.speed[t] > h.own_speed[t] * 1.01 && sp[t] > HANDS[t] * 1.02).map(|t| tr.used[t]).sum();
            if let Some(it) = self.pacts[g as usize].gear.iter_mut().find(|x| x.d == d) {
                it.now += hours;
            }
        }
        for it in &mut h.gear {
            let g = self.n.t.get(it.d);
            let mut hours = 0.0;
            for t in 0..TASKS {
                if g.speed[t] > HANDS[t] * 1.02 && g.speed[t] >= h.speed[t] * 0.999 {
                    hours += tr.used[t];
                }
            }
            let life = if g.can.life <= 0.0 { 1e6 } else { g.can.life };
            it.n -= (hours / life).max(it.n.max(1.0) / self.n.t.months(it.d).max(1.0));
            if it.n < 0.34 {
                broke = true;
            }
        }
        // Some wore out several of a kind in one month. They had to make them all.
        let more: Vec<(DesignId, f32)> = h.gear.iter().filter(|i| i.n < 0.0 && !self.n.t.is_bulk(i.d)).map(|i| (i.d, -i.n)).collect();
        for (d, n) in more {
            let c = h.cost_of(d);
            if c < FAR && self.all_there(h, d, n) {
                let can = (*left / c.max(1e-3)).min(n);
                *left -= can * c;
                self.made_by(h, d, can, tr);
            }
        }
        if broke {
            // Metal does not vanish: what broke can be hammered or melted again.
            let mut scrap: Vec<(DesignId, f32)> = vec![];
            for it in h.gear.iter().filter(|i| i.n < 0.34 && !self.n.t.is_bulk(i.d)) {
                let mut todo = vec![it.d];
                while let Some(d) = todo.pop() {
                    match self.n.t.get(d).shape {
                        Shape::Piece { stuff, .. } if self.n.m.get(stuff).kind == Kind::Metal => scrap.push((d, 0.7 * self.n.t.get(d).can.kg)),
                        Shape::Joined { a, b, .. } => todo.extend([a, b]),
                        _ => {}
                    }
                }
            }
            h.gear.retain(|i| i.n >= 0.34);
            for (d, kg) in scrap {
                let s = self.n.t.stuff_of(d).unwrap();
                let d = self.n.t.bulk(&self.n.m, s);
                h.give_gear(d, kg);
            }
            self.grip(h, place);
            self.ready_again(h);
        }
    }

    /// Some work goes much slower than it has to, because a tool broke or is gone: they put a new one on their list,
    /// the one that is now worth most for its trouble.
    fn make_another(&mut self, h: &mut Hearth, place: &Place) {
        let lost = |h: &Hearth, t: usize| h.load[t] > 0.5 && 1.0 / h.speed[t] > 1.25 * h.plan.each[t];
        if !(0..TASKS).any(|t| lost(h, t)) {
            return;
        }
        let (power, settled) = self.power_of(h, place);
        for t in 0..TASKS {
            if !lost(h, t) || h.plan.wish.iter().any(|w| self.n.t.get(w.d).speed[t] > h.speed[t] * 1.2 && h.has(w.d) < 0.34) {
                continue;
            }
            let mut best = (1.0 / h.speed[t] * 0.97, NONE, 0.0, 0.0);
            for m in &h.plan.cost {
                let g = self.n.t.get(m.d);
                if m.hours >= FAR || g.speed[t] <= HANDS[t] * 1.02 {
                    continue;
                }
                let sp = if driven(&g.can, &power) { speeds(&g.can, ALL_FACTS, &power, settled) } else { g.speed };
                let life = self.n.t.months(m.d).min(if g.can.kg > 6.0 { 1.0 / h.moves.max(0.001) } else { 1e9 });
                let month = m.hours * share(g.can.life, life, h.load[t].max(1.0)) * h.load[t].max(1.0);
                let e = (1.0 + month / h.load[t].max(1.0)) / sp[t];
                if e < best.0 {
                    let saves: f32 = (0..TASKS).map(|i| h.load[i] * (1.0 - h.speed[i] / sp[i]).max(0.0)).sum();
                    best = (e, m.d, saves - month, m.hours);
                }
            }
            if best.1 != NONE && best.2 > 0.0 && !h.plan.wish.iter().any(|w| w.d == best.1) {
                h.plan.wish.insert(0, Wish { d: best.1, n: 1.0, gain: best.2, cost: best.3 });
            }
        }
    }

    /// Stay or go? People go when another place feeds them with clearly less work.
    fn roam(&mut self, _slot: u32, h: &mut Hearth, place: &Place, m: usize, l: &mut Luck) {
        let mut moved = false;
        let next = (m + 1) % 12;
        // How good was it here this month? Remembered for next year.
        let cost_now = if h.fed < 0.97 { 9.0 } else { h.lean[m] };
        let r = &mut h.round[m];
        if r.0 == h.sq {
            r.1 += 0.5 * (cost_now - r.1);
        } else if cost_now < r.1 {
            *r = (h.sq, cost_now);
        } else {
            r.1 *= 1.02;
        }
        // What would be left behind: stores, fields, a good house, heavy things.
        let kcal: f32 = (0..self.foods.len()).map(|f| h.food[f] * h.ready[f].kcal).sum();
        let sown = self.fields_at[h.sq as usize].iter().filter(|&&p| { let q = &self.patches[p as usize]; q.by == h.id && (q.sown > 0.0 || q.ripe > 0.0) }).count();
        let heavy: f32 = h.gear.iter().filter(|i| self.n.t.get(i.d).can.kg > 6.0).map(|i| h.plan.cost.binary_search_by_key(&i.d, |m| m.d).map_or(5.0, |x| h.plan.cost[x].hours) * i.n).sum();
        let months_of_food = kcal / (66_000.0 * h.mouths.max(0.5));
        let hungry = h.fed < 0.98 || h.lean[m] > 2.0 || h.scare > 0.5;
        let look = hungry || (sown == 0 && months_of_food < 0.5 && l.chance(0.35)) || l.chance(0.01);
        if look && sown == 0 || h.fed < 0.8 {
            let here = h.sq as usize;
            let cost_here = self.square_cost(h, here, next);
            // What lies at home is worth what it would cost to do without it.
            let store: f32 = (0..self.foods.len()).map(|f| h.food[f] * h.dear[f]).sum();
            let stay_worth = h.way_of(STAY) * ((1.0 - h.scare) * heavy / 6.0 + store + sown as f32 * 300.0);
            let per = 66.0 * h.mouths.max(0.5);
            let walk = |w: &World, to: usize| (12.0 + 0.35 * w.land.km(here, to)) * h.hands / per;
            let mut best = (cost_here * 0.9 + 0.5 * h.scare - stay_worth / per, here);
            // The squares around, sometimes some further off, and where it was good at this time of the year.
            let mut spots: Vec<usize> = place.near.iter().skip(1).map(|&x| x as usize).collect();
            if !spots.is_empty() && (hungry || l.chance(0.2)) {
                for _ in 0..4 {
                    let a = spots[l.below(spots.len())];
                    let far: Vec<usize> = self.land.near(a).collect();
                    if let Some(&b) = l.pick(&far) {
                        spots.push(b);
                    }
                }
            }
            // Now and then the boldest one walks far to see what is there, more often when food is hard to find.
            let bold = h.who.iter().map(|&p| self.people[p as usize].bold * (self.month - self.people[p as usize].born > 180) as i32 as f32).fold(0.0, f32::max);
            if l.chance(bold * if hungry { 0.5 } else { 0.1 }) {
                let (x, y) = ((here % self.land.w) as i32, (here / self.land.w) as i32);
                for _ in 0..4 {
                    let (a, b) = (x + l.below(17) as i32 - 8, y + l.below(17) as i32 - 8);
                    if a >= 0 && b >= 0 && a < self.land.w as i32 && b < self.land.h as i32 {
                        let s = b as usize * self.land.w + a as usize;
                        if self.land.sq[s].land && !spots.contains(&s) && s != here {
                            let c = self.square_cost(h, s, next);
                            if c < h.round[next].1 {
                                h.round[next] = (s as u16, c);
                            }
                            spots.push(s);
                        }
                    }
                }
            }
            for x in [m, next, (m + 2) % 12] {
                let r = h.round[x];
                if r.0 as usize != here && r.1 < cost_here && !spots.contains(&(r.0 as usize)) {
                    spots.push(r.0 as usize);
                }
            }
            for s in spots {
                if !self.land.sq[s].land {
                    continue;
                }
                let closeness = self.closeness(h, s) - self.closeness(h, here);
                let c = self.square_cost(h, s, next) + walk(self, s) - closeness + 0.02 * l.bell();
                if c < best.0 {
                    best = (c, s);
                }
            }
            if best.1 != here {
                self.walk_to(h, best.1 as u16);
                moved = true;
            }
        }
        h.moves += 0.06 * (moved as i32 as f32 - h.moves);
    }

    /// How dear 1,000 kcal would be if this hearth lived there next month (hours).
    fn square_cost(&mut self, h: &Hearth, sq: usize, _month: usize) -> f32 {
        self.look_at_square(sq);
        let k = self.k.clone();
        let carry = 1.5 * h.ease[CARRY] / h.speed[Task::Haul as usize];
        let need = 66_000.0 * h.mouths.max(0.5);
        let mut rates: [(f32, f32); 32] = [(9.0, 0.0); 32];
        let mut c = 0;
        for (j, p) in k.parts.iter().enumerate() {
            let v = self.pick[sq * 32 + j];
            if v > 0.0 && c < 32 {
                let r = &h.ready[self.food_of[p.stuff as usize] as usize];
                let cost = (h.ease[if p.by == How::Dig { ROOTS } else { GATHER }] / (v * by_tool(p.by, &h.speed)) + carry + r.hours) * 1000.0 / r.kcal.max(1.0);
                rates[c] = (cost, self.life.parts[sq * self.life.np + j] * 0.4 * r.kcal);
                c += 1;
            }
        }
        for (j, b) in k.beasts.iter().enumerate() {
            let v = self.hunt[sq * 16 + j] * weapon(b, &h.speed) * h.hands.max(0.5) / (h.hands.max(0.5) + b.kg / 130.0);
            if v > 0.0 && c < 32 {
                let r = &h.ready[self.food_of[if b.place == 2 { k.fish } else { k.meat } as usize] as usize];
                let kcal = b.meat * r.kcal + b.fat * 7500.0;
                rates[c] = ((h.ease[if b.snare >= 1.0 { SNARING } else { HUNT }] / v + carry) * 1000.0 / kcal, self.life.beasts[sq * self.life.nb + j] * 0.3 * kcal);
                c += 1;
            }
        }
        rates[..c].sort_unstable_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        // Others live off the same ground.
        let others = 1.0 + self.mouths_at[sq] / h.mouths.max(0.5) * if sq == h.sq as usize { 0.0 } else { 0.5 };
        let (mut left, mut sum) = (need, 0.0);
        for r in &rates[..c] {
            // Nobody runs after the last deer when that costs more than going without.
            if r.0 >= 8.0 {
                break;
            }
            let g = left.min(r.1 / others);
            sum += g * r.0;
            left -= g;
            if left <= 0.0 {
                break;
            }
        }
        (sum + left * 8.0) / need
    }

    /// How glad this hearth would be of those who live there: friends draw, enemies push away.
    fn closeness(&self, h: &Hearth, sq: usize) -> f32 {
        let mut v = 0.0;
        for &o in self.here[sq].iter().take(30) {
            let x = &self.hearths[o as usize];
            if !x.alive || x.id == h.id {
                continue;
            }
            v += h.tie(o, x.id).map_or(0.01, |t| t.fond * 0.12);
        }
        self.knobs.closeness * v.clamp(-0.5, 0.2)
    }

    /// They pack what they can carry and walk.
    pub fn walk_to(&mut self, h: &mut Hearth, sq: u16) {
        let mut can = h.hands * LOAD * 1.3 + h.herd.iter().map(|x| x.n * self.k.beasts[x.kind as usize].pull * 60.0).sum::<f32>() * has(h.facts, F::BeastsPull) as i32 as f32;
        // Light things first.
        let mut gear = std::mem::take(&mut h.gear);
        gear.sort_unstable_by(|a, b| self.n.t.get(a.d).can.kg.partial_cmp(&self.n.t.get(b.d).can.kg).unwrap());
        for i in gear {
            let kg = self.n.t.get(i.d).can.kg * i.n.max(1.0);
            if kg <= can && self.n.t.get(i.d).can.room < 2.0 {
                can -= kg;
                h.gear.push(i);
            }
        }
        h.gear.sort_unstable_by_key(|i| i.d);
        for f in 0..FOODS {
            h.food[f] = h.food[f].min(can.max(0.0));
            can -= h.food[f];
        }
        for s in 0..SOWN {
            h.seed[s] = h.seed[s].min(can.max(0.0));
            can -= h.seed[s];
        }
        self.mouths_at[h.sq as usize] -= h.mouths;
        self.mouths_at[sq as usize] += h.mouths;
        h.dung = 0.0;
        h.sq = sq;
        h.since = self.month;
        h.doing = None;
        h.stale = true;
        h.speed = HANDS;
        let place = self.place(sq);
        self.grip(h, &place);
        self.ready_again(h);
    }

    fn bodies(&mut self, slot: u32, _m: usize) {
        let a = ages();
        let h = &self.hearths[slot as usize];
        if !h.alive {
            return;
        }
        let (fed, fat, spare, id) = (h.fed, h.fat, h.spare, h.id);
        let who = h.who.clone();
        let soft = h.gear.iter().any(|i| self.n.t.good(i.d)[3] > 0.0) as i32 as f32 * h.has_fire as i32 as f32;
        let mut l = self.luck(id as u64, 2);
        // Dirt of many people in the water.
        let dirt = if self.knobs.hale { 0.0 } else { crate::ills::dirt(self.mouths_at[h.sq as usize], self.land.sq[h.sq as usize].river) * Self::guard_dirt(h) };
        let mut born = vec![];
        let mut dead = vec![];
        for &i in &who {
            let p = &self.people[i as usize];
            let age = ((self.month - p.born).max(0) as usize).min(OLDEST - 1);
            let weak = 1.0 - p.health;
            let mut die = a.dying[age] * (if age < 180 { 4.5 } else { 3.5 } * weak - 0.45).exp();
            if fed < 0.75 {
                die += (0.75 - fed) * if age < 60 || age > 660 { 0.25 } else { 0.10 };
            }
            if age < 60 && dirt > 0.0 && l.chance(0.006 * dirt * if age < 24 { 1.0 } else { 0.4 } * (1.0 + weak)) {
                dead.push((i, false));
                self.log.now.died_dirt += 1;
                self.hearths[slot as usize].belly = self.month;
                continue;
            }
            if l.chance(die.min(0.9)) {
                dead.push((i, fed < 0.75));
                continue;
            }
            if !p.woman {
                continue;
            }
            if p.due == self.month {
                born.push(i);
                if l.chance(0.012) {
                    dead.push((i, false));
                }
            } else if p.due < 0 && p.mate != NOBODY && self.people[p.mate as usize].hearth == slot {
                let since = (self.month - p.gave_birth) as f32;
                if since > crate::body::nursing(0.5 * soft) {
                    let well = if fed < 0.95 { 0.1 } else { 0.35 + 0.65 * fat } * if spare < 0.05 { 0.6 } else { 1.0 };
                    // One in twenty-five never conceives.
                    if p.id % 25 != 7 && l.chance(a.conceive[age] * well) {
                        self.people[i as usize].due = self.month + 9;
                    }
                }
            }
        }
        for mother in born {
            let (ma, pa) = (mother, self.people[mother as usize].mate);
            let x = self.people[ma as usize].clone();
            let y = if pa != NOBODY { self.people[pa as usize].clone() } else { x.clone() };
            let mut mix = |p: f32, q: f32| (0.5 * (p + q) + 0.15 * l.bell() + 0.15 * (0.5 - 0.5 * (p + q))).clamp(0.02, 0.98);
            let t = (mix(x.curious, y.curious), mix(x.bold, y.bold), mix(x.friendly, y.friendly));
            let woman = l.chance(0.49);
            let c = self.new_person(Person { born: self.month, woman, mother: x.id, father: y.id, mate: NOBODY, hearth: slot, curious: t.0, bold: t.1, friendly: t.2, health: 0.9, due: -1, gave_birth: -999, hand: 0, signs: 0, safe: 0, ill: 0, ..Default::default() });
            self.people[ma as usize].due = -1;
            self.people[ma as usize].gave_birth = self.month;
            self.hearths[slot as usize].who.push(c);
            self.log.now.born += 1;
        }
        for (i, hunger) in dead {
            self.log.now.died += 1;
            self.log.now.starved += hunger as u32;
            self.gone(i);
        }
    }

    /// Someone dies.
    pub fn gone(&mut self, i: u32) {
        let (mate, slot) = (self.people[i as usize].mate, self.people[i as usize].hearth);
        if !self.people[i as usize].alive {
            return;
        }
        if !self.people[i as usize].woman {
            // Every woman who lived with him is alone now.
            for p in &mut self.people {
                if p.mate == i {
                    p.mate = NOBODY;
                }
            }
        } else if mate != NOBODY && self.people[mate as usize].mate == i {
            let other = self.people.iter().position(|p| p.alive && p.woman && p.mate == mate && p.id != self.people[i as usize].id);
            self.people[mate as usize].mate = other.map_or(NOBODY, |x| x as u32);
        }
        // A mother who loses her small child stops nursing.
        let (ma, born) = (self.people[i as usize].mother, self.people[i as usize].born);
        if self.month - born < 26 {
            for &p in &self.hearths[slot as usize].who {
                if self.people[p as usize].id == ma {
                    self.people[p as usize].gave_birth = self.people[p as usize].gave_birth.min(self.month - 25);
                    break;
                }
            }
        }
        // They grieve.
        self.hearths[slot as usize].seen.felt -= 3.0;
        let ill = std::mem::take(&mut self.people[i as usize].ill);
        if ill > 0 {
            self.ills[ill as usize - 1].now -= 1;
        }
        self.people[i as usize].alive = false;
        self.people[i as usize].ways = vec![];
        self.free_people.push(i);
        self.hearths[slot as usize].who.retain(|&x| x != i);
        self.gather_heads(slot);
        let grown = self.hearths[slot as usize].who.iter().any(|&p| self.month - self.people[p as usize].born > 14 * 12);
        if !grown {
            self.break_up(slot);
        }
    }

    /// No grown-up is left. The children go to whoever takes them. Their things lie there.
    pub fn break_up(&mut self, slot: u32) {
        self.came.0 += 1.0;
        self.what_they_leave(slot);
        let h = std::mem::take(&mut self.hearths[slot as usize]);
        let sq = h.sq as usize;
        self.free_hearths.push(slot);
        self.here[sq].retain(|&x| x != slot);
        if !h.who.is_empty() {
            let mut to: Option<(f32, u32)> = None;
            for s in std::iter::once(sq).chain(self.land.near(sq)) {
                for &o in &self.here[s] {
                    let x = &self.hearths[o as usize];
                    if x.alive {
                        let v = h.tie(o, x.id).map_or(0.0, |t| t.fond) + if s == sq { 0.3 } else { 0.0 } + 0.2 * x.spare - 0.03 * x.who.len() as f32;
                        if to.map_or(true, |t| v > t.0) {
                            to = Some((v, o));
                        }
                    }
                }
            }
            for &p in &h.who {
                if let Some((_, o)) = to {
                    self.people[p as usize].hearth = o;
                    self.hearths[o as usize].who.push(p);
                } else {
                    let ill = std::mem::take(&mut self.people[p as usize].ill);
                    if ill > 0 {
                        self.ills[ill as usize - 1].now -= 1;
                    }
                    self.people[p as usize].alive = false;
                    self.free_people.push(p);
                    self.log.now.died += 1;
                }
            }
            if let Some((_, o)) = to {
                self.gather_heads(o);
            }
        }
        let near: Vec<(u32, u32, f32)> = h.ties.iter().map(|t| (t.slot, t.id, t.fond)).collect();
        self.first_come(sq, Loose { food: h.food, gear: h.gear, herd: h.herd, seed: h.seed, big: h.big, hold: h.hold, hand: h.hand, notes: h.notes, from: h.id }, &near);
    }

    /// Things that nobody holds any more lie where they were left. Whoever comes takes what is of use to them and can be
    /// carried, the next one finds what is left, and in the end the rest rots. Who stood near to those who left it
    /// (`near`: where filed, name, how fond) hears of it first. Nothing here says who should have it.
    pub(crate) fn first_come(&mut self, sq: usize, mut x: Loose, near: &[(u32, u32, f32)]) {
        let mut l = self.luck(x.from as u64, 16);
        let m = self.month.rem_euclid(12) as usize;
        let mut come: Vec<(f32, u32)> = vec![];
        for &o in &self.here[sq] {
            let h = &self.hearths[o as usize];
            if h.alive && h.mouths > 0.0 {
                let fond = near.iter().find(|t| t.0 == o && t.1 == h.id).map_or(0.0, |t| t.2.max(0.0));
                come.push((l.unit() / (0.05 + fond), o));
            }
        }
        come.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (_, o) in come {
            if x.food.iter().sum::<f32>() + x.seed.iter().sum::<f32>() < 1.0 && x.gear.is_empty() && x.herd.is_empty() {
                break;
            }
            let mut h = std::mem::take(&mut self.hearths[o as usize]);
            let place = self.place(h.sq);
            let (power, settled) = self.power_of(&h, &place);
            // A few times to and fro.
            let mut can = 100.0 * h.hands;
            let mut left = vec![];
            for g in std::mem::take(&mut x.gear) {
                let kg = self.n.t.get(g.d).can.kg * g.n;
                let use_for = kg <= can && (self.worth(&h, crate::deal::Good::Thing(g.d), m) > 0.0 || !self.n.t.is_bulk(g.d) && h.has(g.d) < 0.34 && self.gain(&h, &place, g.d, 1.0, &power, settled) > 0.05);
                if use_for {
                    can -= kg;
                    h.give_gear(g.d, g.n);
                } else {
                    left.push(g);
                }
            }
            x.gear = left;
            for f in 0..self.foods.len() {
                if x.food[f] > 0.0 && h.dear[f] > 0.0 && h.months_of_food() < 12.0 {
                    let q = x.food[f].min(can);
                    x.food[f] -= q;
                    can -= q;
                    h.lay_by(f, q, 0.0);
                }
            }
            if has(h.facts, F::SeedsGrow) {
                for j in 0..SOWN {
                    let q = x.seed[j].min(can);
                    x.seed[j] -= q;
                    can -= q;
                    self.put_aside(&mut h, j, q, x.big[j], x.hold[j]);
                }
            }
            if has(h.facts, F::FedStay) {
                x.herd.retain(|s| {
                    let takes = h.herd.len() < 3 || h.herd.iter().any(|y| y.kind == s.kind);
                    if takes {
                        h.add_stock(*s);
                        h.stale = true;
                    }
                    !takes
                });
            }
            if x.hand != 0 && h.hand == x.hand && h.notes.len() < x.notes.len() {
                h.notes = std::mem::take(&mut x.notes);
            }
            self.hearths[o as usize] = h;
        }
    }

    /// Not every couple stays together. Who sees that life is much better at the home of someone they are close to goes there.
    /// Small children go with their mother.
    fn drift_apart(&mut self, l: &mut Luck) {
        let pairs: Vec<u32> = (0..self.people.len() as u32).filter(|&i| { let p = &self.people[i as usize]; p.alive && p.woman && p.mate != NOBODY && self.people[p.mate as usize].hearth == p.hearth }).collect();
        for a in pairs {
            let (b, slot) = (self.people[a as usize].mate, self.people[a as usize].hearth);
            if b == NOBODY || !self.people[a as usize].alive || self.people[b as usize].hearth != slot {
                continue;
            }
            let h = &self.hearths[slot as usize];
            if h.well <= -9.0 {
                continue;
            }
            let mut best = (h.well + 0.25, NOBODY);
            for t in &h.ties {
                let o = &self.hearths[t.slot as usize];
                if t.fond > 0.4 && o.alive && o.id == t.id && t.slot != slot && o.well > best.0 && self.land.km(o.sq as usize, h.sq as usize) < 40.0 {
                    best = (o.well, t.slot);
                }
            }
            if best.1 == NOBODY || !l.chance(0.3 * (best.0 - h.well).min(1.0)) {
                continue;
            }
            let goes = if l.chance(0.5) { a } else { b };
            let mut who = vec![goes];
            if goes == a {
                let id = self.people[a as usize].id;
                who.extend(h.who.iter().copied().filter(|&c| self.people[c as usize].mother == id && self.month - self.people[c as usize].born < 12 * 12));
                self.people[a as usize].mate = NOBODY;
                let other = h.who.iter().copied().find(|&p| p != a && self.people[p as usize].woman && self.people[p as usize].mate == b);
                self.people[b as usize].mate = other.unwrap_or(NOBODY);
            } else {
                for p in h.who.clone() {
                    if self.people[p as usize].mate == b {
                        self.people[p as usize].mate = NOBODY;
                    }
                }
                self.people[b as usize].mate = NOBODY;
            }
            self.log.now.parted += 1;
            self.go_live_with(&who, best.1);
        }
    }

    /// Women without a man choose one, and mostly light a fire of their own with him. Someone who already lives with
    /// another is less attractive, not impossible. (What people agree about it, if anything, is up to them.)
    fn pair_up(&mut self) {
        let mut l = self.luck(0, 6);
        self.drift_apart(&mut l);
        let mut taken = vec![0u8; self.people.len()];
        for p in self.people.iter().filter(|p| p.alive && p.woman && p.mate != NOBODY) {
            taken[p.mate as usize] += 1;
        }
        let (w, hgt) = (self.land.w as i32, self.land.h as i32);
        let mut men: Vec<Vec<u32>> = vec![vec![]; self.land.sq.len()];
        let mut women = vec![];
        for (i, p) in self.people.iter().enumerate() {
            if p.alive && (p.mate == NOBODY || !p.woman) {
                let age = (self.month - p.born) as f32 / 12.0;
                let sq = self.hearths[p.hearth as usize].sq as usize;
                if p.woman && (16.0..43.0).contains(&age) {
                    women.push(i as u32);
                } else if !p.woman && (17.0..55.0).contains(&age) {
                    men[sq].push(i as u32);
                }
            }
        }
        // What can be seen of how well someone lives: a year's food at home, fine things.
        let means: Vec<f32> = self.hearths.iter().map(|h| if h.alive { 0.3 * (h.usual / 2000.0).min(1.5) + 0.1 * self.finery(h).min(4.0) } else { 0.0 }).collect();
        for i in (1..women.len()).rev() {
            women.swap(i, l.below(i + 1));
        }
        for a in women {
            let x = &self.people[a as usize];
            let sq = self.hearths[x.hearth as usize].sq as i32;
            let mut best: Option<(f32, u32, usize)> = None;
            for r in [2i32, 5, 9] {
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (cx, cy) = (sq % w + dx, sq / w + dy);
                        if cx < 0 || cy < 0 || cx >= w || cy >= hgt {
                            continue;
                        }
                        let s = (cy * w + cx) as usize;
                        for &b in &men[s] {
                            let y = &self.people[b as usize];
                            let kin = x.mother != NOBODY && x.mother == y.mother || x.father != NOBODY && x.father == y.father || x.mother == y.id || y.mother == x.id || x.father == y.id;
                            if kin {
                                continue;
                            }
                            let v = -((x.born - y.born) as f32 / 12.0 - 3.0).abs() * 0.08 - 0.1 * (dx * dx + dy * dy) as f32 / 4.0
                                + 0.5 * y.health + 0.4 * l.unit() + 0.3 * self.hearths[y.hearth as usize].spare + means.get(y.hearth as usize).copied().unwrap_or(0.0) - 1.1 * taken[b as usize] as f32;
                            if best.map_or(true, |t| v > t.0) {
                                best = Some((v, b, s));
                            }
                        }
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            let Some((_, b, s)) = best else { continue };
            let _ = s;
            taken[b as usize] += 1;
            let more = taken[b as usize] > 1;
            self.people[a as usize].mate = b;
            if self.people[b as usize].mate == NOBODY {
                self.people[b as usize].mate = a;
            }
            self.new_home(a, b, more, &mut l);
        }
    }

    /// Where will a new pair live? With his people, with hers, or at a fire of their own.
    fn new_home(&mut self, a: u32, b: u32, more: bool, l: &mut Luck) {
        let (ha, hb) = (self.people[a as usize].hearth, self.people[b as usize].hearth);
        let grown = |w: &World, h: u32| w.hearths[h as usize].who.iter().filter(|&&p| w.month - w.people[p as usize].born > 15 * 12).count();
        let (ga, gb) = (grown(self, ha), grown(self, hb));
        // Their children come along.
        let kids = |w: &World, p: u32| -> Vec<u32> {
            let id = w.people[p as usize].id;
            let h = w.people[p as usize].hearth;
            w.hearths[h as usize].who.iter().copied().filter(|&c| (w.people[c as usize].mother == id || w.people[c as usize].father == id) && w.month - w.people[c as usize].born < 15 * 12).collect()
        };
        let (mut from_a, mut from_b) = (kids(self, a), kids(self, b));
        from_a.push(a);
        from_b.push(b);
        // Someone who lives alone already has a fire.
        if ha == hb && more {
            return;
        }
        if (gb == 1 || more) && ha != hb {
            self.go_live_with(&from_a, hb);
            return;
        }
        if ga == 1 && ha != hb {
            self.go_live_with(&from_b, ha);
            return;
        }
        // Small households keep their young; full ones do not.
        let (small, size) = if self.hearths[ha as usize].who.len() < self.hearths[hb as usize].who.len() { (ha, self.hearths[ha as usize].who.len()) } else { (hb, self.hearths[hb as usize].who.len()) };
        if size <= 4 && l.chance(0.5) {
            if small == ha { self.go_live_with(&from_b, ha) } else { self.go_live_with(&from_a, hb) }
            return;
        }
        let base = if l.chance(0.5) { ha } else { hb };
        let sq = self.hearths[base as usize].sq;
        let mut who = from_a;
        who.extend(from_b.iter().filter(|x| !who.contains(x)).copied().collect::<Vec<_>>());
        let new = self.new_hearth(sq, vec![]);
        // What they take along: what those who stay let them have, and what their hands have learned.
        let mut first = true;
        for old in [ha, hb] {
            if old == hb && ha == hb {
                break;
            }
            // Each doubling of what one has feels like one step. So whoever is fond of the others as much as of themselves gives
            // until all have the same, and others stop sooner. How fond they are is their nature, how much they keep their habit.
            let part = {
                let o = &self.hearths[old as usize];
                let go = who.iter().filter(|&&p| self.people[p as usize].hearth == old).count() as f32;
                let stay: Vec<f32> = o.who.iter().filter(|p| !who.contains(p)).map(|&p| self.people[p as usize].friendly).collect();
                let fond = if stay.is_empty() { 1.0 } else { 0.4 + 0.6 * stay.iter().sum::<f32>() / stay.len() as f32 };
                go * fond / (go * fond + stay.len() as f32 * o.way_of(KEEP)).max(0.1)
            };
            let mut o = std::mem::take(&mut self.hearths[old as usize]);
            let mut h = std::mem::take(&mut self.hearths[new as usize]);
            for f in 0..FOODS {
                let q = o.food[f] * part;
                o.food[f] -= q;
                h.lay_by(f, q, o.grew(f));
            }
            for s in 0..SOWN {
                let q = o.seed[s] * part;
                o.seed[s] -= q;
                self.put_aside(&mut h, s, q, o.big[s], o.hold[s]);
                h.grown[s] = h.grown[s].max(o.grown[s]);
            }
            for g in &mut o.gear {
                if g.n >= 2.0 {
                    let q = g.n * part;
                    g.n -= q;
                    h.give_gear(g.d, q);
                }
            }
            for c in 0..BROAD {
                h.craft[c] = h.craft[c].max(o.craft[c] * 0.7);
            }
            for x in &o.special {
                if !h.special.iter().any(|y| y.0 == x.0) {
                    h.special.push((x.0, x.1 * 0.6));
                }
            }
            for i in 0..12 {
                h.lean[i] = o.lean[i];
            }
            for s in &mut o.herd {
                let q = (s.n * part).floor();
                if q >= 1.0 {
                    s.n -= q;
                    h.add_stock(Stock { n: q, ..*s });
                }
            }
            h.has_fire |= o.has_fire;
            h.moves = o.moves;
            h.fat = o.fat;
            h.load = o.load;
            h.safe = o.safe;
            h.take_habits(&o, if first { 1.0 } else { 0.5 }, l);
            first = false;
            h.fear = o.fear;
            h.raid = o.raid;
            h.robbed = o.robbed;
            h.hurt = o.hurt;
            h.loot = o.loot;
            h.band = o.band;
            h.lack = o.lack;
            h.heard = o.heard.clone();
            h.heard_from = o.heard_from;
            h.round = o.round;
            h.seen_fine = o.seen_fine;
            for t in &o.ties {
                h.feel(t.slot, t.id, t.fond * 0.6, t.trust * 0.6, t.last);
            }
            o.feel(new, h.id, 0.8, 0.8, self.month);
            h.feel(old, o.id, 0.8, 0.8, self.month);
            self.hearths[old as usize] = o;
            self.hearths[new as usize] = h;
        }
        self.go_live_with(&who, new);
    }

    /// These people move to another fire.
    pub fn go_live_with(&mut self, who: &[u32], to: u32) {
        let mut left = vec![];
        for &p in who {
            let old = self.people[p as usize].hearth;
            if old == to && self.hearths[to as usize].who.contains(&p) {
                continue;
            }
            if self.hearths[old as usize].alive {
                self.hearths[old as usize].who.retain(|&x| x != p);
                if !left.contains(&old) {
                    left.push(old);
                }
            }
            self.people[p as usize].hearth = to;
            self.hearths[to as usize].who.push(p);
        }
        self.gather_heads(to);
        for old in left {
            if old == to {
                continue;
            }
            self.gather_heads(old);
            let grown = self.hearths[old as usize].who.iter().any(|&p| self.month - self.people[p as usize].born > 14 * 12);
            if !grown {
                // The last ones follow, with everything there is.
                let mut h = std::mem::take(&mut self.hearths[old as usize]);
                self.here[h.sq as usize].retain(|&x| x != old);
                self.free_hearths.push(old);
                for &p in &h.who {
                    self.people[p as usize].hearth = to;
                    self.hearths[to as usize].who.push(p);
                }
                for g in h.gear.drain(..) {
                    self.hearths[to as usize].give_gear(g.d, g.n);
                }
                for f in 0..FOODS {
                    self.hearths[to as usize].lay_by(f, h.food[f], h.grew(f));
                }
                for x in &h.herd {
                    self.hearths[to as usize].add_stock(*x);
                }
                for j in 0..SOWN {
                    let mut t = std::mem::take(&mut self.hearths[to as usize]);
                    self.put_aside(&mut t, j, h.seed[j], h.big[j], h.hold[j]);
                    self.hearths[to as usize] = t;
                }
                for c in 0..BROAD {
                    let x = &mut self.hearths[to as usize].craft[c];
                    *x = x.max(h.craft[c]);
                }
                self.gather_heads(to);
            }
        }
    }

    fn year_end(&mut self) {
        let mut c = std::mem::take(&mut self.log.now);
        c.year = self.month / 12;
        // What people have seen around them this year: homes that came to an end, someone new in a group.
        let groups = self.pacts.iter().filter(|p| p.alive).count() as f32;
        let homes = self.hearths.iter().filter(|h| h.alive).count() as f32;
        let (ends, comes) = std::mem::take(&mut self.came);
        self.often[0] += 0.2 * (ends / homes.max(1.0) - self.often[0]);
        if groups > 0.0 {
            self.often[1] += 0.2 * ((comes / groups).min(3.0) - self.often[1]);
        }
        let mut squares = vec![0u32; self.land.sq.len()];
        let mut facts = [0u32; 64];
        for x in &mut self.ideas.list {
            x.users = 0;
        }
        let mut used: std::collections::HashSet<IdeaId> = Default::default();
        for h in self.hearths.iter().filter(|h| h.alive) {
            c.hearths += 1;
            c.people += h.who.len() as u32;
            c.fed += h.fed;
            c.spare += h.spare;
            c.moves += h.moves;
            squares[h.sq as usize] += h.who.len() as u32;
            for (f, x) in facts.iter_mut().enumerate() {
                *x += (h.facts >> f & 1) as u32;
            }
            used.clear();
            for g in &h.gear {
                self.ideas_behind(h, g.d, None, &mut used);
            }
            for &i in &used {
                self.ideas.list[i as usize].users += 1;
            }
        }
        let n = c.hearths.max(1) as f32;
        c.fed /= n;
        c.spare /= n;
        c.moves /= n;
        c.squares = squares.iter().filter(|x| **x > 0).count() as u32;
        c.biggest = squares.iter().copied().max().unwrap_or(0);
        c.facts = facts.iter().filter(|x| **x as f32 >= 0.05 * n && **x > 0).count() as u32;
        for x in &mut self.ideas.list {
            if x.users > 0 {
                c.ways += 1;
                x.peak = x.peak.max(x.users);
                x.last = c.year;
                if x.first < 0 {
                    x.first = c.year;
                }
            }
        }
        let e = self.log.eaten.max(1.0);
        c.sown = (self.log.eaten_sown / e) as f32;
        c.kept = (self.log.eaten_kept / e) as f32;
        c.stored = (self.log.eaten_stored / e) as f32;
        self.log.eaten = 0.0;
        self.log.last_deals = std::mem::take(&mut self.log.deals);
        self.log.last_brought = std::mem::take(&mut self.log.brought);
        self.log.last_pays = std::mem::take(&mut self.log.pays);
        c.from_others = self.hearths.iter().filter(|h| h.alive).map(|h| h.got_food).sum::<f32>() / self.hearths.iter().filter(|h| h.alive).map(|h| 792_000.0 * h.mouths).sum::<f32>().max(1.0);
        self.log.eaten_sown = 0.0;
        self.log.eaten_kept = 0.0;
        self.log.eaten_stored = 0.0;
        self.log.years.push(c);
        self.log.now = Count::default();
        for w in &mut self.works {
            for x in w.iter_mut() {
                *x *= 0.97;
            }
        }
        self.n.tidy(3_000_000);
    }

    /// All ways that went into a thing, as this hearth would make it.
    pub fn ideas_behind(&self, h: &Hearth, d: DesignId, but: Option<&Hearth>, out: &mut std::collections::HashSet<IdeaId>) {
        let mut todo = vec![d];
        while let Some(d) = todo.pop() {
            if but.map_or(false, |b| b.knows(&self.n.t, d)) {
                continue;
            }
            let Ok(i) = h.plan.cost.binary_search_by_key(&d, |m| m.d) else { continue };
            let x = &h.plan.cost[i];
            if x.idea == BOUGHT || !out.insert(x.idea) {
                continue;
            }
            let t = &x.way;
            for y in [t.on, t.also, t.with, t.fuel] {
                if y < ANY {
                    todo.push(y);
                }
            }
        }
    }

    /// Skill of a hearth in a craft, as a factor on the time it takes.
    pub fn ease_of(h: &Hearth, c: usize) -> f32 {
        crate::ways::eased(c, h.craft[c])
    }
}
