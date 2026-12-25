//! Plants and animals: wild stocks that grow, shrink and learn to flee; sown ground; kept animals.
//! Young are a little like their parents, so what people eat, save and breed slowly changes the kinds they live with.

use crate::land::{Land, KM2};
use crate::luck::Luck;
use crate::matter::{Kind, Matter, Props, Stuff, StuffId, Table};
use crate::things::{Task, TASKS};
use serde::{Deserialize, Serialize};

/// What a body gets from 1 kg.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Food {
    pub raw: f32,
    pub cooked: f32,
    /// hours to shell, husk or clean 1 kg
    pub free: f32,
    /// gives little unless ground
    pub grind: bool,
    /// makes ill unless soaked
    pub bitter: bool,
    /// months it lasts when dry, and when not
    pub keeps: f32,
    pub meat: bool,
    pub seed_of: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum How {
    None,
    Soft,
    Dig,
    Chop,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Plant {
    pub name: String,
    pub temp: (f32, f32),
    pub rain: (f32, f32),
    pub wet: bool,
    /// lives on the shore
    pub shore: bool,
    pub open: bool,
    pub tree: bool,
    pub sow: bool,
    pub field: f32,
    pub seed: f32,
    pub back: f32,
}
/// One thing that can be taken from a wild plant.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub plant: u8,
    pub stuff: StuffId,
    pub per_km2: f32,
    pub m0: u8,
    pub m1: u8,
    pub hand: f32,
    pub by: How,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Beast {
    pub name: String,
    pub temp: (f32, f32),
    pub rain: (f32, f32),
    pub place: u8,
    pub open: f32,
    pub per_km2: f32,
    pub kg: f32,
    pub young: f32,
    pub near: f32,
    pub far: f32,
    pub snare: f32,
    pub hour: f32,
    pub flee: f32,
    pub calm: f32,
    pub meat: f32,
    pub fat: f32,
    pub hide: f32,
    pub bone: f32,
    pub horn: f32,
    pub sinew: f32,
    pub wool: f32,
    pub milk: f32,
    pub pull: f32,
    pub grass: f32,
    pub seeds: f32,
    pub meats: f32,
    pub danger: f32,
}

/// Fixed facts about the living kinds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Kinds {
    pub plants: Vec<Plant>,
    pub parts: Vec<Part>,
    pub beasts: Vec<Beast>,
    /// by stuff id; zero for what is not food
    pub food: Vec<Food>,
    pub meat: StuffId,
    pub fish: StuffId,
    pub milk: StuffId,
    pub fat: StuffId,
}
pub const NO_KIND: u8 = 255;

