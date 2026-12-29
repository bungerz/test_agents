//! How a feeling travels: to those around who are close, and to those who had a hand in it.
use crate::{given::*, world::*};
use folk::given::ACTS;

pub fn soft(x: f32) -> f32 { x / (1.0 + x.abs()) }
fn joins(hands: &mut Vec<u32>, i: u32) { hands.retain(|q| *q != i); hands.push(i); if hands.len() > HANDS { hands.remove(0); } }

impl World {
    pub fn into_thing(&mut self, x: u32, i: u32) { joins(&mut self.things[x as usize].hands, i); }
    pub fn into_field(&mut self, f: u32, i: u32) { joins(&mut self.fields[f as usize].hands, i); }
    /// Somebody feels something that came from a thing these people had a hand in, or from somebody. Those around who are close feel a part of it too. Whoever did one harm leaves one cold.
    pub fn feels(&mut self, i: u32, much: f32, hands: &[u32], from: u32) {
        self.takes_in(i, much, hands, from, NONE); if much.abs() < 1e-3 { return; } let there = &self.cells[self.p[i as usize].cell as usize].people; if there.len() < 2 { return; }
        let with: Vec<(u32, f32)> = there.iter().copied().filter(|q| *q != i && *q != from && self.p[*q as usize].size >= ACTS).map(|q| (q, if much < 0.0 { self.minds(q, i, -much) } else { self.close(q, i) * much })).filter(|x| x.1.abs() > 1e-3).collect(); for (q, r) in with { self.takes_in(q, r, hands, from, i); if much < 0.0 && r > 0.0 { let k = self.known(q, i); k.came = (k.came + r).min(0.0); } }
        // anger is spent when it has what it wants: whoever sees somebody suffer who did them harm bears them less of a grudge afterwards
        if much < 0.0 && from != NONE && from != i && self.p[from as usize].on { let r = self.minds(from, i, -much); if r > 0.0 { let k = self.known(from, i); k.came = (k.came + r).min(0.0); } }
    }
    /// `with`: the one whose feeling one shares. Whoever only feels something hasn't brought it about.
    fn takes_in(&mut self, i: u32, much: f32, hands: &[u32], from: u32, with: u32) {
        if much == 0.0 || !self.p[i as usize].on { return; } let mut others: Vec<u32> = hands.iter().copied().filter(|q| *q != i && *q != with && self.p[*q as usize].on).collect(); if from != NONE && from != i && from != with && !others.contains(&from) { others.push(from); }
        // what others do to one is part of how a moment felt
        if from != NONE && with == NONE { self.p[i as usize].felt -= much; }
        let n = others.len() as f32; for q in others { let k = self.known(i, q); k.came += much / n; if self.how.learns { self.it_came(i, q, much / n); } }
    }
    /// How bad somebody feels, as one sees it.
    pub fn looks_bad(&self, q: u32, heart: &[f32; HEARTS]) -> f32 { let p = &self.p[q as usize]; heart[4] * folk::given::hurts(p.hungry, p.size).min(20.0) + heart[5] * (p.hours / DAYS / folk::given::TIRED_AT).powi(2) + heart[6] * p.year[2] + heart[7] * p.hurt }
    /// What one feels of how those one knows feel, the more the closer: the strongest of it, for one has only one heart to feel it with. Whom one doesn't see any more, one feels as one last saw them, and that pales, whether they live or not: so going away takes no pain from anybody.
    pub fn others(&self, i: u32) -> f32 { let p = &self.p[i as usize]; p.knows.iter().map(|k| { let q = &self.p[k.who as usize]; self.with(i, k) * if q.on && q.cell == p.cell { self.looks_bad(k.who, &p.heart) } else { k.seen } }).fold(p.grief, f32::max) }
    /// The moment is over: how it felt, only counted; and how those looked whom one saw.
    pub fn moment_ends(&mut self, who: &[u32]) {
        for &i in who { if !self.p[i as usize].on || !self.acts(i) { continue; } let with = self.others(i); let k = 0; self.count.bad[k][0] += self.p[i as usize].felt as f64; self.count.bad[k][1] += with as f64; self.count.with += with as f64; self.count.grown[k] += 1.0 / (12 * MOMENTS) as f64; }
        for &i in who { self.p[i as usize].felt = 0.0; if !self.p[i as usize].on { continue; } let (cell, heart) = (self.p[i as usize].cell, self.p[i as usize].heart); for k in 0..self.p[i as usize].knows.len() { let q = self.p[i as usize].knows[k].who; if self.p[q as usize].on && self.p[q as usize].cell == cell { self.p[i as usize].knows[k].seen = self.looks_bad(q, &heart); } } }
    }
    /// Those who saw somebody die know how it had gone, and how they felt.
    pub fn is_mourned(&mut self, i: u32, cell: u16) {
        for q in self.cells[cell as usize].people.clone() { if q != i && self.knows(q, i).is_some() { let heart = self.p[q as usize].heart; let bad = self.looks_bad(i, &heart); self.known(q, i).seen = bad; } }
    }
}
