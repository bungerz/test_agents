//! The perfect planner: people who always make the best choice, for test worlds only.
//! Given everything that is known, how many hours a month does one person need to live well at a place?

use std::collections::HashMap;
use world::acts::{Act, Nature, Try};
use world::land::{Land, KM2};
use world::facts::{has, Facts, F};
use world::life::{Kinds, Life};
use world::matter::StuffId;
use world::things::*;
use world::ways::*;

pub const FAR: f32 = 1e9;

/// A place to live, seen over a whole year.
#[derive(Clone)]
pub struct Site {
    /// kg a year of each plant part, and how thick it stands (1 = as good as it gets)
    pub parts: Vec<(f32, f32)>,
    /// kg of live animals that can be taken each year without using them up, and how common they are
    pub beasts: Vec<(f32, f32)>,
    /// how well each plant grows when sown here, 0 to 1
    pub fields: Vec<f32>,
    pub warmth: [f32; 12],
    pub km2: f32,
    pub open: f32,
    pub soil: f32,
    pub power: Power,
    /// kg lying about, km away, whether it is loose earth, and kg in the ground
    pub stones: HashMap<StuffId, (f32, f32, bool, f32)>,
    /// km2 of ground around a home for each person
    pub hard_wood: f32,
    pub soft_wood: f32,
}

impl Site {
    /// The squares within `r` of `home`.
    pub fn from_map(n: &Nature, k: &Kinds, land: &Land, life: &Life, home: usize, r: i32) -> Self {
        let (x, y) = ((home % land.w) as i32, (home / land.w) as i32);
        let mut near = vec![];
        for b in (y - r).max(0)..=(y + r).min(land.h as i32 - 1) {
            for a in (x - r).max(0)..=(x + r).min(land.w as i32 - 1) {
                let j = b as usize * land.w + a as usize;
                if land.sq[j].land {
                    near.push(j);
                }
            }
        }
        let c = near.len() as f32;
        let mut parts = vec![(0.0, 0.0); k.parts.len()];
        for (j, p) in k.parts.iter().enumerate() {
            let fit: Vec<f32> = near.iter().map(|&i| life.plant_fit[i * life.npl + p.plant as usize]).collect();
            parts[j] = (fit.iter().sum::<f32>() * p.per_km2 * KM2, fit.iter().cloned().fold(0.0, f32::max));
        }
        let mut beasts = vec![(0.0, 0.0); k.beasts.len()];
        for (j, b) in k.beasts.iter().enumerate() {
            let full: f32 = near.iter().map(|&i| life.beast_full[i * life.nb + j]).sum();
            let common = b.per_km2 * KM2 * if b.place == 2 { 0.5 } else { 0.8 };
            beasts[j] = (full * b.young * 0.25, (full / c / common).min(1.5) * 0.6);
        }
        let s = &land.sq[home];
        let fields = k.plants.iter().map(|p| if p.sow { fit(s.warm, p.temp) * fit(s.rain, p.rain) } else { 0.0 }).collect();
        let mut stones = HashMap::new();
        for (r, raw) in n.m.raw.iter().enumerate() {
            // The nearest place that has it, within 60 km.
            let mut best: Option<(f32, f32, f32)> = None;
            for i in 0..land.sq.len() {
                let km = land.km(home, i);
                if km > 60.0 {
                    continue;
                }
                for d in &land.stones[i] {
                    if d.raw == r as u16 && best.map_or(true, |b| km < b.0) {
                        best = Some((km.max(1.0), d.top, d.deep));
                    }
                }
            }
            if let Some((km, top, deep)) = best {
                stones.insert(raw.stuff, (top, km, n.m.get(raw.stuff).p.loose > 0.5, deep));
            }
        }
        let mut warmth = [0.0; 12];
        for m in 0..12 {
            warmth[m] = land.warmth(home, m);
        }
        let (water, wind) = land.flows(home);
        let pf = |name: &str| near.iter().map(|&i| life.plant_fit[i * life.npl + k.plants.iter().position(|p| p.name == name).unwrap()]).sum::<f32>() / c;
        Site {
            parts, beasts, fields, warmth, km2: c * KM2, open: near.iter().map(|&i| land.sq[i].open).sum::<f32>() / c, soil: s.soil,
            power: Power { water, wind, ..Default::default() }, stones, hard_wood: pf("oak") + pf("hazel") * 0.3 + pf("linden and willow") * 0.5, soft_wood: pf("pine"),
        }
    }
    /// The same kind of country, but with room for this many people at this many per km2.
    pub fn for_people(&self, people: f32, per_km2: f32) -> Site {
        let f = people / per_km2 / self.km2;
        let mut s = self.clone();
        for p in &mut s.parts {
            p.0 *= f;
        }
        for b in &mut s.beasts {
            b.0 *= f;
        }
        s.km2 *= f;
        s
    }
}