impl Kinds {
    pub fn new(m: &mut Matter) -> Self {
        let mut k = Kinds { plants: vec![], parts: vec![], beasts: vec![], food: vec![], meat: 0, fish: 0, milk: 0, fat: 0 };
        let t = Table::new(include_str!("../data/plants.csv"));
        for r in &t.rows {
            let n = |c: &str| t.num(r, c);
            k.plants.push(Plant { name: r[0].clone(), temp: (n("t0"), n("t1")), rain: (n("r0"), n("r1")), wet: n("wet") == 1.0, shore: n("wet") == 2.0, open: n("open") > 0.5, tree: n("tree") > 0.5, sow: n("sow") > 0.5, field: n("field"), seed: n("seed"), back: n("back") });
        }
        let mut foods: Vec<(StuffId, Food)> = vec![];
        let mut add = |m: &mut Matter, name: &str, f: Food| -> StuffId {
            let p = Props { dens: 700.0, hard: 1.0, tough: 0.5, strong: 0.5, stiff: 0.01, burn: 15.0, conduct: 0.2, rots: f.keeps, big: 1.0, ..Default::default() };
            let id = m.find(name).unwrap_or_else(|| m.add_named(Stuff { name: name.into(), kind: Kind::Food, mix: vec![], p, fired: 0.0 }));
            foods.push((id, f));
            id
        };
        let t = Table::new(include_str!("../data/parts.csv"));
        for r in &t.rows {
            let n = |c: &str| t.num(r, c);
            let plant = k.plants.iter().position(|p| p.name == t.text(r, "of")).unwrap() as u8;
            let seed_of = if k.plants[plant as usize].sow && t.text(r, "stuff").is_empty() { plant } else { NO_KIND };
            let stuff = if t.text(r, "stuff").is_empty() {
                add(m, &r[0], Food { raw: n("raw"), cooked: n("cooked"), free: n("free"), grind: n("grind") > 0.5, bitter: n("bitter") > 0.5, keeps: n("keeps"), meat: false, seed_of })
            } else {
                m.id(t.text(r, "stuff"))
            };
            let by = match t.text(r, "by") { "soft" => How::Soft, "dig" => How::Dig, "chop" => How::Chop, _ => How::None };
            k.parts.push(Part { name: r[0].clone(), plant, stuff, per_km2: n("per_km2"), m0: n("m0") as u8, m1: n("m1") as u8, hand: n("hand"), by });
        }
        // Meat, fat and milk of all kinds of animals are close enough to be one stuff each (values from food tables).
        k.meat = add(m, "meat", Food { raw: 1000.0, cooked: 1400.0, keeps: 0.4, meat: true, seed_of: NO_KIND, ..Default::default() });
        k.fish = add(m, "fish meat", Food { raw: 800.0, cooked: 1000.0, keeps: 0.3, meat: true, seed_of: NO_KIND, ..Default::default() });
        k.milk = add(m, "milk", Food { raw: 650.0, cooked: 650.0, keeps: 0.2, meat: true, seed_of: NO_KIND, ..Default::default() });
        k.fat = add(m, "fat", Food { raw: 7500.0, cooked: 8500.0, keeps: 6.0, meat: true, seed_of: NO_KIND, ..Default::default() });
        let t = Table::new(include_str!("../data/animals.csv"));
        for r in &t.rows {
            let n = |c: &str| t.num(r, c);
            k.beasts.push(Beast {
                name: r[0].clone(), temp: (n("t0"), n("t1")), rain: (n("r0"), n("r1")), place: n("wet") as u8, open: n("open"), per_km2: n("per_km2"), kg: n("kg"),
                young: n("young"), near: n("near"), far: n("far"), snare: n("snare"), hour: n("hour"), flee: n("flee"), calm: n("calm"), meat: n("meat"), fat: n("fat"),
                hide: n("hide"), bone: n("bone"), horn: n("horn"), sinew: n("sinew"), wool: n("wool"), milk: n("milk"), pull: n("pull"), grass: n("grass"), seeds: n("seeds"), meats: n("meats"), danger: n("danger"),
            });
        }
        k.food = vec![Food { seed_of: NO_KIND, ..Default::default() }; m.stuffs.len()];
        for (id, f) in foods {
            k.food[id as usize] = f;
        }
        k
    }
    /// Mixes up which plant feeds how well, how it has to be prepared, and how well it does when sown.
    pub fn mix_up(&mut self, seed: u64) {
        let mut l = Luck::new(seed, 0, 0, 4712);
        let ids: Vec<usize> = (0..self.food.len()).filter(|&i| self.food[i].cooked > 0.0 && !self.food[i].meat).collect();
        for i in (1..ids.len()).rev() {
            let (a, b) = (ids[i], ids[l.below(i + 1)]);
            let (x, y) = (self.food[a], self.food[b]);
            self.food[a] = Food { seed_of: x.seed_of, ..y };
            self.food[b] = Food { seed_of: y.seed_of, ..x };
        }
        let sown: Vec<usize> = (0..self.plants.len()).filter(|&i| self.plants[i].sow).collect();
        for i in (1..sown.len()).rev() {
            let (a, b) = (sown[i], sown[l.below(i + 1)]);
            let (x, y) = ((self.plants[a].field, self.plants[a].seed, self.plants[a].back), (self.plants[b].field, self.plants[b].seed, self.plants[b].back));
            (self.plants[a].field, self.plants[a].seed, self.plants[a].back) = y;
            (self.plants[b].field, self.plants[b].seed, self.plants[b].back) = x;
        }
        for i in (1..self.beasts.len()).rev() {
            let j = l.below(i + 1);
            let (x, y) = ((self.beasts[i].calm, self.beasts[i].wool, self.beasts[i].milk), (self.beasts[j].calm, self.beasts[j].wool, self.beasts[j].milk));
            (self.beasts[i].calm, self.beasts[i].wool, self.beasts[i].milk) = y;
            (self.beasts[j].calm, self.beasts[j].wool, self.beasts[j].milk) = x;
        }
    }
    #[inline]
    pub fn food(&self, s: StuffId) -> Food {
        self.food.get(s as usize).copied().unwrap_or(Food { seed_of: NO_KIND, ..Default::default() })
    }
    /// kcal a body gets from 1 kg, given what was done to it.
    pub fn kcal(&self, s: StuffId, cooked: bool, ground: bool, soaked: bool) -> f32 {
        let f = self.food(s);
        if f.bitter && !soaked {
            return f.raw * 0.25; // little can be eaten before it makes ill
        }
        let mut v = if cooked { f.cooked } else { f.raw };
        if f.grind && !ground {
            v = if cooked { v * 0.55 } else { v * 0.5 };
        }
        v
    }
}

