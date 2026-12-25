//! How a hearth thinks its year through, with only the ways it knows and the skill it has.
//! It works out what each thing would cost it to make, which tool is best for each kind of work,
//! which things are worth having, and where its food would best come from.

use crate::acts::{Act, Nature, Try};
use crate::facts::{has, Facts, ALL_FACTS, F};
use crate::luck::FastMap;
use crate::ideas::*;
use crate::life::{How, Kinds};
use crate::people::*;
use crate::place::{Place, Raw};
use crate::things::*;
use crate::ways::*;
use crate::world::World;

pub const FAR: f32 = 1e9;
pub const NO_IDEA: IdeaId = u32::MAX;
/// Not made at home: someone else gives it for something.
pub const BOUGHT: IdeaId = u32::MAX - 1;

/// Notepad for sums, used again and again.
#[derive(Clone, Default)]
pub struct Notes {
    pub cost: Vec<f32>,
    pub idea: Vec<IdeaId>,
    pub way: Vec<Try>,
    pub seen: Vec<DesignId>,
    pub special: Vec<f32>,
    pub fires: Vec<DesignId>,
    pub chosen: Vec<(DesignId, DesignId)>,
    pub src: Vec<Src>,
    /// stuff that lies ready at home, kg
    pub home: Vec<(DesignId, f32)>,
    /// of each kind of thing (see `Things::kin`) the one they get with the least work, and the most exact one
    pub cheap: Vec<DesignId>,
    pub fine: Vec<DesignId>,
    pub kinds: Vec<DesignId>,
    /// how fast work goes with those that beasts, water, wind or fire drive here
    pub driven: FastMap<DesignId, [f32; TASKS]>,
}
#[derive(Clone, Copy, Debug)]
pub struct Src {
    pub from: From,
    pub rate: f32,
    pub most: f32,
    pub start: u8,
    pub months: u8,
}

impl Notes {
    fn begin(&mut self, t: &Things) {
        self.grow(t.list.len());
        for d in self.seen.drain(..) {
            self.cost[d as usize] = FAR;
            self.idea[d as usize] = NO_IDEA;
        }
        for k in self.kinds.drain(..) {
            self.cheap[k as usize] = NONE;
            self.fine[k as usize] = NONE;
        }
        if self.special.is_empty() {
            self.special = vec![practised(0.0); CRAFTS];
        }
        self.fires.clear();
        self.chosen.clear();
        self.driven.clear();
    }
    fn grow(&mut self, designs: usize) {
        if self.cost.len() < designs {
            self.cost.resize(designs, FAR);
            self.idea.resize(designs, NO_IDEA);
            self.way.resize(designs, Try::new(Act::Strike, NONE));
            self.cheap.resize(designs, NONE);
            self.fine.resize(designs, NONE);
        }
    }
    /// What they would take where a way asks for this: whatever of its kind is easiest to get, or the most exact.
    #[inline]
    fn fit(&self, t: &Things, d: DesignId, exact: bool) -> DesignId {
        if d >= ANY {
            return d;
        }
        let k = t.kin(d) as usize;
        let x = if exact { self.fine[k] } else { self.cheap[k] };
        if x == NONE { d } else { x }
    }
    #[inline]
    fn better(&mut self, t: &Things, d: DesignId, c: f32, idea: IdeaId, way: &Try) {
        debug_assert!(c >= 0.0, "a cost below nothing");
        let i = d as usize;
        if c < self.cost[i] * 0.999 {
            if self.cost[i] >= FAR {
                self.seen.push(d);
            }
            self.cost[i] = c;
            self.idea[i] = idea;
            if idea < BOUGHT {
                self.way[i] = *way;
            }
            let k = t.kin(d);
            let (a, b) = (self.cheap[k as usize], self.fine[k as usize]);
            if a == NONE {
                self.kinds.push(k);
            }
            if a == NONE || c < self.cost[a as usize] {
                self.cheap[k as usize] = d;
            }
            let fine = |d: DesignId| t.get(d).can.fine;
            if b == NONE || fine(d) > fine(b) + 0.01 || fine(d) > fine(b) - 0.01 && c < self.cost[b as usize] {
                self.fine[k as usize] = d;
            }
        }
    }
}

/// What one hour of use takes away from a thing that stands this many hours of use and this many months.
/// Things that stand idle cost as much as things in use.
#[inline]
pub fn share(life: f32, months: f32, hours: f32) -> f32 {
    (1.0 / life.max(0.2)).max(1.0 / (months * hours.max(0.05)))
}

/// Which kinds of things they can make, sorted.
pub fn kinds_made(t: &Things, cost: &[Made], out: &mut Vec<DesignId>) {
    out.clear();
    out.extend(cost.iter().filter(|m| m.idea != BOUGHT && m.hours < FAR).map(|m| t.kin(m.d)));
    out.sort_unstable();
    out.dedup();
}

pub const WANTS: usize = 5;
/// the wish to look as fine as others
pub const FINE: usize = 4;
/// how much is made of a thing nobody around here has
pub const NEW: f32 = 2.4;
const BIG: usize = 4;
const COSTLY: [f32; BIG] = [100.0, 400.0, 1600.0, 8000.0];
pub const WANT_NAMES: [&str; WANTS] = ["clothes", "roof", "store", "cooking pot", "fine thing"];
/// How much of this want one such thing fills.
pub fn good_for(c: &Can, g: usize, know: Facts) -> f32 {
    match g {
        // A scrap covers nobody: it takes about half a square metre in one piece, or sewn together, to stay on a body.
        0 if c.bendy > 0.5 && c.kg < 12.0 && has(know, F::FurWarms) => c.warm * (c.flat / 0.5).min(1.0).powi(2),
        // In a small hut one can only crouch.
        1 if c.room > 2.0 && has(know, F::CoverDry) => c.cover * (c.room / 20.0).min(1.0).powf(0.33),
        2 if (c.closed > 0.5 || c.kg < 60.0) && has(know, F::Hollow) => c.dry.min(20000.0),
        3 if c.heat_ok > 650.0 && has(know, F::Tight) && c.wet > 0.5 => c.wet,
        4 => beauty(c),
        _ => 0.0,
    }
}

