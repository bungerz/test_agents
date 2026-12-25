//! What goes on in heads: noticing how nature works, imagining things that do not exist yet,
//! trying them for real, learning from others with mistakes, and forgetting.

use crate::acts::{Act, Nature, Try, Why};
use crate::facts::{bit, has, Facts, ALL_FACTS, F, FACT_COUNT};
use crate::ideas::*;
use crate::log::Event;
use crate::luck::Luck;
use crate::matter::{Kind, StuffId};
use crate::people::*;
use crate::place::Place;
use crate::plan::*;
use crate::step::Traces;
use crate::things::*;
use crate::ways::practised;
use crate::world::World;

/// A piece of something in the mind's eye: one that exists, or one that could be made.
#[derive(Clone, Copy, Debug)]
enum Bit {
    Old(DesignId),
    New(StuffId, Form, u8),
}
/// A part of a whole: 2^n of a piece, how it is joined to what was there before, and which of the two comes first.
#[derive(Clone, Copy, Debug)]
struct Part {
    bit: Bit,
    n: u8,
    joint: Joint,
    first: bool,
}
#[derive(Clone, Copy, Debug)]
enum Dream {
    One(Bit),
    Two(Bit, Bit, Joint),
    /// a whole of several parts. None of them needs to be of any use alone.
    Whole(Part, [Option<Part>; 3]),
    Lots(Bit, u8),
    Room(Bit, Option<Bit>, u8),
    Fire(DesignId, DesignId, u8, u8),
    Mix(DesignId, DesignId, u8),
    Soak(DesignId, DesignId),
}

/// Facts that say something about what a thing can do.
const ABOUT_THINGS: [F; 27] = [
    F::Sharp, F::HardSoft, F::Heavy, F::LongSwing, F::Tough, F::RoughRubs, F::Springs, F::Twisting, F::Crossing, F::Hollow, F::Tight, F::Rolling, F::Turning, F::Floating, F::WideCatches,
    F::FurWarms, F::CoverDry, F::WideDigs, F::AirHotter, F::ClosedHotter, F::HammerHard, F::Quench, F::WaterPushes, F::WindPushes, F::BeastsPull, F::MixHarder, F::GlassyBreaks,
];

struct Thinker<'a> {
    n: &'a mut Nature,
    h: &'a Hearth,
    l: &'a mut Luck,
    know: Facts,
    power: Power,
    settled: bool,
    /// loose stuffs at hand
    stuffs: Vec<DesignId>,
    /// things they have or know how to make
    pieces: Vec<DesignId>,
    fires: Vec<DesignId>,
    fuels: Vec<DesignId>,
    /// can they turn a whole over in the mind, part by part?
    long: bool,
}

/// How many different things something can do or be used for, whatever for.
fn able(c: &Can) -> f32 {
    [c.edge > 0.0, c.point > 0.0, c.spring > 0.0, c.bind > 60.0, c.dry > 5.0, c.wet > 0.5, c.warm > 0.0, c.cover > 0.5, c.room > 0.0, c.puff > 0.0, c.float > 80.0, c.roll > 0.0, c.turn > 0.0, c.catch > 0.0, c.lift > 0.0, c.mill > 0.0, c.hammer > 0.0, c.saw > 0.0, c.flat > 0.3, c.net > 0.0, c.rough_area > 0.0, c.pipe > 0.0, c.clear > 0.5]
        .iter().filter(|x| **x).count() as f32
}

impl World {
    /// Now and then someone notices what nature does, when it happens in front of them.
    pub(crate) fn notice(&mut self, h: &mut Hearth, place: &Place, m: usize, tr: &Traces, l: &mut Luck) {
        // Fire comes from lightning, and goes out on the way if nobody can make a new one.
        let makes_fire = has(h.facts, F::RubFire);
        if !h.has_fire {
            if makes_fire || (4..9).contains(&m) && l.chance(0.003) {
                h.has_fire = true;
                h.stale = true;
            }
        } else if !makes_fire && l.chance(0.02 + 0.05 * h.moves) {
            h.has_fire = false;
            h.stale = true;
        }
        let k = h.facts;
        // Looked at once in three months, with three times the chance.
        if k.count_ones() as usize >= FACT_COUNT || (self.month as u32 + h.id) % 3 != 0 {
            return;
        }
        let fire = h.has_fire;
        let near = |w: &World, name: &str| place.raws.iter().any(|(d, r)| matches!(r, crate::place::Raw::Stone { km, .. } if *km < 8.0) && w.n.name(*d) == name);
        let have = |w: &World, f: &dyn Fn(&Can) -> bool| h.gear.iter().any(|i| f(&w.n.t.get(i.d).can));
        let used = |t: Task| tr.used[t as usize];
        let made = |lo: usize, hi: usize| (lo..=hi).any(|c| tr.craft[c] > 0.0);
        let stays = self.month - h.since;
        let mut seen: Vec<(F, f32)> = Vec::with_capacity(60);
        let mut s = |f: F, p: f32| {
            if p > 0.0 && !has(k, f) {
                seen.push((f, p));
            }
        };
        let yes = |b: bool| b as i32 as f32;
        // Seen while working with stone, wood and fibre.
        s(F::Sharp, 0.01 + 0.02 * yes(made(0, 4)));
        s(F::LongSwing, 0.004 * yes(used(Task::Pound) > 0.0 || used(Task::Chop) > 0.0));
        s(F::Tough, 0.007 * yes(tr.made));
        s(F::GlassyBreaks, 0.008 * yes(near(self, "flint") || near(self, "obsidian")));
        s(F::RoughRubs, 0.006);
        s(F::Springs, 0.004 * yes(used(Task::Chop) > 0.0));
        s(F::Twisting, 0.003 + 0.007 * yes(made(8, 9)));
        s(F::Crossing, 0.002 + 0.006 * yes(made(8, 9)));
        s(F::Hollow, 0.006);
        s(F::Tight, 0.003 + 0.004 * yes(have(self, &|c| c.dry > 0.5)));
        s(F::Rolling, 0.003 * yes(used(Task::Chop) > 3.0));
        s(F::Turning, 0.003 * yes(have(self, &|c| c.turn > 0.0)) + 0.0015 * yes(made(4, 4) || made(8, 8)));
        s(F::Floating, 0.006 * yes(place.water));
        s(F::WideCatches, 0.002 * yes(have(self, &|c| c.flat > 0.5) && (place.water || place.power.wind > 15.0)));
        s(F::FurWarms, 0.03 * yes(tr.meat) * place.warmth[m].min(12.0).max(0.0).mul_add(-0.08, 1.0));
        s(F::CoverDry, 0.015);
        s(F::WideDigs, 0.004 * yes(used(Task::Dig) > 0.0));
        // Seen at the fire.
        s(F::RubFire, 0.003 * yes(made(2, 4)) + 0.0015 * yes(fire));
        s(F::FireCooks, 0.05 * yes(fire));
        s(F::FireHardens, 0.003 * yes(fire && near(self, "clay")));
        s(F::ClosedHotter, 0.0015 * yes(fire) + 0.004 * yes(made(13, 14)));
        s(F::AirHotter, 0.002 * yes(fire) + 0.004 * yes(made(13, 14)));
        s(F::SmotherChar, 0.0025 * yes(fire));
        let ore = near(self, "green stone") || near(self, "red iron stone") || near(self, "limestone") || near(self, "lead stone");
        s(F::StoneChanges, 0.0006 * yes(fire && ore) + 0.0015 * yes(made(13, 13) && ore) + 0.006 * yes(made(14, 14)));
        s(F::Pouring, 0.004 * yes(fire && made(6, 6)) + 0.006 * yes(made(14, 14)));
        s(F::MixHarder, 0.005 * yes(made(7, 7)));
        s(F::HammerHard, 0.01 * yes(made(6, 6)));
        s(F::Quench, 0.004 * yes(fire && made(6, 6)));
        s(F::SandMelts, 0.001 * yes(made(13, 14)));
        s(F::LimeSets, 0.0005 * yes(fire && near(self, "limestone")) + 0.003 * yes(made(14, 14)));
        // Seen in plants and animals.
        let years = stays as f32 / 12.0;
        s(F::SeedsGrow, 0.0015 * yes(tr.seeds) * (1.0 + years.min(5.0)));
        s(F::WaterGrows, 0.001 * yes(tr.seeds) + 0.004 * yes(tr.craft[TEND] > 0.0));
        // Seeds spilled around a home where people dig come up thicker there than out in the wild: as plain to see as that seeds grow at all.
        let spilled = 0.0015 * yes(tr.seeds && has(k, F::SeedsGrow)) * (1.0 + years.min(5.0)) * (used(Task::Dig) / 20.0).min(1.0);
        s(F::BareGrows, 0.0012 * yes(used(Task::Dig) > 5.0) + spilled + 0.01 * yes(tr.craft[TEND] > 0.0 || tr.craft[BREAK_GROUND] > 0.0));
        s(F::FeedSoil, 0.002 * yes(tr.craft[TEND] > 0.0) + 0.003 * yes(!h.herd.is_empty() && tr.craft[TEND] > 0.0));
        s(F::LikeParents, 0.003 * yes(!h.herd.is_empty() || tr.craft[TEND] > 0.0));
        s(F::FedStay, 0.0008 * yes(tr.meat) * (1.0 + years.min(3.0)));
        s(F::BeastsPull, 0.004 * yes(!h.herd.is_empty()));
        s(F::ThornsStop, 0.005 * yes(tr.craft[TEND] > 0.0 || tr.craft[HERDING] > 0.0));
        // Seen with food kept for later.
        s(F::DryKeeps, 0.005 * yes(tr.seeds || tr.meat));
        s(F::SaltSmoke, 0.003 * yes(fire && tr.meat));
        s(F::MiceGnaw, 0.02 * yes(tr.stored > 0.0));
        s(F::Souring, 0.004 * yes(have(self, &|c| c.wet > 0.5)));
        s(F::Soaking, 0.002 * yes(place.water && (tr.seeds || made(8, 9))));
        s(F::BarkKeepsHide, 0.0015 * yes(tr.meat && have(self, &|c| c.wet > 0.5)));
        // Seen in water, wind and steam.
        s(F::WaterPushes, 0.0015 * yes(place.power.water > 0.0));
        s(F::WindPushes, 0.0025 * yes(have(self, &|c| c.flat > 0.5)));
        s(F::SteamPushes, 0.0005 * yes(fire && have(self, &|c| c.wet > 0.5 && c.heat_ok > 700.0)) + 0.003 * yes(fire && have(self, &|c| c.boil > 0.0 && c.closed >= 0.9)));
        s(F::CloseFit, 0.0007 * yes(have(self, &|c| c.pipe > 0.0)) + 0.0015 * yes(have(self, &|c| c.puff > 0.0)));
        // Seen by those who look back.
        s(F::SeasonsReturn, 0.012);
        s(F::Practice, 0.01);
        // Someone at home is ill, and others lay ill before.
        s(F::CrowdSick, 0.02 * yes(h.ill > 0.0) * (self.mouths_at[h.sq as usize] / 50.0).min(5.0));
        s(F::FoulWater, 0.006 * yes(self.month - h.belly < 3 && h.belly > 0));
        // Someone reads out a sign for one thing and hears the name of another.
        s(F::SignSounds, 0.0006 * yes(h.signs >= 60.0));
        s(F::PressMoulds, 0.0015 * yes(near(self, "clay")) + 0.006 * yes(made(5, 5)));
        let heads = (h.hands / 2.0).min(4.0);
        for (f, p) in seen {
            // What is ten times harder to see comes a hundred times less often.
            let p = 0.01 * (p / 0.01).powi(2);
            if l.chance(p * 0.3 * self.knobs.notice * heads) {
                // Whoever is most curious sees it first, mostly.
                let Some(p) = self.someone(h, l) else { return };
                if l.chance(self.people[p as usize].curious) {
                    self.learn_fact(h, p, f as u8, false);
                }
            }
        }
    }