fn fits(x: f32, r: (f32, f32)) -> f32 {
    let soft = (r.1 - r.0) * 0.25;
    ((x - r.0) / soft + 0.5).clamp(0.0, 1.0) * ((r.1 - x) / soft + 0.5).clamp(0.0, 1.0)
}

/// How a line of plants or animals kept by people differs from the wild ones (0 = wild).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Line {
    pub kind: u8,
    /// bigger seeds or bodies
    pub big: f32,
    /// ears that hold their seeds until cut; animals that stay calm
    pub hold: f32,
    /// more wool, more milk
    pub wool: f32,
    pub milk: f32,
}

/// Ground where someone changed what grows.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Patch {
    pub sq: u16,
    /// who worked it last. Only a memory of who was seen there.
    pub by: u32,
    /// 0 to 1: how much of it nature or feet keep bare: fresh mud by a river, trodden and dunged ground round the homes
    pub bare: f32,
    pub ha: f32,
    pub line: Line,
    /// kg of seed in the ground (0: nothing sown)
    pub sown: f32,
    pub sown_month: u8,
    /// 0 to 1: how well loosened and cleared
    pub ready: f32,
    /// 1 = good new ground
    pub soil: f32,
    pub water: f32,
    pub weeded: f32,
    pub fenced: f32,
    /// kg standing ripe, and how much stood there when it became ripe
    pub ripe: f32,
    pub stood: f32,
    /// share of it that came of water led here
    pub led: f32,
    pub idle: u16,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Life {
    /// by square, then part or animal: kg there now
    pub parts: Vec<f32>,
    pub beasts: Vec<f32>,
    /// how shy the animals are, 0 to 1
    pub shy: Vec<f32>,
    /// kg of standing wood by square, and the share of the woods still there
    pub wood: Vec<f32>,
    pub wood_full: Vec<f32>,
    pub np: usize,
    pub nb: usize,
    /// how well each plant and animal does in each square, 0 to 1
    pub plant_fit: Vec<f32>,
    pub beast_full: Vec<f32>,
    pub npl: usize,
    /// share of each square that fields leave to wild plants, of the pasture that kept animals leave to wild ones, and of the nuts that kept pigs leave
    pub wild: Vec<[f32; 3]>,
}