/// What strikes the eye: things that shine, that light goes through, that are made very exactly. Bigger ones do so more.
/// How much people make of it also depends on how seldom they see such a thing (see `World::rare`).
#[inline]
pub fn beauty(c: &Can) -> f32 {
    let look = c.shine.max(c.clear) + if c.parts > 0.0 { 0.05 * c.fine.min(9.0) } else { 0.0 };
    if look < 0.55 || c.kg < 0.002 { 0.0 } else { (look - 0.4) * 1.5 * (c.kg / 0.1).powf(0.3).clamp(0.3, 3.0) }
}

/// How much of its strength a wish keeps once the body has what it needs, for each time what they have grows by a factor of e.
/// People feel such things in steps: twice as much always feels like one step more, never twice as good.
const MORE: f32 = 0.15;
/// Nobody can do anything with more than so many times what the body needs.
const SATED: f32 = 32.0;
/// Nor does anyone care to look finer than so many times what others around them have.
const FINEST: f32 = 8.0;

/// What an hour of rest is worth to them, against an hour of work when a quarter of their time is their own:
/// the more free hours they have, the less one more of them means.
pub fn rest(h: &Hearth) -> f32 {
    (0.25 / h.spare.max(0.05)).clamp(0.25, 2.5)
}

/// How many units of each want a hearth has use for, and the trouble of going without, in hours a month.
/// These are feelings of the body: cold, wet, a wish for soft hot food, and to look as fine as others.
/// For fine things the units are what others around them have, and the trouble is what it means to them to have e times more or less.
pub fn wants(h: &Hearth, p: &Place) -> [(f32, f32); WANTS] {
    let m = h.mouths.max(0.5);
    let keeps = has(h.facts, F::DryKeeps) && has(h.facts, F::SeasonsReturn);
    let mut all = [
        (1.6 * (0.2 + p.worst) * m, (5.0 * p.worst + 12.0 * p.chill) * m),
        (4.0 * m, (3.0 + 5.0 * (p.rain / 800.0).min(2.0) + 4.0 * p.worst) * m),
        (150.0 * m, if keeps { 4.0 * m } else if h.has_fire { 0.5 * m } else { 0.2 * m }),
        (2.0 * m, if h.has_fire { 4.0 * m } else { 0.3 * m }),
        (0.3 + h.seen_fine, 3.0 * m),
    ];
    let w = rest(h);
    for x in &mut all {
        x.1 /= w;
    }
    all
}

/// The trouble that is left, in hours a month, when they have `q` times the units of this want.
/// Nobody is ever quite content: beyond what the body needs, comfort goes on growing, but slower and slower.
#[inline]
pub fn lacking(g: usize, trouble: f32, q: f32) -> f32 {
    match g {
        FINE => trouble * (FINEST / q.max(0.25)).ln().max(0.0),
        2 | 3 => trouble * (1.0 - q).max(0.0),
        _ => trouble * ((1.0 - q).max(0.0) + MORE * (SATED / q.clamp(1.0, SATED)).ln()),
    }
}
/// How many of a thing that gives `v` units they might think of having, when `q` times the units are there without it.
#[inline]
pub fn amounts(g: usize, units: f32, v: f32, q: f32) -> impl Iterator<Item = f32> {
    let most = if g == FINE { 2 } else if g == 2 || g == 3 { 1 } else { 5 };
    (0..most).filter_map(move |i| {
        if g == FINE {
            return Some(1.0 + i as f32);
        }
        let n = (units * (1u32 << i) as f32 - q * units) / v;
        if n > 0.0 { Some(n.ceil()) } else { None }
    })
}

/// Hours to find and pick up 1 kg when this much lies about in one square.
pub fn pick_up(top: f32) -> f32 {
    0.02 + 3000.0 / top.max(1.0)
}

/// kg of hide, bone, sinew, horn and fat that one mouth has use for in a year.
const GAME_USE: [f32; 5] = [3.0, 0.6, 0.1, 0.2, 0.4];

/// Is this a way that needs a fire of whatever kind is hot enough?
pub fn by_fire(t: &Try) -> bool {
    t.fuel == ANY
}

/// kcal and hours of making ready, for each food, with these speeds.
pub fn all_ready(k: &Kinds, foods: &[u16], know: Facts, fire: bool, sp: &[f32; TASKS], fuel: f32) -> Vec<Ready> {
    let know = if fire { know } else { know & !crate::facts::bit(F::FireCooks) };
    foods.iter().map(|&s| make_ready(k, s, know, sp, fuel, 0.3)).collect()
}

/// Food that cannot be found is as bad as work that brings so many kcal an hour.
const MISSING: f32 = 120.0;

pub struct Year<'a> {
    pub k: &'a Kinds,
    pub foods: &'a [u16],
    pub food_of: &'a [u8],
    pub place: &'a Place,
    pub know: Facts,
    /// mouths of everyone who lives off the same squares
    pub crowd: f32,
    /// ha that can still be sown by this hearth
    pub ground: f32,
    pub grass: f32,
}

