//! Goes through the coming year in one's head, month by month, as it went so far: what each deed brought when somebody did it, with the others in it who eat at the same fire. Things add up, what is eaten is gone, a part spoils as it did.
//! This file can't look into nature or into the world: every amount in it was seen by somebody. What one hasn't seen is supposed to be like the most alike one has seen; where there is nothing like it, nothing comes of it.
use crate::{deed::*, given::*};
use std::{cell::RefCell, collections::HashMap};

pub const NEVER: i32 = i32::MIN;
/// What came of an hour of gathering something: where, what, in which month of the year, and how many hours all together were there then (each step twice as many); thousand kcal; when that was.
#[derive(Clone, Copy)]
pub struct Hour { pub key: u32, pub came: f32, pub when: i32 }
impl Hour { pub fn at(&self) -> u16 { (self.key >> 16) as u16 } pub fn what(&self) -> u8 { (self.key >> 8) as u8 } pub fn month(&self) -> usize { (self.key >> 4 & 15) as usize } pub fn many(&self) -> u32 { self.key & 15 } }
fn key(at: u16, what: u8, m: usize, hours: f32) -> u32 { (at as u32) << 16 | (what as u32) << 8 | (m as u32) << 4 | ((1.0 + hours.max(0.0) / 50.0).log2().round() as u32).min(15) }
/// What part of what one wanted one got out of a heap where one doesn't eat, by the month of the year.
#[derive(Clone, Copy)]
pub struct Went { pub from: Spot, pub came: [f32; 12], pub when: [i32; 12] }
/// What came of a field: by the month it was sown, thousand kcal a hectare; hours for a hectare, hours to bring in a thousand kcal, when it was ripe and how long it stood.
#[derive(Clone, Copy)]
pub struct Grew { pub at: u16, pub what: u8, pub came: [f32; 12], pub when: [i32; 12], pub sow: f32, pub reap: f32, pub ripe: u8, pub stays: u8 }
/// `unlike`: how different an hour usually was a month later, a kilometre further, with twice as many hours put in: summed up, and how many steps that were. Everybody learns it from what they saw; it begins alike for all three.
#[derive(Clone)]
pub struct Knows { pub hours: Vec<Hour>, pub went: Vec<Went>, pub grew: Vec<Grew>, pub unlike: [(f32, f32); 3] }
impl Default for Knows { fn default() -> Self { Knows { hours: vec![], went: vec![], grew: vec![], unlike: [(1.0, 1.0); 3] } } }