impl Life {
    pub fn new(k: &Kinds, land: &Land, seed: u64) -> Self {
        let n = land.sq.len();
        let mut l = Life { np: k.parts.len(), nb: k.beasts.len(), npl: k.plants.len(), ..Default::default() };
        let mut luck = Luck::new(seed, 0, 0, 2);
        // What lives in one land need not live in another. Fish swim everywhere.
        let (grow, live) = (Land::natives(seed, 34, land.lands, k.plants.len(), 0.55), Land::natives(seed, 35, land.lands, k.beasts.len(), 0.55));
        for i in 0..n {
            let s = land.sq[i];
            for p in &k.plants {
                let mut f = if s.land { fits(s.warm, p.temp) * fits(s.rain, p.rain) } else { 0.0 };
                f *= if p.shore { if s.coast { 1.0 } else if s.river > 1.0 { 0.08 } else { 0.0 } } else if p.wet { s.wet } else if p.open { s.open } else if p.tree { 1.0 - s.open * 0.9 } else { 0.4 + 0.6 * (1.0 - s.open) };
                // Not every kind made it to every place.
                f *= if luck.chance(0.85) { luck.between(0.4, 1.3) } else { 0.0 };
                l.plant_fit.push(f.min(1.2));
            }
            for b in &k.beasts {
                let mut f = if s.land { fits(s.warm, b.temp) * fits(s.rain, b.rain) } else { 0.0 };
                f *= match b.place {
                    2 => 0.0,
                    1 => (s.wet * 25.0).min(1.5),
                    _ => 1.0 - (b.open - s.open).abs() * 0.8,
                };
                if b.place == 2 && s.land {
                    f = (s.river / 6.0).min(2.0) * 0.15 + if s.coast { 0.5 } else { 0.0 };
                }
                f *= luck.between(0.5, 1.4);
                l.beast_full.push((f * b.per_km2 * KM2).max(0.0));
            }
            l.wood_full.push(if s.land { (1.0 - s.open * 0.93) * KM2 * 1.2e7 * fits(s.warm, (-2.0, 26.0)) } else { 0.0 });
        }
        // Where one kind is missing others take its room: a land with fewer kinds is not a poorer one.
        let plant_kcal: Vec<f32> = (0..l.npl).map(|x| k.parts.iter().filter(|p| p.plant as usize == x).map(|p| p.per_km2 * k.food(p.stuff).cooked).sum()).collect();
        for here in 0..if land.lands > 1 { land.lands as usize } else { 0 } {
            let sq: Vec<usize> = (0..n).filter(|&i| land.part[i] as usize == here).collect();
            let stays = |x: usize| grow[here][x] || k.plants[x].shore;
            let sum = |all: bool| sq.iter().map(|&i| (0..l.npl).filter(|&x| all || stays(x)).map(|x| l.plant_fit[i * l.npl + x] * plant_kcal[x]).sum::<f32>()).sum::<f32>();
            let more = (sum(true) / sum(false).max(1.0)).min(4.0);
            for &i in &sq { for x in 0..l.npl { l.plant_fit[i * l.npl + x] *= if !stays(x) { 0.0 } else if k.plants[x].shore { 1.0 } else { more }; } }
            let stays = |x: usize| live[here][x] || k.beasts[x].place == 2;
            let sum = |all: bool| sq.iter().map(|&i| (0..l.nb).filter(|&x| k.beasts[x].place != 2 && (all || stays(x))).map(|x| l.beast_full[i * l.nb + x] * k.beasts[x].young).sum::<f32>()).sum::<f32>();
            let more = (sum(true) / sum(false).max(1.0)).min(4.0);
            for &i in &sq { for x in 0..l.nb { l.beast_full[i * l.nb + x] *= if !stays(x) { 0.0 } else if k.beasts[x].place == 2 { 1.0 } else { more }; } }
        }
        l.parts = vec![0.0; n * l.np];
        l.beasts = l.beast_full.clone();
        l.shy = vec![0.0; n * l.nb];
        l.wood = l.wood_full.clone();
        l.wild = vec![[1.0; 3]; n];
        l
    }

