//! What lies where: square kilometres with what grows wild, fields, heaps. Nature only.
use earth::{body::*, flow::*, land, stuff::*};

pub const SIDE: usize = 12;
/// Whoever gathers roams: what grows wild is counted for stretches of three by three kilometres, and kept with the square kilometre in the middle.
pub fn stretch_of(cell: u16) -> u16 { let (x, y) = (cell % SIDE as u16, cell / SIDE as u16); (x / 3 * 3 + 1) + (y / 3 * 3 + 1) * SIDE as u16 }
/// How far one walks on average to gather there.
pub fn roams(stretch: u16, cell: u16) -> f32 { let d = apart(stretch, cell); (d * d + 1.5).sqrt() }
/// What can be had in the wild on such a stretch: small things that don't keep, small things that do, or one kind of large animal. Whoever goes out for small things takes of all of them what is
/// worth most of the time at that moment. Thousand kcal in each month it can be had; `curve`: what comes out of 10, 15, 22.5... hours of everybody together; and hours spent on it when it was last this month.
#[derive(Clone)]
pub struct Wild { pub kind: u8, pub had: f32, pub open: [bool; 12], pub food: Stuff, pub curve: Vec<[f32; 24]>, pub last: [f32; 12], pub large: bool }
pub const SOON: u8 = 40;
pub const KEEPS_WELL: u8 = 41;
const FROM: f32 = 10.0;
const BY: f32 = 1.5;
/// Of several small things, each with so much there and so much an hour while there is plenty: the best use of so many hours.
pub fn curve(things: &[(f32, f32)]) -> [f32; 24] {
    std::array::from_fn(|j| { let hours = FROM * BY.powi(j as i32); let best = things.iter().map(|t| t.1).fold(0.0, f32::max); if best <= 0.0 { return 0.0; } let (mut a, mut b) = (0.0f32, 30.0f32);
        let spent = |x: f32| { let at = best * (-x).exp(); things.iter().filter(|t| t.1 > at).map(|t| t.0 / t.1 * (t.1 / at).ln()).sum::<f32>() }; for _ in 0..30 { let m = 0.5 * (a + b); if spent(m) < hours { a = m } else { b = m } } let at = best * (-a).exp(); things.iter().filter(|t| t.1 > at).map(|t| t.0 * (1.0 - at / t.1)).sum() })
}
impl Wild {
    /// Thousand kcal an hour when everybody together spends so many hours on it in a month: the more is taken, the longer one looks.
    pub fn an_hour(&self, hours: f32, m: usize) -> f32 { let c = &self.curve[m]; let j = (hours / FROM).max(1.0).ln() / BY.ln(); if j <= 0.0 { return c[0] / FROM; } let k = (j as usize).min(22); let f = (j - k as f32).min(1.0); (c[k] * (1.0 - f) + c[k + 1] * f) / hours }
}
/// What was seen: in a spot like this so much was taken by those who had put nothing in, and so often somebody tried.
#[derive(Clone, Copy)]
pub struct Seen { pub x: [f32; 4], pub gone: f32, pub tries: f32 }
#[derive(Clone)]
pub struct Cell { pub c: land::Cell, pub wild: Vec<Wild>, pub level: f32, pub used: f32, pub rest: f32, pub people: Vec<u32>, pub heaps: Vec<u32>, pub fields: Vec<u32>, pub seen: Vec<Seen>, pub at: usize, pub stuffs: Vec<Stuff>, pub seeds: Vec<u8>, pub grown: usize, pub sexes: [f32; 2], pub ready: Ready }
/// (who, how much they put in, how much they took)
pub type Who = Vec<(u32, f32, f32)>;
pub fn of(w: &Who, i: u32) -> (f32, f32) { w.iter().find(|x| x.0 == i).map_or((0.0, 0.0), |x| (x.1, x.2)) }
pub fn add(w: &mut Who, i: u32, put: f32, took: f32) { match w.iter_mut().find(|x| x.0 == i) { Some(x) => { x.1 += put; x.2 += took; } None => w.push((i, put, took)) } }
/// Those who press if something is touched there: who, on whom (see Deed::much), and what part of the day they are there.
pub type Ready = Vec<(u32, f32, f32)>;

#[derive(Clone)]
pub struct Field { pub cell: u16, pub kind: u8, pub ha: f32, pub rich: f32, pub bred: f32, pub sown: f32, pub stands: f32, pub who: Who, pub was: Who, pub idle: u8, pub on: bool, pub ready: Ready, pub tries: f32, pub grew: f32, pub first: u32,
    /// as everybody can see: hectares that all together put into it in a year, parts of the harvest that all together want, hectares sown when it is next ripe, and what it will give then
    pub plan: (f32, f32, f32), pub who_does: Who, pub grows: f32 }