    /// One of the grown or half-grown people of a hearth, the curious ones more often.
    pub(crate) fn someone(&self, h: &Hearth, l: &mut Luck) -> Option<u32> {
        let mut best = None;
        let mut v = -1.0;
        for &p in &h.who {
            let x = &self.people[p as usize];
            if self.month - x.born > 11 * 12 {
                let w = x.curious * l.unit();
                if w > v {
                    v = w;
                    best = Some(p);
                }
            }
        }
        best
    }

    fn learn_fact(&mut self, h: &mut Hearth, p: u32, f: u8, by_try: bool) {
        if h.facts >> f & 1 == 0 {
            let who = self.people[p as usize].id;
            self.log.events.push((self.month, h.sq, Event::Noticed { fact: f, who, by_try }));
            h.stale = true;
        }
        self.people[p as usize].facts |= 1 << f;
        h.facts |= 1 << f;
    }

    /// With time to spare, someone imagines a few things and tries the most promising one.
    pub(crate) fn wonder(&mut self, h: &mut Hearth, place: &Place, left: &mut f32, tr: &mut Traces, l: &mut Luck) {
        if *left < 6.0 {
            return;
        }
        let Some(p) = self.someone(h, l) else { return };
        // What was begun goes first.
        if let Some(mut b) = h.begun.take() {
            let now = (*left * 0.7).min(b.cost - b.done).max(0.0);
            *left -= now;
            b.done += now;
            for s in &b.steps {
                tr.craft[craft_of(&self.n, s)] += now / b.steps.len() as f32;
            }
            if b.done >= b.cost - 0.1 {
                self.weigh_try(h, place, p, b, None, l);
            } else if self.month - b.since < 36 {
                h.begun = Some(b);
            }
        }
        let curious = self.people[p as usize].curious;
        // A well thought-out try at something quite new is rare: about one in ten years for a grown person.
        h.tries += 0.05 * self.knobs.wonder * curious * (0.35 + (*left / 200.0).min(1.5)) * (h.hands / 2.0).min(3.0) * h.way_of(crate::habits::TRY);
        let mut times = 0;
        while h.tries >= 1.0 && times < 4 && *left > 4.0 {
            h.tries -= 1.0;
            times += 1;
            self.log.tries += 1;
            self.one_try(h, place, p, left, tr, l);
        }
        h.tries = h.tries.min(2.0);
    }

    /// What someone has at hand to think and work with.
    fn at_hand(&self, h: &Hearth, place: &Place) -> (Power, bool, [Vec<DesignId>; 4]) {
        let (power, settled) = self.power_of(h, place);
        let mut stuffs: Vec<DesignId> = h.plan.raw.iter().filter(|r| r.1 < 60.0).map(|r| r.0).collect();
        let mut pieces: Vec<DesignId> = h.gear.iter().map(|g| g.d).collect();
        let mut fires = vec![NONE];
        let mut fuels = vec![];
        for m in &h.plan.cost {
            if self.n.t.is_bulk(m.d) {
                stuffs.push(m.d);
            } else if m.hours < 80.0 {
                pieces.push(m.d);
            }
            let c = &self.n.t.get(m.d).can;
            if c.closed >= 0.5 && c.heat_ok >= 700.0 && c.room >= 0.005 && m.hours < 300.0 {
                fires.push(m.d);
            }
        }
        for g in &h.gear {
            if g.n >= 0.3 && self.n.t.is_bulk(g.d) && !stuffs.contains(&g.d) {
                stuffs.push(g.d);
            }
        }
        for f in [self.hard_wood, self.soft_wood, self.charcoal, self.stone_coal] {
            if stuffs.contains(&f) {
                fuels.push(f);
            }
        }
        (power, settled, [stuffs, pieces, fires, fuels])
    }

    /// For tests: this home has many ideas in a row, without anything coming of them.
    /// Gives for each that would be of use: what it is for, hours a month it would save, hours to make it, and the thing.
    pub fn ideas_at(&mut self, slot: u32, times: u32, long: bool) -> Vec<(Option<usize>, f32, f32, String)> {
        let h = self.hearths[slot as usize].clone();
        let place = self.place(h.sq);
        let mut out = vec![];
        let (power, settled, [stuffs, pieces, fires, fuels]) = self.at_hand(&h, &place);
        if stuffs.is_empty() {
            return out;
        }
        for i in 0..times {
            let mut l = Luck::new(self.seed ^ 77, i, h.id as u64, 99);
            let mark = self.n.mark();
            let mut th = Thinker { n: &mut self.n, h: &h, l: &mut l, know: h.facts, power, settled, stuffs: stuffs.clone(), pieces: pieces.clone(), fires: fires.clone(), fuels: fuels.clone(), long };
            if let Some((dream, aim, _)) = th.imagine() {
                if let Some((steps, d)) = th.make(dream) {
                    let (cost, _) = self.cost_steps(&h, &steps);
                    let gain = self.gain(&h, &place, d, cost.min(FAR), &power, settled);
                    if gain > 0.0 {
                        out.push((aim, gain, cost, self.n.name(d)));
                    }
                }
            }
            self.n.undo(mark);
        }
        out
    }

    /// For tests: hours a month this thing would save this home if it could make it for so many hours.
    pub fn worth_to(&mut self, slot: u32, d: DesignId, cost: f32) -> f32 {
        let h = self.hearths[slot as usize].clone();
        let place = self.place(h.sq);
        let (power, settled) = self.power_of(&h, &place);
        self.gain(&h, &place, d, cost, &power, settled)
    }

    /// For tests: how fast each kind of work would go with this thing in this home, with the animals, water and wind it has.
    pub fn speeds_at(&mut self, slot: u32, d: DesignId) -> [f32; TASKS] {
        let h = std::mem::take(&mut self.hearths[slot as usize]);
        let place = self.place(h.sq);
        let (power, settled) = self.power_of(&h, &place);
        let v = speeds(&self.n.t.get(d).can, ALL_FACTS, &power, settled);
        self.hearths[slot as usize] = h;
        v
    }

    /// For tests: why does this home not do this work faster? Looks at what the others in the same place use.
    /// Gives how fast it goes now, the fastest thing around as it would work here, and the reason (see `lab why`).
    pub fn why_not(&mut self, slot: u32, t: usize) -> (f32, f32, DesignId, &'static str) {
        let h = self.hearths[slot as usize].clone();
        let place = self.place(h.sq);
        let (power, settled) = self.power_of(&h, &place);
        let now = h.speed[t];
        let mut best = (now * 1.3, NONE, NOBODY);
        for &o in &self.here[h.sq as usize] {
            for g in &self.hearths[o as usize].gear {
                let v = speeds(&self.n.t.get(g.d).can, ALL_FACTS, &power, settled)[t];
                if v > best.0 {
                    best = (v, g.d, o);
                }
            }
        }
        if best.1 == NONE {
            return (now, now, NONE, "nobody around is faster");
        }
        let d = best.1;
        let wish = h.plan.wish.iter().any(|w| speeds(&self.n.t.get(w.d).can, ALL_FACTS, &power, settled)[t] > now * 1.2 && h.has(w.d) < 0.34);
        let known: Vec<(DesignId, f32)> = h.plan.cost.iter().filter(|m| m.hours < FAR && speeds(&self.n.t.get(m.d).can, ALL_FACTS, &power, settled)[t] > now * 1.2).map(|m| (m.d, m.hours)).collect();
        let why = if wish {
            if h.plan.wish.iter().any(|w| w.gain * 1.5 > w.cost && w.cost < 0.2 * h.hands * crate::body::HOURS && speeds(&self.n.t.get(w.d).can, ALL_FACTS, &power, settled)[t] > now * 1.2) { "makes one first thing next month" } else { "wants one, has not made it yet" }
        } else if !known.is_empty() {
            // Hours a month it saves, less what making it anew costs.
            let pays = known.iter().any(|&(d, c)| {
                let x = self.n.t.get(d).can;
                let v = speeds(&x, ALL_FACTS, &power, settled)[t];
                let months = self.n.t.months(d).min(if x.kg > 6.0 { 1.0 / h.moves.max(0.001) } else { 1e9 });
                h.load[t] * (1.0 - now / v) > 1.2 * c * share(x.life, months, h.load[t].max(1.0)) * h.load[t].max(1.0) + 0.5
            });
            if pays { "could make one, thinks it would pay, does not plan it" } else { "could make one, not worth the trouble" }
        } else {
            let o = self.hearths[best.2 as usize].clone();
            let cost = o.cost_of(d) * 1.2;
            if cost >= FAR {
                "the other could not make another"
            } else if self.gain(&h, &place, d, cost, &power, settled) <= 0.05 {
                "does not know how, not worth the trouble"
            } else {
                "does not know how, it would pay"
            }
        };
        (now, best.0, d, why)
    }

