//! How a feeling travels: through the thing it came from, to everything one did to it before, and to the people who are in its story.
use crate::{given::*, head::*, world::*};

impl World {
    /// A deed begins its story. Whoever is there and looks can learn from it too.
    pub fn begins(&mut self, i: u32, verb: usize, key: Key, looked: f32) -> u32 {
        let there = &self.cells[self.p[i as usize].cell as usize].people; let mut seen = [NONE; WATCHES]; if self.way.watches && there.len() > 1 { let from = self.l.below(there.len()); let mut n = 0; for k in 0..there.len() { let q = there[(from + k) % there.len()]; if q != i && self.p[q as usize].size >= folk::given::ACTS { seen[n] = q; n += 1; if n == WATCHES { break; } } } }
        let d = Deed { who: i, verb: verb as u8, key, looked, at: self.t, came: 0.0, at_once: 0.0, next: None, seen, saw: [0.0; WATCHES], held_by: 1, over: false, sort: 0, more: 0.0 };
        let id = match self.free_deeds.pop() { Some(k) => { self.deeds[k as usize] = d; k } None => { self.deeds.push(d); self.deeds.len() as u32 - 1 } }; if self.way.through_time { self.p[i as usize].lately.push_back(id); self.deeds[id as usize].held_by += 1; if self.p[i as usize].lately.len() > LATELY { let old = self.p[i as usize].lately.pop_front().unwrap(); self.forget(vec![old]); } } id
    }
    /// This deed is now part of the story of something. What the same person did to it before has led here.
    pub fn joins_story(&mut self, mut story: Vec<u32>, d: u32) -> Vec<u32> {
        if story.contains(&d) { return story; } let (who, at, verb, key) = { let x = &self.deeds[d as usize]; (x.who, x.at, x.verb, x.key) }; for o in &story { let x = &mut self.deeds[*o as usize]; if x.who == who && x.next.is_none() && !x.over && x.at <= at { x.next = Some(Box::new((verb, key, (at - x.at) as f32 / MOMENTS as f32))); } }
        story.push(d); self.deeds[d as usize].held_by += 1; if story.len() > DEEDS { let old = story.remove(0); self.forget(vec![old]); } story
    }
    pub fn into_thing(&mut self, x: u32, d: u32) { let s = std::mem::take(&mut self.things[x as usize].story); let s = self.joins_story(s, d); self.things[x as usize].story = s; }
    pub fn into_field(&mut self, f: u32, d: u32) { let s = std::mem::take(&mut self.fields[f as usize].story); let s = self.joins_story(s, d); self.fields[f as usize].story = s; }
    pub fn into_person(&mut self, q: u32, d: u32) { let i = self.deeds[d as usize].who; if i == q || !self.p[i as usize].on || !self.p[q as usize].on { return; } let s = std::mem::take(&mut self.known(i, q).story); let s = self.joins_story(s, d); self.known(i, q).story = s; }
    /// No longer part of some story. A deed that is part of none any more is over.
    pub fn forget(&mut self, story: Vec<u32>) { for d in story { let x = &mut self.deeds[d as usize]; x.held_by -= 1; if x.held_by == 0 { self.ends(d); self.free_deeds.push(d); } } }
    /// Now one knows what came of it. Those who saw it and are still there know what they saw come of it, whenever they were around, and that only roughly.
    pub fn ends(&mut self, d: u32) {
        if self.deeds[d as usize].over { return; } self.deeds[d as usize].over = true; if !self.way.learns { return; } let x = self.deeds[d as usize].clone(); if let Some(v) = &mut self.ended { v.push((x.verb as usize, x.sort, x.looked, x.more, x.came)); }
        let next = x.next.as_ref().map(|n| (n.0 as usize, &n.1, n.2)); let lesson = Lesson { verb: x.verb as usize, key: &x.key, looked: x.looked, came: x.came, at_once: x.at_once, next }; let mut l = self.l.clone(); if self.p[x.who as usize].on { let h = self.p[x.who as usize].heart; let found = self.p[x.who as usize].head.learn(&mut l, &lesson, h[9], h[11], h[12]); self.finds(x.who, found); } let cell = self.p[x.who as usize].cell;
        for (k, q) in x.seen.into_iter().enumerate() { if q == NONE || !self.p[q as usize].on || self.p[q as usize].cell != cell { continue; } let rough = (0.5 * ROUGHLY * l.bell()).exp(); let h = self.p[q as usize].heart; let lesson = Lesson { came: x.looked + (x.saw[k] - x.looked) * rough, ..lesson }; let found = self.p[q as usize].head.learn(&mut l, &lesson, h[9] * h[10], h[11], h[12]); self.finds(q, found); }
        self.l = l;
    }
    /// One found out how true somebody's words were.
    fn finds(&mut self, i: u32, found: Option<(u32, f32)>) { if let Some((who, truth)) = found { if who != i && self.p[who as usize].on { let k = self.known(i, who); k.truth += BELIEVES.1 * (truth - k.truth); } } }

