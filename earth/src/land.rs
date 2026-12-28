//! The land and what lives on it. Endless in every direction: a square kilometre is worked out from the seed the moment somebody asks for it, and costs nothing until then.
use crate::luck::*;
use crate::stuff::*;

/// What lives. Plants and animals differ only in the numbers.
#[derive(Clone)]
pub struct Kind {
    pub food: Stuff, pub rest: Stuff,       // the part that feeds; wood, stalks, or hide
    pub warm: f32, pub wet: f32,            // where it feels well: degrees over the year, metres of rain
    pub hand: f32,                          // kcal an hour for whoever stands in it with a stick in the hand
    pub hard: f32,                          // part of that hour spent pressing (digging out, cracking)
    pub fine: f32,                          // how small it must be broken before it feeds
    pub ripe: f32, pub lasts: f32,          // when in the year there is something to eat, and for what part of the year
    pub wild: f32,                          // kcal a square km and year where it feels well, taken for ever
    pub alone: f32,                         // the most a hectare gives in a year as it grows wild, if nothing else takes its light and the ground is loose and well fed
    pub takes: f32, pub brings: f32,        // kg it takes out of the ground for a million kcal; kg a hectare and year it takes from the air and leaves in the ground
    pub seed: f32, pub waits: f32,          // part that has to go back into the ground; years until it bears
    pub kg: f32, pub calm: f32, pub herd: f32, // of one animal; how near it lets others come; kcal a hectare and year from its young and milk, on good grass
    pub heat: bool,                         // feeds only once it has been through heat
    pub shifts: f32,                        // how far it can change if the best are always kept for seed (times)
}
/// A stuff that lies in the ground, and how much of the land has it.
#[derive(Clone)]
pub struct Ground { pub stuff: Stuff, pub often: f32 }
/// An illness lives too: among how many people it can go round for ever, and what part of their days it takes then.
#[derive(Clone, Copy)]
pub struct Ill { pub needs: f32, pub takes: f32 }

#[derive(Clone)]
pub struct World { pub seed: u64, pub change: Change, pub kinds: Vec<Kind>, pub ground: Vec<Ground>, pub ills: Vec<Ill>, warm: f32, rain: f32, pub common: f32 }

#[derive(Clone, Copy, Debug)]
pub struct Cell { pub warm: f32, pub swing: f32, pub rain: f32, pub soil: f32, pub wood: f32, pub grass: f32, pub river: f32, pub fast: f32, pub wind: f32, pub sun: f32, pub gives: f32, pub level: f32 }

fn ln(l: &mut Luck, m: f32, s: f32) -> f32 { m * (l.bell() * s).exp() }
fn from_to(l: &mut Luck, a: f32, b: f32) -> f32 { a + (b - a) * l.unit() }

/// Raw stuffs of Earth, class by class: usual values of the main properties. Spread around them by luck; what they are deep inside is all luck.
const EARTH: [[f32; MAIN]; 11] = [
    [1700.0, 0.3, 0.1, 480.0, 0.0, 0.9, 1e-2, 0.0, 1e-6, 0.0, 0.05, 1e-3, 1e-3],      // 0 what lies loose: clays, loams
    [2600.0, 110.0, 0.08, 1100.0, 0.0, 2.3, 1e-5, 0.0, 1e-6, 0.0, 0.1, 1e-7, 1e-4],   // 1 stones
    [3800.0, 90.0, 0.1, 850.0, 0.5, 3.0, 1e-5, 0.0, 1e-6, 0.1, 0.4, 1e-3, 3e-3],      // 2 what is rare in the ground
    [650.0, 15.0, 10.0, 240.0, 16.0, 0.15, 5e-3, 5.0, 3e-4, 0.0, 0.08, 1e-7, 1.5e-3],   // 3 wood
    [180.0, 5.0, 4.0, 200.0, 15.0, 0.06, 2.0, 20.0, 2e-3, 0.0, 0.08, 1e-7, 6e-3],     // 4 stalks, leaves
    [950.0, 12.0, 15.0, 110.0, 18.0, 0.045, 2e-3, 5.0, 2e-3, 0.0, 0.08, 1e-7, 0.03],   // 5 hides with their hair
    [1000.0, 0.2, 0.2, 62.0, 2.0, 0.5, 0.1, 550.0, 0.05, 0.03, 0.1, 1e-3, 1.5e-3],      // 6 fruit
    [850.0, 3.0, 0.5, 85.0, 25.0, 0.2, 0.1, 5000.0, 5e-4, 0.05, 0.08, 1e-7, 0.02],    // 7 nuts
    [1100.0, 0.6, 0.3, 65.0, 3.0, 0.5, 0.1, 1000.0, 0.006, 0.05, 0.05, 1e-3, 3e-3],   // 8 roots
    [800.0, 1.5, 0.3, 80.0, 15.0, 0.15, 0.3, 3400.0, 1e-4, 0.02, 0.08, 1e-7, 0.02],   // 9 seeds
    [1050.0, 0.4, 1.0, 62.0, 5.0, 0.5, 0.1, 1500.0, 0.15, 0.05, 0.05, 1e-3, 0.03],    // 10 flesh
];
/// Turning flows into each other is next to nothing in nearly everything.
fn raw(l: &mut Luck, class: usize, wide: f32) -> Stuff {
    let mut s = Stuff::from(EARTH[class], std::array::from_fn(|_| l.bell()), std::array::from_fn(|_| -4.0 + 1.2 * l.bell()));
    for k in 0..MAIN { s.x[k] += l.bell() * wide * if k == FEEDS || k == STANDS { 0.3 } else { 0.6 }; }
    s
}
/// A stuff of Earth itself, without luck; only for comparing with what was measured.
pub fn earth(class: usize) -> Stuff { Stuff::from(EARTH[class], [0.0; DEEP], [-5.0; P - MAIN]) }

