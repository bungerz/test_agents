//! What a place has to offer to someone living there: the square itself and the ones around it.

use crate::acts::Nature;
use crate::land::{Land, KM2};
use crate::life::{How, Kinds, Life};
use crate::matter::StuffId;
use crate::things::*;
use crate::ways::cold;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Raw {
    Wood,
    /// kg lying about and kg to be dug in the best spot within reach, how far that is, and which square it is
    Stone { top: f32, km: f32, loose: bool, deep: f32, at: u16 },
    /// hours to pick 1 kg
    Plant(f32),
    /// hours to clean 1 kg, and its share of the animal; which of the five
    Beast(f32, f32, usize),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Place {
    pub made: i32,
    /// this square first, then its neighbours
    pub near: Vec<u16>,
    pub raws: Vec<(DesignId, Raw)>,
    /// by part of a plant: kg a year within reach, and how quickly it is picked where it stands (1 = as good as it gets)
    pub parts: Vec<(f32, f32)>,
    /// by animal: kg a year that can be taken for good, and how common it is
    pub beasts: Vec<(f32, f32)>,
    /// how well each plant would do if sown here
    pub fields: Vec<f32>,
    pub warmth: [f32; 12],
    /// layers of clothing missing in the coldest month, and on average
    pub worst: f32,
    pub chill: f32,
    pub open: f32,
    pub soil: f32,
    pub rain: f32,
    pub power: Power,
    pub water: bool,
    pub stuffs: Vec<StuffId>,
}

pub const HIDES: [(&str, f32, f32); 5] = [("hide", 0.25, 0.08), ("bone", 0.05, 0.13), ("sinew", 1.0, 0.01), ("horn", 0.1, 0.02), ("fat", 0.1, 0.05)];
/// How far people know the ground around them, km.
pub const KNOWN: f32 = 26.0;

fn fit(x: f32, r: (f32, f32)) -> f32 {
    let soft = (r.1 - r.0) * 0.25;
    ((x - r.0) / soft + 0.5).clamp(0.0, 1.0) * ((r.1 - x) / soft + 0.5).clamp(0.0, 1.0)
}

impl Place {
    pub fn new(n: &mut Nature, k: &Kinds, land: &Land, life: &Life, home: usize, month: i32) -> Self {
        let mut near = vec![home as u16];
        near.extend(land.near(home).map(|j| j as u16));
        let c = near.len() as f32;
        let mut raws = vec![];
        let mut stuffs = vec![];
        let fits = |p: usize| near.iter().map(|&i| life.plant_fit[i as usize * life.npl + p]).sum::<f32>() / c;
        let parts: Vec<(f32, f32)> = k.parts.iter().map(|p| {
            let best = near.iter().map(|&i| life.plant_fit[i as usize * life.npl + p.plant as usize]).fold(0.0, f32::max);
            (fits(p.plant as usize) * c * p.per_km2 * KM2, best.powf(0.6))
        }).collect();
        let beasts = k.beasts.iter().enumerate().map(|(j, b)| {
            let full: f32 = near.iter().map(|&i| life.beast_full[i as usize * life.nb + j]).sum();
            let there: f32 = near.iter().map(|&i| life.beasts[i as usize * life.nb + j]).sum();
            let common = b.per_km2 * KM2 * if b.place == 2 { 0.5 } else { 0.8 };
            let x = (there / full.max(1.0)).min(1.0);
            // Few animals have few young; a full land has no room for more.
            (full * b.young * (x * (1.0 - x)).max(0.25 * x.min(0.5)), (there / c / common).min(1.5) * 0.8)
        }).collect();
        let wood: f32 = near.iter().map(|&i| life.wood_full[i as usize]).sum();
        for (name, trees) in [("hard wood", ["oak", "hazel", "linden and willow"].as_slice()), ("soft wood", ["pine"].as_slice())] {
            let f: f32 = trees.iter().map(|t| fits(k.plants.iter().position(|p| p.name == *t).unwrap())).sum();
            if f > 0.03 && wood > 0.0 {
                raws.push((n.bulk(name), Raw::Wood));
            }
        }
        for (r, raw) in n.m.raw.clone().iter().enumerate() {
            let mut best: Option<(f32, f32, f32, f32, u16)> = None;
            let reach = (KNOWN / crate::land::SIDE) as i32;
            let (x, y) = ((home % land.w) as i32, (home / land.w) as i32);
            for b in (y - reach).max(0)..=(y + reach).min(land.h as i32 - 1) {
                for a in (x - reach).max(0)..=(x + reach).min(land.w as i32 - 1) {
                    let i = b as usize * land.w + a as usize;
                    for d in &land.stones[i] {
                        if d.raw == r as u16 && d.top + d.deep > 1.0 {
                            let km = land.km(home, i).max(1.0);
                            // Near and plenty is best; what is nearly used up is hard to find.
                            let hard = (crate::plan::pick_up(d.top) * 3.0).min(0.3 * (1.0 + 2e6 / d.deep.max(1.0))) + 0.05 * km;
                            if best.map_or(true, |z| hard < z.0) {
                                best = Some((hard, km, d.top, d.deep, i as u16));
                            }
                        }
                    }
                }
            }
            if let Some((_, km, top, deep, at)) = best {
                let d = n.t.bulk(&n.m, raw.stuff);
                raws.push((d, Raw::Stone { top, km, loose: n.m.get(raw.stuff).p.loose > 0.5, deep, at }));
            }
        }
        for (j, p) in k.parts.iter().enumerate() {
            if k.food(p.stuff).cooked <= 0.0 && parts[j].0 > 1000.0 {
                let d = n.t.bulk(&n.m, p.stuff);
                let hard = matches!(p.by, How::Chop) as i32 as f32;
                raws.push((d, Raw::Plant((1.0 + 0.5 * hard) / (p.hand * parts[j].1.max(0.05) * 1.2))));
            }
        }
        for (i, (name, h, share)) in HIDES.iter().enumerate() {
            raws.push((n.bulk(name), Raw::Beast(*h, *share, i)));
        }
        for (d, _) in &raws {
            stuffs.push(n.t.stuff_of(*d).unwrap());
        }
        let s = &land.sq[home];
        let mut warmth = [0.0; 12];
        for (m, w) in warmth.iter_mut().enumerate() {
            *w = land.warmth(home, m);
        }
        let (water, wind) = land.flows(home);
        Place {
            made: month, near, raws, parts, beasts, warmth, stuffs,
            fields: k.plants.iter().map(|p| if p.sow { fit(s.warm, p.temp) * fit(s.rain, p.rain) } else { 0.0 }).collect(),
            worst: warmth.iter().map(|w| cold(*w)).fold(0.0, f32::max),
            chill: warmth.iter().map(|w| cold(*w)).sum::<f32>() / 12.0,
            open: s.open, soil: s.soil, rain: s.rain, power: Power { water, wind, ..Default::default() }, water: s.river > 0.4 || s.coast,
        }
    }
}