impl<'a> Year<'a> {
    /// kg of 1 ha sown with this plant, and hours of work for it before the harvest.
    pub fn field(&self, h: &Hearth, j: usize, sp: &[f32; TASKS]) -> (f32, f32) {
        let dig = if has(self.know, F::BareGrows) { 150.0 / sp[Task::Dig as usize] * h.ease[BREAK_GROUND] } else { 3.0 };
        let tend = 15.0 * h.ease[TEND] + if has(self.know, F::BareGrows) { 150.0 * (0.3 / sp[Task::Dig as usize]).powf(0.5).min(2.0) * h.ease[TEND] } else { 0.0 };
        (h.yields[j], dig + tend)
    }

    /// Hours a month that a year's food would take with these speeds. Fills `src` with the sources used and kcal from each.
    pub fn food(&self, h: &Hearth, sp: &[f32; TASKS], ready: &[Ready], src: &mut Vec<Src>, mut used: Option<&mut Vec<(From, f32)>>) -> f32 {
        let k = self.k;
        // What goes to others has to be found as well.
        let need = 66_000.0 * h.mouths.max(0.5) * (1.0 + 0.04 * self.place.chill) + h.sold_food / 12.0;
        let part = (h.mouths / self.crowd.max(h.mouths)).min(1.0);
        let keep = has(self.know, F::DryKeeps) && has(self.know, F::SeasonsReturn);
        let haul = 1.5 / sp[Task::Haul as usize] * h.ease[CARRY];
        src.clear();
        for (j, p) in k.parts.iter().enumerate() {
            let (kg, thick) = self.place.parts[j];
            let f = k.food(p.stuff);
            if f.cooked <= 0.0 || kg <= 1.0 {
                continue;
            }
            let v = p.hand * thick * 0.75 * by_tool(p.by, sp);
            let r = &ready[self.food_of[p.stuff as usize] as usize];
            let c = if p.by == How::Dig { ROOTS } else { GATHER };
            let hours = h.ease[c] / v + haul + r.hours + r.fuel * 0.08;
            let long = (p.m1 as i32 - p.m0 as i32).rem_euclid(12) as u8 + 1;
            let store = if keep { (f.keeps * 0.7) as u8 } else { 0 };
            src.push(Src { from: From::Part(j as u8), rate: r.kcal / hours, most: kg * 0.5 * r.kcal * part, start: p.m0, months: (long + store).min(12) });
        }
        let crew = h.hands.max(0.5);
        for (j, b) in k.beasts.iter().enumerate() {
            let (kg, common) = self.place.beasts[j];
            if kg <= 1.0 || common <= 0.0 {
                continue;
            }
            let v = b.hour * common * weapon(b, sp) * 1.6 * crew / (crew + b.kg / 130.0);
            let c = if b.snare >= 1.0 { SNARING } else { HUNT };
            let meat = &ready[self.food_of[if b.place == 2 { k.fish } else { k.meat } as usize] as usize];
            let kcal = b.meat * meat.kcal + b.fat * 7500.0;
            let hours = h.ease[c] / v.max(1e-6) + haul + 0.05 / sp[0] + b.meat * meat.hours;
            src.push(Src { from: From::Beast(j as u8), rate: kcal / hours, most: kg * kcal * part, start: 0, months: 12 });
        }
        // Those who have been moving about can think of fields too: whoever has sown stays (see `roam`).
        if has(self.know, F::SeedsGrow) {
            for (j, p) in k.plants.iter().enumerate() {
                if !p.sow || self.place.fields[j] < 0.05 {
                    continue;
                }
                let Some(pt) = k.parts.iter().find(|x| x.plant as usize == j && k.food(x.stuff).cooked > 0.0) else { continue };
                let (kg, work) = self.field(h, j, sp);
                let net = kg * h.safe - p.seed;
                if net <= 0.0 {
                    continue;
                }
                let r = &ready[self.food_of[pt.stuff as usize] as usize];
                let one = h.ease[REAP] / (pt.hand * by_tool(pt.by, sp) * crate::life::reaped(kg, h.hold[j])) + haul * 0.5;
                let reap = kg * h.safe * one;
                // All of it is ripe at once: more than these hands can cut in that month stays on the field.
                let can = (1.2 * crate::body::HOURS * h.hands / one - p.seed * 2.0).max(0.0);
                let hours = work + reap + net * (r.hours + r.fuel * 0.08);
                let months = if keep { (2.0 + k.food(pt.stuff).keeps * 0.7).min(12.0) as u8 } else { 2 };
                src.push(Src { from: From::Field(j as u8), rate: net * r.kcal / hours, most: (self.ground * net).min(can) * r.kcal, start: ripe_month(k, j), months });
            }
        }
        for s in &h.herd {
            let x = &k.beasts[s.kind as usize];
            let (kcal, hours) = kept(x, s.tame, h);
            src.push(Src { from: From::Kept(s.kind), rate: kcal / hours, most: (self.grass / graze(x)).min(s.n * 1.4) * kcal, start: 0, months: 12 });
        }
        // What others gave for their work, they count on again, and on a little more.
        if h.by_work > 0.0 && h.got_for > 5_000.0 {
            src.push(Src { from: From::Others, rate: 0.9 * h.by_work, most: 1.3 * h.got_for, start: 0, months: 12 });
        }
        // If this ever breaks off, something upstream is no longer a number. Better to stop than to grow a wrong world.
        if let Some(x) = src.iter().find(|x| x.rate.is_nan()) {
            panic!("a source of food whose worth is not a number: {x:?}, speeds {sp:?}, ease {:?}, hands {} mouths {} safe {} herd {:?}, by work {}", h.ease, h.hands, h.mouths, h.safe, h.herd, h.by_work);
        }
        src.sort_unstable_by(|a, b| b.rate.total_cmp(&a.rate));
        let mut open = [need; 12];
        let mut hours = 0.0;
        let mut missing = need * 12.0;
        for s in src.iter() {
            // What brings less for an hour than going without costs is left alone.
            if s.rate < MISSING {
                break;
            }
            let mut left = s.most;
            let mut got = 0.0;
            for m in 0..s.months {
                let m = ((s.start + m) % 12) as usize;
                let g = open[m].min(left);
                open[m] -= g;
                left -= g;
                got += g;
            }
            if got > 1.0 {
                hours += got / s.rate;
                missing -= got;
                if let Some(u) = used.as_deref_mut() {
                    u.push((s.from, got));
                }
                if missing < 1.0 {
                    break;
                }
            }
        }
        // Food that cannot be found counts as very hard work.
        (hours + missing.max(0.0) / MISSING) / 12.0
    }
}