impl World {
    pub fn new(seed: u64) -> World {
        let mut l = Luck(mix(seed, 0xEA27, 1));
        let change = Change::new(&mut l);
        let mut kinds = Vec::new();
        for i in 0..40 {
            // fruits 7, nuts 5, roots 7, seeds 7, small animals 4, animals of the water 3, large animals 7
            let class = match i { 0..=6 => 6, 7..=11 => 7, 12..=18 => 8, 19..=25 => 9, _ => 10 }; let (small, water, large) = ((26..30).contains(&i), (30..33).contains(&i), i >= 33);
            let food = raw(&mut l, class, 1.0); let rest = raw(&mut l, match class { 6 | 7 => 3, 8 | 9 => 4, _ => 5 }, 1.0);
            // what one gets in an hour, measured on foragers: 300 to 3000 kcal for plants, about as much for small animals (sources in results/nature)
            let hand = match class { 6 => ln(&mut l, 1500.0, 0.5), 7 => ln(&mut l, 1800.0, 0.4), 8 => ln(&mut l, 1100.0, 0.5), 9 => ln(&mut l, 700.0, 0.5), _ => ln(&mut l, 1300.0, 0.5) };
            let kg = if large { ln(&mut l, 180.0, 0.9).clamp(30.0, 3000.0) } else { 0.0 };
            kinds.push(Kind { food, rest, warm: from_to(&mut l, -5.0, 30.0), wet: 0.2 * (15.0f32).powf(l.unit()), hand,
                hard: match class { 6 => 0.05, 7 => 0.4, 8 => 0.6, 9 => 0.2, _ => 0.1 }, fine: match class { 7 => 3.0, 9 => 50.0, _ => 0.0 },
                ripe: l.unit(), lasts: match class { 6 => from_to(&mut l, 0.05, 0.25), 7 => from_to(&mut l, 0.08, 0.2), 8 => from_to(&mut l, 0.4, 1.0), 9 => from_to(&mut l, 0.05, 0.15), _ if water => from_to(&mut l, 0.2, 1.0), _ => 1.0 },
                // all together 0.01 to 1 person live from a square km where nobody sows; some eight kinds share that
                wild: if large { ln(&mut l, 60000.0, 1.0) } else if small { ln(&mut l, 15000.0, 1.0) } else { ln(&mut l, 25000.0, 1.3) },
                // dense wild wheat gives half a tonne; kept for seed and well fed its offspring give 6 to 10
                alone: match class { 6 => ln(&mut l, 1.5e6, 0.5), 7 => ln(&mut l, 1.5e6, 0.5), 8 => ln(&mut l, 2.2e6, 0.5), 9 => ln(&mut l, 1.7e6, 0.5), _ => 0.0 },
                takes: match class { 6 | 8 => ln(&mut l, 4.0, 0.3), 7 | 9 => ln(&mut l, 7.0, 0.3), _ => 0.0 }, brings: if class < 10 && l.chance(0.15) { ln(&mut l, 80.0, 0.4) } else { 0.0 },
                seed: match class { 9 => from_to(&mut l, 0.03, 0.2), 8 => from_to(&mut l, 0.05, 0.2), _ => 0.02 }, waits: match class { 6 => from_to(&mut l, 1.0, 6.0), 7 => from_to(&mut l, 5.0, 20.0), _ => 0.0 },
                // few large animals let anybody come near
                kg, calm: if large || small { l.unit().powi(2) } else { 0.0 }, herd: if large { ln(&mut l, 2.0e4, 0.7) } else { 0.0 },
                heat: match class { 6 | 7 => false, _ => true }, shifts: 4.0 * 4f32.powf(l.unit()) });
        }
        let mut ground = Vec::new();
        for i in 0..28 { let (class, often) = match i { 0..=4 => (0, from_to(&mut l, 0.05, 0.5)), 5..=12 => (1, 0.02 * (20f32).powf(l.unit())), _ => (2, 0.0003 * (60f32).powf(l.unit())) };
            ground.push(Ground { stuff: raw(&mut l, class, if class == 2 { 2.0 } else { 1.0 }), often }); }
        // some illnesses go round in a camp, others only live where hundreds of thousands meet
        let ills = (0..14).map(|_| Ill { needs: 10.0 * (1.0e5f32).powf(l.unit()), takes: 0.001 * (30f32).powf(l.unit()) }).collect();
        World { seed, change, kinds, ground, ills, warm: from_to(&mut l, 2.0, 27.0), rain: 0.35 * (7f32).powf(l.unit()), common: from_to(&mut l, 0.3, 0.8) }
    }

