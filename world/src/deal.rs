//! Giving something to get something. Two hearths that meet compare what is easy for the one and hard for the other.
//! Every hearth measures in its own hours: what something would cost it to get in another way.
//! Nothing here says what things are worth. That is learned, by each hearth for itself.

use crate::body::HOURS;
use crate::facts::{has, F};
use crate::heads::learn_way;
use crate::ideas::ANY;
use crate::life::NO_KIND;
use crate::luck::Luck;
use crate::people::*;
use crate::plan::*;
use crate::step::Traces;
use crate::things::*;
use crate::world::World;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Good {
    Thing(DesignId),
    Food(u8),
    Beast(u8),
    /// a kind of work done with the other's better tool
    Work(u8),
    /// hours of helping hands
    Hands,
    /// a word that something will come later
    Word,
}

/// What someone else could give, as remembered.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Offer {
    pub what: Good,
    /// own hours for one unit
    pub asks: f32,
    pub slot: u32,
    pub id: u32,
    pub month: i32,
}

/// What a thing brought when it was passed on.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Passed {
    pub d: DesignId,
    /// how much food one of these brought, in 1,000 kcal: everybody eats, so everybody can tell each other that
    pub brings: f32,
    /// how often of late
    pub often: f32,
}

/// A way to pay: what, how much, and what giving it up costs.
#[derive(Clone, Copy, Debug)]
pub struct Pay {
    pub what: Good,
    pub q: f32,
    pub cost: f32,
}

/// Work that can be done for someone else.
const FOR_OTHERS: [Task; 3] = [Task::Grind, Task::Dig, Task::Haul];
/// Share of an open store that mice and insects leave each month, and of a closed one.
pub const MICE: f32 = 0.97;
pub const MICE_CLOSED: f32 = 0.993;
/// kg: the least of a stuff that can be told apart and handed over with bare hands and eyes.
const PINCH: f32 = 0.01;
/// How much of a month's work may be put off to the next for someone who gives something for it.
const PUT_OFF: f32 = 0.25;
const MOST_OFFERS: usize = 24;
const MOST_PASSED: usize = 12;

impl Hearth {
    pub fn passed(&self, d: DesignId) -> Option<&Passed> {
        self.passed.iter().find(|p| p.d == d)
    }
    /// What 1,000 kcal cost them, on average over the year, in their own hours.
    pub fn meal(&self) -> f32 {
        (self.lean.iter().sum::<f32>() / 12.0).clamp(0.05, 8.0)
    }
    /// What lies at home only to be passed on is of use as far as they look ahead, and that is about a year.
    /// Whoever could live a year on it cares only half as much for more.
    pub fn enough(&self) -> f32 {
        let there: f32 = self.passed.iter().map(|p| p.brings * self.has(p.d)).sum();
        1.0 / (1.0 + there / (12.0 * 66.0 * self.mouths.max(0.5)))
    }
    /// What one of these would bring from others, in their own hours.
    pub fn would_bring(&self, d: DesignId) -> Option<f32> {
        self.passed(d).map(|p| p.brings * self.meal())
    }
    /// One of these brought (or cost) them what takes them so many hours.
    pub fn learn_passed(&mut self, d: DesignId, hours: f32, often: f32) {
        self.learn_brings(d, hours / self.meal(), often);
    }
    pub fn learn_brings(&mut self, d: DesignId, worth: f32, often: f32) {
        debug_assert!(worth.is_finite());
        if !(worth.is_finite() && often > 0.0) {
            return;
        }
        match self.passed.iter_mut().find(|p| p.d == d) {
            Some(p) => {
                let w = often / (p.often + often).max(0.01);
                p.brings += w.min(0.5) * (worth - p.brings);
                p.often += often;
            }
            None => {
                if self.passed.len() >= MOST_PASSED {
                    let i = (0..self.passed.len()).min_by(|&a, &b| self.passed[a].often.partial_cmp(&self.passed[b].often).unwrap()).unwrap();
                    self.passed.swap_remove(i);
                }
                self.passed.push(Passed { d, brings: worth, often });
            }
        }
    }
    /// `saves`: hours that this would save them. Only that much news makes them think everything over again.
    fn remember_offer(&mut self, o: Offer, saves: f32) {
        match self.offers.iter_mut().find(|x| x.what == o.what) {
            Some(x) => {
                if x.id == o.id || o.asks < x.asks || o.month - x.month > 24 {
                    if (o.asks - x.asks).abs() > 0.3 * x.asks && saves > 15.0 {
                        self.news = true;
                    }
                    *x = o;
                }
            }
            None => {
                if self.offers.len() >= MOST_OFFERS {
                    let i = (0..self.offers.len()).min_by_key(|&i| self.offers[i].month).unwrap();
                    self.offers.swap_remove(i);
                }
                self.offers.push(o);
                self.news |= saves > 10.0;
            }
        }
    }
    /// What 1 kg of this food is worth to them: the hours it saves now, or later if it keeps.
    pub fn food_worth(&self, f: usize, keeps: f32, m: usize) -> f32 {
        let Some(r) = self.ready.get(f) else { return 0.0 };
        if r.kcal < 50.0 {
            return 0.0;
        }
        let ready = r.hours * 1000.0 / r.kcal;
        let mut best = self.lean[m] * if self.fed < 0.95 { 2.0 } else { 1.0 };
        if has(self.facts, F::DryKeeps) && has(self.facts, F::SeasonsReturn) {
            let s = MICE * (-1.0 / keeps.max(0.1)).exp() * (1.0 - self.robbed).max(0.3);
            let mut x = 1.0;
            for j in 1..10 {
                x *= s;
                best = best.max(self.lean[(m + j) % 12] * x);
            }
        }
        (best - ready).max(0.0) * r.kcal / 1000.0
    }
    /// An hour of their own work brought this much food from others. They remember it, the last times most.
    fn worked_for(&mut self, kcal: f32, hours: f32) {
        if hours > 0.05 && hours.is_finite() && kcal.is_finite() {
            let r = (kcal / hours).clamp(50.0, 30_000.0);
            self.by_work = if self.by_work == 0.0 { r } else { self.by_work + 0.15 * (r - self.by_work) };
            self.got_for += kcal;
        }
    }
    /// The more lies in store, the less one more basket matters.
    pub fn plenty(&self) -> f32 {
        self.plenty_with(0.0)
    }
    /// The same for a whole load of so many kcal that comes (or goes, if below zero): halfway through it.
    pub fn plenty_with(&self, kcal: f32) -> f32 {
        (1.15 - (self.months_of_food() + 0.5 * kcal / (66_000.0 * self.mouths.max(0.5))) / 9.0).clamp(0.12, 1.0)
    }
    fn kcal_of(&self, f: usize) -> f32 {
        self.ready.get(f).map_or(0.0, |r| r.kcal)
    }
    /// What so many kg of this food are worth to them on top of what they have, in hours.
    pub fn load_worth(&self, f: usize, kg: f32) -> f32 {
        kg * self.dear[f] * self.plenty_with(kg * self.kcal_of(f))
    }
    /// What it takes from them when so many kg are gone.
    pub fn loss_worth(&self, f: usize, kg: f32) -> f32 {
        kg * self.dear[f] * self.plenty_with(-kg * self.kcal_of(f))
    }
    pub fn months_of_food(&self) -> f32 {
        self.food.iter().zip(&self.ready).map(|(f, r)| f * r.kcal).sum::<f32>() / (66_000.0 * self.mouths.max(0.5))
    }
}