pub fn fit(x: f32, r: (f32, f32)) -> f32 {
    let soft = (r.1 - r.0) * 0.25;
    ((x - r.0) / soft + 0.5).clamp(0.0, 1.0) * ((r.1 - x) / soft + 0.5).clamp(0.0, 1.0)
}

/// Hours to find and pick up 1 kg when this much lies about in 25 km2.
pub fn pick_up(top: f32) -> f32 {
    0.02 + 3000.0 / top.max(1.0)
}

/// Everything that is known: ways of making things, by the order they were found.
#[derive(Clone, Default)]
pub struct Book {
    pub ways: Vec<Try>,
    pub facts: Facts,
}

/// Kinds of skill. The first 40 are broad ones; the rest are one for each way of working, kind of stuff and form.
/// Practice in one helps little in another, so the more different things people use, the more there is to be good at.
pub const CRAFTS: usize = 40 + 15 * 8 * 12;
fn special(n: &Nature, t: &Try) -> usize {
    let k = n.t.stuff_of(t.on).map_or(7, |s| (n.m.get(s).kind as usize).min(6));
    let f = match t.act {
        Act::Join => t.joint as usize,
        Act::Enclose | Act::Lay => (t.size as usize / 2).min(11),
        Act::Heat | Act::Mix | Act::Soak => n.t.stuff_of(t.on).map_or(0, |s| s as usize % 12),
        _ => t.form as usize,
    };
    40 + ((t.act as usize) * 8 + k) * 12 + f
}
fn craft_of(n: &Nature, t: &Try) -> usize {
    use world::matter::Kind::*;
    let k = n.t.stuff_of(t.on).map(|s| n.m.get(s).kind);
    match (t.act, k) {
        (Act::Strike, _) => 0,
        (Act::Cut, Some(Living)) => if n.t.stuff_of(t.on).map_or(false, |s| n.m.get(s).p.bendy > 0.5) { 1 } else { 2 },
        (Act::Cut, _) => 3,
        (Act::Rub, _) => 4,
        (Act::Press, _) => 5,
        (Act::Hammer, _) | (Act::Dip, _) => 6,
        (Act::Pour, _) => 7,
        (Act::Twist, _) => 8,
        (Act::Cross, _) => 9,
        (Act::Join, _) | (Act::Lay, _) => 10,
        (Act::Enclose, _) => 11,
        (Act::Heat, Some(Living)) => 12,
        (Act::Heat, Some(Earth)) => 13,
        (Act::Heat, Some(Rock)) => 14,
        (Act::Heat, _) => 15,
        (Act::Mix, _) => 16,
        (Act::Soak, _) => 17,
    }
}
pub const CRAFT_NAMES: [&str; 40] = [
    "breaking stone", "cutting hides", "cutting wood and bone", "cutting stone", "grinding and pecking stone", "forming clay", "beating metal", "casting", "twisting thread",
    "weaving", "putting together", "building", "burning charcoal", "firing clay", "smelting", "other fires", "mixing", "tanning", "", "", "gathering", "digging roots", "hunting", "fishing and snaring",
    "felling", "digging earth", "digging stone", "carrying", "grinding seeds", "cooking", "breaking ground", "sowing and weeding", "reaping", "herding", "", "", "", "", "", "",
];