    #[allow(clippy::too_many_arguments)]
    fn one_try(&mut self, h: &mut Hearth, place: &Place, p: u32, left: &mut f32, tr: &mut Traces, l: &mut Luck) {
        let know = h.facts;
        let (power, settled, [stuffs, pieces, fires, fuels]) = self.at_hand(h, place);
        if stuffs.is_empty() {
            return;
        }
        let mark = self.n.mark();
        let mut th = Thinker { n: &mut self.n, h, l, know, power, settled, stuffs, pieces, fires, fuels, long: !self.knobs.short };
        let Some((dream, aim, hoped)) = th.imagine() else { return };
        let made = th.make(dream);
        let Some((steps, d)) = made else {
            self.n.undo(mark);
            *left -= 0.5;
            return;
        };
        // What it cost, with the tools they have.
        let (cost, _) = self.cost_steps(h, &steps);
        let cost = cost.min(FAR);
        let spent = cost.min(*left * 0.7) + 0.3;
        if cost > *left {
            // It takes longer than this month. If it promises enough for the trouble, they go on with it next month.
            let promises = aim.map_or(3.0 * *left, |t| 36.0 * h.plan.hope[t] * (hoped / h.speed[t].max(1e-6)).ln().max(0.0));
            if h.begun.is_none() && cost < promises && cost < 1500.0 {
                *left -= spent;
                h.begun = Some(Begun { steps, makes: d, aim, hoped, cost, done: spent, since: self.month });
            } else {
                *left -= 0.5;
                self.n.undo(mark);
            }
            return;
        }
        *left -= spent;
        for s in &steps {
            tr.craft[craft_of(&self.n, s)] += spent / steps.len() as f32;
        }
        let b = Begun { steps, makes: d, aim, hoped, cost, done: cost, since: self.month };
        self.weigh_try(h, place, p, b, Some(mark), l);
    }

    /// It is made. What is it good for, and what does it teach?
    fn weigh_try(&mut self, h: &mut Hearth, place: &Place, p: u32, b: Begun, mark: Option<(usize, usize, usize)>, l: &mut Luck) {
        let know = h.facts;
        let (power, settled, _) = self.at_hand(h, place);
        let Begun { steps, makes: d, aim, hoped, cost, .. } = b;
        // Better than what they have?
        let gain = self.gain(h, place, d, cost, &power, settled);
        // Did it go better than their idea of nature said it would? Then something is there to be learned.
        if let Some(t) = aim {
            let c = self.n.t.get(d).can;
            let truth = speeds(&c, ALL_FACTS, &power, settled)[t];
            if truth > h.speed[t] * 1.1 && truth > hoped * 1.12 {
                let shape = self.n.t.get(d).shape;
                let mut best = (0.02, None);
                for f in ABOUT_THINGS {
                    if !has(know, f) {
                        let with = know | bit(f);
                        let c = self.n.t.can(&self.n.m, shape, with);
                        let v = (speeds(&c, with, &power, settled)[t] - hoped) / truth;
                        if v > best.0 {
                            best = (v, Some(f));
                        }
                    }
                }
                if let Some(f) = best.1 {
                    if l.chance(0.5 * self.knobs.notice.min(2.0)) {
                        self.learn_fact(h, p, f as u8, true);
                    }
                }
            }
        }
        if gain <= 0.0 {
            if let Some(mark) = mark {
                self.n.undo(mark);
            }
            return;
        }
        let who = self.people[p as usize].id;
        let mut last = [NO_IDEA; 2];
        // What gave rise to it: the ways behind the parts it was built from.
        let known: Vec<IdeaId> = steps.iter().flat_map(|s| [s.on, s.also]).filter_map(|x| h.plan.cost.binary_search_by_key(&x, |m| m.d).ok().map(|i| h.plan.cost[i].idea)).filter(|i| *i < BOUGHT).take(2).collect();
        for (i, x) in known.iter().enumerate() {
            last[i] = *x;
        }
        for s in &steps {
            let Ok(o) = self.n.look(s) else { continue };
            let made = self.n.outcome(o).made[0].0;
            let way = general(&self.n, s);
            let before = self.ideas.list.len();
            let id = self.ideas.add(&self.n, way, made, last, who, self.month, h.sq, Origin::Tried);
            if self.ideas.list.len() > before {
                self.log.events.push((self.month, h.sq, Event::Found { idea: id, who }));
            }
            last = [id, last[0]];
            learn_way(&mut self.people[p as usize], id);
            if let Err(i) = h.ways.binary_search(&id) {
                h.ways.insert(i, id);
            }
        }
        h.stale = true;
        // They keep what they made. What they took from their own things for it is used up.
        let mut new: Vec<DesignId> = vec![];
        for s in &steps {
            let Ok(o) = self.n.look(s) else { continue };
            for &(x, q) in &self.n.outcome(o).uses {
                if !new.contains(&x) && h.has(x) > 0.3 && h.cost_of(x) > 2.0 {
                    h.take_gear(x, q.min(h.has(x)));
                }
            }
            new.push(self.n.outcome(o).made[0].0);
        }
        h.give_gear(d, 1.0);
        self.grip(h, place);
        self.ready_again(h);
    }

    /// Hours for a chain of steps, with this hearth's tools and skill, and the last thing made.
    fn cost_steps(&mut self, h: &Hearth, steps: &[Try]) -> (f32, DesignId) {
        let mut new: Vec<(DesignId, f32)> = vec![];
        let mut last = (FAR, NONE);
        let special = |x: u16| h.special.iter().find(|s| s.0 == x).map_or(practised(0.0), |s| practised(s.1));
        for t in steps {
            let Ok(o) = self.n.look(t) else { return (FAR, NONE) };
            let o = self.n.outcome(o);
            let get = |d: DesignId| new.iter().find(|x| x.0 == d).map_or(FAR, |x| x.1).min(h.cost_of(d)).min(if h.has(d) > 0.3 { 2.0 } else { FAR });
            let mut c = o.hours * (h.ease[craft_of(&self.n, t)] * special(special_of(&self.n, t) as u16)).sqrt();
            for &(d, q) in &o.uses {
                let home = if self.n.t.is_bulk(d) { h.has(d).min(q) } else { 0.0 };
                c += home * 0.05;
                let q = q - home;
                if q <= 0.0 {
                    continue;
                }
                c += q * if d == t.fuel && self.n.t.stuff_of(d).map_or(false, |s| self.n.m.get(s).kind == Kind::Living) { get(d).min(0.1) } else { get(d) };
            }
            for &(d, u) in &o.wears {
                c += get(d) * u / self.n.t.get(d).can.life.max(0.2);
            }
            let (d, q) = o.made[0];
            last = (c / q.max(0.001), d);
            new.push(last_pair(last));
        }
        last
    }

    /// Hours a month this thing would save the hearth. Zero or less: not worth keeping in mind.
    pub(crate) fn gain(&mut self, h: &Hearth, place: &Place, d: DesignId, cost: f32, power: &Power, settled: bool) -> f32 {
        let x = self.n.t.get(d);
        let c = x.can;
        let sp = speeds(&c, ALL_FACTS, power, settled);
        let months = self.n.t.months(d).min(if c.kg > 6.0 { 1.0 / h.moves.max(0.001) } else { 1e9 });
        let mut best = 0.0f32;
        for t in 0..TASKS {
            if sp[t] > HANDS[t] * 1.02 {
                let load = h.load[t].max(1.0);
                let new = (1.0 + cost * share(c.life, months, load)) / sp[t];
                let old = h.plan.each[t].min(1.0 / h.speed[t].max(1e-6));
                if new < old * 0.97 {
                    best = best.max(h.plan.hope[t].max(0.1) * ((old / new).ln() / 0.405).min(4.0));
                }
            }
        }
        for (g, (units, trouble)) in wants(h, place).into_iter().enumerate() {
            let v = good_for(&c, g, ALL_FACTS) * if g == FINE { self.admired(h.sq as usize, d, cost) } else { 1.0 };
            if v <= 0.0 {
                continue;
            }
            let have = if g == FINE { self.finery(h) } else { h.gear.iter().map(|i| self.n.t.good(i.d)[g] * i.n.min(1e6)).sum::<f32>() } / units;
            let now = lacking(g, trouble, have).min(if g == FINE { FAR } else { h.plan.want[g] });
            for count in amounts(g, units, v, have) {
                let month = cost * count / months + lacking(g, trouble, if g == FINE { (have * have + v * v * count / (units * units)).sqrt() } else { have + v * count / units });
                if month < now * 0.96 {
                    best = best.max(now - month);
                }
            }
        }
        // A hotter fire than any they know.
        if c.closed >= 0.5 && c.heat_ok >= 700.0 && c.room >= 0.005 && h.has_fire {
            let fuel = if h.cost_of(self.charcoal) < FAR { self.charcoal } else { self.hard_wood };
            let heat = self.n.fire(d, fuel, 1).0;
            let known = h.plan.cost.iter().filter(|m| { let c = &self.n.t.get(m.d).can; c.closed >= 0.5 && c.heat_ok >= 700.0 && c.room >= 0.005 }).map(|m| self.n.fire(m.d, fuel, 1).0).fold(self.n.fire(NONE, fuel, 1).0, f32::max);
            if heat > known + 15.0 {
                best = best.max(1.0);
            }
        }
        // A new stuff that beats all others they have in something.
        if self.n.t.is_bulk(d) && h.cost_of(d) >= FAR {
            let s = self.n.t.stuff_of(d).unwrap();
            let p = self.n.m.get(s).p;
            let kind = self.n.m.get(s).kind;
            let others: Vec<crate::matter::Props> = h.plan.raw.iter().map(|r| r.0).chain(h.plan.cost.iter().map(|m| m.d)).filter(|&x| self.n.t.is_bulk(x)).map(|x| self.n.m.get(self.n.t.stuff_of(x).unwrap()).p).collect();
            let top = |f: &dyn Fn(&crate::matter::Props) -> f32| others.iter().map(f).fold(0.0f32, f32::max);
            let beats = |v: f32, o: f32| v > o * 1.08 + 1e-3;
            if beats(p.burn, top(&|x| x.burn)) || beats(p.shine, top(&|x| x.shine)) || beats(p.sticky, top(&|x| x.sticky)) || beats(p.sets, top(&|x| x.sets))
                || beats(p.ductile, top(&|x| x.ductile)) || (kind == Kind::Metal && beats(p.hard, top(&|x| if x.ductile > 0.0 || x.softens > 0.0 { x.hard } else { 0.0 })))
                || (kind == Kind::Metal && beats(p.tough, top(&|x| if x.hard > 300.0 { x.tough } else { 0.0 }))) || (kind == Kind::Glass && beats(p.tight, top(&|x| if x.hard > 3000.0 { x.tight } else { 0.0 })))
            {
                best = best.max(1.0);
            }
        }
        best
    }

