//! A country: places of three by three kilometres, and what grows and lives there. What things look like, and which of them make ill, is drawn anew for every country.
use crate::given::*;
use earth::{flow::*, land::{self, Cell}, luck::*, stuff::*};
use folk::place::grinds;

pub const KINDS: usize = 40;
pub const LOOKS: usize = 8;
/// How many kilometres a place is wide. How far good and bad years go up and down.
pub const KM: f32 = 3.0;
pub const UPS: f32 = 0.25;
/// Something that lives there. `had`: thousand kcal a month while there is any; `hand`: thousand kcal an hour while there is plenty; `hours`: spent on it this month by everybody; `stock`: large animals that are there, and how many there can be; `chase`: when they were last gone after, how strong those were together, and how many.
#[derive(Clone)]
pub struct Wild { pub kind: u8, pub had: f32, pub hand: f32, pub open: [bool; 12], pub large: bool, pub hours: f32, pub stock: (f32, f32), pub chase: (i32, f32, f32) }
#[derive(Clone)]
pub struct Place { pub c: Cell, pub x: f32, pub y: f32, pub wild: Vec<Wild>, pub year: f32, pub level: f32, pub used: f32, pub rest: f32, pub raw: Vec<Stuff>, pub raw_sorts: Vec<u16>, pub burns: Option<Stuff>, /// for how many moments the fire there is still fed
    pub fire: f32, pub people: Vec<u32>, pub heaps: Vec<u32>, pub fields: Vec<u32> }
#[derive(Clone)]
pub struct Country { pub n: land::World, pub wide: usize, pub places: Vec<Place>, /// how ill each kind makes: 0 not at all
    pub harms: [f32; KINDS], /// how often a beast finds a camp, a year
    pub beasts: f32, pub start: u16 }

/// Which countries. `Usual`: those people are raised in. `Left`: the kinds that are left out of the raising: very cold, or nearly everything makes ill. `Any`: as they come.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sort { Usual, Left, Any }
const FREEZES: f32 = 8.0;