#[derive(Clone)]
pub struct Living {
    /// hours a month for each person
    pub hours: f32,
    /// share of the food that could be found
    pub fed: f32,
    pub cost: Vec<f32>,
    pub way: Vec<u32>,
    pub depth: Vec<u16>,
    pub tool: [DesignId; TASKS],
    pub each: [f32; TASKS],
    /// the best tool of really hard stuff, for work the usual one is too soft for
    pub hard: [DesignId; TASKS],
    pub craft: Vec<f32>,
    pub foods: Vec<(String, f32, f32)>,
    /// things used for living: what, how many a month for each person
    pub uses: Vec<(DesignId, f32)>,
    /// the best thing for each want, and its cost in hours a month
    pub goods: [(DesignId, f32); GOODS],
    pub load: Load,
}

/// Hours a month that all people together use each kind of tool, and each kiln, mould and the like.
/// A thing that stands idle costs as much as one in use, so people who share one live cheaper.
#[derive(Clone, Default)]
pub struct Load {
    pub task: [f32; TASKS],
    pub thing: HashMap<DesignId, f32>,
}
impl Load {
    /// What one hour of use takes away from a thing of this life and age limit.
    fn share(life: f32, months: f32, hours: f32) -> f32 {
        (1.0 / life.max(0.2)).max(1.0 / (months * hours.max(0.05)))
    }
}

pub const GOODS: usize = 5;
pub const GOOD_NAMES: [&str; GOODS] = ["clothes", "roof", "store", "cooking pot", "fine thing"];
/// How much of this want one such thing fills.
pub fn good_for(c: &Can, g: usize, know: Facts) -> f32 {
    match g {
        0 if c.bendy > 0.5 && c.kg < 12.0 && has(know, F::FurWarms) => c.warm,
        1 if c.room > 2.0 && has(know, F::CoverDry) => c.cover,
        2 if (c.closed > 0.5 || c.kg < 60.0) && has(know, F::Hollow) => c.dry.min(20000.0),
        3 if c.heat_ok > 650.0 && has(know, F::Tight) && c.wet > 0.5 => c.wet,
        4 if c.shine > 0.6 && c.kg < 0.5 => c.kg * c.shine,
        _ => 0.0,
    }
}

pub struct Planner<'a> {
    pub k: &'a Kinds,
    pub site: &'a Site,
    pub people: f32,
    /// 1 = a plain good life, more = a rich one: so many times more of everything but food
    pub rich: f32,
}

impl<'a> Planner<'a> {
    /// `start`: an earlier answer to begin from, which makes it much quicker.
    pub fn live(&self, n: &mut Nature, book: &Book) -> Living {
        let mut skill = vec![1.0f32; CRAFTS];
        let mut load = Load { task: [200.0; TASKS], thing: HashMap::new() };
        let mut out = self.pass(n, book, &skill, &load);
        for _ in 0..7 {
            for c in 0..CRAFTS {
                let total = out.craft[c] * self.people;
                skill[c] = (skill[c] * eased(c, total.min(180.0))).sqrt();
            }
            for t in 0..TASKS {
                load.task[t] = (load.task[t] * out.load.task[t].max(3.0)).sqrt();
            }
            load.thing = std::mem::take(&mut out.load.thing);
            out = self.pass(n, book, &skill, &load);
        }
        out
    }