#[derive(Clone)]
pub struct Heap { pub cell: u16, pub much: f32, pub rots: f32, pub first: u32, pub hull: Stuff, pub inn: [f32; 12], pub out: [f32; 12], pub late: [f32; 12], pub level: [f32; 12], pub who: Who, pub was: Who, pub on: bool, pub idle: u8, pub ready: Ready, pub tries: f32, pub mouths: f32, pub fires: f32, pub worth: f32, pub eats: Vec<u32>,
    /// as everybody can see: who will bring how much in the coming year, and who will take how much
    pub who_does: Who }

/// Part of a heap that rots or is gnawed in a year. The larger, the smaller the part.
pub fn lost(c: &land::Cell, hull: &Stuff, food: &Stuff, mcal: f32) -> f32 {
    let v = (mcal * 1000.0 / (food.get(FEEDS).max(50.0) * food.get(HEAVY))).max(0.05); lost_in_a_year(&Hull { volume: v, thick: 0.1, open: 0.02 }, hull, food, c.rain, c.warm, 1.0).min(0.9999)
}
/// Thousand kcal a hectare gives in a usual year, from `rich` kg of what it needs in each hectare sown.
pub fn harvest(w: &land::World, c: &land::Cell, kind: usize, bred: f32, rich: f32) -> f32 {
    let k = &w.kinds[kind]; let fit = (-0.5 * ((c.warm - k.warm) / 9.0).powi(2)).exp(); let water = (c.rain / 0.9).min(1.0);
    let light = (k.alone * k.shifts.powf(bred)).min(3.5e7) * (0.5 + 0.5 * c.soil.min(1.0)) * water * fit; if light < 1.0 { return 0.0; }
    grows(light, 0.8 * rich.min(160.0) + k.brings, k.takes) * (1.0 - k.seed) / 1000.0
}
/// Hours to loosen a cubic metre of ground, with the time to make the edge anew.
pub fn digs(edge: &Stuff) -> f32 { 1.0 / press_on(edge, 0.3, WATTS, 1.0).max(1e-3) + 1.0 / edge_lasts(edge, 0.3).max(0.1) }
/// Hours to bring in a thousand kcal that stand on a field.
pub fn reaps(w: &land::World, kind: usize, edge: &Stuff) -> f32 { let k = &w.kinds[kind]; let kg = 1000.0 / k.food.get(FEEDS).max(50.0); if k.hard > 0.5 { 0.03 * kg * digs(edge) / 2.5 + kg / 60.0 } else { kg / 12.0 } }
/// Hours to make a thousand kcal ready to eat that has to be ground.
pub fn grinds(w: &land::World, kind: usize) -> f32 { let k = &w.kinds[kind]; if k.fine > 10.0 { 0.35 * 1000.0 / k.food.get(FEEDS).max(50.0) } else { 0.0 } }
/// What is put into the ground needs at least three months until it is ripe, and nothing can be sown where something still stands.
pub fn in_time(m: usize, ripe: usize, stands: usize) -> bool { let d = (ripe + 12 - m) % 12; d >= 3 && d <= 12 - stands }
pub fn apart(a: u16, b: u16) -> f32 { let (x, y) = ((a as i32 % SIDE as i32 - b as i32 % SIDE as i32) as f32, (a as i32 / SIDE as i32 - b as i32 / SIDE as i32) as f32); (x * x + y * y).sqrt() }
/// The more is taken of what is there, the longer one looks: `rate` an hour while there is plenty, so many hours by everybody.
pub fn thins(had: f32, rate: f32, hours: f32) -> f32 { let x = rate * hours / had.max(1e-3); if x < 1e-3 { rate } else { rate * (1.0 - (-x).exp()) / x } }
/// Thousand kcal an hour when so many go after a large animal at the same moment.
pub fn hunts(k: &land::Kind, had: f32, many: f32, arm: f32) -> f32 {
    let one = k.kg * 0.5 * k.food.get(FEEDS) / 1000.0; let there = had * 12.0 / 9.0 / (0.15 * one); let meet = 0.4 * there * 0.1 * (0.3 + k.calm); one * meet * struggle(many, arm, k.kg / 70.0, 1.0) / (many * (1.0 + 3.0 * meet))
}