impl Country {
    pub fn new(seed: u64, wide: usize, sort: Sort) -> Country {
        let mut l = Luck(mix(seed, 0x0A15ED, 7)); let chosen = match sort { Sort::Any => l.below(3), Sort::Left => 1 + l.below(2), Sort::Usual => 0 };
        // the first country of that sort that chance brings
        let (n, x0, y0) = (0..).find_map(|k| { let n = land::World::new(mix(seed, k, 3)); let half = wide as f32 * KM / 2.0; let (_, x, y) = (0..12).map(|_| { let (x, y) = (half + l.unit() * 200.0, half + l.unit() * 200.0); (folk::place::leanest(&n, x, y), x, y) }).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap(); let cold = n.cell(x, y).warm < FREEZES; (cold == (chosen == 1)).then_some((n, x - half, y - half)) }).unwrap();
        let ill = if chosen == 2 { 0.6 + 0.2 * l.unit() } else { 0.1 + 0.4 * l.unit() }; let harms = std::array::from_fn(|k| if k < 33 && l.chance(ill) { 0.7 * (0.5 * l.bell()).exp() } else { 0.0 });
        let places = (0..wide * wide).map(|k| {
            let (x, y) = (x0 + KM * (k % wide) as f32 + 1.0, y0 + KM * (k / wide) as f32 + 1.0); let c = n.cell(x, y); let spots: Vec<(f32, f32, Cell)> = (0..9).map(|d| { let (x, y) = (x + (d % 3) as f32 - 1.0, y + (d / 3) as f32 - 1.0); (x, y, n.cell(x, y)) }).collect();
            let wild = (0..KINDS).filter_map(|i| { let k = &n.kinds[i]; let lives: f32 = spots.iter().map(|s| n.lives(i, &s.2, s.0, s.1)).sum(); if lives < 0.1 { return None; } let open: [bool; 12] = std::array::from_fn(|m| ((m as f32 + 0.5) / 12.0 - k.ripe).rem_euclid(1.0) < k.lasts.max(1.0 / 12.0)); let months = open.iter().filter(|o| **o).count().max(1) as f32; let had = k.wild * lives / 1000.0 / months;
                let large = k.kg > 0.0; let many = if large { had * 12.0 / (0.15 * k.kg * 0.5 * k.food.get(FEEDS) / 1000.0) } else { 0.0 }; if large && many < 1.0 { return None; } Some(Wild { kind: i as u8, had, hand: if large { 0.0 } else { k.hand / 1000.0 / (1.0 + grinds(&n, i) * k.hand / 1000.0) }, open, large, hours: 0.0, stock: (many, many), chase: (-1, 0.0, 0.0) }) }).collect();
            let mut raw: Vec<Stuff> = (0..28).filter(|g| spots.iter().any(|s| n.lies(*g, s.0, s.1))).map(|g| n.ground[g].stuff).collect(); raw.extend((0..KINDS).filter(|i| n.lives(*i, &c, x, y) > 0.1).map(|i| n.kinds[i].rest)); let burns = raw.iter().filter(|s| s.get(BURNS) > 3.0).max_by(|a, b| a.get(BURNS).total_cmp(&b.get(BURNS))).copied();
            Place { level: c.level * 100.0 * KM * KM, c, x, y, wild, year: 1.0, used: 0.0, rest: 160.0, raw, raw_sorts: vec![], burns, fire: 0.0, people: vec![], heaps: vec![], fields: vec![] } }).collect();
        Country { n, wide, places, harms, beasts: BEAST.1 * l.unit(), start: (wide / 2 * wide + wide / 2) as u16 }
    }
    /// For the small situations: so many times as much grows in a year as `heads` grown people need, counted in what doesn't make ill and doesn't run away; all of it in one place, if asked; beasts so often.
    pub fn set(&mut self, heads: f32, times: f32, one_place: bool, beasts: Option<f32>) {
        let all: f32 = self.places.iter().flat_map(|p| &p.wild).filter(|w| !w.large && self.harms[w.kind as usize] <= 0.0).map(|w| w.had * w.open.iter().filter(|o| **o).count() as f32).sum(); let by = heads * times * 12.0 * folk::given::NEED / all.max(1e-3); for w in self.places.iter_mut().flat_map(|p| &mut p.wild) { if !w.large { w.had *= by; } }
        if one_place { let mut at: Vec<Wild> = vec![]; for p in &mut self.places { for w in std::mem::take(&mut p.wild) { if w.large { p.wild.push(w); } else if let Some(k) = at.iter_mut().find(|k| k.kind == w.kind) { k.had += w.had; k.hand = k.hand.max(w.hand); } else { at.push(w); } } } let s = self.start as usize; self.places[s].wild.extend(at); }
        if let Some(b) = beasts { self.beasts = b; }
    }
    /// What such a thing looks like here: it says nothing about what the thing is good for.
    pub fn looks(&self, sort: u16) -> [f32; LOOKS] { std::array::from_fn(|k| 2.0 * fixed(self.n.seed ^ 0x100C5, sort as u64, k as u64) - 1.0) }
}
pub fn apart(wide: usize, a: u16, b: u16) -> f32 { let (a, b) = (a as usize, b as usize); let (x, y) = ((a % wide) as f32 - (b % wide) as f32, (a / wide) as f32 - (b / wide) as f32); KM * (x * x + y * y).sqrt() }
/// The place itself and those around it, so many rings of them.
pub fn near(wide: usize, a: u16, rings: i32) -> impl Iterator<Item = u16> { let (x, y, w) = (a as i32 % wide as i32, a as i32 / wide as i32, wide as i32); let r = 2 * rings + 1; (0..r * r).filter_map(move |k| { let (x, y) = (x + k % r - rings, y + k / r - rings); (x >= 0 && y >= 0 && x < w && y < w).then_some((x + y * w) as u16) }) }
/// How far one walks on average to gather there.
pub fn roams(far: f32) -> f32 { (far * far + 1.5).sqrt() }
/// How fast food goes bad where it lies, a year (as earth::flow::lost_in_a_year says, only not cut off at a year): part of it is lost by exp. What is wet inside anyway can't get much wetter: nothing goes bad faster than a quarter a day at 15 degrees (e).
pub fn rots(c: &Cell, hull: &Stuff, food: &Stuff, kg: f32) -> f32 {
    let h = Hull { volume: (kg / food.get(HEAVY)).max(0.01), thick: 0.1, open: 0.02 }; let per = h.skin() / h.volume; let through = (hull.get(WATER) * 365.0 * 0.02 / h.thick).min(1.0) * (1.0 - h.open) + h.open; let wet = per * c.rain * 0.02 * through; let damp = wet / (wet + 0.15);
    let gnaw = 1.0 / (1.0 + hull.get(HARD) / 20.0 * h.thick / 0.05); let bad = food.get(ROTS) * (1.0 + 30.0 * damp * damp); 365.0 * bad / (1.0 + 4.0 * bad) * 2f32.powf((c.warm - 15.0) / 10.0) + per * 0.02 * (h.open.sqrt() + (1.0 - h.open) * gnaw).min(1.0)
}
/// How cold the nights of that month are without a fire: 0 not at all, 1 freezing.
pub fn nights(c: &Cell, m: usize) -> f32 { let t = c.warm + c.swing * (std::f32::consts::TAU * (m as f32 - 6.5) / 12.0).cos() - NIGHT.0; ((NIGHT.1 - t) / NIGHT.2).clamp(0.0, 1.6) }