    /// Two hearths meet: they look at what the other has, show, tell, and grow used to each other.
    pub(crate) fn meet(&mut self, slot: u32) {
        let (sq, id) = (self.hearths[slot as usize].sq as usize, self.hearths[slot as usize].id);
        let mut l = self.luck(id as u64, 7);
        // Something they have set their mind on: every other month they go back to who can show it, as long as that is near.
        if let Some(a) = self.hearths[slot as usize].after {
            let (h, o) = (&self.hearths[slot as usize], &self.hearths[a.slot as usize]);
            let there = o.alive && o.id == a.id && o.knows(&self.n.t, a.d) && self.land.km(sq, o.sq as usize) < 40.0 && h.tie(a.slot, a.id).map_or(true, |t| t.fond > -0.3);
            if h.cost_of(a.d) < FAR || h.knows(&self.n.t, a.d) || self.month - a.since > 36 {
                self.hearths[slot as usize].after = None;
            } else if !there {
                // Is there someone else who can?
                let new = self.who_makes(sq, a.d, slot, &mut l);
                let id = new.map(|x| (x, self.hearths[x as usize].id));
                self.hearths[slot as usize].after = id.map(|(slot, id)| After { slot, id, ..a });
            } else if l.chance(0.5) {
                let hours = 0.5 * self.land.km(sq, o.sq as usize);
                self.hearths[slot as usize].free -= hours;
                self.meet_with(slot, a.slot, Some(a.d), &mut l);
                return;
            }
        }
        if !self.knobs.still {
            self.look_about(slot, &mut l);
        }
        // Mostly people from here. Once or twice a year they go and see the next place, those who live alone more often.
        let mut at = sq;
        if l.chance(if self.here[sq].len() > 1 { 0.12 } else { 0.4 }) {
            let near: Vec<usize> = self.land.near(sq).filter(|&j| !self.here[j].is_empty()).collect();
            if let Some(&j) = l.pick(&near) {
                at = j;
            }
        }
        // Now and then someone with time and nerve walks further, to see who lives there. It costs them the hours, and nothing else stops them.
        let free = self.hearths[slot as usize].free;
        if at == sq && free > 30.0 && l.chance(0.01 + 0.04 * self.boldest(&self.hearths[slot as usize])) {
            let (w, x, y) = (self.land.w as i32, (sq % self.land.w) as i32, (sq / self.land.w) as i32);
            for _ in 0..6 {
                let (a, b) = (x + l.below(25) as i32 - 12, y + l.below(25) as i32 - 12);
                if a < 0 || b < 0 || a >= w || b >= self.land.h as i32 {
                    continue;
                }
                let j = (b * w + a) as usize;
                let hours = 0.5 * self.land.km(sq, j);
                if j != sq && !self.here[j].is_empty() && hours < 0.6 * free {
                    self.hearths[slot as usize].free -= hours;
                    self.log.now.trips += 1;
                    // Once there, they talk to more than one.
                    for _ in 0..2 {
                        let o = self.here[j][l.below(self.here[j].len())];
                        if o != slot && self.hearths[o as usize].alive {
                            self.meet_with(slot, o, None, &mut l);
                        }
                    }
                    at = j;
                    break;
                }
            }
        }
        if self.here[at].is_empty() {
            return;
        }
        let mut other = self.here[at][l.below(self.here[at].len())];
        // Half of the time they have in mind what wears them out most, and notice who gets it done faster.
        let mut aim = None;
        if !self.knobs.still && l.chance(0.5) {
            let h = &self.hearths[slot as usize];
            let mut x = l.unit() * h.load.iter().sum::<f32>();
            let t = h.load.iter().position(|v| { x -= v; x <= 0.0 }).unwrap_or(0);
            let mut best = h.speed[t] * 1.1;
            for _ in 0..6 {
                let o = self.here[at][l.below(self.here[at].len())];
                let v = self.hearths[o as usize].speed[t];
                if o != slot && v > best {
                    (best, other, aim) = (v, o, Some(t));
                }
            }
        }
        if other == slot || !self.hearths[other as usize].alive {
            return;
        }
        // The thing they came to look at. If this neighbour got it from someone else: "Who makes these?"
        let mut thing = None;
        if let Some(t) = aim {
            let o = &self.hearths[other as usize];
            let d = o.plan.tool[t];
            if d != NONE && o.has(d) >= 0.34 {
                thing = Some(d);
                if !o.knows(&self.n.t, d) && !self.hearths[slot as usize].knows(&self.n.t, d) {
                    let h = std::mem::take(&mut self.hearths[slot as usize]);
                    let place = self.place(h.sq);
                    let (power, settled) = self.power_of(&h, &place);
                    let worth = self.gain(&h, &place, d, 20.0, &power, settled);
                    self.hearths[slot as usize] = h;
                    if worth > 0.05 {
                        if let Some(m) = self.who_makes(at, d, slot, &mut l) {
                            other = m;
                        }
                    }
                }
            }
        }
        self.meet_with(slot, other, thing, &mut l);
    }
    /// What stands and lies about in each place, and who there can make it.
    pub(crate) fn what_is_about(&mut self) {
        let mut all = std::mem::take(&mut self.about);
        all.resize(self.here.len(), vec![]);
        for (sq, v) in all.iter_mut().enumerate() {
            v.clear();
            for &x in &self.here[sq] {
                let o = &self.hearths[x as usize];
                if o.alive {
                    v.extend(o.gear.iter().filter(|g| g.n >= 0.34 && !self.n.t.is_bulk(g.d)).map(|g| (g.d, !o.knows(&self.n.t, g.d), x)));
                }
            }
            v.sort_unstable();
            v.dedup_by_key(|x| x.0);
        }
        self.about = all;
    }
    /// At a glance: does this make light of something that wears them out, or is it something they miss?
    fn catches_eye(&self, h: &Hearth, d: DesignId, power: &Power, settled: bool) -> f32 {
        let x = self.n.t.get(d);
        let sp = if driven(&x.can, power) { speeds(&x.can, ALL_FACTS, power, settled) } else { x.speed };
        let work: f32 = bits(helps(&sp)).filter(|&t| sp[t] > 1.1 * h.speed[t]).map(|t| h.load[t] * (1.0 - h.speed[t] / sp[t])).sum();
        let good = self.n.t.good(d);
        (0..WANTS).filter(|&g| good[g] > 0.0).map(|g| 0.2 * h.plan.want[g]).fold(work, f32::max)
    }
    /// Going about their place they see what others have. Would that be something for us?
    fn look_about(&mut self, slot: u32, l: &mut Luck) {
        let sq = self.hearths[slot as usize].sq as usize;
        if self.about.get(sq).map_or(true, |v| v.is_empty()) || !l.chance(self.knobs.learn.min(1.0)) {
            return;
        }
        let h = std::mem::take(&mut self.hearths[slot as usize]);
        let place = self.place(h.sq);
        let (power, settled) = self.power_of(&h, &place);
        // Of all that passes before their eyes they think over the few things that would help them most.
        let mut top = [(0.05, usize::MAX); 3];
        for _ in 0..GLANCES.min(2 * self.about[sq].len()) {
            let i = l.below(self.about[sq].len());
            let x = self.about[sq][i];
            if x.2 == slot || top.iter().any(|y| y.1 == i) {
                continue;
            }
            let v = self.catches_eye(&h, x.0, &power, settled);
            if v > top[2].0 && h.cost_of(x.0) >= FAR && h.has(x.0) < 0.34 && !h.knows(&self.n.t, x.0) {
                top[2] = (v, i);
                top.sort_by(|a, b| b.0.total_cmp(&a.0));
            }
        }
        // They give up what they had in mind only for something much better.
        let mut best: (f32, Option<(DesignId, bool, u32)>) = (h.after.map_or(0.3, |a| 1.5 * a.gain), None);
        for (_, i) in top {
            if i == usize::MAX {
                continue;
            }
            let x = self.about[sq][i];
            let o = &self.hearths[x.2 as usize];
            let cost = o.own(&self.n.t, x.0).map_or(20.0, |d| o.cost_of(d) * 1.2);
            let v = self.gain(&h, &place, x.0, cost, &power, settled);
            if v > best.0 {
                best = (v, Some(x));
            }
        }
        self.hearths[slot as usize] = h;
        let Some((d, bought, who)) = best.1 else { return };
        // Got from someone else? Then: who makes these?
        let Some(who) = (if bought { self.who_makes(sq, d, slot, l) } else { Some(who) }) else { return };
        let id = self.hearths[who as usize].id;
        self.hearths[slot as usize].after = Some(After { d, slot: who, id, since: self.month, gain: best.0 });
    }
    /// Somebody who can make this, here or in the next places.
    fn who_makes(&self, at: usize, d: DesignId, but: u32, l: &mut Luck) -> Option<u32> {
        for sq in std::iter::once(at).chain(self.land.near(at)) {
            let v = &self.here[sq];
            if v.is_empty() {
                continue;
            }
            let from = l.below(v.len());
            if let Some(&o) = v[from..].iter().chain(&v[..from]).find(|&&o| o != but && self.hearths[o as usize].alive && self.hearths[o as usize].knows(&self.n.t, d)) {
                return Some(o);
            }
        }
        None
    }
    /// Hours of work it takes a home to bring in fuel that burns like 1 kg of dry wood, and which fuel that is.
    pub(crate) fn fuel_hours(&self, h: &Hearth) -> (f32, DesignId) {
        if !h.has_fire {
            return (0.0, NONE);
        }
        let haul = h.ease[CARRY] / h.speed[Task::Haul as usize];
        let mut best = (0.03 + 0.8 * haul * self.wood_km(h.sq as usize), self.soft_wood);
        let burns = |d: DesignId| self.n.t.stuff_of(d).map_or(0.0, |s| self.n.m.get(s).p.burn) / 16.0;
        if let Some(r) = h.plan.raw.iter().find(|r| r.0 == self.stone_coal) {
            let c = r.1 / burns(r.0).max(0.1);
            if c < best.0 {
                best = (c, r.0);
            }
        }
        best
    }
    /// What drives tools where they live: water, wind, their own beasts and fire.
    pub(crate) fn power_of(&self, h: &Hearth, place: &Place) -> (Power, bool) {
        let settled = h.moves < 0.1;
        let beasts = if has(h.facts, F::BeastsPull) { pulling(&self.k, h) } else { 0.0 };
        (if settled { Power { beasts, fire: self.fuel_hours(h).0, ..place.power } } else { Power::default() }, settled)
    }
    pub(crate) fn meet_with(&mut self, slot: u32, other: u32, aim: Option<DesignId>, l: &mut Luck) {
        debug_assert!(slot != other);
        if slot == other {
            return;
        }
        let month = self.month;
        let mut h = std::mem::take(&mut self.hearths[slot as usize]);
        let mut o = std::mem::take(&mut self.hearths[other as usize]);
        // Being together without harm makes people a little fonder, up to a point.
        let t = h.tie(other, o.id).copied().unwrap_or_default();
        if t.fond > -0.1 && t.fond < 0.4 {
            h.feel(other, o.id, 0.015, 0.01, month);
        }
        // They tell each other where it was good to be.
        if t.fond > -0.3 {
            let m = l.below(12);
            let (theirs, mine) = (o.round[m], h.round[m]);
            if theirs.1 * 1.15 < mine.1 {
                h.round[m] = (theirs.0, theirs.1 * 1.15);
            }
        }
        if !self.knobs.still && t.fond > -0.3 {
            let open = (0.5 + 0.5 * t.fond.max(0.0)) * if self.hushes(&o, other, slot) { 0.1 } else { 1.0 };
            if o.has_fire && !h.has_fire && l.chance(0.7) {
                h.has_fire = true;
                h.stale = true;
            }
            // A fact of nature told or seen.
            let new = o.facts & !h.facts;
            if new != 0 && l.chance(0.1 * self.knobs.learn * open) {
                let c = l.below(new.count_ones() as usize);
                let f = (0..64).filter(|f| new >> f & 1 == 1).nth(c).unwrap() as u8;
                if let Some(p) = self.someone(&h, l) {
                    self.people[p as usize].facts |= 1 << f;
                    h.facts |= 1 << f;
                    h.stale = true;
                }
            }
            self.look_and_copy(&mut h, &o, aim, l, open);
            self.do_as_they_do(&mut h, &o, l);
            self.see_marks(&mut h, &o, l);
        }
        if t.fond > -0.3 && self.knobs.deals {
            self.compare(&mut h, other, &mut o, aim, l, t.fond);
            self.give_back(&mut h, other, &mut o, month.rem_euclid(12) as usize);
        }
        if self.knobs.words {
            self.hear_of(&mut h, &o, l);
        }
        // Who has fine things that few have is looked up to, and people like to be near them.
        let (theirs, ours) = (self.finery(&o), self.finery(&h));
        h.seen_fine += 0.08 * (theirs - h.seen_fine);
        if theirs > 1.3 * ours + 0.3 {
            let (oid, up) = (o.id, 0.03 * (theirs / (ours + 0.5) - 1.0).min(1.5));
            h.feel(other, oid, up, 0.3 * up, month);
        }
        self.hearths[slot as usize] = h;
        self.hearths[other as usize] = o;
    }

