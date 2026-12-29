//! How a feeling travels: to those around who are close, and to those who had a hand in it.
use crate::{given::*, head::*, world::*};
use folk::given::ACTS;

pub fn soft(x: f32) -> f32 { x / (1.0 + x.abs()) }
fn joins(hands: &mut Vec<u32>, i: u32) { hands.retain(|q| *q != i); hands.push(i); if hands.len() > HANDS { hands.remove(0); } }

impl World {
    pub fn into_thing(&mut self, x: u32, i: u32) { joins(&mut self.things[x as usize].hands, i); }
    pub fn into_field(&mut self, f: u32, i: u32) { joins(&mut self.fields[f as usize].hands, i); }
    /// Somebody feels something that came from a thing these people had a hand in, or from somebody. Those around who are close feel a part of it too. Whoever did one harm leaves one cold.
    pub fn feels(&mut self, i: u32, much: f32, hands: &[u32], from: u32) {
        self.takes_in(i, much, hands, from, NONE); if much.abs() < 1e-3 { return; } let there = &self.cells[self.p[i as usize].cell as usize].people; if there.len() < 2 { return; }
        let with: Vec<(u32, f32)> = there.iter().copied().filter(|q| *q != i && *q != from && self.p[*q as usize].size >= ACTS).map(|q| (q, self.close(q, i) * much)).filter(|x| x.1.abs() > 1e-3).collect(); for (q, r) in with { self.takes_in(q, r, hands, from, i); }
    }
    /// `with`: the one whose feeling one shares. Whoever only feels something hasn't brought it about.
    fn takes_in(&mut self, i: u32, much: f32, hands: &[u32], from: u32, with: u32) {
        if much == 0.0 || !self.p[i as usize].on { return; } let mut others: Vec<u32> = hands.iter().copied().filter(|q| *q != i && *q != with && self.p[*q as usize].on).collect(); if from != NONE && from != i && from != with && !others.contains(&from) { others.push(from); }
        // what comes from others is part of how a moment felt
        if from != NONE || with != NONE { self.p[i as usize].felt -= much; }
        let n = others.len() as f32; for q in others { let k = self.known(i, q); k.came += much / n; }
    }
    /// The moment is over: how it stood, how it felt. One learns from it, and from what those one is with tell. What people lived passes on that way, also when they are gone.
    pub fn moment_ends(&mut self, who: &[u32]) {
        let mut l = self.l.clone(); let now = self.t;
        for &i in who { if !self.p[i as usize].on || !self.acts(i) { continue; } let s = self.stands(i); let k = self.goes_by(i) as usize; self.count.grown[k] += 1.0 / (12 * MOMENTS) as f64; let felt = self.p[i as usize].felt; let (looks, spans) = (self.p[i as usize].heart[2], self.how.spans); let h = self.p[i as usize].head.get_or_insert_with(|| Box::new(Head::new(looks, spans, l.0.wrapping_add(i as u64 * 7919)))); if let Some(x) = h.lives(&mut l, i, now, s, felt) { h.hears(x); } }
        if self.how.stories { for &i in who { if !self.p[i as usize].on || self.p[i as usize].head.is_none() { continue; } let there = &self.cells[self.p[i as usize].cell as usize].people; if there.len() < 2 { continue; } let from: [u32; HEARS] = std::array::from_fn(|_| there[l.below(there.len())]);
            for q in from { if q == i { continue; } let Some(h) = &self.p[q as usize].head else { continue }; let s = if h.stories.is_empty() { None } else { Some(h.stories[l.below(h.stories.len())].clone()) }; let d = if h.dids.is_empty() { None } else { Some(h.dids[l.below(h.dids.len())].clone()) }; let me = self.p[i as usize].head.as_mut().unwrap();
                if let Some(s) = s { if s.who != i { self.count.heard += 1.0; if !self.alive[s.who as usize] { self.count.of_dead += 1.0; } me.hears(s); } } if let Some(d) = d { me.learns(d); } } } }
        self.l = l; for &i in who { self.p[i as usize].felt = 0.0; }
    }
    /// Those who saw somebody die know how it had gone.
    pub fn is_mourned(&mut self, i: u32, cell: u16) {
        let Some(h) = self.p[i as usize].head.take() else { return }; if !self.how.stories { return; } let now = self.t; let mut l = self.l.clone(); for q in self.cells[cell as usize].people.clone() { if q == i { continue; } if let (Some(s), Some(me)) = (h.ends(&mut l, i, now), self.p[q as usize].head.as_mut()) { me.hears(s); } } self.l = l;
    }
}
