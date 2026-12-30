//! What somebody feels, and how feelings travel: to those around who are close, and to those who had a hand in it.
use crate::{given::*, world::*};

impl World {
    /// How much of what q feels i feels too: more the closer, a little for anybody one knows, more for a small one; nothing for somebody who did one harm.
    pub fn close(&self, i: u32, q: u32) -> f32 { let p = &self.p[i as usize]; self.with_heart(p, self.knows(i, q).map_or(0.0, |k| k.warm(p.heart[9])), q) }
    pub fn with(&self, i: u32, k: &Known) -> f32 { let p = &self.p[i as usize]; self.with_heart(p, k.warm(p.heart[9]), k.who) }
    fn with_heart(&self, p: &Person, warm: f32, q: u32) -> f32 { (p.heart[0] * warm + p.heart[1] + if warm < 0.0 { 0.0 } else { p.heart[2] * (1.0 - self.p[q as usize].size).max(0.0).powi(2) }).clamp(0.0, 1.0) }
    /// How bad somebody feels, as one sees it, with one's own heart.
    pub fn looks_bad(&self, q: u32, heart: &[f32; HEARTS]) -> f32 { let p = &self.p[q as usize]; deep(body_feels(p, heart) + heart[6] * p.alone) }
    /// What one feels of how those one knows feel, and of having lost somebody: the strongest most of all, but none of it is ever drowned by the rest. Whom one doesn't see any more, one feels as one last saw them, and that pales, whether they live or not: so going away takes no pain from anybody.
    pub fn others(&self, i: u32) -> f32 {
        let p = &self.p[i as usize]; let (mut live, mut lost) = (0.0, p.grief); for k in &p.knows { let q = &self.p[k.who as usize]; let with = self.with(i, k); if !q.on { lost = lost.max(with * k.seen); } else { live += (with * if q.place == p.place { self.looks_bad(k.who, &p.heart) } else { k.seen }).powi(2); } } live.sqrt() + lost
    }
    /// All that somebody feels at this moment, as one number: 0 is nothing bad at all. What one feels oneself, and what one feels for others; the worst of each is as bad as dying.
    pub fn bad(&self, i: u32) -> f32 { self.bad_if(i, self.p[i as usize].alone) }
    /// The same, if one were so alone.
    pub fn bad_if(&self, i: u32, alone: f32) -> f32 { let p = &self.p[i as usize]; deep(body_feels(p, &p.heart) + p.heart[6] * alone + p.heart[10] * p.wrong) + deep(self.others(i)) }
    /// How good a moment is: 1 when nothing is bad, 0 at the worst there is, and nothing for the dead. A straight line between, so that relief counts as much for the wretched as for the well.
    pub fn good(&self, i: u32) -> f32 { let p = &self.p[i as usize]; if p.on { 1.0 - (p.bad - p.joy - self.held(i)) / WORST } else { 0.0 } }
    /// Holding a small one feels good, for as long as one holds it.
    pub fn held(&self, i: u32) -> f32 { let p = &self.p[i as usize]; if self.places[p.place as usize].people.iter().any(|q| self.p[*q as usize].carried == i) { p.heart[6] * HOLDS } else { 0.0 } }
    /// How it is now for everybody, and how those look whom one sees.
    pub fn feels_now(&mut self) {
        let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on).collect(); if self.which == 0 || self.which == TURNS { for &i in &who { self.p[i as usize].alone = self.alone_at(i, self.p[i as usize].place); } }
        let all: Vec<f32> = who.iter().map(|i| self.bad(*i)).collect(); for (&i, b) in who.iter().zip(all) { let p = &mut self.p[i as usize]; p.was = p.bad; p.bad = b; let g = self.good(i); self.count.good += g as f64 / (12 * MOMENTS * TURNS as i32) as f64; }
        for &i in &who { let (place, heart) = (self.p[i as usize].place, self.p[i as usize].heart); for k in 0..self.p[i as usize].knows.len() { let q = self.p[i as usize].knows[k].who; if self.p[q as usize].on && self.p[q as usize].place == place { let b = self.looks_bad(q, &heart); let k = &mut self.p[i as usize].knows[k]; k.seen = b; k.place = place; } } }
    }
    /// Something good or bad came to somebody from these people: it changes how close they are.
    pub fn came(&mut self, i: u32, much: f32, from: &[u32]) { if much.abs() < 1e-4 || !self.p[i as usize].on { return; } let v: Vec<u32> = from.iter().copied().filter(|q| *q != i && *q != NONE && self.p[*q as usize].on).collect(); let n = v.len() as f32; for q in v { let k = self.known(i, q); k.came = (k.came + much / n).clamp(-20.0, 20.0); } }
    /// Somebody was wronged by somebody: it hurts, it stays for a while, and one thinks less of them.
    pub fn is_wronged(&mut self, i: u32, much: f32, by: u32) { if !self.p[i as usize].on || by == i { return; } let p = &mut self.p[i as usize]; p.wrong = (p.wrong + much).min(10.0); self.came(i, -much, &[by]); }
    /// Those who saw somebody die know how it had gone.
    pub fn is_mourned(&mut self, i: u32, place: u16) { for q in self.places[place as usize].people.clone() { if q != i && self.knows(q, i).is_some() { let heart = self.p[q as usize].heart; let bad = self.looks_bad(i, &heart).max(2.0); self.known(q, i).seen = bad; } } }
}
