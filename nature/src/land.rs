//! The ground people live on: height, warmth, rain, rivers, rocks. A new map for every seed.

use crate::luck::Luck;
use crate::matter::Matter;
use serde::{Deserialize, Serialize};

/// km along one side of a square, and its area in km2.
/// 10 km is what one can walk out and back again in a day, so whoever lives in a square knows all of it.
pub const SIDE: f32 = 10.0;
pub const KM2: f32 = 100.0;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Square {
    pub land: bool,
    pub coast: bool,
    /// m
    pub height: f32,
    /// C, yearly mean, and how far summer and winter lie from it
    pub warm: f32,
    pub swing: f32,
    /// mm a year
    pub rain: f32,
    /// m3 of water per second in the biggest river here (0: none)
    pub river: f32,
    /// share of the ground that is wet, and share that is open (no closed woods)
    pub wet: f32,
    pub open: f32,
    /// 1 = good deep soil
    pub soil: f32,
    /// m of height difference inside the square
    pub steep: f32,
    pub rocks: u8,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Deposit {
    /// which row of the raw table
    pub raw: u16,
    /// kg left lying about, and kg in the ground
    pub top: f32,
    pub deep: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Land {
    pub w: usize,
    pub h: usize,
    pub sq: Vec<Square>,
    pub stones: Vec<Vec<Deposit>>,
    /// how many lands with a nature of their own lie here, and to which of them each square belongs
    pub lands: u8,
    pub part: Vec<u8>,
    /// squares that one can walk to from each other have the same number here (0: sea)
    pub isle: Vec<u16>,
    /// from the shore of each square: other shores in sight across the water that cannot be reached on foot
    pub across: Vec<Vec<u32>>,
}
/// How many squares of sea one can see across.
const SIGHT: f32 = 3.0;

pub const ROCKS: [&str; 7] = ["granite", "lava", "chalk", "sand", "mud", "dry", "river"];

/// Smooth random hills: several sizes of bumps laid over each other.
pub struct Bumps {
    seed: u64,
}
impl Bumps {
    pub fn new(seed: u64) -> Self {
        Bumps { seed }
    }
    fn at(&self, x: i64, y: i64, layer: u64) -> f32 {
        Luck::new(self.seed, layer as u32, (x as u64).wrapping_mul(0x9E37_79B1) ^ (y as u64).rotate_left(32), 77).unit()
    }
    /// About 0 to 1. `size`: how many squares wide the largest bumps are.
    pub fn get(&self, x: f32, y: f32, size: f32, layers: u32) -> f32 {
        let (mut sum, mut total, mut amp, mut s) = (0.0, 0.0, 1.0, size);
        for l in 0..layers {
            let (fx, fy) = (x / s, y / s);
            let (x0, y0) = (fx.floor(), fy.floor());
            let (u, v) = (fx - x0, fy - y0);
            let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
            let (x0, y0) = (x0 as i64, y0 as i64);
            let a = self.at(x0, y0, l as u64) * (1.0 - u) + self.at(x0 + 1, y0, l as u64) * u;
            let b = self.at(x0, y0 + 1, l as u64) * (1.0 - u) + self.at(x0 + 1, y0 + 1, l as u64) * u;
            sum += amp * (a * (1.0 - v) + b * v);
            total += amp;
            amp *= 0.5;
            s *= 0.5;
        }
        sum / total
    }
}

impl Land {
    /// `lands`: 1 for one land where everything can grow and lie everywhere. More: straits between them, and what lives and
    /// lies in one need not be found in another.
    pub fn new(seed: u64, w: usize, h: usize, m: &Matter, lands: u8) -> Self {
        let b = |k: u64| Bumps::new(crate::luck::stir(seed ^ k.wrapping_mul(0x5851_F42D)));
        let (hills, wet, warm, soil) = (b(1), b(2), b(3), b(4));
        let mut l = Luck::new(seed, 0, 0, 1);
        let size = w.max(h) as f32;
        // Height: hills, lower towards the rim so that the land has coasts.
        let mut raw: Vec<f32> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                let (dx, dy) = ((x / w as f32 - 0.5).abs() * 2.0, (y / h as f32 - 0.5).abs() * 2.0);
                let rim = dx.max(dy).powi(4);
                hills.get(x, y, size / 3.0, 5) - 0.35 * rim
            })
            .collect();
        let mut sorted = raw.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let sea = sorted[(sorted.len() as f32 * 0.42) as usize];
        let top = *sorted.last().unwrap();
        for v in &mut raw {
            *v = (*v - sea) / (top - sea);
        }
        // Which land is it? The nearest middle, with crooked borders. Along the borders runs the sea.
        let lands = lands.max(1);
        let mut part = vec![0u8; w * h];
        if lands > 1 {
            let mut l = Luck::new(seed, 0, 0, 30);
            let cols = (lands as f32).sqrt().ceil() as usize;
            let rows = (lands as usize).div_ceil(cols);
            let mid: Vec<(f32, f32)> = (0..lands as usize).map(|k| ((((k % cols) as f32 + l.between(0.3, 0.7)) / cols as f32) * w as f32, (((k / cols) as f32 + l.between(0.3, 0.7)) / rows as f32) * h as f32)).collect();
            let (bx, by) = (b(31), b(32));
            for i in 0..w * h {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                let (x, y) = (x + (bx.get(x, y, size / 5.0, 3) - 0.5) * size * 0.25, y + (by.get(x, y, size / 5.0, 3) - 0.5) * size * 0.25);
                let far = |k: usize| (mid[k].0 - x).powi(2) + (mid[k].1 - y).powi(2);
                part[i] = (0..mid.len()).min_by(|&a, &b| far(a).partial_cmp(&far(b)).unwrap()).unwrap() as u8;
            }
            for i in 0..w * h {
                let (x, y) = ((i % w) as i32, (i / w) as i32);
                let edge = (0..9).any(|k| { let (a, b) = (x + k % 3 - 1, y + k / 3 - 1); a >= 0 && b >= 0 && a < w as i32 && b < h as i32 && part[b as usize * w + a as usize] > part[i] });
                if edge { raw[i] = raw[i].min(-0.01); }
            }
        }
        let lat_warm = l.between(10.5, 15.5); // a temperate to warm part of the Earth
        let mut sq: Vec<Square> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                let up = raw[i];
                let land = up > 0.0;
                let height = if land { 2400.0 * up.powf(1.8) + 2.0 } else { 0.0 };
                let t = lat_warm + (y / h as f32 - 0.5) * 9.0 + (warm.get(x, y, size / 2.0, 2) - 0.5) * 4.0 - height * 0.0062;
                let r = 150.0 + 1300.0 * wet.get(x, y, size / 2.5, 3).powf(1.3) + height * 0.25;
                Square { land, height, warm: t, swing: 8.0 + 4.0 * up.max(0.0), rain: r, soil: 0.45 + 0.75 * soil.get(x, y, size / 6.0, 3), ..Default::default() }
            })
            .collect();
        // Rivers: rain runs to the lowest neighbour.
        let near = |i: usize| -> Vec<usize> {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let mut v = vec![];
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (a, b) = (x + dx, y + dy);
                    if (dx, dy) != (0, 0) && a >= 0 && b >= 0 && a < w as i32 && b < h as i32 {
                        v.push((b as usize) * w + a as usize);
                    }
                }
            }
            v
        };
        let mut order: Vec<usize> = (0..w * h).filter(|&i| sq[i].land).collect();
        order.sort_by(|&a, &b| sq[b].height.partial_cmp(&sq[a].height).unwrap().then(a.cmp(&b)));
        let mut water = vec![0.0f32; w * h];
        for &i in &order {
            // m3 per second from the rain on one square, of which about 35% runs off
            water[i] += sq[i].rain * 1e-3 * KM2 * 1e6 * 0.35 / 3.15e7;
            let low = near(i).into_iter().min_by(|&a, &b| sq[a].height.partial_cmp(&sq[b].height).unwrap()).unwrap();
            if sq[low].height < sq[i].height || !sq[low].land {
                water[low] += water[i];
            }
        }
        for i in 0..w * h {
            let n = near(i);
            let lowest = n.iter().map(|&j| sq[j].height).fold(f32::MAX, f32::min);
            let highest = n.iter().map(|&j| sq[j].height).fold(0.0, f32::max);
            let s = &mut sq[i];
            if !s.land {
                continue;
            }
            s.coast = n.iter().any(|&j| raw[j] <= 0.0);
            s.steep = (highest - lowest) * 0.5;
            s.river = if water[i] > 0.4 { water[i] } else { 0.0 };
            s.wet = ((0.004 + 0.02 * (s.river / 3.0).min(1.5)) * (60.0 / (s.steep + 30.0)).min(1.5) + if s.coast { 0.01 } else { 0.0 }).min(0.12);
            // Woods close where there is rain enough for the warmth.
            let need = 350.0 + 14.0 * s.warm.max(0.0);
            s.open = (1.2 - (s.rain - need * 0.6) / need).clamp(0.08, 1.0);
            if s.warm < 1.0 {
                s.open = 1.0;
            }
            s.soil = (s.soil * (1.0 - s.steep / 1800.0).max(0.25) + if s.river > 2.0 { 0.15 } else { 0.0 }).clamp(0.1, 1.2);
        }
        // Rocks: each kind lies in broad patches. What is not common everywhere is missing in some lands altogether.
        let has = Self::natives(seed, 33, lands, m.raw.len(), 0.6);
        let kinds: Vec<Bumps> = (0..7).map(|k| b(100 + k)).collect();
        let mut stones = vec![vec![]; w * h];
        for i in 0..w * h {
            if !sq[i].land {
                continue;
            }
            let (x, y) = ((i % w) as f32, (i / w) as f32);
            let g = |k: usize| kinds[k].get(x, y, size / 5.0, 3);
            let s = &mut sq[i];
            let mut r = 0u8;
            if g(0) + s.height / 6000.0 > 0.60 { r |= 1; }
            if g(1) + s.height / 9000.0 > 0.66 { r |= 2; }
            if g(2) > 0.55 { r |= 4; }
            if g(3) > 0.48 || r == 0 { r |= 8; }
            if s.steep < 160.0 || s.river > 1.0 { r |= 16; }
            if s.rain < 520.0 && s.steep < 220.0 { r |= 32; }
            if s.river > 0.8 && g(0) > 0.42 { r |= 64; }
            s.rocks = r;
            for (n, p) in m.raw.iter().enumerate() {
                let k = ROCKS.iter().position(|x| *x == p.rock).unwrap();
                let common = p.share >= 0.99;
                // Clay and sand turn up nearly everywhere in small amounts.
                let here = r >> k & 1 == 1;
                let spare = !here && (p.rock == "mud" || p.rock == "sand") && common && l.chance(0.6);
                let there = (here && (common || l.chance(p.share))) || spare;
                if there && (common || has[part[i] as usize][n]) {
                    let f = (l.bell() * 0.8).exp() * if spare { 0.02 } else { 1.0 };
                    stones[i].push(Deposit { raw: n as u16, top: p.near_top * f * KM2 / 25.0, deep: p.deep * f * KM2 / 25.0 });
                }
            }
        }
        let mut land = Land { w, h, sq, stones, lands, part, isle: vec![0; w * h], across: vec![vec![]; w * h] };
        land.shores();
        land
    }
    /// By land: which of so many kinds are found there. Every kind is found somewhere.
    pub fn natives(seed: u64, tag: u64, lands: u8, kinds: usize, share: f32) -> Vec<Vec<bool>> {
        let mut has = vec![vec![true; kinds]; lands as usize];
        if lands < 2 { return has; }
        let mut l = Luck::new(seed, 0, 0, tag);
        for k in 0..kinds {
            for h in &mut has { h[k] = l.chance(share); }
            if has.iter().all(|h| !h[k]) { let a = l.below(lands as usize); has[a][k] = true; }
        }
        has
    }
    fn shores(&mut self) {
        let mut next = 0u16;
        for i in 0..self.sq.len() {
            if !self.sq[i].land || self.isle[i] > 0 { continue; }
            next += 1;
            let mut todo = vec![i];
            self.isle[i] = next;
            while let Some(a) = todo.pop() {
                let v: Vec<usize> = self.near(a).filter(|&b| self.isle[b] == 0).collect();
                for b in v { self.isle[b] = next; todo.push(b); }
            }
        }
        let far = SIGHT as i32;
        for i in 0..self.sq.len() {
            if !self.sq[i].land { continue; }
            let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
            for dy in -far..=far {
                for dx in -far..=far {
                    let (a, b) = (x + dx, y + dy);
                    if a < 0 || b < 0 || a >= self.w as i32 || b >= self.h as i32 || ((dx * dx + dy * dy) as f32) > SIGHT * SIGHT { continue; }
                    let j = b as usize * self.w + a as usize;
                    if !self.sq[j].land || self.isle[j] == self.isle[i] { continue; }
                    // Nothing but water on the way.
                    let clear = (1..6).all(|k| { let f = k as f32 / 6.0; let c = (y as f32 + dy as f32 * f).round() as usize * self.w + (x as f32 + dx as f32 * f).round() as usize; c == i || c == j || !self.sq[c].land });
                    if clear { self.across[i].push(j as u32); }
                }
            }
        }
    }

    /// The land squares next to this one.
    pub fn near(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = ((i % self.w) as i32, (i / self.w) as i32);
        (0..9).filter(|k| *k != 4).filter_map(move |k| {
            let (a, b) = (x + k % 3 - 1, y + k / 3 - 1);
            if a < 0 || b < 0 || a >= self.w as i32 || b >= self.h as i32 {
                return None;
            }
            let j = b as usize * self.w + a as usize;
            self.sq[j].land.then_some(j)
        })
    }
    /// km between the middles of two squares.
    pub fn km(&self, a: usize, b: usize) -> f32 {
        let (dx, dy) = ((a % self.w) as f32 - (b % self.w) as f32, (a / self.w) as f32 - (b / self.w) as f32);
        SIDE * (dx * dx + dy * dy).sqrt()
    }
    /// C, middle of the month. Month 0 is the coldest, 6 the warmest.
    pub fn warmth(&self, i: usize, month: usize) -> f32 {
        let s = &self.sq[i];
        s.warm - s.swing * (std::f32::consts::TAU * (month as f32 - 0.3) / 12.0).cos()
    }
    /// W per m2 of paddle in running water, and of sail in the wind.
    pub fn flows(&self, i: usize) -> (f32, f32) {
        let s = &self.sq[i];
        // A steeper river runs faster. Power goes with the cube of the speed.
        let v = if s.river > 0.4 { (0.8 + (s.steep / 250.0).min(1.7)) * (s.river / 5.0).min(1.0).powf(0.3) } else { 0.0 };
        let wind = if s.coast { 6.5 } else { 3.6 + s.open * 1.2 + (s.height / 1500.0).min(1.0) };
        (500.0 * v.powi(3) * 0.25, 0.6 * wind.powi(3) * 0.2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::acts::Nature;
    use crate::life::{Kinds, Life};

    /// With several lands there is sea between any two of them, each has something the others lack, and nothing is missing everywhere.
    #[test]
    fn lands_lie_apart_and_differ() {
        let mut n = Nature::new();
        let k = Kinds::new(&mut n.m);
        for seed in 1..9 {
            let l = Land::new(seed, 32, 32, &n.m, 4);
            for i in 0..l.sq.len() {
                if l.sq[i].land { for j in l.near(i) { assert_eq!(l.part[i], l.part[j]); } }
                for &j in &l.across[i] { assert!(l.isle[i] != l.isle[j as usize] && l.km(i, j as usize) >= 2.0 * SIDE && l.across[j as usize].contains(&(i as u32)) ); }
            }
            assert!(l.across.iter().any(|x| !x.is_empty()));
            let life = Life::new(&k, &l, seed);
            let grows = |p: usize, x: usize| (0..l.sq.len()).any(|i| l.part[i] == p as u8 && life.plant_fit[i * life.npl + x] > 0.0);
            assert!((0..k.plants.len()).any(|x| grows(0, x) != grows(1, x)));
            for has in [Land::natives(seed, 34, 4, 30, 0.5)] { assert!((0..30).all(|x| has.iter().any(|h| h[x]))); }
        }
        // One land is what it always was: everything can be anywhere.
        assert!(Land::natives(1, 34, 1, 30, 0.5)[0].iter().all(|x| *x));
    }
}