    /// Sees what the other uses and tries to do the same.
    pub(crate) fn look_and_copy(&mut self, h: &mut Hearth, o: &Hearth, aim: Option<DesignId>, l: &mut Luck, open: f32) {
        if !l.chance(0.5 * self.knobs.learn * open) || o.gear.is_empty() {
            return;
        }
        let place = self.place(h.sq);
        let (power, settled) = self.power_of(h, &place);
        // Of a few things seen, the one that would help most. What they came to look at is among them.
        let mut best = (0.05, NONE);
        let back = h.after.map_or(false, |a| Some(a.d) == aim);
        let mut look = [NONE; 4];
        look[0] = aim.unwrap_or(NONE);
        if !back {
            // What stands in their home is seen at a glance.
            let mut top = [(0.05, NONE); 3];
            for g in &o.gear {
                if top.iter().any(|x| x.1 == g.d) || self.n.t.is_bulk(g.d) && !l.chance(0.1) {
                    continue;
                }
                let v = if self.n.t.is_bulk(g.d) { 1.0 } else { self.catches_eye(h, g.d, &power, settled) };
                if v > top[2].0 && h.plan.cost.binary_search_by_key(&g.d, |m| m.d).is_err() && !h.knows(&self.n.t, g.d) {
                    top[2] = (v, g.d);
                    top.sort_by(|a, b| b.0.total_cmp(&a.0));
                }
            }
            for (i, x) in top.iter().enumerate() {
                look[i + 1] = x.1;
            }
        }
        for d in look {
            if d == NONE {
                continue;
            }
            let mut g = Item { d, n: 1.0, got: 0.0 };
            if g.d as usize >= self.n.t.list.len() || h.plan.cost.binary_search_by_key(&g.d, |m| m.d).is_ok() || h.knows(&self.n.t, g.d) {
                continue;
            }
            // Whoever got it from someone else cannot show how it is made.
            let Some(d) = o.own(&self.n.t, g.d) else { continue };
            g.d = d;
            let cost = o.cost_of(g.d) * 1.2;
            let v = self.gain(h, &place, g.d, cost, &power, settled);
            if v > best.0 {
                best = (v, g.d);
            }
        }
        if best.1 == NONE {
            return;
        }
        let mut behind = Default::default();
        // What they can make already in some way of their own need not be shown.
        self.ideas_behind(o, best.1, Some(h), &mut behind);
        let mut missing: Vec<IdeaId> = behind.into_iter().filter(|i| h.ways.binary_search(i).is_err()).collect();
        missing.sort_unstable();
        let Some(p) = self.someone(h, l) else { return };
        let mut got = 0;
        if h.after.map_or(true, |a| h.cost_of(a.d) < FAR || h.knows(&self.n.t, a.d) || best.0 > 1.5 * a.gain) {
            h.after = Some(After { d: best.1, slot: o.slot, id: o.id, since: self.month, gain: best.0 });
        }
        for i in missing {
            if got >= 3 || !l.chance(0.75) {
                break;
            }
            got += 1;
            let i = if l.chance(self.knobs.slip) { self.slip(h, i, p, l).unwrap_or(i) } else { i };
            learn_way(&mut self.people[p as usize], i);
            if let Err(x) = h.ways.binary_search(&i) {
                h.ways.insert(x, i);
            }
            h.stale = true;
        }
    }

    /// Remembers it a little differently. Sometimes that still gives something.
    fn slip(&mut self, h: &Hearth, i: IdeaId, p: u32, l: &mut Luck) -> Option<IdeaId> {
        let mut t = self.ideas.get(i).way;
        if by_fire(&t) {
            return None;
        }
        match l.below(3) {
            0 => t.size = (t.size as i32 + if l.chance(0.5) { 1 } else { -1 }).clamp(0, 12) as u8,
            1 => t.joint = JOINTS[l.below(5)],
            _ => {
                if let Some(&(d, _)) = l.pick(&h.plan.raw) {
                    if self.n.t.is_bulk(t.on) {
                        t.on = d;
                    }
                }
            }
        }
        if let Some(x) = self.ideas.find(&self.n, &t) {
            return Some(x);
        }
        let mark = self.n.mark();
        let mut real = t;
        let work = crate::ways::tool_work(&self.n, &t);
        if let Some(w) = work {
            if real.with == NONE {
                real.with = h.plan.tool[w as usize];
            }
        }
        match self.n.attempt_once(&real) {
            Ok(o) => {
                let who = self.people[p as usize].id;
                Some(self.ideas.add(&self.n, t, o.made[0].0, [i, NO_IDEA], who, self.month, h.sq, Origin::Miscopied))
            }
            Err(_) => {
                self.n.undo(mark);
                None
            }
        }
    }

    /// Once a year: the young learn from those they live with, everyone forgets what is never used.
    pub(crate) fn raise(&mut self, slot: u32) {
        let h = std::mem::take(&mut self.hearths[slot as usize]);
        let mut l = self.luck(h.id as u64, 8);
        let mut used = std::collections::HashSet::new();
        for g in &h.gear {
            self.ideas_behind(&h, g.d, None, &mut used);
        }
        for w in &h.plan.wish {
            self.ideas_behind(&h, w.d, None, &mut used);
        }
        let mut used: Vec<IdeaId> = used.into_iter().collect();
        used.sort_unstable();
        let facts = h.facts;
        for &p in &h.who {
            let x = &mut self.people[p as usize];
            let age = (self.month - x.born) / 12;
            if age < 3 {
                continue;
            }
            x.facts |= bit(F::Heavy) | bit(F::HardSoft);
            for w in &mut x.ways {
                w.1 = if used.binary_search(&w.0).is_ok() { 255 } else { w.1.saturating_sub(9) };
            }
            x.ways.retain(|w| w.1 > 0);
            // Children take in much, grown-ups less.
            let many = if age < 18 { 9.0 } else { 3.0 } * self.knobs.learn;
            for _ in 0..l.count(many) {
                let i = if !used.is_empty() && l.chance(0.8) { used[l.below(used.len())] } else if !h.ways.is_empty() { h.ways[l.below(h.ways.len())] } else { break };
                if !x.ways.iter().any(|w| w.0 == i) {
                    learn_way(x, i);
                }
            }
            let tell = if age < 18 { 0.3 } else { 0.12 } * self.knobs.learn;
            let mut new = facts & !x.facts;
            while new != 0 {
                let f = new.trailing_zeros();
                new &= new - 1;
                if l.chance(tell) {
                    x.facts |= 1 << f;
                }
            }
        }
        let old = (h.facts, h.ways.len());
        self.hearths[slot as usize] = h;
        let was = self.hearths[slot as usize].stale;
        self.gather_heads(slot);
        let h = &mut self.hearths[slot as usize];
        h.stale = was || old != (h.facts, h.ways.len());
    }
}

fn last_pair(x: (f32, DesignId)) -> (DesignId, f32) {
    (x.1, x.0)
}