/// Month in which a sown plant is ripe.
pub fn ripe_month(k: &Kinds, plant: usize) -> u8 {
    let p = k.parts.iter().find(|x| x.plant as usize == plant && k.food(x.stuff).cooked > 0.0);
    p.map_or(6, |p| if p.by == How::Dig { p.m1 } else { p.m0 })
}
/// How much a tool speeds up picking.
#[inline]
pub fn by_tool(by: How, sp: &[f32; TASKS]) -> f32 {
    match by {
        How::None => 1.0,
        How::Soft => 1.0 + 0.5 * (sp[Task::CutSoft as usize] - 0.15),
        How::Dig => (sp[Task::Dig as usize] / 0.25).clamp(0.3, 1.8),
        How::Chop => 0.5 + (sp[Task::Chop as usize] / 20.0).min(2.5),
    }
}
#[inline]
pub fn weapon(b: &crate::life::Beast, sp: &[f32; TASKS]) -> f32 {
    (b.near * sp[Task::Near as usize]).max(b.far * sp[Task::Far as usize]).max(b.snare * sp[Task::Snare as usize])
}
/// How quiet an animal is among people: some kinds are by nature, all can become so over many generations.
#[inline]
pub fn quiet(b: &crate::life::Beast, tame: f32) -> f32 {
    b.calm + (1.0 - b.calm) * tame
}
/// Young a year. Wild ones breed badly behind thorns.
#[inline]
pub fn breeds(b: &crate::life::Beast, tame: f32) -> f32 {
    b.young * (0.25 + 0.75 * quiet(b, tame))
}
/// kcal a year from one kept animal, and hours of care.
pub fn kept(b: &crate::life::Beast, tame: f32, h: &Hearth) -> (f32, f32) {
    let q = quiet(b, tame);
    let kcal = b.milk * 100.0 * 650.0 * (b.kg / 40.0).powf(0.7) * q * q + 0.3 * breeds(b, tame).min(0.6) / 0.35 * b.kg * (b.meat * 1300.0 + b.fat * 7500.0);
    (kcal, (30.0 * (b.kg / 40.0).powf(0.4) + 8.0) * (1.0 + 2.0 * (1.0 - q)) * h.ease[HERDING])
}
/// How many beasts strong and quiet enough to pull there are.
pub fn pulling(k: &Kinds, h: &Hearth) -> f32 {
    h.herd.iter().filter(|s| k.beasts[s.kind as usize].pull >= 1.0 && quiet(&k.beasts[s.kind as usize], s.tame) > 0.6).map(|s| s.n).sum()
}
/// ha of grass one animal needs.
#[inline]
pub fn graze(b: &crate::life::Beast) -> f32 {
    b.kg / 40.0 * 1.2 * (b.grass + b.seeds).max(0.2)
}

/// kg of wood a month for one fire: cooking, and warmth that the walls do not keep in.
pub fn firewood(h: &Hearth, p: &Place, walls: f32) -> f32 {
    900.0 * h.mouths.max(0.5).powf(0.6) * (0.5 + p.chill) * (1.2 - 0.9 * walls) / 16.0
}

/// Hours a month for water, wood and carrying, with these speeds. `walls`: how well the home keeps its warmth.
pub fn chores(h: &Hearth, p: &Place, sp: &[f32; TASKS], wood_km: f32, walls: f32) -> f32 {
    let haul = h.ease[CARRY] / sp[Task::Haul as usize];
    let mut t = 600.0 * h.mouths * haul;
    if h.has_fire {
        t += firewood(h, p, walls) * (0.03 + haul * wood_km);
    }
    t
}