    fn pass(&self, n: &mut Nature, book: &Book, skill: &[f32], load: &Load) -> Living {
        let know = book.facts;
        let mut size = n.t.list.len();
        let mut cost = vec![FAR; size];
        let mut way = vec![u32::MAX; size];
        let mut depth = vec![0u16; size];
        let mut tool = [NONE; TASKS];
        let mut hard_tool = [NONE; TASKS];
        let mut hard_each = [FAR; TASKS];
        let mut each: [f32; TASKS] = std::array::from_fn(|i| if HANDS[i] > 0.0 { 1.0 / HANDS[i] } else { FAR });
        let (hard, soft) = (n.bulk("hard wood"), n.bulk("soft wood"));
        let pullers = has(know, F::FedStay) && self.k.beasts.iter().zip(&self.site.beasts).any(|(b, s)| b.pull >= 1.0 && b.calm >= 0.4 && s.0 > 0.0);
        let place = Power { beasts: if pullers { 2.0 } else { 0.0 }, ..self.site.power }.code();
        let power = Power::from_code(place);
        let mut fuel = [0.06f32; 1];
        for round in 0..5 {
            // Raw matter.
            let mut haul = each[Task::Haul as usize] * skill[27].max(0.8);
            let by_land = haul;
            let mut raw = |d: DesignId, h: f32| {
                if h < cost[d as usize] {
                    cost[d as usize] = h;
                    way[d as usize] = u32::MAX;
                    depth[d as usize] = 0;
                }
            };
            let chop = each[Task::Chop as usize] * skill[24];
            if self.site.hard_wood > 0.02 {
                raw(hard, chop + haul * 1.0);
            }
            if self.site.soft_wood > 0.02 {
                raw(soft, chop + haul * 1.0);
            }
            // Dead wood is free for the picking but there is only so much of it: about 300 kg a year on a hectare of woods.
            let dead = self.site.km2 * 100.0 * (1.0 - self.site.open * 0.9) * 300.0 / 12.0 / self.people;
            let short = (1.0 - dead / (60.0 * self.rich)).clamp(0.0, 1.0);
            fuel[0] = (0.03 + haul * 0.8) * (1.0 - short) + (chop + haul) * short;
            fuel[0] = fuel[0].min(chop + haul);
            if self.site.power.water > 0.0 {
                haul = haul.min(each[Task::Float as usize] * skill[27].max(0.8) + 0.2 * by_land); // by river, and to it
            }
            for (&s, &(top, km, loose, deep)) in &self.site.stones {
                let d = n.t.bulk(&n.m, s);
                let dig = if loose { each[Task::Dig as usize] / 1600.0 * skill[25] } else { (each[Task::Mine as usize] * 4.0 * skill[26]).min(FAR) };
                // What lies on top is soon picked up. Rare things in the ground mean moving much rock for little.
                raw(d, (pick_up(top) * 3.0).min((dig + 0.02) * (1.0 + 2e6 / deep.max(1.0))) + haul * km);
            }
            let haul = by_land;
            for (j, p) in self.k.parts.iter().enumerate() {
                let (kg, thick) = self.site.parts[j];
                if self.k.food(p.stuff).cooked > 0.0 || kg <= 0.0 {
                    continue;
                }
                let d = n.t.bulk(&n.m, p.stuff);
                raw(d, 1.0 / (p.hand * thick.max(0.02).powf(0.6) * 1.2) * skill[20] + haul);
            }
            // Parts of animals come with the hunt.
            // Where many people share few animals they are scarce: then it takes a hunt of their own to get them.
            let game: f32 = self.site.beasts.iter().zip(&self.k.beasts).map(|(b, x)| b.0 * x.hide / 0.08).sum::<f32>() / self.people / 12.0
                + if has(know, F::FedStay) { self.site.km2 * 30.0 / self.people / 12.0 } else { 0.0 };
            for (name, h, share, use_kg) in [("hide", 0.25, 0.08, 0.5 * self.rich), ("bone", 0.05, 0.13, 0.05), ("sinew", 1.0, 0.01, 0.01), ("horn", 0.1, 0.02, 0.02), ("fat", 0.1, 0.05, 0.05)] {
                let d = n.bulk(name);
                let scarce = (1.0 - game * share / use_kg).max(0.0);
                raw(d, h + scarce * 0.8 / share);
            }
            // Ways of making.
            for (i, t) in book.ways.iter().enumerate() {
                let mut t = *t;
                t.place = if round > 1 { place } else { 0 };
                let work = tool_work(n, &t);
                if let Some(w) = work {
                    if t.with == NONE {
                        t.with = tool[w as usize];
                    }
                }
                let mut r = n.attempt(&t);
                if r.is_err() {
                    if let Some(w) = work {
                        t.with = hard_tool[w as usize];
                        r = n.attempt(&t);
                    }
                }
                let Ok(o) = r else { continue };
                if n.t.list.len() > size {
                    size = n.t.list.len();
                    cost.resize(size, FAR);
                    way.resize(size, u32::MAX);
                    depth.resize(size, 0);
                }
                let mut h = o.hours * (skill[craft_of(n, &t)] * skill[special(n, &t)]).sqrt();
                let mut deep = 0u16;
                for &(d, q) in &o.uses {
                    let c = if d == t.fuel && (d == hard || d == soft) { fuel[0] } else { cost[d as usize] };
                    h += c * q;
                    deep = deep.max(depth[d as usize]);
                }
                for &(d, u) in &o.wears {
                    let hours = match (work, d == t.with) {
                        (Some(w), true) => load.task[w as usize],
                        _ => load.thing.get(&d).copied().unwrap_or(20.0),
                    };
                    h += cost[d as usize] * u * Load::share(n.t.get(d).can.life, n.t.months(d), hours);
                    deep = deep.max(depth[d as usize]);
                }
                if h >= FAR {
                    continue;
                }
                let (d, q) = o.made[0];
                let c = h / q.max(0.001);
                if c < cost[d as usize] * 0.999 {
                    cost[d as usize] = c;
                    way[d as usize] = i as u32;
                    depth[d as usize] = deep + 1;
                }
            }
            // Which tool is best for each kind of work, counting what it costs to make and how soon it wears out.
            for d in 0..size {
                if cost[d] >= FAR {
                    continue;
                }
                let x = n.t.get(d as DesignId);
                let sp = if round > 1 { speeds(&x.can, know, &power, true) } else { x.speed };
                let months = n.t.months(d as DesignId);
                for t in 0..TASKS {
                    if sp[t] > HANDS[t] {
                        let e = (1.0 + cost[d] * Load::share(x.can.life, months, load.task[t])) / sp[t];
                        if e < each[t] * 0.999 {
                            each[t] = e;
                            tool[t] = d as DesignId;
                        }
                        if x.can.edge_hard > 2500.0 && e < hard_each[t] * 0.999 {
                            hard_each[t] = e;
                            hard_tool[t] = d as DesignId;
                        }
                    }
                }
            }
        }
        let mut craft = vec![0.0f32; CRAFTS];
        let mut uses: Vec<(DesignId, f32)> = vec![];

        // A good life: warm clothes, a roof, stores, pots, something fine to wear, fuel, and things carried where they are wanted.
        // Units each person wants to have, and what going without costs in trouble (hours a month, my estimate).
        let worst = self.site.warmth.iter().map(|w| cold(*w)).fold(0.0, f32::max);
        let year: f32 = self.site.warmth.iter().map(|w| cold(*w)).sum::<f32>() / 12.0;
        let wants: [(f32, f32, usize); GOODS] = [(1.6 * (0.2 + worst), 5.0 + 12.0 * worst, 9), (8.0, 12.0, 11), (150.0, 8.0, 5), (2.0, 6.0, 5), (0.05, 2.0, 6)];
        let wants = wants.map(|w| (w.0 * self.rich, w.1 * self.rich.sqrt(), w.2));
        let mut hours = 0.0;
        let mut goods = [(NONE, 0.0f32); GOODS];
        for (g, &(units, without, c)) in wants.iter().enumerate() {
            let mut best = (without, NONE);
            for d in 0..size {
                if cost[d] < FAR {
                    let v = good_for(&n.t.get(d as DesignId).can, g, know);
                    if v > 0.0 {
                        let per = cost[d] / v / n.t.months(d as DesignId) * units;
                        if per < best.0 {
                            best = (per, d as DesignId);
                        }
                    }
                }
            }
            goods[g] = (best.1, best.0);
            hours += best.0;
            craft[c] += best.0;
            if best.1 != NONE {
                uses.push((best.1, units / good_for(&n.t.get(best.1).can, g, know) / n.t.months(best.1)));
            }
        }
        let need = 66_000.0f32 * (1.0 + 0.35 / self.people.sqrt()) * (1.0 + 0.04 * year);
        // Cooking and warming fires, and 600 kg carried over 1 km each month: water, wood, stores.
        // The warmth of a fire: 700 MJ a month in the open and more where it is cold. Walls and a closed hearth keep it in.
        let walls = if goods[1].0 == NONE { 0.0 } else { n.t.get(goods[1].0).can.closed };
        let mut heat = fuel[0] / 16.0;
        for d in 0..size {
            if cost[d] < FAR && n.t.is_bulk(d as DesignId) {
                let f = fuel_value(n, d as DesignId);
                if f > 5.0 {
                    heat = heat.min(cost[d] / f);
                }
            }
        }
        let mj = self.rich.sqrt() * 700.0 * (0.6 + year) * (1.2 - 0.9 * walls);
        let warmth_h = mj * heat * skill[24];
        hours += warmth_h;
        craft[24] += warmth_h;
        let extra = self.rich * 600.0 * each[Task::Haul as usize] * skill[27];
        hours += extra;
        craft[27] += extra;

        // Food. Each source: kcal an hour, kcal a month for each person at most, the months it can cover.
        let sp: [f32; TASKS] = std::array::from_fn(|i| if each[i] < FAR { 1.0 / each[i] } else { 0.0 });
        struct Src {
            name: String,
            rate: f32,
            most: f32,
            from: usize,
            months: usize,
            craft: [(usize, f32); 4],
        }
        let mut src: Vec<Src> = vec![];
        let grind_h = |r: &Ready| if r.grind { each[Task::Grind as usize] * skill[28] } else { 0.0 };
        let cook_h = |r: &Ready| if r.cook { 0.03 + r.fuel * fuel[0] } else { 0.0 };
        let haul = each[Task::Haul as usize] * 1.5;
        let store = |keeps: f32| (keeps * if n_has_closed(n, &cost) { 1.0 } else { 0.6 }).max(1.0);
        for (j, p) in self.k.parts.iter().enumerate() {
            let (kg, thick) = self.site.parts[j];
            let f = self.k.food(p.stuff);
            if f.cooked <= 0.0 || kg <= 0.0 {
                continue;
            }
            use world::life::How;
            let v = p.hand * (thick * 0.7).min(1.0).powf(0.6)
                * match p.by {
                    How::Soft => 1.0 + 0.5 * (sp[0] - 0.15),
                    How::Dig => (sp[Task::Dig as usize] / 0.25).min(1.8),
                    _ => 1.0,
                };
            let sk = skill[if p.by == How::Dig { 21 } else { 20 }];
            let take = sk / v + haul;
            let r = make_ready(self.k, p.stuff, know, &sp, fuel[0], take);
            let hours = take + grind_h(&r) + cook_h(&r) + if r.soak { 0.12 } else { 0.0 };
            let long = (p.m1 as i32 - p.m0 as i32).rem_euclid(12) as usize + 1;
            src.push(Src { name: p.name.clone(), rate: r.kcal / hours, most: kg * 0.5 * r.kcal / self.people / 12.0, from: p.m0 as usize, months: (long + store(f.keeps) as usize).min(12), craft: [(if p.by == How::Dig { 21 } else { 20 }, take / hours), (28, grind_h(&r) / hours), (29, cook_h(&r) / hours), (0, 0.0)] });
        }
        for (j, b) in self.k.beasts.iter().enumerate() {
            let (kg, common) = self.site.beasts[j];
            if kg <= 0.0 {
                continue;
            }
            let crew = self.people.min(6.0);
            let weapon = (b.near * sp[Task::Near as usize]).max(b.far * sp[Task::Far as usize]).max(b.snare * sp[Task::Snare as usize]);
            let v = b.hour * common * weapon * 1.6 * crew / (crew + b.kg / 130.0);
            let c = if b.snare >= 1.0 { 23 } else { 22 };
            let take = skill[c] / v.max(1e-6) + haul + 0.05 / sp[0];
            let kcal = b.meat * if b.place == 2 { 1000.0 } else { 1400.0 } + b.fat * 8500.0;
            let hours = take + 0.03 * b.meat;
            src.push(Src { name: b.name.clone(), rate: kcal / hours, most: kg * kcal / self.people / 12.0, from: 0, months: 12, craft: [(c, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)] });
        }
        // Sowing.
        for (j, p) in self.k.plants.iter().enumerate() {
            if !p.sow || self.site.fields[j] < 0.05 || !has(know, F::SeedsGrow) {
                continue;
            }
            let Some((part, pt)) = self.k.parts.iter().enumerate().find(|x| x.1.plant as usize == j && self.k.food(x.1.stuff).cooked > 0.0) else { continue };
            let _ = part;
            let bare = if has(know, F::BareGrows) { 1.0 } else { 0.12 };
            let fed = if has(know, F::FeedSoil) { 1.0 } else { 0.7 };
            let kg = p.field * self.site.fields[j] * self.site.soil.min(1.2) * 0.75 * bare * fed;
            let net = kg - p.seed;
            if net <= 0.0 {
                continue;
            }
            let r = make_ready(self.k, pt.stuff, know, &sp, fuel[0], 0.5);
            let dig = if bare < 1.0 { 0.0 } else { 150.0 * each[Task::Dig as usize] * skill[30] };
            let tend = 15.0 * skill[31] + 150.0 * (0.3 / sp[Task::Dig as usize]).powf(0.5).min(2.0) * skill[31];
            let reap = kg * (skill[32] / (pt.hand * (1.0 + 0.5 * (sp[0] - 0.15)) * 2.2) + haul * 0.5);
            let after = net * (grind_h(&r) + cook_h(&r) + if r.soak { 0.12 } else { 0.0 });
            let hours = dig + tend + reap + after;
            let ha = self.site.km2 * 100.0 * 0.25 / self.people;
            src.push(Src { name: format!("sown {}", p.name), rate: net * r.kcal / hours, most: ha * net * r.kcal / 12.0, from: pt.m0 as usize, months: 12, craft: [(30, dig / hours), (31, tend / hours), (32, reap / hours), (28, after / hours)] });
        }
        // Kept animals: milk and meat.
        for b in &self.k.beasts {
            if b.calm < 0.5 || b.milk <= 0.0 || !has(know, F::FedStay) || self.site.beasts[self.k.beasts.iter().position(|x| x.name == b.name).unwrap()].0 <= 0.0 {
                continue;
            }
            let ha_each = b.kg / 40.0 * 1.2;
            let kcal = b.milk * 100.0 * 650.0 * (b.kg / 40.0).powf(0.7) + 0.3 * b.kg * (b.meat * 1400.0 + b.fat * 8500.0);
            let hours = (30.0 * (b.kg / 40.0).powf(0.4) + 8.0) * skill[33];
            let heads = self.site.km2 * 100.0 * (0.2 + 0.6 * self.site.open) / ha_each / self.people;
            src.push(Src { name: format!("kept {}", b.name), rate: kcal / hours, most: heads * kcal / 12.0, from: 0, months: 12, craft: [(33, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)] });
        }
        src.sort_by(|a, b| b.rate.partial_cmp(&a.rate).unwrap());
        let mut open = [need; 12];
        let mut foods = vec![];
        for s in &src {
            // Going without counts as 150 kcal an hour: nobody does work that brings less.
            if s.rate < 150.0 {
                break;
            }
            let mut left = s.most * 12.0;
            let mut got = 0.0;
            for m in 0..s.months {
                let m = (s.from + m) % 12;
                let g = open[m].min(left);
                open[m] -= g;
                left -= g;
                got += g;
            }
            if got > 1.0 {
                let h = got / s.rate / 12.0;
                hours += h;
                for (c, x) in s.craft {
                    craft[c] += h * x;
                }
                foods.push((s.name.clone(), got / 12.0 / need, s.rate));
            }
        }
        let missing: f32 = open.iter().sum::<f32>() / 12.0;
        let fed = 1.0 - missing / need;
        // Food that cannot be found counts as very hard work: 150 kcal an hour.
        hours += missing / 150.0;
        craft[4] += 0.02 * hours;
        craft[2] += 0.05 * hours;
        craft[10] += 0.03 * hours;
        // How long is everything used? Follow what is needed back to what it is made of and made with.
        let mut used = Load::default();
        let direct = [(Task::Grind, craft[28]), (Task::Dig, craft[30] + 0.5 * craft[31] + craft[21]), (Task::CutSoft, craft[32] + 0.3 * craft[20]), (Task::Haul, craft[27]), (Task::Chop, 0.7 * craft[24]), (Task::Near, craft[22]), (Task::Far, craft[22]), (Task::Snare, craft[23])];
        let mut todo: Vec<(DesignId, f32)> = uses.iter().map(|u| (u.0, u.1 * self.people)).collect();
        for (t, h) in direct {
            used.task[t as usize] += h * self.people;
            let d = tool[t as usize];
            if d != NONE {
                todo.push((d, h * self.people * Load::share(n.t.get(d).can.life, n.t.months(d), h * self.people)));
            }
        }
        let mut steps = 0;
        while let Some((d, q)) = todo.pop() {
            steps += 1;
            if steps > 4000 || q < 1e-5 || way[d as usize] == u32::MAX {
                continue;
            }
            let mut t = book.ways[way[d as usize] as usize];
            t.place = place;
            let work = tool_work(n, &t);
            if let Some(w) = work {
                if t.with == NONE {
                    t.with = tool[w as usize];
                }
            }
            let mut r = n.attempt(&t);
            if r.is_err() {
                if let Some(w) = work {
                    t.with = hard_tool[w as usize];
                    r = n.attempt(&t);
                }
            }
            let Ok(o) = r else { continue };
            let runs = q / o.made[0].1.max(0.001);
            craft[special(n, &t)] += runs * o.hours / self.people;
            for &(x, y) in &o.uses {
                todo.push((x, y * runs));
            }
            for &(x, u) in &o.wears {
                match (work, x == t.with) {
                    (Some(w), true) => used.task[w as usize] += u * runs,
                    _ => *used.thing.entry(x).or_default() += u * runs,
                }
                todo.push((x, u * runs / n.t.get(x).can.life.max(0.2)));
            }
        }
        Living { load: used, hours, fed, cost, way, depth, tool, each, hard: hard_tool, craft, foods, uses, goods }
    }
}