impl World {
    /// What one of these would bring them from others, less the more of it lies at home already.
    /// `enough`: see `Hearth::enough`; `meal`: see `Hearth::meal`.
    #[inline]
    fn to_pass_on(h: &Hearth, p: &Passed, enough: f32, meal: f32) -> f32 {
        let held = h.has(p.d) / (p.often * 2.0 + 1.0);
        // Nobody thinks more of it than getting it themselves would cost.
        0.8 * (p.brings * meal).min(1.2 * h.cost_of(p.d)) / (1.0 + held) * enough * (p.often / (p.often + 0.5))
    }
    /// What one more of these is worth to this hearth, in its own hours.
    pub fn worth(&self, h: &Hearth, g: Good, m: usize) -> f32 {
        match g {
            Good::Food(f) => h.dear[f as usize] * h.plenty(),
            Good::Thing(d) => self.of_use(h, d).unwrap_or(0.0).max(h.passed(d).map_or(0.0, |p| Self::to_pass_on(h, p, h.enough(), h.meal()))),
            Good::Beast(b) => {
                let x = &self.k.beasts[b as usize];
                if !has(h.facts, F::FedStay) {
                    return h.food_worth(self.food_of[self.k.meat as usize] as usize, 0.4, m) * x.kg * x.meat * 0.5;
                }
                let have = h.herd.iter().find(|s| s.kind == b).map_or(0.0, |s| s.n);
                let (kcal, hours) = kept(x, 0.3, h);
                let year = kcal / 1000.0 * h.lean.iter().sum::<f32>() / 12.0 - hours;
                let room = self.grass(h) / graze(x);
                if have > room * 0.7 || h.herd.len() >= 3 && have == 0.0 { 0.0 } else { (year * 2.0).max(0.0) / (1.0 + have * 0.1) }
            }
            // One more pair of hands gives them an hour for an hour, less the time to show what is to be done.
            Good::Hands => 0.8,
            Good::Work(_) | Good::Word => 0.0,
        }
    }

    /// What one more of these is worth to them for their own use, if they have any use for it.
    fn of_use(&self, h: &Hearth, d: DesignId) -> Option<f32> {
        self.fills(h, h.plan.wish.iter().find(|w| w.d == d)?)
    }
    fn fills(&self, h: &Hearth, w: &Wish) -> Option<f32> {
        if h.has(w.d) >= w.n * 0.7 {
            return None;
        }
        let months = self.n.t.months(w.d).min(24.0);
        // Nobody gives more for it than getting it themselves would cost.
        Some((w.gain * months + w.cost * 0.5).min(w.cost * 1.2) / w.n)
    }
    /// The hours of work one of these saves them while it lasts, whatever was asked for it.
    fn saves(&self, h: &Hearth, d: DesignId) -> Option<f32> {
        let w = h.plan.wish.iter().find(|w| w.d == d)?;
        Some(w.gain.min(HOURS * h.hands) * self.n.t.months(d).min(24.0) / w.n.max(PINCH))
    }
    /// Is all there that is needed to make so many? What comes from others has to lie at home already.
    pub(crate) fn all_there(&mut self, h: &Hearth, d: DesignId, q: f32) -> bool {
        self.leaves(h, d, q, true).iter().all(|&(x, n)| x != d && h.has(x) >= 0.99 * n)
    }