impl World {
    /// Where this hearth could get its food, as it sees it now: for the reports only.
    pub fn sources(&mut self, slot: u32) -> Vec<Src> {
        let h = std::mem::take(&mut self.hearths[slot as usize]);
        let place = self.place(h.sq);
        let year = Year { k: &self.k, foods: &self.foods, food_of: &self.food_of, place: &place, know: h.facts, crowd: self.crowd_near(h.sq as usize), ground: self.ground(&h), grass: self.grass(&h) };
        let mut src = vec![];
        year.food(&h, &h.speed, &h.ready, &mut src, None);
        self.hearths[slot as usize] = h;
        src
    }
    /// What someone who knows what they know would expect of 1 ha here, before ever seeing a harvest.
    pub fn first_guess(&self, h: &Hearth, place: &Place, j: usize) -> f32 {
        let p = &self.k.plants[j];
        if !p.sow {
            return 0.0;
        }
        let care = if has(h.facts, F::BareGrows) { 0.5 } else { 0.1 };
        p.field * place.fields[j] * care * place.soil.min(1.2)
    }
    pub fn replan(&mut self, h: &mut Hearth) {
        let place = self.place(h.sq);
        for j in 0..self.k.plants.len().min(SOWN) {
            h.yields[j] = self.first_guess(h, &place, j) * if h.grown[j] > 0.0 { h.grown[j] } else { 1.0 };
        }
        let know = h.facts;
        for c in 0..BROAD {
            h.ease[c] = crate::ways::eased(c, h.craft[c]);
        }
        let wood_km = self.wood_km(h.sq as usize);
        let finery = self.finery(h);
        let (power, settled) = self.power_of(h, &place);
        let shared: Vec<DesignId> = h.shared.iter().map(|x| x.1).collect();
        let year = Year { k: &self.k, foods: &self.foods, food_of: &self.food_of, place: &place, know, crowd: self.crowd_near(h.sq as usize), ground: self.ground(h), grass: self.grass(h) };
        let region = self.region(h.sq as usize);
        let (n, ideas, s, rares) = (&mut self.n, &self.ideas, &mut self.notes, &self.rares);
        s.begin(&n.t);
        for &(c, x) in &h.special {
            s.special[c as usize] = practised(x);
        }
        let code = power.code();
        let mut each: [f32; TASKS] = std::array::from_fn(|i| if HANDS[i] > 0.0 { 1.0 / HANDS[i] } else { FAR });
        let mut tool = [NONE; TASKS];
        let mut hard = [NONE; TASKS];
        let mut hard_each = [FAR; TASKS];
        let (hard_wood, soft_wood, coal) = (self.hard_wood, self.soft_wood, self.charcoal);
        let load: [f32; TASKS] = std::array::from_fn(|i| h.load[i].max(1.0));
        // the tool that gives the most exact forms, and how exact its own parts are
        let (mut guide, mut exact);
        guide = NONE;
        let idle = Try::new(Act::Strike, NONE);
        let stay = 1.0 / h.moves.max(0.001);
        let lasts = |n: &Nature, d: DesignId| {
            let m = n.t.months(d);
            if n.t.get(d).can.kg > 6.0 { m.min(stay) } else { m }
        };
        s.chosen.resize(h.ways.len(), (NONE, NONE));
        // What the group keeps for all of them.
        for &d in &shared {
            let g = n.t.get(d);
            let sp = if driven(&g.can, &power) { speeds(&g.can, ALL_FACTS, &power, settled) } else { g.speed };
            for t in 0..TASKS {
                if sp[t] > HANDS[t] * 1.02 && h.speed[t] >= sp[t] * 0.8 && 1.0 / h.speed[t] < each[t] {
                    each[t] = 1.0 / h.speed[t];
                    tool[t] = d;
                    if g.can.edge_hard > 2500.0 {
                        hard_each[t] = each[t];
                        hard[t] = d;
                    }
                }
            }
        }
        // For later, when they talk about working together: what would a costly thing save them, if they did not have to pay for it alone?
        let mut together = [(0.0f32, 0.0f32); BIG];
        s.home.clear();
        s.home.extend(h.gear.iter().filter(|g| g.n >= 0.05 && n.t.is_bulk(g.d)).map(|g| (g.d, g.n)));
        for round in 0..3 {
            let haul = each[Task::Haul as usize] * h.ease[CARRY];
            let chop = each[Task::Chop as usize] * h.ease[FELL];
            for (d, r) in &place.raws {
                let c = match *r {
                    Raw::Wood => chop + haul * wood_km,
                    Raw::Stone { top, km, loose, deep, .. } => {
                        let dig = if loose { each[Task::Dig as usize] / 1600.0 * h.ease[EARTH] } else { (each[Task::Mine as usize] * 4.0 * h.ease[STONE]).min(FAR) };
                        (pick_up(top) * 3.0).min((dig + 0.02) * (1.0 + 2e6 / deep.max(1.0))) + haul * km
                    }
                    Raw::Plant(t) => t * h.ease[GATHER] + haul,
                    Raw::Beast(t, part, i) => {
                        let scarce = (1.0 - h.game[i] / (GAME_USE[i] * h.mouths.max(0.5))).max(0.0);
                        t + scarce * 0.8 / part
                    }
                };
                s.better(&n.t, *d, c, NO_IDEA, &idle);
            }
            for o in &h.offers {
                if let crate::deal::Good::Thing(d) = o.what {
                    s.better(&n.t, d, o.asks, BOUGHT, &idle);
                }
            }
            let dead_wood = 0.03 + haul * 0.8 * wood_km;
            for (wi, &w) in h.ways.iter().enumerate() {
                let x = ideas.get(w);
                let asks = |n: &Nature, s: &Notes, t: &Try, o: u32| -> (f32, DesignId) {
                    let o = n.outcome(o);
                    let mut c = o.hours * (h.ease[x.craft as usize] * s.special[x.special as usize]).sqrt();
                    for &(d, q) in &o.uses {
                        // What lies ready at home costs next to nothing, as far as it goes.
                        let home = s.home.iter().find(|x| x.0 == d).map_or(0.0, |x| x.1.min(q));
                        c += home * 0.05;
                        if q > home {
                            c += (q - home) * if d == t.fuel && (d == hard_wood || d == soft_wood) { dead_wood } else { s.cost[d as usize] };
                        }
                    }
                    for &(d, u) in &o.wears {
                        if shared.contains(&d) {
                            continue;
                        }
                        let hours = if x.work != 255 && d == t.with { load[x.work as usize] } else { 3.0 };
                        c += s.cost[d as usize] * u * share(n.t.get(d).can.life, lasts(n, d), hours);
                    }
                    // The same way in another fire may give something else.
                    let kin = n.t.kin(x.made);
                    let made = o.made.iter().find(|m| n.t.kin(m.0) == kin);
                    made.map_or((FAR, NONE), |m| (c / m.1.max(0.001), m.0))
                };
                // Any part of the right kind will do. First with those they get most easily, then with the most exact ones they know,
                // then with the tool that works most exactly. What comes of it is as good as what went in, and nature says what that is good for.
                let mut before = (NONE, NONE, NONE);
                for turn in 0..3 {
                    let mut t = x.way;
                    let free = x.work != 255 && t.with == NONE;
                    if turn == 2 && !(guide != NONE && free && matches!(t.act, Act::Cut | Act::Rub) && n.t.is_bulk(t.on) && guide != tool[x.work as usize]) {
                        break;
                    }
                    t.on = s.fit(&n.t, t.on, turn == 1);
                    t.also = s.fit(&n.t, t.also, turn == 1);
                    if !by_fire(&t) {
                        t.with = s.fit(&n.t, t.with, turn == 1);
                    }
                    if turn == 1 && before == (t.on, t.also, t.with) {
                        continue;
                    }
                    before = (t.on, t.also, t.with);
                    let mut best = (FAR, NONE, t);
                    if t.act == Act::Hammer && t.fuel == ANY {
                        if !h.has_fire {
                            continue;
                        }
                        t.fuel = coal;
                        t.with = tool[Task::Pound as usize];
                        t.also = tool[Task::Air as usize];
                        if let Ok(o) = n.look(&t) {
                            let (c, d) = asks(n, s, &t, o);
                            best = (c, d, t);
                        }
                    } else if by_fire(&t) {
                        if !h.has_fire {
                            continue;
                        }
                        if turn == 0 && (round == 1 || s.chosen[wi].1 == NONE) {
                            let fires = std::mem::take(&mut s.fires);
                            for f in std::iter::once(&NONE).chain(&fires) {
                                for fuel in [hard_wood, soft_wood, coal, self.stone_coal] {
                                    if s.cost[fuel as usize] >= FAR {
                                        continue;
                                    }
                                    t.with = *f;
                                    t.fuel = fuel;
                                    if let Ok(o) = n.look(&t) {
                                        let (c, d) = asks(n, s, &t, o);
                                        if c < best.0 {
                                            best = (c, d, t);
                                        }
                                    }
                                }
                            }
                            s.fires = fires;
                            s.chosen[wi] = (best.2.with, if best.0 < FAR { best.2.fuel } else { NONE });
                        } else {
                            t.with = s.chosen[wi].0;
                            t.fuel = s.chosen[wi].1;
                            if let Ok(o) = n.look(&t) {
                                let (c, d) = asks(n, s, &t, o);
                                best = (c, d, t);
                            }
                        }
                    } else {
                        if turn == 2 {
                            t.with = guide;
                            t.place = code;
                        } else if x.work != 255 && t.with == NONE {
                            t.with = tool[x.work as usize];
                            if t.with != NONE && n.t.get(t.with).can.turn > 0.0 {
                                t.place = code;
                            }
                        }
                        let mut r = n.look(&t);
                        if r.is_err() && x.work != 255 && hard[x.work as usize] != NONE {
                            t.with = hard[x.work as usize];
                            t.place = if n.t.get(t.with).can.turn > 0.0 { code } else { 0 };
                            r = n.look(&t);
                        }
                        if let Ok(o) = r {
                            let (c, d) = asks(n, s, &t, o);
                            best = (c, d, t);
                        }
                    }
                    if best.0 < FAR {
                        s.grow(n.t.list.len());
                        s.better(&n.t, best.1, best.0, w, &best.2);
                    }
                }
            }
            // The best tool for each kind of work, counting what it costs to make and how soon it is gone.
            guide = NONE;
            exact = 0.0;
            s.fires.clear();
            s.fires.extend(shared.iter().filter(|&&d| { let c = &n.t.get(d).can; c.closed >= 0.5 && c.heat_ok >= 700.0 && c.room >= 0.005 }));
            for i in 0..s.seen.len() {
                let d = s.seen[i];
                let c = s.cost[d as usize];
                let g = n.t.get(d);
                if g.can.closed >= 0.5 && g.can.heat_ok >= 700.0 && g.can.room >= 0.005 && s.fires.len() < 24 {
                    s.fires.push(d);
                }
                if g.can.parts == 0.0 && g.can.bind == 0.0 && g.can.net == 0.0 && g.can.dry == 0.0 && g.can.puff == 0.0 && g.can.room == 0.0 {
                    continue;
                }
                let more = driven(&g.can, &power).then(|| *s.driven.entry(d).or_insert_with(|| speeds(&g.can, ALL_FACTS, &power, settled)));
                let sp = more.as_ref().unwrap_or(&g.speed);
                let good = more.as_ref().map_or_else(|| n.t.helps(d), helps);
                let (life, months) = (g.can.life, lasts(n, d));
                if g.can.turn_kg > 0.3 && g.can.turn > 0.0 && (g.can.saw > 0.0 || g.can.mill > 0.0) && sp[Task::Carve as usize] > 0.03 && (g.can.fine > exact + 0.01 || g.can.fine > exact - 0.01 && guide != NONE && c < s.cost[guide as usize]) {
                    exact = g.can.fine;
                    guide = d;
                }
                if round == 2 && c > 15.0 && !shared.contains(&d) {
                    if let Some(b) = COSTLY.iter().position(|x| c <= *x) {
                        let saves: f32 = 12.0 * bits(good).filter(|&t| sp[t] > h.speed[t] * 1.05).map(|t| h.load[t] * (1.0 - h.speed[t] / sp[t])).sum::<f32>();
                        if saves > together[b].1 {
                            together[b] = (c, saves);
                        }
                    }
                }
                for t in bits(good) {
                    let e = (1.0 + c * share(life, months, load[t])) / sp[t];
                    if e < each[t] * 0.999 {
                        each[t] = e;
                        tool[t] = d;
                    }
                    if g.can.edge_hard > 2500.0 && e < hard_each[t] * 0.999 {
                        hard_each[t] = e;
                        hard[t] = d;
                    }
                }
            }
            if s.fires.len() > 4 {
                // The two hottest and the two cheapest.
                let heat = |d: DesignId| n.fire(d, coal, 1).0;
                let mut f = std::mem::take(&mut s.fires);
                f.sort_unstable_by(|a, b| heat(*b).partial_cmp(&heat(*a)).unwrap().then(a.cmp(b)));
                let hot = [f[0], f[1]];
                f.sort_unstable_by(|a, b| s.cost[*a as usize].partial_cmp(&s.cost[*b as usize]).unwrap().then(a.cmp(b)));
                s.fires = vec![hot[0], hot[1]];
                for d in f {
                    if s.fires.len() < 4 && !s.fires.contains(&d) {
                        s.fires.push(d);
                    }
                }
            }
        }

        // Things worth having.
        let mut wish = std::mem::take(&mut h.plan.wish);
        wish.clear();
        let mut want = [0.0; WANTS];
        for (g, (units, trouble)) in wants(h, &place).into_iter().enumerate() {
            if g == FINE {
                // Of the things that look alike the one that gives most for its trouble, and then one after the other,
                // as long as the next is still worth it.
                let mut looks: std::collections::BTreeMap<DesignId, (f32, DesignId, f32, f32, f32)> = Default::default();
                for &d in &s.seen {
                    let b = n.t.good(d)[FINE];
                    if b <= 0.0 || n.t.is_bulk(d) {
                        continue;
                    }
                    let look = n.t.look(d);
                    let have: f32 = h.gear.iter().filter(|i| n.t.look(i.d) == look).map(|i| i.n).sum();
                    let c = s.cost[d as usize];
                    let v = b * crate::heads::admired(rares, &n.t, region, d, c);
                    for count in amounts(g, units, v, 0.0) {
                        let more = v * v * ((have + count).min(9.0) - have.min(9.0));
                        let month = c * count / lasts(n, d);
                        let x = (more / month.max(1e-6), d, count, more, month);
                        let e = looks.entry(look).or_insert(x);
                        if x.0 > e.0 {
                            *e = x;
                        }
                    }
                }
                let mut looks: Vec<_> = looks.into_values().collect();
                looks.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                let mut q = finery * finery;
                let (mut spent, mut now) = (0.0, lacking(g, trouble, finery / units));
                let mut some = 0;
                for (_, d, count, more, month) in looks {
                    let then = lacking(g, trouble, (q + more).sqrt() / units);
                    if now - then < month * 1.05 {
                        continue;
                    }
                    let have = h.has(d);
                    wish.push(Wish { d, n: count + have, gain: now - then - month, cost: s.cost[d as usize] * (count + have) });
                    q += more;
                    now = then;
                    spent += month;
                    some += 1;
                    if some == 10 {
                        break;
                    }
                }
                want[g] = now + spent;
                continue;
            }
            let there = |d: DesignId| n.t.good(d)[g];
            let have: f32 = h.gear.iter().map(|i| there(i.d) * i.n.min(1e6)).sum();
            let mut best = (FAR, NONE, 0.0, 0.0, 0.0);
            for &d in &s.seen {
                let v = there(d);
                if v > 0.0 && !n.t.is_bulk(d) {
                    let c = s.cost[d as usize];
                    // What the other things there do for them already.
                    let others = (have - v * h.has(d).min(1e6)).max(0.0) / units;
                    let without = lacking(g, trouble, others);
                    for count in amounts(g, units, v, others) {
                        let month = c * count / lasts(n, d) + lacking(g, trouble, others + v * count / units);
                        if month < best.0 && month < 0.98 * without {
                            best = (month, d, count, c * count, without - month);
                        }
                    }
                }
            }
            let now = lacking(g, trouble, have / units);
            want[g] = best.0.min(now);
            if best.1 != NONE {
                wish.push(Wish { d: best.1, n: best.2, gain: best.4, cost: best.3 });
            }
        }
        // Tools: how much easier would life be with them?
        let fuel = 0.03 + 0.8 * h.ease[CARRY] / h.speed[Task::Haul as usize];
        let ready = all_ready(year.k, year.foods, know, h.has_fire, &h.speed, fuel);
        let mut src = std::mem::take(&mut s.src);
        let mut food = std::mem::take(&mut h.plan.food);
        food.clear();
        let now = year.food(h, &h.speed, &ready, &mut src, None);
        let walls = 0.0;
        // Where would a better tool help most?
        let mut hope: [f32; TASKS] = std::array::from_fn(|t| (h.load[t] * 0.33).max(0.1));
        for t in [Task::Dig, Task::Near, Task::Far, Task::Snare, Task::Haul, Task::Grind] {
            let i = t as usize;
            let mut with = h.speed;
            with[i] = (with[i] * 1.5).max(match t { Task::Near | Task::Far | Task::Snare => 0.35, Task::Grind => 0.4, _ => 0.0 });
            let r2 = if t == Task::Grind { all_ready(year.k, year.foods, know, h.has_fire, &with, fuel) } else { vec![] };
            hope[i] = (now - year.food(h, &with, if t == Task::Grind { &r2 } else { &ready }, &mut src, None)).max(0.1);
            if t == Task::Haul {
                hope[i] += chores(h, &place, &h.speed, wood_km, walls) - chores(h, &place, &with, wood_km, walls);
            }
            // What they really spend their days on counts, whatever they had planned.
            hope[i] = hope[i].max(h.load[i] * (1.0 - h.speed[i] / with[i]));
        }
        for t in 0..TASKS {
            let d = tool[t];
            if d == NONE {
                continue;
            }
            let g = n.t.get(d);
            let machine = driven(&g.can, &power);
            let sp = if machine { speeds(&g.can, ALL_FACTS, &power, settled) } else { g.speed };
            if sp[t] <= h.speed[t] * 1.03 {
                continue;
            }
            let mut with = h.speed;
            for i in 0..TASKS {
                with[i] = with[i].max(sp[i]);
            }
            let mut gain = 0.0;
            if matches!(ALL_TASKS[t], Task::CutSoft | Task::Dig | Task::Near | Task::Far | Task::Snare | Task::Haul | Task::Grind) {
                let r2 = if with[Task::Grind as usize] > h.speed[Task::Grind as usize] { all_ready(year.k, year.foods, know, h.has_fire, &with, fuel) } else { ready.clone() };
                gain += now - year.food(h, &with, &r2, &mut src, None);
                if with[Task::Haul as usize] > h.speed[Task::Haul as usize] {
                    gain += chores(h, &place, &h.speed, wood_km, walls) - chores(h, &place, &with, wood_km, walls);
                }
            }
            // Work that serves other work: what it takes now, or would take if they did it.
            for i in 0..TASKS {
                if !matches!(ALL_TASKS[i], Task::Dig | Task::Near | Task::Far | Task::Snare | Task::Haul | Task::Grind) && with[i] > h.speed[i] {
                    gain += (h.load[i] + 0.3) * (1.0 - h.speed[i] / with[i]);
                }
            }
            gain = gain.max((0..TASKS).map(|i| h.load[i] * (1.0 - h.speed[i] / with[i])).sum::<f32>());
            let c = s.cost[d as usize];
            let month = c * share(g.can.life, lasts(n, d), load[t]) * load[t];
            if gain > month && !wish.iter().any(|w| w.d == d) {
                wish.push(Wish { d, n: 1.0, gain: gain - month, cost: c });
            }
        }
        wish.sort_unstable_by(|a, b| (b.gain / (b.cost + 0.5)).partial_cmp(&(a.gain / (a.cost + 0.5))).unwrap().then(a.d.cmp(&b.d)));
        let hours = year.food(h, &h.speed, &ready, &mut src, Some(&mut food));
        h.crop = src.iter().find_map(|x| if let From::Field(j) = x.from {
            let stuff = year.k.parts.iter().find(|y| y.plant == j && year.k.food(y.stuff).cooked > 0.0)?.stuff;
            let kcal = ready[year.food_of[stuff as usize] as usize].kcal.max(100.0);
            let (kg, work) = year.field(h, j as usize, &h.speed);
            let net = (kg * h.safe - year.k.plants[j as usize].seed).max(1.0);
            let all = 1000.0 / x.rate.max(1.0);
            Some(Crop { all, sow: (work * 1000.0 / (net * kcal)).min(all), kcal })
        } else { None });
        s.src = src;
        h.ready = ready;
        let mut cost = std::mem::take(&mut h.plan.cost);
        cost.clear();
        for &d in &s.seen {
            if s.idea[d as usize] != NO_IDEA {
                cost.push(Made { d, hours: s.cost[d as usize], idea: s.idea[d as usize], way: s.way[d as usize] });
            }
        }
        cost.sort_unstable_by_key(|m| m.d);
        let mut kinds = std::mem::take(&mut h.plan.kinds);
        kinds_made(&self.n.t, &cost, &mut kinds);
        let mut raw = std::mem::take(&mut h.plan.raw);
        raw.clear();
        raw.extend(place.raws.iter().map(|r| (r.0, s.cost[r.0 as usize])));
        for &(c, _) in &h.special {
            s.special[c as usize] = practised(0.0);
        }
        h.plan = Plan { month: self.month, sq: h.sq, tool, each, wish, cost, raw, hope, want, food, hours, parts: vec![], together: together.into_iter().filter(|x| x.1 > 1.0).collect(), kinds };
        h.stale = false;
        h.news = false;
        if h.plan.cost.iter().any(|c| c.idea == BOUGHT) || !self.notes.home.is_empty() {
            for i in 0..h.plan.wish.len() {
                let w = h.plan.wish[i];
                let parts = self.leaves(h, w.d, w.n, false);
                h.plan.parts.extend(parts.into_iter().map(|p| (w.d, p.0, p.1 / w.n)));
            }
        }
    }
}