/// The storey of everything that is known: the length of the shortest chain that leads to it from bare hands,
/// where each link can only be made with something from the link before.
pub fn storeys(n: &mut Nature, book: &Book, place: u8) -> Vec<u16> {
    const NO: u16 = u16::MAX;
    let mut depth: Vec<u16> = vec![NO; n.t.list.len()];
    for d in 0..depth.len() {
        // What nature gives. A stuff made in a fire is not among them.
        if n.t.is_bulk(d as DesignId) {
            let s = n.t.stuff_of(d as DesignId).unwrap();
            let x = n.m.get(s);
            if x.kind == world::matter::Kind::Living && x.name != "leather" || n.m.raw.iter().any(|r| r.stuff == s) {
                depth[d] = 0;
            }
        }
    }
    for round in 1..=80u16 {
        let mut new = false;
        // Tools that exist by now, the simplest first, for each kind of work.
        // Of tools that would give the same result, one is enough.
        let mut tools: Vec<Vec<DesignId>> = vec![vec![NONE]; TASKS];
        let mut alike: std::collections::HashSet<(usize, i32, i32, i32, i32)> = Default::default();
        for t in 0..TASKS {
            for d in 0..n.t.list.len() {
                if depth.get(d).map_or(false, |x| *x < round) {
                    let x = n.t.get(d as DesignId);
                    if x.speed[t] > HANDS[t] || x.can.rough > 0.4 && t == Task::Peck as usize {
                        let c = &x.can;
                        let step = |v: f32| (v.max(0.01).ln() * 2.0).round() as i32;
                        let kind = (c.edge > 0.0) as i32 + 2 * (c.turn > 0.0 && c.turn_kg > 0.3) as i32 + 4 * (c.saw > 0.0) as i32 + 8 * (c.mill > 0.0) as i32 + 16 * (c.edge_tough > 20.0) as i32;
                        if alike.insert((t, step(c.edge_hard), step(c.blow), c.fine as i32 * 40 + kind, step(c.rough))) {
                            tools[t].push(d as DesignId);
                        }
                    }
                }
            }
        }
        for t in &book.ways {
            let mut t = *t;
            t.place = place;
            let have = |d: DesignId, depth: &Vec<u16>| d == NONE || depth.get(d as usize).map_or(false, |x| *x < round);
            if !have(t.on, &depth) || !have(t.also, &depth) || !have(t.fuel, &depth) || !have(t.with, &depth) {
                continue;
            }
            let work = tool_work(n, &t);
            let options: Vec<DesignId> = if t.with == NONE && work.is_some() { tools[work.unwrap() as usize].clone() } else { vec![t.with] };
            for w in options {
                t.with = w;
                if let Ok(o) = n.attempt(&t) {
                    depth.resize(n.t.list.len(), NO);
                    for &(d, _) in &o.made {
                        if depth[d as usize] == NO {
                            depth[d as usize] = round;
                            new = true;
                        }
                    }
                }
            }
        }
        if !new {
            break;
        }
    }
    depth
}

fn n_has_closed(n: &Nature, cost: &[f32]) -> bool {
    let _ = (n, cost);
    true
}