    /// Smooth luck over the land, from 0 to 1, even in how often each value comes.
    fn wave(&self, layer: u64, x: f32, y: f32, scale: f32) -> f32 {
        let (x, y) = (x / scale, y / scale); let (i, j) = (x.floor(), y.floor()); let (u, v) = (x - i, y - j);
        let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
        let at = |a: f32, b: f32| fixed(self.seed ^ (layer << 40), a as i64 as u64, b as i64 as u64);
        let m = (at(i, j) * (1.0 - u) + at(i + 1.0, j) * u) * (1.0 - v) + (at(i, j + 1.0) * (1.0 - u) + at(i + 1.0, j + 1.0) * u) * v;
        let c = 1.0 / (1.0 + (-(m - 0.5) * 7.5).exp()); c.clamp(0.0, 1.0)
    }

    pub fn cell(&self, x: f32, y: f32) -> Cell {
        let high = self.wave(1, x, y, 60.0); let far = self.wave(2, x, y, 900.0) - 0.5;
        let warm = self.warm - 9.0 * high * high + 14.0 * far; let rain = (self.rain * (0.45 + 1.1 * self.wave(3, x, y, 220.0)) * (0.8 + 0.5 * high)).clamp(0.05, 4.0);
        let bend = (self.wave(4, x, y, 24.0) - 0.5).abs(); let river = bend * 30.0 / (0.3 + rain.min(1.5));
        let water = (rain / 0.9).min(1.2) * (1.0 - ((warm - 24.0) / 40.0).max(0.0));
        let soil = (0.35 + 0.9 * self.wave(5, x, y, 9.0) + if river < 1.5 { 0.35 } else { 0.0 }).min(1.5);
        let grows = (water.min(1.0) * ((warm + 4.0) / 16.0).clamp(0.05, 1.0)).max(0.02);
        Cell { warm, swing: 4.0 + 12.0 * self.wave(6, x, y, 1500.0) + (10.0 - self.warm * 0.3).max(0.0), rain, soil, wood: grows * (0.3 + self.wave(7, x, y, 15.0)), grass: grows * (1.2 - 0.6 * self.wave(7, x, y, 15.0)),
            river, fast: 0.4 + 2.2 * high * self.wave(8, x, y, 12.0), wind: 2.0 + 6.0 * self.wave(9, x, y, 50.0) * (0.5 + high), sun: 120.0 + 130.0 * (warm / 30.0).clamp(0.0, 1.0),
            gives: 12.0 + 12.0 * soil + if river < 1.0 { 15.0 * rain.min(2.0) } else { 0.0 },
            // how much of the land can be sown at all: not too steep, stony or wet. On Earth about a tenth is, about a third could be
            level: (0.05 + 0.6 * self.wave(11, x, y, 9.0)).min(1.0) }
    }
    /// How well a kind lives here, 0 to 1 and a little above where it is at home.
    pub fn lives(&self, kind: usize, c: &Cell, x: f32, y: f32) -> f32 {
        let k = &self.kinds[kind]; let (a, b) = ((c.warm - k.warm) / 7.0, (c.rain / k.wet).ln() / 0.8);
        let here = (-0.5 * (a * a + b * b)).exp() * 2.0 * self.wave(100 + kind as u64, x, y, 20.0);
        if (30..33).contains(&kind) { here * (2.0 - c.river).clamp(0.0, 1.0) } else { here }
    }
    /// Whether this stuff lies in the ground here.
    pub fn lies(&self, ground: usize, x: f32, y: f32) -> bool { self.wave(200 + ground as u64, x, y, 11.0) > 1.0 - self.ground[ground].often }
    /// How a year turns out (1: as usual): partly the same for everybody, partly different from one valley to the next. `ups`: how much that kind of land goes up and down.
    pub fn year(&self, year: u64, x: f32, y: f32, ups: f32) -> f32 {
        let all = fixed_bell(self.seed ^ 0x77, year, 0); let here = self.wave(1000 + year, x, y, 8.0) * 3.5 - 1.75;
        (1.0 + ups * (self.common.sqrt() * all + (1.0 - self.common).sqrt() * here)).max(0.05)
    }
    /// Part of their days that people are ill where so many live close together.
    pub fn ill(&self, together: f32) -> f32 { self.ills.iter().map(|i| i.takes * together / (together + i.needs)).sum::<f32>().min(0.6) }
}
