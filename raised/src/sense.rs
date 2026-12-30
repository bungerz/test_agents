//! What a brain gets to know of its own body and of what is around it, as numbers. What a deed looks like stands in deeds.rs, what is remembered in memory.rs.
use crate::{deeds::*, given::*, land::*, world::*};
use folk::given::TIRED_AT;
pub const SELF: usize = 63;
fn soft(x: f32) -> f32 { x / (1.0 + x.abs()) }
impl World {
    pub fn self_looks(&self, i: u32) -> [f32; SELF] {
        let mut v = [0.0f32; SELF]; let p = &self.p[i as usize]; let c = &self.places[p.place as usize]; let y = std::f32::consts::TAU * self.month_of_year() as f32 / 12.0; let now = self.t * TURNS as i32 + self.which as i32; let kg = |v: &[u32], food: bool| v.iter().filter(|x| (self.things[**x as usize].kind != 255) == food).map(|x| self.weighs(*x)).sum::<f32>().ln_1p() / 3.0;
        let a = [p.hungry.min(3.0), p.hungry.powi(2).min(4.0), p.size, self.age(i) as f32 / 600.0, p.woman as u8 as f32, soft(p.alone), soft(p.hurt), soft(p.ill / 5.0), (p.ill > 0.0) as u8 as f32, p.hours / DAYS / TIRED_AT, self.slot(i) / 7.0, self.which as f32 / 3.0, soft(p.cold), nights(&c.c, self.month_of_year()), c.fire.min(2.0), c.burns.is_some() as u8 as f32, y.sin(), y.cos(), (p.due > self.month()) as u8 as f32, p.gives, self.belly_left(i) / belly(1.0), soft(p.wrong), soft(p.grief), soft(p.bad), (5.0 * (p.was - p.bad)).asinh() / 2.0, p.joy, self.good(i), kg(&p.hands, true), kg(&p.hands, false), kg(&c.heaps, true), (c.people.len() as f32).ln_1p() / 2.0, c.people.iter().filter(|q| self.p[**q as usize].carried == i).count() as f32];
        v[..32].copy_from_slice(&a); for k in 0..HEARTS { v[32 + k] = (p.heart[k] / MIDDLE[k]).ln(); }
        // what is said around: of each sound, by how many just now
        if self.how.sees { for q in &c.people { let s = self.p[*q as usize].said; if *q != i && s.0 != 0 && now - s.1 <= 1 { v[44 + s.0 as usize - 1] += 0.5; } } }
        // how well one can do each kind of work by now: one feels it in one's own hands
        for k in 0..3 { v[60 + k] = self.practice(i, k) - 1.0; }
        v
    }
    /// What the one a deed is about said just now.
    pub fn sound_of(&self, i: u32, x: &Idea) -> u8 { let now = self.t * TURNS as i32 + self.which as i32; self.about(x).filter(|q| *q != i && self.how.sees).map_or(0, |q| { let s = self.p[q as usize].said; if now - s.1 <= 1 && self.p[q as usize].place == self.p[i as usize].place { s.0 } else { 0 } }) }
}
