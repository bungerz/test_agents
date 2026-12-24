//! The perfect planner: people who always make the best choice, for test worlds only.
//! Given everything that is known, how many hours a month does one person need to live well at a place?

use std::collections::HashMap;
use world::acts::{Act, Nature, Try};
use world::land::{Land, KM2};
use world::laws::{has, Laws, L};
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
            power: Power { water, wind, beasts: 0.0 }, stones, hard_wood: pf("oak") + pf("hazel") * 0.3 + pf("linden and willow") * 0.5, soft_wood: pf("pine"),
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
    pub laws: Laws,
}

/// Kinds of skill. Practice in one does not help the others.
pub const CRAFTS: usize = 40;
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
pub const CRAFT_NAMES: [&str; CRAFTS] = [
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
    pub craft: [f32; CRAFTS],
    pub foods: Vec<(String, f32, f32)>,
    /// things used for living: what, how many a month for each person
    pub uses: Vec<(DesignId, f32)>,
    /// the best thing for each want, and its cost in hours a month
    pub goods: [(DesignId, f32); GOODS],
}

pub const GOODS: usize = 5;
pub const GOOD_NAMES: [&str; GOODS] = ["clothes", "roof", "store", "cooking pot", "fine thing"];
/// How much of this want one such thing fills.
pub fn good_for(c: &Can, g: usize, know: Laws) -> f32 {
    match g {
        0 if c.bendy > 0.5 && c.kg < 12.0 && has(know, L::FurWarms) => c.warm,
        1 if c.room > 2.0 && has(know, L::CoverDry) => c.cover,
        2 if (c.closed > 0.5 || c.kg < 60.0) && has(know, L::Hollow) => c.dry.min(20000.0),
        3 if c.heat_ok > 650.0 && has(know, L::Tight) && c.wet > 0.5 => c.wet,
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
        let mut skill = [1.0f32; CRAFTS];
        let mut out = self.pass(n, book, &skill);
        for _ in 0..2 {
            for c in 0..CRAFTS {
                let total = out.craft[c] * self.people;
                skill[c] = practised(total.min(180.0));
            }
            out = self.pass(n, book, &skill);
        }
        out
    }

    fn pass(&self, n: &mut Nature, book: &Book, skill: &[f32; CRAFTS]) -> Living {
        let know = book.laws;
        let mut size = n.t.list.len();
        let mut cost = vec![FAR; size];
        let mut way = vec![u32::MAX; size];
        let mut depth = vec![0u16; size];
        let mut tool = [NONE; TASKS];
        let mut hard_tool = [NONE; TASKS];
        let mut hard_each = [FAR; TASKS];
        let mut each: [f32; TASKS] = std::array::from_fn(|i| if HANDS[i] > 0.0 { 1.0 / HANDS[i] } else { FAR });
        let (hard, soft) = (n.bulk("hard wood"), n.bulk("soft wood"));
        let pullers = has(know, L::FedStay) && self.k.beasts.iter().zip(&self.site.beasts).any(|(b, s)| b.pull >= 1.0 && b.calm >= 0.4 && s.0 > 0.0);
        let place = Power { beasts: if pullers { 2.0 } else { 0.0 }, ..self.site.power }.code();
        let power = Power::from_code(place);
        let mut fuel = [0.06f32; 1];
        for round in 0..5 {
            // Raw matter.
            let haul = each[Task::Haul as usize] * skill[27].max(0.8);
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
            for (&s, &(top, km, loose, deep)) in &self.site.stones {
                let d = n.t.bulk(&n.m, s);
                let dig = if loose { each[Task::Dig as usize] / 1600.0 * skill[25] } else { (each[Task::Mine as usize] * 4.0 * skill[26]).min(FAR) };
                // What lies on top is soon picked up. Rare things in the ground mean moving much rock for little.
                raw(d, (pick_up(top) * 3.0).min((dig + 0.02) * (1.0 + 2e6 / deep.max(1.0))) + haul * km);
            }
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
                + if has(know, L::FedStay) { self.site.km2 * 30.0 / self.people / 12.0 } else { 0.0 };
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
                let mut h = o.hours * skill[craft_of(n, &t)];
                let mut deep = 0u16;
                for &(d, q) in &o.uses {
                    let c = if d == t.fuel && (d == hard || d == soft) { fuel[0] } else { cost[d as usize] };
                    h += c * q;
                    deep = deep.max(depth[d as usize]);
                }
                for &(d, u) in &o.wears {
                    let life = n.t.get(d).can.life.max(0.2);
                    h += cost[d as usize] * u / life;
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
                let wear = 1.0 + cost[d] / x.can.life.max(0.2);
                for t in 0..TASKS {
                    if sp[t] > HANDS[t] {
                        let e = wear / sp[t];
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
        let mut craft = [0.0f32; CRAFTS];
        let mut uses: Vec<(DesignId, f32)> = vec![];

        // A good life: warm clothes, a roof, stores, pots, something fine to wear, fuel, and things carried where they are wanted.
        // Units each person wants to have, and what going without costs in trouble (hours a month, my estimate).
        let worst = self.site.warmth.iter().map(|w| cold(*w)).fold(0.0, f32::max);
        let year: f32 = self.site.warmth.iter().map(|w| cold(*w)).sum::<f32>() / 12.0;
        let wants: [(f32, f32, usize); GOODS] = [(1.6 * (1.0 + worst), 10.0 + 10.0 * worst, 9), (8.0, 12.0, 11), (150.0, 8.0, 5), (2.0, 6.0, 5), (0.05, 2.0, 6)];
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
            if !p.sow || self.site.fields[j] < 0.05 || !has(know, L::SeedsGrow) {
                continue;
            }
            let Some((part, pt)) = self.k.parts.iter().enumerate().find(|x| x.1.plant as usize == j && self.k.food(x.1.stuff).cooked > 0.0) else { continue };
            let _ = part;
            let bare = if has(know, L::BareGrows) { 1.0 } else { 0.12 };
            let fed = if has(know, L::FeedSoil) { 1.0 } else { 0.7 };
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
            if b.calm < 0.5 || b.milk <= 0.0 || !has(know, L::FedStay) || self.site.beasts[self.k.beasts.iter().position(|x| x.name == b.name).unwrap()].0 <= 0.0 {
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
        Living { hours, fed, cost, way, depth, tool, each, hard: hard_tool, craft, foods, uses, goods }
    }
}

fn n_has_closed(n: &Nature, cost: &[f32]) -> bool {
    let _ = (n, cost);
    true
}