fn months_apart(a: usize, b: usize) -> f32 { let d = a.abs_diff(b); d.min(12 - d) as f32 }
impl Knows {
    fn steps(&self) -> [f32; 3] { self.unlike.map(|u| u.0 / u.1) }
    pub fn saw(&mut self, at: u16, what: u8, m: usize, hours: f32, came: f32, when: i32, away: impl Fn(u16, u16) -> f32) {
        let k = key(at, what, m, hours); let new = Hour { key: k, came, when }; let mut near = [(f32::INFINITY, 0.0f32); 3];
        for h in &self.hours { if h.what() != what || h.key == k { continue; } let far = [months_apart(h.month(), m), if h.at() == at { 0.0 } else { away(h.at(), at) }, h.many().abs_diff(new.many()) as f32]; let on: Vec<usize> = (0..3).filter(|j| far[*j] > 0.0).collect(); if let [j] = on[..] { if far[j] < near[j].0 { near[j] = (far[j], (h.came - came).abs()); } } }
        for j in 0..3 { if near[j].0.is_finite() { self.unlike[j].0 += near[j].1; self.unlike[j].1 += near[j].0; } }
        match self.hours.binary_search_by_key(&k, |h| h.key) { Ok(i) => self.hours[i] = new, Err(i) => self.hours.insert(i, new) }
    }
    pub fn got(&mut self, from: Spot, m: usize, came: f32, when: i32) { let k = match self.went.iter().position(|w| w.from == from) { Some(k) => k, None => { self.went.push(Went { from, came: [0.0; 12], when: [NEVER; 12] }); self.went.len() - 1 } }; let w = &mut self.went[k]; w.came[m] = came; w.when[m] = when; }
    pub fn field(&mut self, at: u16, what: u8) -> &mut Grew { let k = match self.grew.iter().position(|w| w.at == at && w.what == what) { Some(k) => k, None => { self.grew.push(Grew { at, what, came: [0.0; 12], when: [NEVER; 12], sow: 0.0, reap: 0.0, ripe: 0, stays: 0 }); self.grew.len() - 1 } }; &mut self.grew[k] }
    /// Hears from somebody what came of their deeds; what was seen last counts.
    pub fn hears(&mut self, o: &Knows) {
        let mut all = Vec::with_capacity(self.hours.len() + 8); let (mut a, mut b) = (self.hours.iter().peekable(), o.hours.iter().peekable());
        loop { match (a.peek(), b.peek()) { (Some(x), Some(y)) if x.key == y.key => { all.push(if y.when > x.when { **y } else { **x }); a.next(); b.next(); } (Some(x), Some(y)) if x.key < y.key => { all.push(**x); a.next(); } (_, Some(y)) => { all.push(**y); b.next(); } (Some(x), None) => { all.push(**x); a.next(); } (None, None) => break } } self.hours = all;
        for w in &o.went { match self.went.iter_mut().find(|x| x.from == w.from) { Some(x) => for m in 0..12 { if w.when[m] > x.when[m] { x.came[m] = w.came[m]; x.when[m] = w.when[m]; } }, None => self.went.push(*w) } }
        for w in &o.grew { match self.grew.iter_mut().find(|x| x.at == w.at && x.what == w.what) { Some(x) => for m in 0..12 { if w.when[m] > x.when[m] { x.came[m] = w.came[m]; x.when[m] = w.when[m]; (x.sow, x.reap, x.ripe, x.stays) = (w.sow, w.reap, w.ripe, w.stays); } }, None => self.grew.push(*w) } }
    }
    fn sown(&self, at: u16, what: u8, m: usize, away: &impl Fn(u16, u16) -> f32) -> Option<(f32, Grew)> {
        let s = self.steps(); let mut best: (f32, i32, Option<(f32, Grew)>) = (f32::INFINITY, NEVER, None);
        for w in &self.grew { if w.what != what { continue; } let far = if w.at == at { 0.0 } else { away(w.at, at) } * s[1]; if far > best.0 { continue; } for k in 0..12 { if w.when[k] == NEVER { continue; } let d = far + months_apart(k, m) * s[0]; if d < best.0 || d == best.0 && w.when[k] > best.1 { best = (d, w.when[k], Some((w.came[k], *w))); } } } best.2
    }
    fn heap(&self, from: Spot, m: usize) -> Option<f32> { let w = self.went.iter().find(|w| w.from == from)?; (0..12).filter(|k| w.when[*k] != NEVER).min_by(|a, b| months_apart(*a, m).total_cmp(&months_apart(*b, m)).then(w.when[*b].cmp(&w.when[*a]))).map(|k| w.came[k]) }
}
/// What somebody supposes while they think: each question is only thought through once.
pub struct Supposes<'a> { knows: &'a Knows, steps: [f32; 3], hours: RefCell<HashMap<u32, Option<f32>>> }
impl<'a> Supposes<'a> {
    pub fn new(knows: &'a Knows) -> Self { Supposes { knows, steps: knows.steps(), hours: Default::default() } }
    /// What an hour of gathering this brings there in that month, with so many hours put in by all together.
    fn hour(&self, at: u16, what: u8, m: usize, hours: f32, away: &impl Fn(u16, u16) -> f32) -> Option<f32> {
        let k = key(at, what, m, hours); if let Some(x) = self.hours.borrow().get(&k) { return *x; } let s = self.steps; let many = k & 15; let mut best = (f32::INFINITY, NEVER, None);
        for h in &self.knows.hours { if h.what() != what { continue; } let d = months_apart(h.month(), m) * s[0] + if h.at() == at { 0.0 } else { away(h.at(), at) * s[1] } + h.many().abs_diff(many) as f32 * s[2]; if d < best.0 || d == best.0 && h.when > best.1 { best = (d, h.when, Some(h.came)); } }
        self.hours.borrow_mut().insert(k, best.2); best.2
    }
}
/// Somebody who has to do with the fire where one would eat, and oneself: what they do is there to be seen. `mouths`: how much they and the small ones who go after them eat there, `small`: how many of those need looking after, `way`: hours a day to that fire.
#[derive(Clone)]
pub struct One { pub i: u32, pub life: Vec<Deed>, pub cell: u16, pub eats: bool, pub mouths: f32, pub small: f32, pub way: f32, pub hungry: f32, pub strong: f32 }
/// How things stand where one would eat: how much lies there, what part spoils in a year. And how close the small ones are to me, and how it feels to be among those who live there.
pub struct Now { pub month: i32, pub fire: Option<Spot>, pub lies: f32, pub rots: f32, pub kids: f32, pub alone: f32 }
/// A field one would work on: which, where, what grows there, what stands there, what was sown.
#[derive(Clone, Copy)]
pub struct Plot { pub f: Spot, pub at: u16, pub what: u8, pub stands: f32, pub sown: f32 }
/// How a year would go: how each of the next twelve months would feel, how a year would on average over the next two, and whether everything in it was seen before.
#[derive(Clone, Copy)]
pub struct Goes { pub months: [f32; 12], pub year: f32, pub known: bool }

/// `all`: oneself first, then the others at that fire. `far`: what part of a day is left out there after the way. `load`: hours the others put in there. `now`: whether things stand so that a deed is done, where that isn't about hunger or what lies there.
pub fn relive(all: &[&One], n: &Now, s: &Supposes, plots: &[Plot], far: impl Fn(u16, u16) -> f32, away: impl Fn(u16, u16) -> f32, load: impl Fn(u16, u8, usize) -> f32, now: impl Fn(u32, &Deed) -> bool) -> Goes {
    struct Grows { p: Plot, grew: f32, took: Vec<f32>, left: u8 } let k = all.len(); let cap = DAY * 30.4; let knows = s.knows;
    let mut fields: Vec<Grows> = plots.iter().map(|p| { let best = (0..12).filter_map(|m| knows.sown(p.at, p.what, m, &away)).map(|x| x.0).fold(0.0, f32::max); Grows { p: Plot { sown: p.sown * best, ..*p }, grew: p.stands, took: vec![0.0; k], left: if p.stands > 0.0 { 1 } else { 0 } } }).collect();
    let mouths: f32 = all.iter().map(|o| o.mouths).sum(); let fires = all.iter().filter(|o| o.eats).count().max(1) as f32; let small: f32 = all.iter().map(|o| o.small).sum(); let keeps = (FIRE + MOUTH * mouths + CHILD * small) / fires; let eaters = NEED * mouths.max(1.0); let spoils = (1.0 - n.rots.clamp(0.0, 0.9999)).powf(1.0 / 12.0);
    let mut level = n.lies; let mut hungry: Vec<f32> = all.iter().map(|o| o.hungry).collect(); let (mut hours, mut had) = (vec![0.0f32; k], vec![0.0f32; k]); let mut known = true; let mut out = Goes { months: [0.0; 12], year: 0.0, known: true };
    let mine = |at: u16, what: u8, m: usize| all[0].life.iter().filter(|d| d.from == Spot::Wild(at) && d.what == what && d.at(m)).map(|d| d.much.min(cap)).sum::<f32>();
    for t in 0..24 { let m = (n.month + t).rem_euclid(12) as usize; for j in 0..k { hours[j] = (30.4 * (ORDER + if all[j].eats { keeps } else { FIRE + MOUTH } + all[j].way)).min(cap); had[j] = 0.0; }
        // who comes first is luck: one month I, the other month they
        let turn = |j: usize| if t % 2 == 0 { j } else { k - 1 - j };
        let is_on = |j: usize, d: &Deed, hungry: &[f32], level: f32| d.at(m) && match d.when.see { See::Any => true, See::Hungry => d.when.holds(hungry[j]), See::Lies => d.when.holds(level / eaters), _ => now(all[j].i, d) };
        let body = |s: Spot| if let Spot::Body(b) = s { all.iter().position(|o| o.i == b) } else { None };
        let lacks = |d: &Deed, level: f32, had: &[f32]| if Some(d.to) == n.fire { if d.till.is_finite() { (d.till * eaters - level).max(0.0) } else { f32::INFINITY } } else if let Some(b) = body(d.to) { (NEED - had[b]).max(0.0) } else { f32::INFINITY };
        let arrives = |d: &Deed, much: f32, level: &mut f32, had: &mut [f32]| if Some(d.to) == n.fire { *level += much; } else if let Some(b) = body(d.to) { had[b] += much; };
        for j in (0..k).map(turn) { for d in &all[j].life { if d.verb == Verb::Stay && is_on(j, d, &hungry, level) { hours[j] = (hours[j] + d.much * 30.4).min(cap); } }
            for d in &all[j].life { let Spot::Wild(at) = d.from else { continue }; if !is_on(j, d, &hungry, level) { continue; } let want = lacks(d, level, &had); if want <= 0.0 { continue; } let go = d.much.min(cap - hours[j]);
                let Some(c) = s.hour(at, d.what, m, load(at, d.what, m) + mine(at, d.what, m), &away) else { if j == 0 { known = false; } hours[j] += go; continue }; let came = c * far(at, all[j].cell); if came <= 0.0 { continue; } let much = (go * came).min(want); hours[j] += much / came; arrives(d, much, &mut level, &mut had); } }
        if !fields.is_empty() {
            for j in (0..k).map(turn) { for d in &all[j].life { let Spot::Field(_) = d.to else { continue }; if !is_on(j, d, &hungry, level) { continue; } let Some(f) = fields.iter_mut().find(|f| f.p.f == d.to) else { continue }; let Some((came, g)) = knows.sown(f.p.at, d.what, m, &away) else { if j == 0 { known = false; } continue }; let ha = d.much / d.lasts.max(1) as f32; let done = ((cap - hours[j]) / (ha * g.sow).max(1e-3)).min(1.0); hours[j] += ha * g.sow * done; f.p.sown += ha * done * came; } }
            for f in &mut fields { let Some((_, g)) = knows.sown(f.p.at, f.p.what, m, &away).filter(|g| g.1.stays > 0) else { continue }; if g.ripe as usize == m { f.grew = f.p.sown; f.p.stands = f.p.sown; f.p.sown = 0.0; f.took.fill(0.0); f.left = g.stays; } else if f.left > 0 { f.left -= 1; if f.left == 0 { f.p.stands = 0.0; } } }
            for j in (0..k).map(turn) { for d in &all[j].life { let Spot::Field(_) = d.from else { continue }; if !is_on(j, d, &hungry, level) { continue; } let Some(f) = fields.iter_mut().find(|f| f.p.f == d.from) else { continue }; let want = (d.much * f.grew - f.took[j]).min(f.p.stands).min(lacks(d, level, &had)); if want <= 0.0 { continue; } let each = knows.sown(f.p.at, f.p.what, m, &away).map_or(0.0, |g| g.1.reap); let much = want * ((cap - hours[j]) / (want * each).max(1e-3)).min(1.0); hours[j] += much * each; f.took[j] += much; f.p.stands -= much; arrives(d, much, &mut level, &mut had); } }
        }
        for j in (0..k).map(turn) { for d in &all[j].life { let Spot::Heap(_) = d.from else { continue }; if d.to == Spot::Body(all[j].i) && Some(d.from) == n.fire || !is_on(j, d, &hungry, level) { continue; } let much = if let Spot::Body(_) = d.to { d.much * NEED } else { d.much }.min(lacks(d, level, &had)); if much <= 0.0 { continue; }
            let much = if Some(d.from) == n.fire { let x = much.min(level); level -= x; x } else { match knows.heap(d.from, m) { Some(c) => much * c, None => { if j == 0 { known = false; } continue; } } }; hours[j] = (hours[j] + much / CARRIED * 0.2).min(cap); arrives(d, much, &mut level, &mut had); } }
        for j in (0..k).map(turn) { if !all[j].eats && j > 0 { continue; } let need = NEED * all[j].mouths; let eats = (need - had[j]).max(0.0).min(level); level -= eats; hungry[j] = hungry[j] * MENDS + (1.0 - (had[j] + eats) / need).max(0.0); } level *= spoils;
        let f = -(hurts(hungry[0], true) + n.kids * hurts(hungry[0], false) + tires(hours[0], all[0].strong) + n.alone); if t < 12 { out.months[t as usize] = f; if t == 11 { out.known = known; } } out.year += 0.5 * f; }
    out
}