    /// Hours to carry so many kg to where the others live, with what they carry with.
    pub(crate) fn carry(&self, h: &Hearth, to: u16, kg: f32) -> f32 {
        let km = if h.sq == to { 0.5 } else { self.land.km(h.sq as usize, to as usize) };
        kg * km / h.speed[Task::Haul as usize].max(HANDS[Task::Haul as usize]) * h.ease_carry()
    }
    /// A hut or a wall stays where it stands.
    fn stands(&self, d: DesignId) -> bool {
        let t = self.n.t.get(d);
        t.can.kg > 60.0 && matches!(t.shape, Shape::Shell { .. })
    }
    /// The cheapest way for `h` to give `o` something worth this many hours to `o`.
    pub fn best_pay(&self, h: &Hearth, o: &Hearth, need: f32, m: usize, for_food: bool, not: DesignId) -> Option<Pay> {
        let mut best: Option<Pay> = None;
        let mut put = |what: Good, q: f32, cost: f32| {
            if what != Good::Thing(not) && q > 0.0 && cost.is_finite() && best.map_or(true, |b| cost < b.cost) {
                best = Some(Pay { what, q, cost });
            }
        };
        let (enough, meal, plenty) = (if o.passed.is_empty() { 1.0 } else { o.enough() }, o.meal(), o.plenty());
        for f in 0..self.foods.len() {
            // Food for food would fill nobody's store.
            if for_food || h.food[f] < 1.0 {
                continue;
            }
            let v = o.dear[f] * plenty;
            if v > 0.0 {
                let q = need / v;
                if q < h.food[f] * 0.5 && q < o.mouths * 120.0 {
                    put(Good::Food(f as u8), q, q * self.worth(h, Good::Food(f as u8), m).max(0.02) + self.carry(h, o.sq, q));
                }
            }
        }
        // Something they wish for.
        for w in &o.plan.wish {
            let v = self.fills(o, w).unwrap_or(0.0).max(o.passed(w.d).map_or(0.0, |p| Self::to_pass_on(o, p, enough, meal)));
            if v <= 0.0 || h.sq != o.sq && self.stands(w.d) {
                continue;
            }
            let c = self.has_for(h, w.d);
            let q = (need / v).max(if self.n.t.is_bulk(w.d) { PINCH } else { 1.0 });
            if q <= w.n * 2.0 && c.0 * q < h.free.max(0.0) + c.1 {
                put(Good::Thing(w.d), q, c.0 * q + self.carry(h, o.sq, q * self.n.t.get(w.d).can.kg));
            }
        }
        // Something that others will take from them again.
        for p in &o.passed {
            // Those among their wishes have been looked at already.
            if o.plan.wish.iter().any(|w| w.d == p.d) {
                continue;
            }
            let v = Self::to_pass_on(o, p, enough, meal);
            if v <= 0.0 {
                continue;
            }
            let c = self.has_for(h, p.d);
            let q = need / v;
            let q = if self.n.t.is_bulk(p.d) { q.max(PINCH) } else { q.max(1.0).ceil() };
            if c.0 * q < h.free.max(0.0) + c.1 && q * self.n.t.get(p.d).can.kg.max(1.0) < 200.0 {
                // What it would bring from others is given up too.
                let own = h.would_bring(p.d).map_or(0.0, |x| x * 0.8).min(v * 1.5);
                put(Good::Thing(p.d), q, (c.0 * q).max(if h.has(p.d) >= q { own * q * 0.9 } else { 0.0 }) + self.carry(h, o.sq, q * self.n.t.get(p.d).can.kg));
            }
        }
        for s in &h.herd {
            if s.n >= 3.0 {
                let v = self.worth(o, Good::Beast(s.kind), m);
                let q = (need / v.max(1e-3)).max(1.0).ceil();
                if v > 0.0 && q < s.n * 0.4 {
                    put(Good::Beast(s.kind), q, q * self.worth(h, Good::Beast(s.kind), m).max(5.0));
                }
            }
        }
        let v = self.worth(o, Good::Hands, m);
        if v > 0.05 {
            let q = need / v;
            if q < h.free * 0.8 && q < 120.0 {
                put(Good::Hands, q, q);
            }
        }
        best
    }

    /// Hours for one of these from this hearth, and hours' worth of it lying ready.
    fn has_for(&self, h: &Hearth, d: DesignId) -> (f32, f32) {
        let own = h.plan.wish.iter().find(|w| w.d == d).map_or(0.0, |w| w.n);
        let spare = (h.has(d) - own).max(0.0);
        match h.plan.cost.binary_search_by_key(&d, |x| x.d) {
            Ok(i) => {
                let c = h.plan.cost[i];
                // What they only got from others can only be given away while it lasts.
                if c.idea == BOUGHT { (if spare > 0.0 { c.hours } else { FAR }, c.hours * spare) } else { (c.hours, c.hours * spare) }
            }
            Err(_) => match h.plan.raw.iter().find(|r| r.0 == d) {
                Some(r) => (r.1, r.1 * spare),
                None if spare > 0.0 => {
                    let v = h.would_bring(d).unwrap_or(1.0);
                    (v, v * spare)
                }
                None => (FAR, 0.0),
            },
        }
    }

