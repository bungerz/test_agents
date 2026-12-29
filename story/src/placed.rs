//! For measuring only: habits that I put into people by hand, to see what the best that could be learned would bring. Never counts as something people found. No life of a test may use it.
use crate::{deeds::{Idea, To}, given::*, head::*, world::*};
use earth::{body::*, flow::*, stuff::*};
use folk::{given::NEED, place::*, world::SOWN};

/// Puts what grows into the ground, keeps at it and brings it in; brings more than one eats now, for later; makes an edge first; doesn't let others take from what one had a hand in.
pub const SOWS: u8 = 1;
pub const STORES: u8 = 2;
pub const EDGES: u8 = 4;
/// Is back where one put something into the ground when it is ripe, and stays while there is food.
pub const RETURNS: u8 = 8;
/// Doesn't go anywhere else unless really hungry.
pub const STAYS: u8 = 16;
/// So much ground each works at most in a season (ha), and for so many months one puts by.
const GROUND: f32 = 0.5;
const MONTHS: f32 = 8.0;

fn idea(verb: usize, to: To, with: Option<u32>, hours: f32) -> Idea { Idea { verb, to, with, and: None, how: 0, hours, seen: 0.0, words: None, out: 1.0 } }
impl World {
    /// What somebody with such habits does next, if nothing hurts.
    pub fn placed(&mut self, i: u32, slot: f32) -> Option<Idea> {
        let p = &self.p[i as usize]; let habit = p.habit; if habit == 0 || p.hungry > 0.5 || slot < 0.2 || p.hours / DAYS > 9.0 { return None; } let (cell, m) = (p.cell, self.month_of_year());
        let reach = self.in_reach(i, true, true); let sharp = reach.iter().copied().filter(|x| self.things[*x as usize].edge > 0.0).min_by(|a, b| digs(&self.things[*a as usize].stuff).total_cmp(&digs(&self.things[*b as usize].stuff)));
        if habit & RETURNS != 0 { let ripe = |f: u32| { let z = &self.fields[f as usize]; z.on && z.stands > 1.0 }; if !cells_near(cell, 1).flat_map(|c| self.cells[c as usize].fields.iter().copied()).any(ripe) { if let Some(x) = p.tills.iter().filter(|x| ripe(x.2) && apart(self.fields[x.2 as usize].cell, cell) <= 30.0).max_by(|a, b| a.1.total_cmp(&b.1)) { let to = self.fields[x.2 as usize].cell; return Some(idea(GO, To::Place(to, NONE), None, (apart(cell, to) / WALKS).max(0.2))); } } }
        if habit & EDGES != 0 && sharp.is_none() {
            if let Some(y) = reach.iter().copied().find(|x| { let t = &self.things[*x as usize]; t.kind == 255 && digs(&t.stuff) < 0.8 * digs(&self.stick) }) { let hours = self.shapes(None, y, 0).0; if hours <= slot { return Some(idea(PRESS, To::Thing(y), None, hours)); } }
            let stick = digs(&self.stick); if let Some((r, _)) = self.raw(cell).iter().enumerate().map(|(k, s)| (k, digs(s))).filter(|x| x.1 < 0.8 * stick).min_by(|a, b| a.1.total_cmp(&b.1)) { return Some(idea(TAKE, To::Raw(r as u8), None, 1.5f32.min(slot))); }
        }
        if habit & SOWS != 0 {
            let near: Vec<u32> = cells_near(cell, 1).flat_map(|c| self.cells[c as usize].fields.iter().copied()).collect();
            if let Some(f) = near.iter().copied().filter(|f| self.fields[*f as usize].stands > 1.0).max_by(|a, b| self.fields[*a as usize].stands.total_cmp(&self.fields[*b as usize].stands)) { return Some(Idea { and: None, ..idea(TAKE, To::Field(f), sharp, slot) }); }
            let mine: f32 = self.p[i as usize].tills.iter().filter(|x| self.t - x.0 < 11 * MOMENTS).map(|x| x.1).sum(); if mine < GROUND {
                // of what one has that grows and would be ripe in time, what gives most for the work
                let c = self.cells[cell as usize].c; let edge = sharp.map_or(self.stick, |x| self.things[x as usize].stuff);
                let best = reach.iter().copied().filter_map(|x| { let t = &self.things[x as usize]; let k = t.kind as usize; if t.kind == 255 || !SOWN.contains(&k) || !in_time(m, self.ripe(k), self.stays(k)) || self.feeds(x) < 2.0 { return None; } let per = harvest(&self.n, &c, k, t.bred, 160.0); let worth = per / (400.0 * digs(&edge) + 20.0 + per * (reaps(&self.n, k, &edge) + grinds(&self.n, k))); Some((x, k as u8, worth)) }).filter(|x| x.2 > 0.5).max_by(|a, b| a.2.total_cmp(&b.2));
                if let Some((x, kind, _)) = best { let to = near.iter().copied().find(|f| { let z = &self.fields[*f as usize]; z.kind == kind && z.stands <= 0.0 && z.sown < 0.95 * z.ha }).map_or(To::Ground, To::Field); return Some(Idea { and: sharp, ..idea(PUT, to, Some(x), slot) }); }
            }
        }
        if habit & STORES != 0 {
            let all = self.cells[cell as usize].people.len() as f32; let have: f32 = reach.iter().map(|x| self.feeds(*x)).sum(); if have < MONTHS * NEED * all {
                let mut best: Option<(f32, u16, u8)> = None; for s in near_stretches(cell) { let far = (1.0 - 2.0 * roams(s, cell) / WALKS / 8.0).max(0.0); for w in 0..self.cells[s as usize].wild.len() { let k = &self.cells[s as usize].wild[w]; if !k.open[m] || k.kind == SOON { continue; } let r = far * self.brings(s, w, m, slot, 1.0, self.arm(i, sharp)) / slot; if best.is_none_or(|b| r > b.0) { best = Some((r, s, w as u8)); } } }
                if let Some((r, s, w)) = best { if r > 0.3 { return Some(Idea { seen: r, how: 1, ..idea(TAKE, To::Wild(s, w), sharp, slot) }); } }
            }
        }
        None
    }
}