/// How fine a hearth looks: kg of shining things for each mouth.
impl World {
    /// Parts of the land that are small enough for people to know what others there have.
    #[inline]
    pub fn region(&self, sq: usize) -> u16 {
        ((sq / self.land.w / 4) * (self.land.w / 4 + 1) + sq % self.land.w / 4) as u16
    }
    /// How much is made of a thing here: what everybody has catches nobody's eye, nor does what anyone could have in an hour.
    /// `hours`: what it would cost those who ask, in case nobody around here has seen such a thing.
    #[inline]
    pub fn admired(&self, sq: usize, d: DesignId, hours: f32) -> f32 {
        admired(&self.rares, &self.n.t, self.region(sq), d, hours)
    }
    /// How fine this hearth looks to others. The finest things count most: ten small ones do not add up to a great one,
    /// and many that look the same count for less than their number.
    pub fn finery(&self, h: &Hearth) -> f32 {
        let mut looks: Vec<(DesignId, f32, f32)> = vec![];
        let r = self.region(h.sq as usize);
        for i in h.gear.iter().filter(|i| i.n >= 0.34 && !self.n.t.is_bulk(i.d)) {
            let b = self.n.t.good(i.d)[FINE];
            if b > 0.0 {
                let b = b * admired(&self.rares, &self.n.t, r, i.d, h.cost_of(i.d));
                let l = self.n.t.look(i.d);
                match looks.iter_mut().find(|x| x.0 == l) {
                    Some(x) => { x.1 = x.1.max(b); x.2 += i.n; }
                    None => looks.push((l, b, i.n)),
                }
            }
        }
        looks.iter().map(|x| x.1 * x.1 * x.2.min(9.0)).sum::<f32>().sqrt()
    }
    /// Twice a year: what has become common, what is seldom seen, and how much work do people here know it to be?
    pub(crate) fn count_what_is_seen(&mut self) {
        let mut all: std::collections::BTreeMap<u16, f32> = Default::default();
        // homes that have it; hours of work and how many said so
        let mut count: std::collections::BTreeMap<(u16, DesignId), [f32; 3]> = Default::default();
        let mut looks: Vec<DesignId> = vec![];
        for h in self.hearths.iter().filter(|h| h.alive) {
            let r = self.region(h.sq as usize);
            *all.entry(r).or_default() += 1.0;
            looks.clear();
            looks.extend(h.gear.iter().filter(|g| g.n >= 0.34 && !self.n.t.is_bulk(g.d) && self.n.t.good(g.d)[FINE] > 0.0).map(|g| self.n.t.look(g.d)));
            looks.sort_unstable();
            looks.dedup();
            for &l in &looks {
                count.entry((r, l)).or_default()[0] += 1.0;
            }
        }
        for h in self.hearths.iter().filter(|h| h.alive) {
            let r = self.region(h.sq as usize);
            for m in h.plan.cost.iter().filter(|m| m.idea != BOUGHT && m.hours < FAR && self.n.t.good(m.d)[FINE] > 0.0) {
                if let Some(x) = count.get_mut(&(r, self.n.t.look(m.d))) {
                    x[1] += m.hours / self.n.t.get(m.d).can.kg.max(0.001).sqrt();
                    x[2] += 1.0;
                }
            }
        }
        self.rares = count.into_iter().map(|(k, [n, hours, said])| (k, [(0.1 / (n / all[&k.0] + 0.01)).powf(0.4).clamp(0.35, NEW), if said > 0.0 { hours / said } else { 0.0 }])).collect();
    }
}

/// Hours of work people think of when they see something that nobody around them can make.
const WONDER: f32 = 60.0;
/// Who wants to look fine shows what others could not easily have. What takes ten times the work impresses five times as much.
#[inline]
pub fn impresses(hours: f32) -> f32 {
    (hours / 10.0).clamp(0.02, 20.0).powf(0.7)
}
pub fn admired(rares: &Rares, t: &Things, region: u16, d: DesignId, hours: f32) -> f32 {
    match rares.get(&(region, t.look(d))) {
        Some(&[rare, x]) => rare * impresses(if x > 0.0 { x * t.get(d).can.kg.sqrt() } else { WONDER }),
        None => NEW * impresses(if hours < FAR { hours } else { WONDER }),
    }
}
/// For each part of the land and each look: how seldom it is seen, and the hours of work it is known to take, for the root of 1 kg.
pub type Rares = crate::luck::FastMap<(u16, DesignId), [f32; 2]>;

pub fn learn_way(p: &mut Person, i: IdeaId) {
    if let Some(w) = p.ways.iter_mut().find(|w| w.0 == i) {
        w.1 = 255;
        return;
    }
    if p.ways.len() >= HEAD {
        let j = (0..p.ways.len()).min_by_key(|&j| p.ways[j].1).unwrap();
        p.ways.swap_remove(j);
    }
    p.ways.push((i, 200));
}

/// The way as it is remembered: "with the best tool there is", "in whatever fire is hot enough".
pub fn general(n: &Nature, t: &Try) -> Try {
    let mut t = *t;
    t.place = 0;
    match t.act {
        Act::Strike if t.form == Form::Lump => {}
        Act::Strike | Act::Cut | Act::Press | Act::Twist | Act::Cross => t.with = NONE,
        Act::Rub if n.t.is_bulk(t.on) => t.with = NONE,
        Act::Join if !matches!(t.joint, Joint::Tied | Joint::Glued) => t.with = NONE,
        Act::Hammer => {
            t.with = NONE;
            if t.fuel != NONE {
                t.fuel = ANY;
                t.also = NONE;
            }
        }
        Act::Heat | Act::Pour | Act::Dip => {
            t.with = ANY;
            t.fuel = ANY;
        }
        _ => {}
    }
    t
}

const FORMS: [Form; 11] = MAKEABLE;
/// How many different things of others pass before their eyes each month at the place where they live.
const GLANCES: usize = 24;

impl<'a> Thinker<'a> {
    fn can(&self, b: Bit) -> Can {
        match b {
            Bit::Old(d) => self.n.t.get(d).can,
            Bit::New(s, form, size) => {
                let p = &self.n.m.get(s).p;
                let sharp = match form {
                    Form::Flake => (10.0 * p.grain).round().max(4.0) as u8,
                    Form::Rod => 5,
                    _ => 0,
                };
                a_piece(&self.n.m, s, form, size, sharp, 0, 1, self.know)
            }
        }
    }
    fn see(&self, d: &Dream) -> Can {
        match *d {
            Dream::One(a) => self.can(a),
            Dream::Two(a, b, j) => together(&self.can(a), &self.can(b), j, self.know),
            Dream::Lots(a, n) => many_of(&self.can(a), n),
            Dream::Whole(a, more) => more.iter().flatten().fold(self.some_of(a), |c, p| self.with_part(&c, p)),
            Dream::Room(Bit::Old(a), Some(Bit::Old(b)), s) => self.n.t.shell(&self.n.m, a, b, s, self.know),
            Dream::Room(Bit::Old(a), None, s) => self.n.t.shell(&self.n.m, a, NONE, s, self.know),
            Dream::Room(a, _, s) => {
                // Only a rough picture: a room of this size.
                let r = room_m3(s);
                let k = self.know;
                Can { room: r, dry: r * 600.0, closed: 0.6, cover: if has(k, F::CoverDry) { 1.2 * r.powf(2.0 / 3.0) } else { 0.0 }, heat_ok: self.can(a).heat_ok, rots: self.can(a).rots, life: 1e6, holds: 0.9, ..Default::default() }
            }
            _ => Can::default(),
        }
    }

    fn some_of(&self, p: Part) -> Can {
        let c = self.can(p.bit);
        if p.n > 0 { many_of(&c, p.n) } else { c }
    }
    fn with_part(&self, c: &Can, p: &Part) -> Can {
        let x = self.some_of(*p);
        if p.first { together(&x, c, p.joint, self.know) } else { together(c, &x, p.joint, self.know) }
    }
    fn some_part(&mut self) -> Part {
        Part { bit: self.some_piece(), n: if self.l.chance(0.15) { 1 + self.l.below(4) as u8 } else { 0 }, joint: JOINTS[self.l.below(5)], first: self.l.chance(0.5) }
    }

    /// How promising a picture looks for what they need, for the trouble it seems to be, and how well it would do.
    fn promise(&self, c: &Can, joins: f32, task: Option<usize>, want: Option<usize>, units: Option<f32>) -> (f32, f32) {
        let h = self.h;
        let effort = 1.0 + c.kg.max(0.0) * 0.05 + 0.3 * joins;
        if let Some(t) = task {
            let s = speeds(c, self.know, &self.power, self.settled)[t];
            ((s / h.speed[t].max(1e-6)).ln().max(0.0) * h.plan.hope[t].max(0.3) / effort.sqrt(), s)
        } else if let Some(g) = want {
            let v = good_for(c, g, self.know) * if g == FINE { NEW } else { 1.0 };
            (if v > 0.0 { h.plan.want[g].max(0.1) * (v / units.unwrap_or(1.0)).min(1.5).sqrt() * (c.rots / 24.0).min(1.0).max(0.05).sqrt() / effort.sqrt() } else { 0.0 }, v)
        } else {
            (if c.closed > 0.4 && c.heat_ok > 700.0 { 1.0 / effort.sqrt() + c.puff * 20.0 } else { 0.0 }, 0.0)
        }
    }

    /// Turns a whole over in the mind: starts somewhere, adds a part, looks again. As long as nothing is of use yet,
    /// they stay with whatever can do the most different things.
    fn whole(&mut self, base: DesignId, task: Option<usize>, want: Option<usize>, units: Option<f32>) -> (f32, Option<Dream>, f32) {
        let mut start = self.some_part();
        if base != NONE && self.l.chance(0.4) {
            start = Part { bit: Bit::Old(base), n: 0, ..start };
        }
        let mut have = [None; 3];
        let mut now = self.some_of(start);
        let mut best = (0.0, None, 0.0);
        for i in 0..3 {
            let mut next: (f32, Option<(Part, Can)>) = (f32::MIN, None);
            for _ in 0..10 {
                let p = self.some_part();
                let c = self.with_part(&now, &p);
                let (v, t) = self.promise(&c, i as f32 + 1.0, task, want, units);
                let v = v * self.l.between(0.6, 1.4);
                if v > best.0 {
                    let mut x = have;
                    x[i] = Some(p);
                    best = (v, Some(Dream::Whole(start, x)), t);
                }
                let s = v + 0.01 * able(&c) * self.l.between(0.5, 1.5);
                if s > next.0 {
                    next = (s, Some((p, c)));
                }
            }
            let Some((p, c)) = next.1 else { break };
            have[i] = Some(p);
            now = c;
        }
        // Would it do as well without one of the parts?
        if let Some(Dream::Whole(start, mut more)) = best.1 {
            let look = |me: &Self, more: &[Option<Part>; 3]| {
                let c = more.iter().flatten().fold(me.some_of(start), |c, p| me.with_part(&c, p));
                me.promise(&c, more.iter().flatten().count() as f32, task, want, units)
            };
            let mut now = look(self, &more);
            for i in 0..3 {
                let part = more[i].take();
                if part.is_some() {
                    let less = look(self, &more);
                    if less.0 >= now.0 * 0.98 && less.0 > 0.0 {
                        now = less;
                    } else {
                        more[i] = part;
                    }
                }
            }
            best.1 = Some(Dream::Whole(start, more));
            best.2 = now.1;
        }
        best
    }