    /// At a meeting: what could the other give me more cheaply than I can get it myself?
    pub(crate) fn compare(&mut self, h: &mut Hearth, slot: u32, o: &mut Hearth, aim: Option<DesignId>, l: &mut Luck, fond: f32) {
        let m = self.month.rem_euclid(12) as usize;
        let rate = self.best_pay(h, o, 8.0, m, false, NONE).map_or(3.0, |p| (p.cost / 8.0).clamp(0.1, 6.0));
        // Hours to go there and back.
        let far = if h.sq == o.sq { 0.3 } else { 0.5 * self.land.km(h.sq as usize, o.sq as usize) };
        let ask = |x: f32| x * (1.0 + o.margin) * rate;
        let month = self.month;
        let offer = |what: Good, asks: f32| Offer { what, asks, slot, id: o.id, month };
        for i in 0..h.plan.wish.len() {
            let w = h.plan.wish[i];
            let (mut d, mut c) = (w.d, self.has_for(o, w.d).0);
            if c >= FAR {
                // Not this very one, but one of the same kind that is at least as exact.
                if let Some(x) = o.own(&self.n.t, w.d).filter(|&x| self.n.t.get(x).can.fine > self.n.t.get(w.d).can.fine - 0.01) {
                    (d, c) = (x, self.has_for(o, x).0);
                }
            }
            if c < FAR && (h.sq == o.sq || !self.stands(d)) {
                let p = ask(c) + far * h.ease_carry() / w.n.max(1.0) + self.carry(h, o.sq, self.n.t.get(d).can.kg);
                if p < 0.8 * w.cost / w.n {
                    h.remember_offer(offer(Good::Thing(d), p), w.cost - p * w.n);
                }
            }
        }
        // Stuff that one of their own ways would need.
        for _ in 0..3 {
            let Some(&i) = l.pick(&h.ways) else { break };
            let t = self.ideas.get(i).way;
            for d in [t.on, t.also] {
                if d < ANY && self.n.t.is_bulk(d) {
                    let (mine, c) = (h.cost_of(d), self.has_for(o, d).0);
                    let p = ask(c) + self.carry(h, o.sq, self.n.t.get(d).can.kg);
                    if c < FAR && p < 0.7 * mine && p < 100.0 {
                        h.remember_offer(offer(Good::Thing(d), p), (mine.min(100.0) - p) * 0.5);
                    }
                }
            }
        }
        // Something new to them that they would like to have, even if they cannot make it.
        let seen = if o.gear.is_empty() { None } else { Some(o.gear[l.below(o.gear.len())].d) };
        for g in aim.into_iter().chain(seen) {
            let c = self.has_for(o, g).0;
            if c < FAR && h.cost_of(g) > 2.0 * ask(c) && !self.n.t.is_bulk(g) && (h.sq == o.sq || !self.stands(g)) {
                let place = self.place(h.sq);
                let (power, settled) = self.power_of(h, &place);
                let p = ask(c) + far * h.ease_carry() + self.carry(h, o.sq, self.n.t.get(g).can.kg);
                let v = self.gain(h, &place, g, p, &power, settled);
                if v > 0.05 {
                    h.remember_offer(offer(Good::Thing(g), p), v * 12.0);
                }
            }
        }
        // Work that goes much faster with what they have.
        for t in FOR_OTHERS {
            let i = t as usize;
            if o.own_speed[i] > 1.6 * h.own_speed[i] {
                let p = ask(1.0 / o.own_speed[i]) * 1.1;
                if p < 0.75 / h.own_speed[i].max(0.01) {
                    h.remember_offer(offer(Good::Work(i as u8), p), h.load[i] * 6.0 * (1.0 - p * h.own_speed[i]));
                }
            }
        }
        // What did things bring? They tell each other, and believe half of it.
        if fond > -0.1 {
            if let Some(&p) = l.pick(&o.passed) {
                h.learn_brings(p.d, p.brings, 0.05 * p.often.min(4.0));
            }
        }
        // How it goes with those who are caught, and with those who go out to take.
        h.fear += 0.08 * (o.fear - h.fear);
        h.raid += 0.05 * (o.raid - h.raid);
        // Whoever saw the neighbours' harvest knows what to expect.
        for j in 0..SOWN {
            if o.grown[j] > 0.0 && l.chance(0.3) {
                h.grown[j] = if h.grown[j] == 0.0 { o.grown[j] } else { h.grown[j] + 0.15 * (o.grown[j] - h.grown[j]) };
            }
        }
        // Better seed is passed on by the handful.
        if fond > 0.1 && has(h.facts, F::SeedsGrow) {
            for j in 0..SOWN {
                if o.seed[j] > 5.0 && o.big[j] > h.big[j] + 0.05 {
                    h.big[j] += 0.15 * (o.big[j] - h.big[j]);
                    h.hold[j] += 0.15 * (o.hold[j] - h.hold[j]);
                }
            }
        }
    }