    /// One month of growing, rotting, breeding and calming down. `wet_year`: rain this year compared with usual, by square.
    pub fn month(&mut self, k: &Kinds, land: &Land, month: usize, wet_year: &dyn Fn(usize) -> f32) {
        let n = land.sq.len();
        for i in 0..n {
            if !land.sq[i].land {
                continue;
            }
            let wet = wet_year(i);
            let [free, pasture, nuts] = self.wild[i];
            let woods = if self.wood_full[i] > 0.0 { (self.wood[i] / self.wood_full[i]).min(1.0) } else { 0.0 };
            for (j, p) in k.parts.iter().enumerate() {
                let x = &mut self.parts[i * self.np + j];
                let plant = &k.plants[p.plant as usize];
                let fit = self.plant_fit[i * self.npl + p.plant as usize];
                let long = ((p.m1 as i32 - p.m0 as i32).rem_euclid(12) + 1) as f32;
                let on = (month as i32 - p.m0 as i32).rem_euclid(12) < long as i32;
                if on && fit > 0.0 {
                    let year = p.per_km2 * KM2 * fit * if plant.tree { woods } else { 1.0 } * if plant.wet { 1.0 } else { wet.powf(0.8) } * free * if plant.tree { nuts } else { 1.0 };
                    // Most is there at the start of the season; the rest comes slowly.
                    let first = month == p.m0 as usize;
                    *x = (*x + year * if long <= 1.0 { 1.0 } else if long >= 12.0 { 1.0 / 12.0 } else if first { 0.5 } else { 0.5 / (long - 1.0) }).min(year);
                } else {
                    *x *= 0.25;
                }
            }
            for (j, b) in k.beasts.iter().enumerate() {
                let c = i * self.nb + j;
                let full = self.beast_full[c] * if b.place == 2 { 1.0 } else { (0.4 + 0.6 * wet).min(1.2) } * if b.open < 0.5 && b.place == 0 { 0.3 + 0.7 * woods } else { 1.0 } * if b.place == 0 { pasture } else { 1.0 };
                let x = self.beasts[c];
                if full > 0.0 {
                    self.beasts[c] = (x + b.young / 12.0 * x * (1.0 - x / full)).max(0.0);
                }
                self.shy[c] *= 0.97;
            }
            if self.wood[i] < self.wood_full[i] {
                self.wood[i] += self.wood_full[i] * 0.0015 * (0.05 + self.wood[i] / self.wood_full[i]).min(1.0);
            }
        }
        // Animals wander to where there is more room.
        if month % 3 == 0 {
            for i in 0..n {
                if !land.sq[i].land {
                    continue;
                }
                let next: Vec<usize> = land.near(i).filter(|&j| j > i).collect();
                for b in 0..self.nb {
                    for &j in &next {
                        let (ci, cj) = (i * self.nb + b, j * self.nb + b);
                        let (fi, fj) = (self.beast_full[ci], self.beast_full[cj]);
                        if fi <= 0.0 || fj <= 0.0 {
                            continue;
                        }
                        let d = 0.04 * (self.beasts[ci] / fi - self.beasts[cj] / fj) * fi.min(fj);
                        self.beasts[ci] -= d;
                        self.beasts[cj] += d;
                    }
                }
            }
        }
    }

    /// One season of growing, rotting, breeding and calming down in one square. `wet`: rain this year compared with usual.
    /// `parts`, `beasts`, `shy`: what is in this square.
    pub fn season(&mut self, k: &Kinds, i: usize, quarter: usize, wet: f32) {
        let [free, pasture, nuts] = self.wild[i];
        let woods = if self.wood_full[i] > 0.0 { (self.wood[i] / self.wood_full[i]).min(1.0) } else { 0.0 };
        for (j, p) in k.parts.iter().enumerate() {
            let x = &mut self.parts[i * self.np + j];
            let plant = &k.plants[p.plant as usize];
            let fit = self.plant_fit[i * self.npl + p.plant as usize];
            if fit <= 0.0 {
                continue;
            }
            let long = (p.m1 as i32 - p.m0 as i32).rem_euclid(12) + 1;
            let on = (0..3).filter(|m| (quarter as i32 * 3 + m - p.m0 as i32).rem_euclid(12) < long).count() as f32;
            if on > 0.0 {
                let year = p.per_km2 * KM2 * fit * if plant.tree { woods } else { 1.0 } * if plant.wet { 1.0 } else { wet.powf(0.8) } * free * if plant.tree { nuts } else { 1.0 };
                *x = (*x + year * on / long as f32).min(year);
            } else {
                *x *= 0.05;
            }
        }
        for (j, b) in k.beasts.iter().enumerate() {
            let c = i * self.nb + j;
            let full = self.beast_full[c] * if b.place == 2 { 1.0 } else { (0.4 + 0.6 * wet).min(1.2) } * if b.open < 0.5 && b.place == 0 { 0.3 + 0.7 * woods } else { 1.0 } * if b.place == 2 { 1.0 } else { pasture };
            let x = self.beasts[c];
            if full > 0.0 {
                self.beasts[c] = (x + b.young / 4.0 * x * (1.0 - x / full)).max(0.0);
            }
            self.shy[c] *= 0.91;
        }
        if self.wood[i] < self.wood_full[i] {
            self.wood[i] += self.wood_full[i] * 0.0045 * (0.05 + self.wood[i] / self.wood_full[i]).min(1.0);
        }
    }
    /// Animals wander to where there is more room.
    pub fn wander(&mut self, land: &Land) {
        for i in 0..land.sq.len() {
            if !land.sq[i].land {
                continue;
            }
            for j in land.near(i).filter(|&j| j > i) {
                for b in 0..self.nb {
                    let (ci, cj) = (i * self.nb + b, j * self.nb + b);
                    let (fi, fj) = (self.beast_full[ci], self.beast_full[cj]);
                    if fi <= 0.0 || fj <= 0.0 {
                        continue;
                    }
                    let d = 0.04 * (self.beasts[ci] / fi - self.beasts[cj] / fj) * fi.min(fj);
                    self.beasts[ci] -= d;
                    self.beasts[cj] += d;
                }
            }
        }
    }