    /// Something came of a deed. Who watched it back then and is around now sees it in the face.
    fn came_of(&mut self, d: u32, much: f32, now: bool) { let x = &mut self.deeds[d as usize]; if x.over { return; } x.came += much; if now { x.at_once += much; } let cell = self.p[x.who as usize].cell; for k in 0..WATCHES { let q = x.seen[k]; if q != NONE && self.p[q as usize].on && self.p[q as usize].cell == cell { x.saw[k] += much; } } }
    /// The usual way: whatever one feels goes back to what one did lately, whatever it was.
    fn back_through_time(&mut self, i: u32, much: f32, now: bool) { let patience = self.p[i as usize].heart[11] * MOMENTS as f32; let t = self.t; let v = std::mem::take(&mut self.p[i as usize].lately); let mut w = 1.0; for d in v.iter().rev() { let at = self.deeds[*d as usize].at; if now || w < 1.0 { self.came_of(*d, w * 0.5f32.powf((t - at) as f32 / patience) * much, now && at == t && w == 1.0); } w *= STEP_BACK; } self.p[i as usize].lately = v; }
    /// What the deed itself feels like, without any thing in between: only one's own.
    pub fn itself(&mut self, i: u32, d: u32, much: f32) { let p = &mut self.p[i as usize]; p.face += much; p.felt += much; if self.way.through_time { self.back_through_time(i, much, true); } else { self.came_of(d, much, true); } }
    /// Somebody feels something that came from a thing with this story, or from somebody. Those around who are close feel a part of it too.
    pub fn feels(&mut self, i: u32, much: f32, story: &[u32], from: u32) {
        self.takes_in(i, much, story, from, NONE); if much.abs() < 1e-3 { return; } let there = &self.cells[self.p[i as usize].cell as usize].people; if there.len() < 2 { return; }
        let with: Vec<(u32, f32)> = there.iter().copied().filter(|q| *q != i && *q != from && self.p[*q as usize].size >= folk::given::ACTS).map(|q| (q, self.close(q, i) * much)).filter(|x| x.1.abs() > 1e-3).collect(); for (q, r) in with { self.takes_in(q, r, story, from, i); }
        if from != NONE && self.p[from as usize].on && self.p[from as usize].cell == self.p[i as usize].cell { let r = self.close(from, i) * much; self.takes_in(from, r, story, NONE, i); }
    }
    /// `with`: the one whose feeling one shares. Whoever only feels something hasn't brought it about.
    fn takes_in(&mut self, i: u32, much: f32, story: &[u32], from: u32, with: u32) {
        if much == 0.0 || !self.p[i as usize].on { return; } self.p[i as usize].face += much; self.p[i as usize].felt += much; let patience = self.p[i as usize].heart[11] * MOMENTS as f32; let t = self.t; let less = |at: i32| 0.5f32.powf((t - at) as f32 / patience);
        let mut late = false; let mut others: Vec<u32> = if from != NONE && from != i { vec![from] } else { vec![] }; for d in story { let x = &self.deeds[*d as usize]; if x.over { continue; } let (who, at) = (x.who, x.at); if who == i { late |= t - at >= 3 * MOMENTS; if !self.way.through_time { self.came_of(*d, less(at) * much, at == t); } } else if !others.contains(&who) { others.push(who); } }
        if much > 0.0 { self.count.good += much as f64; if late { self.count.late += much as f64; } } others.retain(|q| *q != with && self.p[*q as usize].on);
        if self.way.through_time { self.back_through_time(i, much, true); }
        if others.is_empty() { return; } let n = others.len() as f32; let more = { let p = &mut self.p[i as usize]; let more = much - p.from_others; p.often.1 += 1.0; p.from_others += more * USUAL.max(1.0 / (1.0 + p.often.1)); more }; for q in others { let k = self.known(i, q); k.came += much / n; k.when = t; let s = k.story.clone(); if self.way.through_time { continue; } for d in s { if story.contains(&d) { continue; } let at = self.deeds[d as usize].at; self.came_of(d, less(at) * more / n, false); } }
    }
    /// What a deed was like, against how a deed usually feels, goes back to what one did before to the same thing or person: a moment spent on it isn't spent elsewhere.
    pub fn passes_back(&mut self, i: u32, d: u32, tired: f32, story: Vec<u32>) {
        let r = -tired - self.p[i as usize].usual; let patience = self.p[i as usize].heart[11] * MOMENTS as f32; let t = self.t; let less = |at: i32| 0.5f32.powf((t - at) as f32 / patience);
        if self.way.through_time { let r = -self.p[i as usize].usual; self.back_through_time(i, r, false); return; }
        for o in story { let x = &self.deeds[o as usize]; if o != d && x.who == i { let at = x.at; self.came_of(o, less(at) * r, false); } }
    }
}