    /// Little at home and food hard to find: they go round and ask those who have plenty.
    /// Gives back the hours of work that takes now.
    pub(crate) fn ask_for_food(&mut self, h: &mut Hearth, need: f32, free: f32, months: f32, m: usize, tr: &mut Traces, l: &mut Luck) -> f32 {
        let mut spent = 0.0;
        let mut open = need * (months - h.months_of_food()).max(0.0);
        let mut asked: [u32; 8] = [NOBODY; 8];
        for i in 0..8 {
            if open < 0.1 * need || free - spent < 5.0 {
                break;
            }
            // Friends first, then whoever lives near.
            let friend = if i % 2 == 0 { h.ties.iter().filter(|t| t.fond > 0.2 && !asked.contains(&t.slot) && { let o = &self.hearths[t.slot as usize]; o.alive && o.id == t.id && self.land.km(o.sq as usize, h.sq as usize) < 20.0 && o.months_of_food() > 2.5 }).max_by(|a, b| a.fond.partial_cmp(&b.fond).unwrap()).map(|t| t.slot) } else { None };
            let slot = friend.unwrap_or_else(|| l.pick(&self.here[h.sq as usize]).copied().unwrap_or(NOBODY));
            if slot == NOBODY || slot == h.slot || asked.contains(&slot) {
                continue;
            }
            asked[i] = slot;
            if !self.hearths[slot as usize].alive || h.tie(slot, self.hearths[slot as usize].id).map_or(false, |t| t.fond < -0.3) {
                continue;
            }
            let mut o = std::mem::take(&mut self.hearths[slot as usize]);
            let keep = 2.5 * o.way_of(crate::habits::KEEP) + 2.0 * (1.0 - self.known_as(&o, h)).clamp(0.0, 1.5);
            let over = o.months_of_food() - keep;
            if over > 0.3 {
                // What is easiest to eat for the one and easiest to miss for the other.
                let f = (0..self.foods.len()).filter(|&f| o.food[f] > 2.0 && h.ready[f].kcal > 300.0).max_by(|&a, &b| {
                    let v = |f: usize| h.dear[f] * (o.food[f] * h.ready[f].kcal / need).min(0.5);
                    v(a).partial_cmp(&v(b)).unwrap()
                });
                if let Some(f) = f {
                    let kcal = h.ready[f].kcal;
                    let kg = (open / kcal).min(o.food[f] * 0.5).min(over * 66_000.0 * o.mouths / kcal);
                    // The same yardstick as when they give food away themselves.
                    let cost = 0.8 * self.worth(h, Good::Food(f as u8), m).max(if h.months_of_food() < 0.8 { 0.5 * h.lean[m] * kcal / 1000.0 } else { 0.0 });
                    let of = Offer { what: Good::Food(f as u8), asks: cost, slot, id: o.id, month: self.month };
                    if kg > 0.5 {
                        if let Some(now) = self.agree(h, &mut o, of, kg, free - spent, m, tr) {
                            spent += now;
                            open -= kg * kcal;
                            self.log.now.asked += 1;
                            // Thanks, and a good name.
                            let much = (kg * kcal / need).min(1.0);
                            h.feel(slot, o.id, 0.15 * much, 0.1 * much, self.month);
                            for _ in 0..3 {
                                if let Some(&x) = l.pick(&self.here[h.sq as usize]) {
                                    if x != slot && x != h.slot && self.hearths[x as usize].alive {
                                        self.hearths[x as usize].feel(slot, o.id, 0.03 * much, 0.03 * much, self.month);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            self.hearths[slot as usize] = o;
        }
        spent
    }
    /// How fond `o` is of `h`.
    fn known_as(&self, o: &Hearth, h: &Hearth) -> f32 {
        o.tie(h.slot, h.id).map_or(0.0, |t| t.fond)
    }

    /// Goes to the one who offered it and gets `q` of these, for something in return.
    /// Gives back the hours of work this takes now, or nothing if they do not agree.
    pub(crate) fn buy(&mut self, h: &mut Hearth, what: Good, q: f32, free: f32, tr: &mut Traces) -> Option<f32> {
        if !(q > 1e-4) {
            return Some(0.0);
        }
        let Some(i) = h.offers.iter().position(|x| x.what == what).or_else(|| self.ask_around(h, what)) else {
            self.log.talks[0] += 1.0;
            return None;
        };
        let of = h.offers[i];
        let gone = |w: &World| {
            let o = &w.hearths[of.slot as usize];
            !o.alive || o.id != of.id
        };
        if gone(self) {
            h.offers.swap_remove(i);
            h.news = true;
            self.log.talks[1] += 1.0;
            return None;
        }
        let m = self.month.rem_euclid(12) as usize;
        let mut o = std::mem::take(&mut self.hearths[of.slot as usize]);
        self.heard = 0.0;
        let r = self.agree(h, &mut o, of, q, free, m, tr);
        self.hearths[of.slot as usize] = o;
        match r {
            Some(_) => h.offers[i].month = self.month,
            // Now they know what it really takes, and can think about it.
            None if self.heard > 0.0 => {
                h.news |= self.heard > 1.3 * of.asks;
                h.offers[i].asks = self.heard;
                h.offers[i].month = self.month;
            }
            None => {
                h.offers[i].asks *= 1.25;
                if h.offers[i].asks > 1.6 * of.asks || self.month - of.month > 6 {
                    h.offers.swap_remove(i);
                    h.news = true;
                }
            }
        }
        r
    }

    /// Who offered it before does so no more: they ask a few others who live near.
    fn ask_around(&mut self, h: &mut Hearth, what: Good) -> Option<usize> {
        let mut l = self.luck(h.id as u64, 31 + h.offers.len() as u64);
        let mut best: Option<Offer> = None;
        for _ in 0..4 {
            let Some(&slot) = l.pick(&self.here[h.sq as usize]) else { break };
            let o = &self.hearths[slot as usize];
            if slot == h.slot || !o.alive || h.tie(slot, o.id).map_or(false, |t| t.fond < -0.3) {
                continue;
            }
            let c = match what {
                Good::Thing(d) => self.has_for(o, d).0 + 0.3,
                Good::Work(t) if o.own_speed[t as usize] > 1.6 * h.own_speed[t as usize] => 1.1 / o.own_speed[t as usize],
                _ => FAR,
            } * (1.0 + o.margin);
            if c < FAR && best.map_or(true, |b| c < b.asks) {
                best = Some(Offer { what, asks: c, slot, id: o.id, month: self.month });
            }
        }
        h.remember_offer(best?, 1.0);
        h.offers.iter().position(|x| x.what == what)
    }

    #[allow(clippy::too_many_arguments)]
    fn agree(&mut self, h: &mut Hearth, o: &mut Hearth, of: Offer, q: f32, free: f32, m: usize, tr: &mut Traces) -> Option<f32> {
        let (hours, from_store) = match of.what {
            Good::Thing(d) => {
                let c = self.has_for(o, d);
                (if c.0 < FAR { c.0 * q } else { FAR }, c.0 < FAR && c.1 >= c.0 * q * 0.99)
            }
            Good::Work(t) => (q / o.own_speed[t as usize].max(1e-3), false),
            Good::Food(f) => (q * self.worth(o, of.what, m).max(0.05), o.food[f as usize] >= q),
            _ => return None,
        };
        if h.sq != o.sq && matches!(of.what, Good::Thing(d) if self.stands(d)) {
            self.log.talks[2] += 1.0;
            return None;
        }
        if hours >= FAR || !from_store && (hours > o.free + PUT_OFF * HOURS * o.hands || matches!(of.what, Good::Food(_))) {
            self.log.talks[if hours >= FAR { 3 } else { 4 }] += 1.0;
            return None;
        }
        let month = self.month;
        h.free = free;
        let tie = o.tie(h.slot, h.id).copied().unwrap_or_default();
        // Nobody likes to see those they are fond of go hungry.
        let kind = if matches!(of.what, Good::Food(_)) { 1.0 - 0.9 * tie.fond.max(0.0) } else { 1.0 };
        let ask = hours * (1.0 + o.margin) * kind;
        let mut pay = self.best_pay(h, o, ask, m, matches!(of.what, Good::Food(_)), NONE);
        if let Good::Thing(d) = of.what {
            if !from_store && !self.all_there(o, d, q) {
                self.log.talks[5] += 1.0;
                // They cannot make it today, but they know now that someone would give something for it.
                if pay.map_or(false, |p| p.cost <= 1.5 * of.asks * q) {
                    o.learn_passed(d, ask / q, (0.5 * q).min(1.0));
                }
                return None;
            }
        }
        // Who offers to make something for it needs the stuff to make it of. If not, something else.
        if let Some(Pay { what: Good::Thing(d), q: n, .. }) = pay {
            let ready = (h.has(d) - h.plan.wish.iter().find(|w| w.d == d).map_or(0.0, |w| w.n)).max(0.0);
            if n > ready && !self.all_there(h, d, n - ready) {
                pay = self.best_pay(h, o, ask, m, matches!(of.what, Good::Food(_)), d).filter(|p| match p.what {
                    Good::Thing(d) => h.has(d) - h.plan.wish.iter().find(|w| w.d == d).map_or(0.0, |w| w.n) >= p.q,
                    _ => true,
                });
            }
        }
        if pay.map_or(true, |p| p.cost > 1.5 * of.asks * q) {
            self.heard = pay.map_or(0.0, |p| p.cost / q);
            // A word instead, if they know and trust each other.
            // What stands there in marks that both can read is not forgotten.
            let marked = if h.hand != 0 && h.hand == o.hand { 1.0 + crate::marks::can_say(h.signs.min(o.signs), h.facts & o.facts)[1] } else { 1.0 };
            let limit = 150.0 * marked * (tie.trust + 0.5 * tie.fond - 0.15).max(0.0) + if let Good::Food(f) = of.what { 0.3 * tie.fond.max(0.0) * q * h.dear[f as usize] } else { 0.0 };
            pay = if ask - tie.owes < limit { Some(Pay { what: Good::Word, q: ask, cost: ask }) } else { None };
        }
        let Some(p) = pay else {
            o.margin = (o.margin - 0.01).max(0.05);
            self.log.talks[6] += 1.0;
            return None;
        };
        // Both have to be carried: heavy things far away cost a lot of hours.
        let weighs = |g: Good, q: f32| match g { Good::Thing(d) => self.n.t.get(d).can.kg * q, Good::Food(_) => q, _ => 0.0 };
        let way = self.carry(h, o.sq, weighs(of.what, q) + weighs(p.what, p.q)) + if h.sq == o.sq { 0.0 } else { 0.5 * self.land.km(h.sq as usize, o.sq as usize) };
        if way > free.max(0.0) {
            self.log.talks[7] += 1.0;
            return None;
        }
        self.log.talks[8] += 1.0;
        // What is asked for changes hands.
        let mut other = Traces::default();
        if from_store {
            match of.what {
                Good::Thing(d) => o.take_gear(d, q),
                Good::Food(f) => {
                    o.food[f as usize] -= q;
                    o.sold_food += q * o.ready[f as usize].kcal;
                    self.log.flow[3] += (q * o.ready[f as usize].kcal) as f64;
                    h.lay_by(f as usize, q, o.grew(f as usize));
                    h.got_food += q * h.ready[f as usize].kcal;
                    if matches!(p.what, Good::Thing(_) | Good::Hands) && !self.knobs.homely {
                        h.worked_for(q * h.ready[f as usize].kcal, p.cost);
                    }
                }
                _ => {}
            }
        } else {
            o.free -= hours;
            match of.what {
                Good::Thing(d) => self.made_by(o, d, q, &mut other),
                Good::Work(t) => {
                    other.used[t as usize] += hours;
                    other.craft[match ALL_TASKS[t as usize] { Task::Grind => crate::ideas::GRINDING, Task::Dig => crate::ideas::BREAK_GROUND, _ => crate::ideas::CARRY }] += hours;
                }
                _ => {}
            }
        }
        if let Good::Thing(d) = of.what {
            h.put_gear(d, q, 1.0);
        }
        // And what is given for it.
        let mut now = way;
        tr.used[Task::Haul as usize] += way;
        match p.what {
            Good::Food(f) => {
                h.food[f as usize] -= p.q;
                o.lay_by(f as usize, p.q, h.grew(f as usize));
                h.sold_food += p.q * h.ready[f as usize].kcal;
                self.log.flow[8] += (p.q * h.ready[f as usize].kcal) as f64;
                o.got_food += p.q * o.ready[f as usize].kcal;
                if !self.knobs.homely {
                    o.worked_for(p.q * o.ready[f as usize].kcal, hours);
                }
            }
            Good::Thing(d) => {
                let ready = h.has(d) - h.plan.wish.iter().find(|w| w.d == d).map_or(0.0, |w| w.n);
                let from = ready.max(0.0).min(p.q);
                let made = h.got(d) * from / p.q < 0.5;
                h.take_gear(d, from);
                if p.q > from {
                    self.made_by(h, d, p.q - from, tr);
                    now += p.cost * (p.q - from) / p.q;
                }
                o.put_gear(d, p.q, 1.0);
                let use_for = o.plan.wish.iter().any(|w| w.d == d) || o.plan.parts.iter().any(|x| x.1 == d);
                let e = self.log.pays.entry(d).or_default();
                e[0] += 1;
                e[1] += !made as u32;
                e[2] += !use_for as u32;
                // What did this bring? Only what they can eat, use or save work with teaches them that. What is asked for a thing,
                // or what others say of it, makes it worth no more, and swapping one thing to pass on for another tells nobody anything.
                match of.what {
                    Good::Food(f) => {
                        h.learn_brings(d, q * h.ready[f as usize].kcal / 1000.0 / p.q, 1.0);
                        o.learn_brings(d, q * o.ready[f as usize].kcal / 1000.0 / p.q, 0.3);
                    }
                    Good::Work(_) => {
                        if let Good::Work(t) = of.what {
                            h.learn_passed(d, q / h.own_speed[t as usize].max(1e-3) / p.q, 1.0);
                        }
                        o.learn_passed(d, hours / p.q, 0.3);
                    }
                    Good::Thing(x) => {
                        if let Some(v) = self.saves(h, x) {
                            h.learn_passed(d, v * q / p.q, 1.0);
                        }
                    }
                    _ => {}
                }
            }
            Good::Beast(b) => {
                if let Some(s) = h.herd.iter_mut().find(|s| s.kind == b) {
                    s.n -= p.q;
                    let t = Stock { n: p.q, ..*s };
                    o.add_stock(t);
                }
                o.stale = true;
            }
            Good::Hands => {
                now += p.q;
                o.helped += p.q * 0.9;
            }
            Good::Word => {
                h.owe(of.slot, o.id, p.q, month);
                o.owe(h.slot, h.id, -p.q, month);
            }
            Good::Work(_) => {}
        }
        for c in 0..BROAD_CRAFTS {
            o.craft[c] += other.craft[c] / 48.0;
        }
        for t in 0..TASKS {
            o.load[t] += 0.08 * other.used[t];
        }
        if let Good::Thing(d) = of.what {
            match p.what {
                Good::Food(f) => o.learn_brings(d, p.q * o.ready[f as usize].kcal / 1000.0 / q, 1.0),
                Good::Hands => o.learn_passed(d, p.q / q, 1.0),
                Good::Thing(y) => {
                    if let Some(v) = self.saves(o, y) {
                        o.learn_passed(d, v * p.q / q, 1.0);
                    }
                }
                Good::Word if o.knows(&self.n.t, d) => o.learn_passed(d, hours / q, 0.3),
                _ => {}
            }
        }
        o.margin = (o.margin + 0.01).min(1.5);
        h.feel(of.slot, o.id, 0.01, 0.03, month);
        o.feel(h.slot, h.id, 0.01, if p.what == Good::Word { 0.0 } else { 0.03 }, month);
        self.log.deal(of.what, p.what, ask);
        Some(now)
    }

    /// Those who owe bring something when they have it. Those who never do lose trust.
    pub(crate) fn give_back(&mut self, h: &mut Hearth, slot: u32, o: &mut Hearth, m: usize) {
        let Some(t) = h.tie(slot, o.id).copied() else { return };
        if t.owes < 2.0 {
            return;
        }
        let month = self.month;
        let part = t.owes.min(40.0);
        let honest = 0.4 + 0.6 * t.fond.max(0.0);
        if let Some(p) = self.best_pay(h, o, part, m, false, NONE) {
            if p.cost < part * 2.0 * honest {
                match p.what {
                    Good::Food(f) => {
                        h.food[f as usize] -= p.q;
                        o.lay_by(f as usize, p.q, h.grew(f as usize));
                        o.got_food += p.q * o.ready[f as usize].kcal;
                    }
                    Good::Thing(d) if h.has(d) >= p.q => {
                        h.take_gear(d, p.q);
                        o.give_gear(d, p.q);
                    }
                    Good::Hands => {
                        h.free -= p.q;
                        o.helped += p.q * 0.9;
                    }
                    _ => return,
                }
                h.owe(slot, o.id, -part, month);
                o.owe(h.slot, h.id, part, month);
                o.feel(h.slot, h.id, 0.02, 0.08, month);
                self.log.deal(Good::Word, p.what, part);
                return;
            }
        }
        o.feel(h.slot, h.id, -0.01, -0.02, month);
    }

    /// With time left over, they make more of what others gave much for.
    pub(crate) fn make_to_pass_on(&mut self, h: &mut Hearth, left: &mut f32, tr: &mut Traces) {
        for p in &mut h.passed {
            p.often *= 0.96;
        }
        h.sold_food *= 1.0 - 1.0 / 12.0;
        h.got_food *= 1.0 - 1.0 / 12.0;
        h.got_for *= 1.0 - 1.0 / 12.0;
        if *left < 15.0 {
            return;
        }
        let mut best = (1.25, NONE, 0.0);
        let enough = h.enough();
        for p in &h.passed {
            let Ok(i) = h.plan.cost.binary_search_by_key(&p.d, |x| x.d) else { continue };
            let c = h.plan.cost[i];
            if c.idea != BOUGHT && c.hours > 0.05 && enough * p.brings * h.meal() / c.hours > best.0 && h.has(p.d) < p.often * 1.5 {
                best = (enough * p.brings * h.meal() / c.hours, p.d, c.hours);
            }
        }
        if best.1 != NONE {
            let q = (*left * (0.5 * h.way_of(crate::habits::OTHERS)).min(1.0) / best.2).min(h.passed(best.1).unwrap().often * 1.5 + 1.0);
            let q = if self.n.t.is_bulk(best.1) { q } else { q.floor() };
            if q <= 0.0 {
                return;
            }
            // What they need for it from others is fetched first, if it can be had.
            let mut hours = q * best.2;
            for (d, n) in self.leaves(h, best.1, q, true) {
                let have = if d == best.1 { 0.0 } else { h.has(d) };
                if have >= 0.99 * n {
                    continue;
                }
                let n = if self.n.t.is_bulk(d) { n - have } else { (n - have).ceil() };
                if d == best.1 || n > 1e6 || h.cost_of(d) * n > 0.6 * *left {
                    return;
                }
                let guess = h.cost_of(d) * n;
                match self.buy(h, Good::Thing(d), n, *left, tr) {
                    Some(now) => {
                        *left = (*left - now).max(0.0);
                        hours = (hours - guess).max(0.0);
                    }
                    None => return,
                }
            }
            // One part may have gone for another in the meantime.
            if hours <= *left && self.all_there(h, best.1, q) {
                *left -= hours;
                self.made_by(h, best.1, q, tr);
                h.give_gear(best.1, q);
            }
        }
    }

    /// Which of the five kinds of stuff from animals is this, if any?
    pub(crate) fn from_beasts(&self, d: DesignId) -> Option<usize> {
        let name = &self.n.m.get(self.n.t.stuff_of(d)?).name;
        crate::place::HIDES.iter().position(|x| x.0 == name.as_str())
    }

    /// Which parts of this thing would have to come from others, and how much of each?
    /// `now`: also the hides, horns and the like that no animal has given them yet.
    pub(crate) fn leaves(&mut self, h: &Hearth, d: DesignId, q: f32, now: bool) -> Vec<(DesignId, f32)> {
        let clock = std::time::Instant::now();
        let r = self.leaves_(h, d, q, now);
        self.log.time[10] += clock.elapsed().as_secs_f64();
        r
    }
    fn leaves_(&mut self, h: &Hearth, d: DesignId, q: f32, now: bool) -> Vec<(DesignId, f32)> {
        let mut out: Vec<(DesignId, f32)> = vec![];
        let mut game = h.game;
        let mut spent: Vec<(DesignId, f32)> = vec![];
        let mut todo = vec![(d, q)];
        let mut steps = 0;
        while let Some((d, q)) = todo.pop() {
            steps += 1;
            if steps > 60 || q < 1e-3 {
                continue;
            }
            // What lies at home is used first.
            let bulk = self.n.t.is_bulk(d);
            let old = if bulk && steps > 1 {
                let gone = spent.iter().find(|x| x.0 == d).map_or(0.0, |x| x.1);
                (h.has(d) - gone).clamp(0.0, q)
            } else { 0.0 };
            if old > 0.0 {
                match spent.iter_mut().find(|x| x.0 == d) {
                    Some(x) => x.1 += old,
                    None => spent.push((d, old)),
                }
            }
            let i = h.plan.cost.binary_search_by_key(&d, |m| m.d);
            let foreign = i.is_err() && !h.plan.raw.iter().any(|r| r.0 == d && r.1 < FAR);
            if foreign && bulk {
                // It cannot be had here at all: all of it has to be there.
                match out.iter_mut().find(|y| y.0 == d) {
                    Some(y) => y.1 += q,
                    None => out.push((d, q)),
                }
                continue;
            }
            let Ok(i) = i else {
                if let Some(k) = if now && bulk { self.from_beasts(d) } else { None } {
                    game[k] -= q - old;
                    if game[k] < 0.0 {
                        out.push((d, 1e9));
                    }
                }
                continue;
            };
            let x = h.plan.cost[i];
            if x.idea != BOUGHT && old >= q * 0.999 {
                continue;
            }
            let q = if x.idea == BOUGHT { q } else { q - old };
            if x.idea == BOUGHT {
                match out.iter_mut().find(|y| y.0 == d) {
                    Some(y) => y.1 += q,
                    None => out.push((d, q)),
                }
                continue;
            }
            let Ok(o) = self.n.look(&x.way) else { continue };
            let o = self.n.outcome(o);
            let Some(made) = o.made.iter().find(|m| m.0 == d).or(o.made.first()) else { continue };
            let runs = q / made.1.max(0.001);
            for &(y, u) in &o.uses {
                todo.push((y, u * runs));
            }
        }
        out
    }
}

const BROAD_CRAFTS: usize = crate::ideas::BROAD;

#[allow(dead_code)]
fn unused(_: u8) {
    let _ = (NO_KIND, learn_way);
}
