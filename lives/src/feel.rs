//! How a feeling travels: to those around who are close, and to those who had a hand in it.
use crate::{given::*, ways::*, world::*};
use earth::luck::Luck;
use folk::given::ACTS;

pub fn soft(x: f32) -> f32 { x / (1.0 + x.abs()) }
/// How much better one is off than another, seen by how bad it feels: -1 to 1.
pub fn better(mine: f32, theirs: f32) -> f32 { (theirs - mine) / (theirs + mine).max(1e-3) }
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
        if from != NONE && from != i && from == self.doing.0 && self.how.ways { self.wishes(i, much); } let n = others.len() as f32; for q in others { let k = self.known(i, q); k.came += much / n; }
    }
    /// What somebody just did felt good or bad to me: I would have them do it again, or leave it, as strongly as I felt it. What about it mattered is a guess.
    fn wishes(&mut self, i: u32, much: f32) {
        let v = &self.p[i as usize].wishes; if v.len() >= WISHES && v.iter().all(|w| w.force.abs() >= much.abs()) { return; } let (_, deed, key) = self.doing; let mut l = self.l.clone(); self.new_ways += 1; let w = Way::new(&mut l, deed, key, much, (i, self.new_ways), 0.0); self.l = l;
        let v = &mut self.p[i as usize].wishes; if v.len() >= WISHES { let k = (0..v.len()).min_by(|a, b| v[*a].force.abs().total_cmp(&v[*b].force.abs())).unwrap(); v.swap_remove(k); } v.push(w);
    }
    /// How bad the last year was for q, as i would feel it.
    pub fn bad(&self, i: u32, q: u32) -> f32 { let (h, y) = (&self.p[i as usize].heart, &self.p[q as usize].year); h[4] * y[0] + h[5] * y[1] + h[6] * y[2] + h[7] * y[3] }
    /// How bad somebody's last year looks to me.
    fn seems(&self, l: &mut Luck, i: u32, q: u32) -> f32 { self.bad(i, q) * (LOOKS * l.bell()).exp() }
    /// Somebody follows a way of theirs, against their pull.
    pub fn follows(&mut self, i: u32, n: usize, key: &Key, against: f32) {
        self.count.against += 1.0; let first = self.p[i as usize].ways[n].first.0; if !self.p[first as usize].on { self.count.of_dead += 1.0; } let w = &mut self.p[i as usize].ways[n]; w.used += 1.0; w.costs += against / (MOMENTS as f32 * TURNS as f32); w.lately = *key; let (from, said) = (w.from, w.said);
        if from != i && said && self.p[from as usize].on && self.p[from as usize].cell == self.p[i as usize].cell { self.count.followed += 1.0; let r = self.p[from as usize].heart[2]; let p = &mut self.p[from as usize]; p.heeded += EXPECTS * (1.0 - p.heeded); self.feels(from, r, &[], i); }
    }
    /// Somebody tells me to do or leave something. I go along the more readily the closer they are and the better they live.
    pub fn hears(&mut self, q: u32, i: u32, w: &Way) {
        if self.how.without & 2 != 0 || on_trial(&self.p[q as usize].ways) { return; } let mut l = self.l.clone(); let i2 = if self.how.anybody { let there = &self.cells[self.p[q as usize].cell as usize].people; there[l.below(there.len())] } else { i }; let much = 0.5 * if i2 == q { 0.5 } else { self.close(q, i2).max(0.0) } + 0.5 * better(self.seems(&mut l, q, i2), self.bad(q, q)).max(0.0);
        if l.chance(self.p[q as usize].heart[9] * much) { let now = self.bad(q, q); if takes_over(&mut l, &mut self.p[q as usize].ways, w, &w.key, i, true, now, true) { self.count.passed[1] += 1.0; } } self.l = l;
    }
    /// The month is over. Is my life better than when I took this up? And how do those live who do as others don't?
    pub fn ways_settle(&mut self, who: &[u32]) {
        for &i in who { if !self.p[i as usize].on || !self.acts(i) { continue; } let now = self.bad(i, i); let p = &mut self.p[i as usize]; settles(&mut p.ways, |costs, then| better(now + costs, then), p.heart[10]); for w in &mut p.wishes { w.force *= 1.0 - PALES; } }
        if self.how.others { for &i in who { if self.p[i as usize].on && self.acts(i) { self.looks_around(i); } } }
    }
    /// A few of those around: how do they live, what do they do against the pull, and what do they tell of others? So one gets to know how those live who do this or that, whoever they are.
    /// What goes with a better life one tries; what of one's own goes with a worse one, one lets be. While one grows, one also takes over what somebody close does, however they live.
    fn looks_around(&mut self, i: u32) {
        let there = self.cells[self.p[i as usize].cell as usize].people.clone(); let mut l = self.l.clone(); let (ready, sure) = (self.p[i as usize].heart[9], self.p[i as usize].heart[12]); let grows = 1.0 - self.p[i as usize].size; let now = self.bad(i, i); let start = l.below(there.len()); let mut seen = vec![];
        for k in 0..there.len() { let q = there[(start + k) % there.len()]; if q == i || !self.acts(q) { continue; } seen.push(q); let whose = if self.how.anybody { let k = l.below(there.len()); there[k] } else { q }; let bad = self.seems(&mut l, i, whose); let does = self.p[q as usize].ways.iter().filter(|w| w.is_done()).map(|w| w.first).collect(); let when = self.t; learns_of(&mut self.p[i as usize].lives, Life { who: q, when, bad, does });
            // and they tell me of others
            for _ in 0..TELLS { let v = &self.p[q as usize].lives; if v.is_empty() { break; } let x = v[l.below(v.len())].clone(); if x.who != i { learns_of(&mut self.p[i as usize].lives, x); } } if seen.len() == WATCHES { break; } }
        let me = Life { who: i, when: self.t, bad: now, does: self.p[i as usize].ways.iter().filter(|w| w.is_done()).map(|w| w.first).collect() }; let sure_of = |p: &Person, way: (u32, u32)| goes_with(p.lives.iter().chain(std::iter::once(&me)), way);
        for q in seen { let close = self.close(i, q); let does: Vec<Way> = self.p[q as usize].ways.iter().filter(|w| w.is_done()).cloned().collect(); for w in &does { let p = &mut self.p[i as usize]; if p.ways.iter().any(|o| o.first == w.first) { continue; }
            let young = self.how.without & 1 == 0 && l.chance(ready * grows * close); if !young && (self.how.without & 4 != 0 || on_trial(&p.ways) || sure_of(p, w.first) < sure || !l.chance(ready)) { continue; } if takes_over(&mut l, &mut p.ways, w, &w.lately, q, false, now, !young) { self.count.passed[0] += 1.0; } } }
        let p = &mut self.p[i as usize]; if !on_trial(&p.ways) { if let Some(k) = (0..p.ways.len()).find(|k| sure_of(p, p.ways[*k].first) < -sure) { let w = &mut p.ways[k]; w.off = true; w.trial = true; w.firm = 0.5; w.then = now; } }
        self.l = l;
    }
}