    /// kg an hour of picking this part here now, before carrying it home.
    pub fn picking(&self, k: &Kinds, i: usize, part: usize, speed: &[f32; TASKS]) -> f32 {
        let p = &k.parts[part];
        let have = self.parts[i * self.np + part];
        let thick = p.per_km2 * KM2 * if k.plants[p.plant as usize].wet { 0.03 } else { 0.6 };
        let v = p.hand * (have / thick).min(1.3).powf(0.6);
        v * match p.by {
            How::None => 1.0,
            How::Soft => {
                let c = speed[Task::CutSoft as usize];
                if p.stuff_only() { 0.3 + 0.9 * c.min(2.5) } else { 1.0 + 0.5 * (c - 0.15) }
            }
            How::Dig => (speed[Task::Dig as usize] / 0.25).min(1.8),
            How::Chop => 0.5 + (speed[Task::Chop as usize] / 20.0).min(2.5),
        }
    }
    /// kg of live animal an hour brought down here now by one of `crew` hunters.
    pub fn hunting(&self, k: &Kinds, i: usize, beast: usize, speed: &[f32; TASKS], crew: f32) -> f32 {
        let b = &k.beasts[beast];
        let c = i * self.nb + beast;
        let common = b.per_km2 * KM2 * if b.place == 2 { 0.5 } else { 0.8 };
        let weapon = (b.near * speed[Task::Near as usize]).max(b.far * speed[Task::Far as usize]).max(b.snare * speed[Task::Snare as usize]);
        // A big animal needs several people to surround and bring down.
        let need = b.kg / 130.0;
        b.hour * (self.beasts[c] / common).min(1.5) * (1.0 - 0.75 * self.shy[c]) * weapon * 1.6 * crew / (crew + need)
    }
    pub fn take_part(&mut self, i: usize, part: usize, kg: f32) -> f32 {
        let x = &mut self.parts[i * self.np + part];
        let t = kg.min(*x * 0.9).max(0.0);
        *x -= t;
        t
    }
    pub fn take_beast(&mut self, k: &Kinds, i: usize, beast: usize, kg: f32) -> f32 {
        let c = i * self.nb + beast;
        let t = kg.min(self.beasts[c] * 0.6).max(0.0);
        if self.beasts[c] > 0.0 {
            self.shy[c] = (self.shy[c] + k.beasts[beast].flee * 1.5 * t / self.beast_full[c].max(1.0)).min(1.0);
        }
        self.beasts[c] -= t;
        t
    }
}

impl Part {
    /// Not food: taken for its stuff.
    pub fn stuff_only(&self) -> bool {
        matches!(self.by, How::Soft) && !self.name.contains("seed") && self.name != "lentils"
    }
}

/// How well a sown plant does with this warmth and rain, and with this much water brought to it (0 to 1).
pub fn grows(p: &Plant, warm: f32, rain: f32, water: f32) -> f32 {
    fits(warm, p.temp) * fits((rain + 500.0 * water).min(rain.max(0.5 * (p.rain.0 + p.rain.1))), p.rain)
}