    fn stuff(&mut self) -> StuffId {
        let d = self.stuffs[self.l.below(self.stuffs.len())];
        self.n.t.stuff_of(d).unwrap()
    }
    fn some_piece(&mut self) -> Bit {
        if self.pieces.is_empty() || self.l.chance(0.45) {
            let form = FORMS[self.l.below(FORMS.len())];
            // What the hand can hold comes to mind first.
            let size = (self.l.below(5) + self.l.below(4)) as u8;
            Bit::New(self.stuff(), form, size)
        } else {
            Bit::Old(self.pieces[self.l.below(self.pieces.len())])
        }
    }
    /// The thing they use now for this kind of work.
    fn in_use(&self, t: usize) -> DesignId {
        let mut best = (HANDS[t] * 1.01, NONE);
        for g in &self.h.gear {
            let s = self.n.t.get(g.d).speed[t];
            if s > best.0 {
                best = (s, g.d);
            }
        }
        if best.1 == NONE { self.h.plan.tool[t] } else { best.1 }
    }
    /// The same thing with one part changed.
    fn vary(&mut self, d: DesignId, deep: u8) -> Bit {
        match self.n.t.get(d).shape {
            Shape::Piece { stuff, form, size, .. } if form != Form::Bulk => match self.l.below(5) {
                0 | 1 => Bit::New(self.stuff(), form, size),
                2 => Bit::New(stuff, FORMS[self.l.below(FORMS.len())], size),
                _ => Bit::New(stuff, form, (size as i32 + if self.l.chance(0.5) { 1 } else { -1 }).clamp(0, 9) as u8),
            },
            Shape::Joined { a, b, .. } if deep < 4 => {
                if self.l.chance(0.5) { self.vary(a, deep + 1) } else { self.vary(b, deep + 1) }
            }
            _ => self.some_piece(),
        }
    }

    /// Pictures a few things for the greatest need and returns the most promising, what it is for, and how well it should do.
    fn imagine(&mut self) -> Option<(Dream, Option<usize>, f32)> {
        // What is on their mind? What takes most time, or what they go without.
        let h = self.h;
        let fire = if h.has_fire { 0.6 + if has(self.know, F::StoneChanges) { 2.5 } else { 0.0 } + if has(self.know, F::FireHardens) { 0.8 } else { 0.0 } + if has(self.know, F::SmotherChar) { 0.6 } else { 0.0 } } else { 0.0 };
        let hot = if h.has_fire && (has(self.know, F::ClosedHotter) || has(self.know, F::AirHotter)) { 1.2 } else { 0.0 };
        let mix = 0.3 + if has(self.know, F::MixHarder) { 1.0 } else { 0.0 };
        let tasks: f32 = h.plan.hope.iter().map(|x| x.sqrt()).sum();
        let wants: f32 = h.plan.want.iter().map(|x| x.max(0.0).sqrt()).sum();
        let mut r = self.l.unit() * (tasks + wants + fire + hot + mix);
        if r < fire {
            // Put some stone or earth in the fire and see. Those who know that stones change pick heavy, coloured, shining ones.
            let mut on = self.stuffs[self.l.below(self.stuffs.len())];
            if has(self.know, F::StoneChanges) {
                for _ in 0..3 {
                    let x = self.stuffs[self.l.below(self.stuffs.len())];
                    let w = |d: DesignId, n: &Nature| { let s = n.m.get(n.t.stuff_of(d).unwrap()); if matches!(s.kind, Kind::Rock | Kind::Earth) { s.p.dens / 2600.0 + s.p.shine } else { 0.0 } };
                    if w(x, self.n) > w(on, self.n) {
                        on = x;
                    }
                }
            }
            let also = if self.l.chance(0.3) { self.stuffs[self.l.below(self.stuffs.len())] } else { NONE };
            let part = self.l.below(5) as u8;
            let smother = has(self.know, F::SmotherChar) && self.l.chance(0.3) || self.l.chance(0.05);
            return Some((Dream::Fire(on, also, part, !smother as u8), None, 0.0));
        }
        r -= fire;
        if r < mix {
            let (a, b) = (self.stuffs[self.l.below(self.stuffs.len())], self.stuffs[self.l.below(self.stuffs.len())]);
            return Some((if self.l.chance(0.7) { Dream::Mix(a, b, self.l.below(4) as u8) } else { Dream::Soak(a, b) }, None, 0.0));
        }
        r -= mix;
        let mut task = None;
        let mut want = None;
        if r < hot {
            // A better place for a fire.
        } else {
            r -= hot;
            for t in 0..TASKS {
                let w = h.plan.hope[t].sqrt();
                if r < w {
                    task = Some(t);
                    break;
                }
                r -= w;
            }
            if task.is_none() {
                for g in 0..WANTS {
                    let w = h.plan.want[g].max(0.0).sqrt();
                    if r < w {
                        want = Some(g);
                        break;
                    }
                    r -= w;
                }
            }
        }
        let units = want.map(|g| crate::plan::wants(h, &blank_place()).get(g).map_or(1.0, |x| x.0.max(0.01)));
        let base = task.map_or(NONE, |t| self.in_use(t));
        let mut best: (f32, Option<Dream>, f32) = (0.0, None, 0.0);
        let mut wild = None;
        for _ in 0..24 {
            let x = self.l.unit();
            let d = if task.is_none() && (want.is_none() || matches!(want, Some(1) | Some(2))) && x < 0.7 {
                // Close in a space.
                let skin = if self.l.chance(0.6) { Bit::Old(self.stuffs[self.l.below(self.stuffs.len())]) } else { self.some_piece() };
                let frame = if self.l.chance(0.6) { Some(if self.l.chance(0.5) { Bit::New(self.stuff(), Form::Rod, 2 + self.l.below(5) as u8) } else { self.some_piece() }) } else { None };
                Dream::Room(skin, frame, self.l.below(9) as u8)
            } else if x < 0.35 {
                Dream::One(self.some_new(task, want))
            } else if base != NONE && x < 0.55 {
                match self.n.t.get(base).shape {
                    Shape::Joined { a, b, joint } => {
                        let j = if self.l.chance(0.7) { joint } else { JOINTS[self.l.below(5)] };
                        if self.l.chance(0.5) { Dream::Two(self.vary(a, 1), Bit::Old(b), j) } else { Dream::Two(Bit::Old(a), self.vary(b, 1), j) }
                    }
                    _ => Dream::One(self.vary(base, 0)),
                }
            } else if x < 0.93 {
                let a = if base != NONE && self.l.chance(0.6) { Bit::Old(base) } else { self.some_piece() };
                let b = self.some_piece();
                let j = JOINTS[self.l.below(5)];
                if self.l.chance(0.5) { Dream::Two(a, b, j) } else { Dream::Two(b, a, j) }
            } else {
                Dream::Lots(self.some_piece(), 1 + self.l.below(4) as u8)
            };
            let c = self.see(&d);
            // How well would it do, as far as they can tell, for the trouble it looks like?
            let (v, t) = self.promise(&c, matches!(d, Dream::Two(..)) as i32 as f32, task, want, units);
            let v = v * self.l.between(0.6, 1.4);
            if v > best.0 {
                best = (v, Some(d), t);
            }
            if wild.is_none() || self.l.chance(0.1) {
                wild = Some(d);
            }
        }
        if self.long {
            for _ in 0..4 {
                let x = self.whole(base, task, want, units);
                if x.0 > best.0 {
                    best = x;
                }
            }
        }
        // Nothing promising: some just try anything.
        if best.1.is_none() || self.l.chance(0.12) {
            return wild.map(|d| (d, task, 0.0f32.max(task.map_or(0.0, |t| { let c = self.see(&d); speeds(&c, self.know, &self.power, self.settled)[t] }))));
        }
        best.1.map(|d| (d, task, best.2))
    }
    fn some_new(&mut self, task: Option<usize>, _want: Option<usize>) -> Bit {
        // Children of the hand: edges for cutting, points for hunting, once they know that sharp cuts.
        if let Some(t) = task {
            if has(self.know, F::Sharp) && self.l.chance(0.4) {
                let f = match ALL_TASKS[t] { Task::CutSoft | Task::Chop | Task::Carve => Form::Flake, Task::Near | Task::Far | Task::Dig => Form::Rod, Task::Pound | Task::Peck => Form::Lump, _ => FORMS[self.l.below(FORMS.len())] };
                return Bit::New(self.stuff(), f, self.l.below(6) as u8);
            }
        }
        let form = FORMS[self.l.below(FORMS.len())];
        Bit::New(self.stuff(), form, (self.l.below(5) + self.l.below(4)) as u8)
    }

    /// Tries it with real hands and real stuff. Returns the steps that worked, or nothing.
    fn make(&mut self, d: Dream) -> Option<(Vec<Try>, DesignId)> {
        let mut steps = vec![];
        let made = match d {
            Dream::One(Bit::Old(_)) => return None,
            Dream::One(a) => self.bit(a, &mut steps)?,
            Dream::Two(a, b, j) => {
                let (x, y) = (self.bit(a, &mut steps)?, self.bit(b, &mut steps)?);
                self.join(x, y, j, &mut steps)?
            }
            Dream::Whole(a, more) => {
                let mut x = self.lay(a, &mut steps)?;
                for p in more.iter().flatten() {
                    let y = self.lay(*p, &mut steps)?;
                    let (a, b) = if p.first { (y, x) } else { (x, y) };
                    // If it does not hold like this, they try once or twice more in another way.
                    let tries = steps.len();
                    x = match self.join(a, b, p.joint, &mut steps) {
                        Some(x) => x,
                        None => {
                            steps.truncate(tries);
                            let j = JOINTS[self.l.below(5)];
                            self.join(a, b, j, &mut steps)?
                        }
                    };
                }
                x
            }
            Dream::Lots(a, n) => {
                let x = self.bit(a, &mut steps)?;
                self.go(Try { size: n, ..Try::new(Act::Lay, x) }, &mut steps)?
            }
            Dream::Room(a, b, s) => {
                let x = self.bit(a, &mut steps)?;
                let y = match b { Some(b) => self.bit(b, &mut steps)?, None => NONE };
                self.go(Try { also: y, size: s, ..Try::new(Act::Enclose, x) }, &mut steps)?
            }
            Dream::Fire(on, also, part, air) => {
                let t = self.a_fire(Try { also, size: part, air, ..Try::new(Act::Heat, on) })?;
                self.go(t, &mut steps)?
            }
            Dream::Mix(a, b, s) => self.go(Try { also: b, size: s, ..Try::new(Act::Mix, a) }, &mut steps)?,
            Dream::Soak(a, b) => self.go(Try { also: b, ..Try::new(Act::Soak, a) }, &mut steps)?,
        };
        if steps.is_empty() { None } else { Some((steps, made)) }
    }
    fn lay(&mut self, p: Part, steps: &mut Vec<Try>) -> Option<DesignId> {
        let x = self.bit(p.bit, steps)?;
        if p.n == 0 { Some(x) } else { self.go(Try { size: p.n, ..Try::new(Act::Lay, x) }, steps) }
    }
    fn go(&mut self, t: Try, steps: &mut Vec<Try>) -> Option<DesignId> {
        let o = self.n.look(&t).ok()?;
        let d = self.n.outcome(o).made[0].0;
        steps.push(t);
        Some(d)
    }
    fn tool(&self, t: Task) -> DesignId {
        self.in_use(t as usize)
    }
    fn a_fire(&mut self, t: Try) -> Option<Try> {
        if !self.h.has_fire || self.fuels.is_empty() {
            return None;
        }
        let with = self.fires[self.l.below(self.fires.len())];
        let fuel = self.fuels[self.l.below(self.fuels.len())];
        Some(Try { with, fuel, ..t })
    }
    fn hottest(&mut self) -> Option<(DesignId, DesignId)> {
        if !self.h.has_fire || self.fuels.is_empty() {
            return None;
        }
        let mut best = (0.0, (NONE, self.fuels[0]));
        for &f in &self.fires {
            for &u in &self.fuels {
                let h = self.n.fire(f, u, 1).0;
                if h > best.0 {
                    best = (h, (f, u));
                }
            }
        }
        Some(best.1)
    }
    fn join(&mut self, a: DesignId, b: DesignId, joint: Joint, steps: &mut Vec<Try>) -> Option<DesignId> {
        let with = match joint {
            Joint::Tied => {
                let c: Vec<DesignId> = self.pieces.iter().copied().filter(|&p| self.n.t.get(p).can.bind > 60.0 && self.n.t.get(p).can.kg < 3.0).collect();
                if c.is_empty() { NONE } else { c[self.l.below(c.len())] }
            }
            Joint::Glued => self.stuffs.iter().copied().find(|&d| self.n.m.get(self.n.t.stuff_of(d).unwrap()).p.sticky > 0.4).unwrap_or(NONE),
            _ => {
                let t = if self.l.chance(0.6) { Task::Carve } else { Task::Peck };
                self.tool(t)
            }
        };
        self.go(Try { also: b, with, joint, ..Try::new(Act::Join, a) }, steps)
    }

    fn bit(&mut self, b: Bit, steps: &mut Vec<Try>) -> Option<DesignId> {
        let (stuff, form, size) = match b {
            Bit::Old(d) => return Some(d),
            Bit::New(s, f, z) => (s, f, z),
        };
        let raw = self.n.t.bulk(&self.n.m, stuff);
        let (kind, p) = (self.n.m.get(stuff).kind, self.n.m.get(stuff).p);
        let t = |act: Act, with: DesignId| Try { with, form, size, ..Try::new(act, raw) };
        let made = match (kind, form) {
            (_, Form::Cord) if p.fibre >= 0.3 => self.go(t(Act::Twist, self.tool(Task::Spin)), steps)?,
            (_, Form::Cloth) | (_, Form::Vessel) if p.fibre >= 0.15 && p.fibre < 0.75 && kind == Kind::Living && p.bendy < 0.9 => self.go(t(Act::Cross, self.tool(Task::Weave)), steps)?,
            (_, Form::Cloth) | (_, Form::Net) if p.fibre > 0.3 => {
                let z = if form == Form::Cloth { 0 } else { 1 };
                let cord = self.go(Try { form: Form::Cord, size: z, ..t(Act::Twist, self.tool(Task::Spin)) }, steps)?;
                return self.go(Try { with: self.tool(Task::Weave), form, size, ..Try::new(Act::Cross, cord) }, steps);
            }
            (Kind::Living, _) => self.go(t(Act::Cut, self.tool(if p.bendy > 0.5 { Task::CutSoft } else { Task::Carve })), steps)?,
            (Kind::Rock, Form::Lump) => return self.go(t(Act::Strike, NONE), steps),
            (Kind::Rock, Form::Flake) if p.grain > 0.3 && size <= 4 => {
                // The first blow needs a stone in the hand.
                let mut hammer = self.tool(Task::Pound);
                if hammer == NONE {
                    let s = self.stone(|p| p.hard > 3000.0)?;
                    hammer = self.go(Try { form: Form::Lump, size: 3, ..Try::new(Act::Strike, s) }, steps)?;
                }
                return self.go(t(Act::Strike, hammer), steps);
            }
            (Kind::Rock | Kind::Fired | Kind::Glass, _) => {
                let mut with = self.tool(Task::Peck);
                if with == NONE {
                    let s = self.stone(|p| p.hard > 5000.0)?;
                    with = self.go(Try { form: Form::Lump, size: 3, ..Try::new(Act::Strike, s) }, steps)?;
                }
                return self.go(t(Act::Rub, with), steps);
            }
            (Kind::Metal, _) => {
                if !matches!(form, Form::Cord | Form::Tube) && has(self.know, F::Pouring) && self.l.chance(0.5) {
                    return self.cast(raw, stuff, form, size, steps);
                }
                let mut with = self.tool(Task::Pound);
                if with == NONE {
                    let s = self.stone(|p| p.hard > 3000.0)?;
                    with = self.go(Try { form: Form::Lump, size: 3, ..Try::new(Act::Strike, s) }, steps)?;
                }
                let hot = p.ductile < 0.3 || self.l.chance(0.3);
                let coal = if hot { *self.fuels.iter().find(|f| self.n.name(**f) == "charcoal")? } else { NONE };
                let made = self.go(Try { with, form, size, fuel: coal, also: if hot { self.tool(Task::Air) } else { NONE }, ..Try::new(Act::Hammer, raw) }, steps)?;
                if has(self.know, F::Quench) && self.l.chance(0.5) {
                    if let Some((f, u)) = self.hottest() {
                        if let Some(d) = self.go(Try { with: f, fuel: u, ..Try::new(Act::Dip, made) }, steps) {
                            return Some(d);
                        }
                    }
                }
                made
            }
            (Kind::Earth, _) => {
                let wet = self.go(t(Act::Press, self.tool(Task::Wheel)), steps)?;
                if !self.h.has_fire {
                    return Some(wet);
                }
                let f = if self.l.chance(0.5) { let (a, b) = self.hottest()?; Try { with: a, fuel: b, ..Try::new(Act::Heat, wet) } } else { self.a_fire(Try::new(Act::Heat, wet))? };
                return self.go(f, steps).or(Some(wet));
            }
            _ => return None,
        };
        // An edge or a point.
        if matches!(form, Form::Rod | Form::Flake) && self.l.chance(0.7) {
            let knife = self.tool(Task::Carve);
            if let Some(d) = self.go(Try { with: knife, ..Try::new(Act::Cut, made) }, steps) {
                return Some(d);
            }
            let rough = self.pieces.iter().copied().find(|&p| self.n.t.get(p).can.rough > 0.4);
            let rough = match rough {
                Some(r) => Some(r),
                None => self.stone(|p| p.rough > 0.4).and_then(|s| self.go(Try { form: Form::Lump, size: 3, ..Try::new(Act::Strike, s) }, steps)),
            };
            if let Some(r) = rough {
                if let Some(d) = self.go(Try { with: r, ..Try::new(Act::Rub, made) }, steps) {
                    return Some(d);
                }
            }
        }
        Some(made)
    }
    fn stone(&mut self, ok: impl Fn(&crate::matter::Props) -> bool) -> Option<DesignId> {
        self.stuffs.iter().copied().find(|&d| { let s = self.n.m.get(self.n.t.stuff_of(d).unwrap()); s.kind == Kind::Rock && ok(&s.p) && s.p.big > 1.0 })
    }
    fn cast(&mut self, raw: DesignId, _stuff: StuffId, form: Form, size: u8, steps: &mut Vec<Try>) -> Option<DesignId> {
        let clay = self.stuffs.iter().copied().find(|&d| self.n.name(d) == "clay")?;
        let wood = self.stuffs.iter().copied().find(|&d| d == self.fuels[0])?;
        let model = self.go(Try { with: self.tool(Task::Carve), form, size, ..Try::new(Act::Cut, wood) }, steps)?;
        let print = self.go(Try { also: model, ..Try::new(Act::Press, clay) }, steps)?;
        let (f, u) = self.hottest()?;
        let mould = self.go(Try { with: f, fuel: u, ..Try::new(Act::Heat, print) }, steps)?;
        let made = self.go(Try { with: f, fuel: u, also: mould, ..Try::new(Act::Pour, raw) }, steps)?;
        if form == Form::Flake {
            if let Some(r) = self.pieces.iter().copied().find(|&p| self.n.t.get(p).can.rough > 0.4) {
                if let Some(d) = self.go(Try { with: r, ..Try::new(Act::Rub, made) }, steps) {
                    return Some(d);
                }
            }
        }
        Some(made)
    }
}

/// Only for the size of wants, which do not depend on the place here.
fn blank_place() -> Place {
    Place { made: 0, near: vec![], raws: vec![], parts: vec![], beasts: vec![], fields: vec![], warmth: [10.0; 12], worst: 1.0, chill: 0.5, open: 0.5, soil: 1.0, rain: 800.0, power: Power::default(), water: false, stuffs: vec![] }
}

#[allow(dead_code)]
fn nature_says(_: Why) {}