impl Patch {
    /// What this ground gives in kg per ha if all goes on as it is, for a year with this much rain.
    pub fn promise(&self, k: &Kinds, warm: f32, rain: f32) -> f32 {
        let p = &k.plants[self.line.kind as usize];
        let grow = grows(p, warm, rain, self.water);
        // Seeds thrown on unbroken ground mostly fail.
        let ground = 0.08 + 0.92 * self.ready.max(0.75 * self.bare);
        let clean = 0.55 + 0.45 * self.weeded.max(0.5 * self.bare);
        let eaten = 0.75 + 0.25 * self.fenced;
        let enough = (self.sown / (p.seed * self.ha).max(0.01)).min(1.0).powf(0.7);
        p.field * (1.0 + 1.6 * self.line.big) * grow * ground * clean * eaten * enough * self.soil.min(1.3)
    }
    /// After harvest: the ground is poorer (or richer, for some plants).
    pub fn tire(&mut self, k: &Kinds, kg_per_ha: f32) {
        let p = &k.plants[self.line.kind as usize];
        self.soil = (self.soil - 0.055 * p.back * kg_per_ha / 700.0).clamp(0.15, 1.4);
    }
    /// How much faster than in the wild the ripe part is taken from a full field.
    pub fn reaping(&self, kg_per_ha: f32) -> f32 {
        reaped(kg_per_ha, self.line.hold)
    }
}

/// A dense field is cut faster than scattered plants: about 200 hours for 1 ha with 700 kg once the seeds hold on (Allen 2024).
pub fn reaped(kg_per_ha: f32, hold: f32) -> f32 {
    (0.8 + 1.7 * (kg_per_ha / 700.0).min(3.0)) * (1.0 + 0.6 * hold)
}

/// Selection: what people do with a line decides which young are kept.
pub fn select(l: &mut Line, cut_with_blade: bool, kept_best: bool) {
    let hold = if cut_with_blade { 0.012 } else { 0.002 };
    l.hold += hold * (1.0 - l.hold);
    l.big += if kept_best { 0.012 } else { 0.003 } * (1.0 - l.big);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::Nature;
    use crate::things::HANDS;

    #[test]
    fn the_land_feeds_a_few_gatherers_and_not_many() {
        let mut n = Nature::new();
        let k = Kinds::new(&mut n.m);
        for seed in 1..=4 {
            let land = Land::new(seed, 48, 48, &n.m, 1);
            let mut life = Life::new(&k, &land, seed);
            let sq = land.sq.iter().filter(|s| s.land).count();
            // kcal of wild food that grows in a year on all the land
            let mut kcal = vec![0.0f32; k.parts.len()];
            for i in 0..land.sq.len() {
                for (j, p) in k.parts.iter().enumerate() {
                    kcal[j] += p.per_km2 * KM2 * life.plant_fit[i * life.npl + p.plant as usize] * k.kcal(p.stuff, true, true, true);
                }
            }
            let game: f32 = (0..land.sq.len()).flat_map(|i| (0..k.beasts.len()).map(move |b| (i, b))).map(|(i, b)| life.beast_full[i * life.nb + b] * k.beasts[b].young * 0.25 * (k.beasts[b].meat * 1400.0 + k.beasts[b].fat * 8500.0)).sum();
            let person = 750_000.0;
            let area = sq as f32 * KM2;
            let words: Vec<String> = k.parts.iter().zip(&kcal).filter(|x| *x.1 > 0.0).map(|(p, x)| format!("{} {:.2}", p.name, x / person / area)).collect();
            println!("seed {seed}: {sq} land squares, people per km2 each food could feed: game {:.2}, {}", game / person / area, words.join(", "));
            for m in 0..12 {
                life.month(&k, &land, m, &|_| 1.0);
            }
            let (warm, rain): (Vec<f32>, Vec<f32>) = land.sq.iter().filter(|s| s.land).map(|s| (s.warm, s.rain)).unzip();
            let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
            println!("   mean {:.1} C, {:.0} mm, rivers in {} squares, stones: {}", mean(&warm), mean(&rain), land.sq.iter().filter(|s| s.river > 0.0).count(),
                n.m.raw.iter().enumerate().map(|(r, p)| format!("{} {}", n.m.get(p.stuff).name, land.stones.iter().filter(|v| v.iter().any(|d| d.raw == r as u16)).count())).collect::<Vec<_>>().join(", "));
            assert!(game / person / area > 0.03 && game / person / area < 1.0);
        }
        let _ = HANDS;
    }
}
