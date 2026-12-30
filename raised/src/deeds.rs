//! A turn: what comes to mind, how it looks, and what then really happens. Every deed is one of four: go, take, put, press. Which one somebody chooses isn't decided here.
use crate::{given::*, land::*, memory::*, world::*};
use earth::{body::*, flow::*, luck::Luck, stuff::*};
use folk::{given::{hurts, ACTS, DAY, DIES, EATS_FROM, HURTS, NEED}, place::{digs, grinds, harvest, in_time, reaps}, world::SOWN};

/// The four things a hand and two feet can do.
pub const GO: usize = 0; pub const TAKE: usize = 1; pub const PUT: usize = 2; pub const PRESS: usize = 3;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum To { Mouth, Here, Thing(u32), Field(u32), Ground, Fire, Oven(u32), Person(u32), Place(u16, u32), Wild(u16, u8), Raw(u8) }
/// Something one could do. `with`: what one puts, or uses; `and`: a second thing one uses or adds; `how`: which of two ways; `seen`: how much there seems to be, kg.
#[derive(Clone, Debug)]
pub struct Idea { pub verb: usize, pub to: To, pub with: Option<u32>, pub and: Option<u32>, pub how: u8, pub hours: f32, pub seen: f32 }
impl To { pub fn sort(&self) -> usize { match self { To::Mouth => 0, To::Here => 1, To::Thing(_) => 2, To::Field(_) => 3, To::Ground => 4, To::Fire => 5, To::Oven(_) => 6, To::Person(_) => 7, To::Place(..) => 8, To::Wild(..) => 9, To::Raw(_) => 10 } } }
pub fn named(deed: u8) -> String { format!("{} {}", ["go", "take", "put", "press"][deed as usize / 16], ["mouth", "down", "thing", "field", "ground", "fire", "oven", "person", "place", "wild", "raw"][deed as usize % 16]) }
/// Somebody is at something: where, who, what, and with which sorts of things, as others see them (with an edge or not).
#[derive(Clone, Debug)]
pub struct Doing { pub place: u16, pub who: u32, pub what: Idea, pub with: Option<(u16, bool)>, pub and: Option<(u16, bool)> }
fn idea(verb: usize, to: To, with: Option<u32>) -> Idea { Idea { verb, to, with, and: None, how: 0, hours: 0.1, seen: 0.0 } }
/// A piece one picks up weighs so much; hours to look for it.
pub const PIECE: f32 = 5.0;
pub const LOOKS_FOR: f32 = 1.5;
fn rough(l: &mut Luck) -> f32 { (ROUGHLY * l.bell()).exp() }
fn soft(x: f32) -> f32 { x / (1.0 + x.abs()) }

impl World {
    pub fn slot(&self, i: u32) -> f32 { let p = &self.p[i as usize]; let day = if p.ill > 0.0 { LYING.0 + KEEP } else { DAY }; (day * DAYS - p.hours).clamp(0.0, DAY * DAYS / TURNS as f32) }
    pub fn room(&self, i: u32) -> f32 { (CARRIES * self.p[i as usize].size - self.p[i as usize].hands.iter().map(|x| self.weighs(*x)).sum::<f32>()).max(0.0) }
    pub fn belly_left(&self, i: u32) -> f32 { (belly(self.whole(i)) - self.p[i as usize].ate).max(0.0) }
    pub fn small_one(&self, q: u32) -> bool { self.p[q as usize].size < ACTS }
    pub fn edge(&self, x: Option<u32>) -> Stuff { x.map(|x| &self.things[x as usize]).filter(|x| x.edge > 0.0).map_or(self.stick, |x| x.stuff) }
    /// Hours of the day left for it after the way there and back.
    pub fn far(&self, s: u16, c: u16) -> f32 { (1.0 - 2.0 * roams(self.apart(s, c)) / WALKS / 8.0).max(0.0) }
    /// Thousand kcal that so many hours bring there, after what has been taken there this month. For large animals: how many each of them brings down on average, if so many go together with so strong arms in all. They go together, so together they meet an animal once, and share it.
    pub fn brings(&self, s: u16, w: usize, hours: f32, arm: f32, many: f32) -> f32 {
        let c = &self.places[s as usize]; let k = &c.wild[w]; if k.large { let kind = &self.n.kinds[k.kind as usize]; let meets = MEETS * k.stock.0 / (KM * KM) * (1.0 - (1.0 - NEARS.0 - NEARS.1 * kind.calm).powf(many)); return hours * meets / (1.0 + 3.0 * meets) * struggle(1.0, arm, kind.kg / 70.0, 1.0) / many; }
        let had = (k.had * c.year).max(1e-3); let all = |h: f32| had * (1.0 - (-k.hand * h / had).exp()); all(k.hours + hours) - all(k.hours)
    }
    /// What is near and what one could do with it: what looks most, some by luck. Nothing is left out because it would be bad.
    pub fn comes_to_mind(&self, l: &mut Luck, i: u32) -> Vec<Idea> {
        let p = &self.p[i as usize]; let slot = self.slot(i); let mut v: Vec<Idea> = Vec::with_capacity(40); if slot <= 0.05 { return v; } let c = &self.places[p.place as usize];
        let some = |l: &mut Luck, from: &[u32]| if from.is_empty() { None } else { Some(from[l.below(from.len())]) }; let few = |l: &mut Luck, from: &[u32], n: usize| -> Vec<u32> { if from.len() <= n { from.to_vec() } else { let a = l.below(from.len()); (0..n).map(|k| from[(a + k) % from.len()]).collect() } };
        let mine = self.in_reach(i, true, false); let lies = self.in_reach(i, false, true); let all: Vec<u32> = mine.iter().chain(&lies).copied().collect(); let (food, others): (Vec<u32>, Vec<u32>) = all.iter().partition(|x| self.things[**x as usize].kind != 255); let hollow: Vec<u32> = others.iter().copied().filter(|x| self.things[*x as usize].holds > 0.0).collect(); let used = |l: &mut Luck| if l.chance(0.5) { self.sharp(i) } else { some(l, &others) };
        for x in few(l, &food, 4) { v.push(idea(PUT, To::Mouth, Some(x))); }
        // what grows and lives around: what looks most, and some by luck
        let around = &self.sight[p.place as usize].1; let mut wild: Vec<(f32, u16, u8, bool)> = vec![]; for (large, eyes, most, luck) in [(false, 6, 3, 3), (true, 2, 1, 1)] { let of: Vec<&(f32, u16, u8, bool)> = around.iter().filter(|x| x.3 == large).collect(); let mut take: Vec<(f32, usize)> = (0..of.len().min(eyes)).map(|k| (of[k].0 * rough(l), k)).collect(); take.sort_by(|a, b| b.0.total_cmp(&a.0)); take.truncate(most); for _ in 0..luck { if !of.is_empty() { let k = l.below(of.len()); if !take.iter().any(|t| t.1 == k) { take.push((of[k].0 * rough(l), k)); } } } wild.extend(take.into_iter().map(|(kg, k)| (kg, of[k].1, of[k].2, large))); }
        for &(seen, s, w, large) in &wild { v.push(Idea { hours: slot * if l.chance(0.7) { 1.0 } else { 0.2 + 0.6 * l.unit() }, seen, ..idea(TAKE, To::Wild(s, w), if large { used(l) } else { None }) }); }
        if c.burns.is_some() && c.fire < FED - 0.5 { v.push(Idea { hours: FIRE * DAYS, ..idea(PUT, To::Fire, None) }); }
        // what lies about, into one's hand; what one holds, down, into something hollow, into the ground, into the fire
        for x in few(l, &lies, 2) { v.push(idea(TAKE, To::Thing(x), None)); } if let Some(x) = some(l, &mine) { v.push(idea(PUT, To::Here, Some(x))); }
        if let (Some(h), Some(x)) = (some(l, &hollow), some(l, &all)) { if x != h && self.things[x as usize].holds <= 0.0 && self.things[x as usize].at != At::In(h) { v.push(idea(PUT, To::Thing(h), Some(x))); } }
        if let Some(x) = some(l, &all) { let to = some(l, &c.fields).filter(|_| l.chance(0.5)).map_or(To::Ground, To::Field); v.push(Idea { and: used(l).filter(|y| *y != x), hours: slot * l.unit().max(0.05), ..idea(PUT, to, Some(x)) }); }
        if let Some(x) = some(l, &others) { let to = some(l, &hollow).filter(|h| *h != x).map_or(To::Fire, |h| if l.chance(0.5) { To::Oven(h) } else { To::Fire }); if to != To::Oven(x) { v.push(Idea { and: if l.chance(0.5) { some(l, &others).filter(|y| *y != x && to != To::Oven(*y)) } else { None }, hours: FIRE, ..idea(PUT, to, Some(x)) }); } }
        if let Some(y) = some(l, &others) { v.push(Idea { how: l.below(2) as u8, ..idea(PRESS, To::Thing(y), some(l, &others).filter(|x| *x != y)) }); }
        if !c.raw.is_empty() { v.push(Idea { hours: LOOKS_FOR, ..idea(TAKE, To::Raw(l.below(c.raw.len()) as u8), None) }); }
        let ripe: Vec<u32> = c.fields.iter().copied().filter(|f| self.fields[*f as usize].stands > 0.0).collect(); for f in few(l, &ripe, 2) { v.push(Idea { hours: slot, ..idea(TAKE, To::Field(f), used(l)) }); }
        // people: a few by luck, whoever one carries, the one who looks worst of those one is close to, and whoever did one most good or harm
        let there: Vec<u32> = c.people.iter().copied().filter(|q| *q != i).collect(); let mut who = few(l, &there, NOTICES); let near: Vec<&Known> = p.knows.iter().filter(|k| self.p[k.who as usize].on && self.p[k.who as usize].place == p.place).collect();
        if let Some(k) = near.iter().filter(|k| k.dear > 0.1).max_by(|a, b| (a.dear * a.seen).total_cmp(&(b.dear * b.seen))) { if !who.contains(&k.who) { who.push(k.who); } } if let Some(k) = near.iter().filter(|k| k.came.abs() > 0.01).max_by(|a, b| a.came.abs().total_cmp(&b.came.abs())) { if !who.contains(&k.who) { who.push(k.who); } } for k in &near { if self.p[k.who as usize].carried == i && !who.contains(&k.who) { who.push(k.who); } }
        for (k, q) in who.iter().copied().enumerate() { if let Some(x) = some(l, &mine) { let x = if l.chance(0.7) { some(l, &mine.iter().copied().filter(|x| self.things[*x as usize].kind != 255).collect::<Vec<_>>()).unwrap_or(x) } else { x }; v.push(Idea { how: l.below(2) as u8, ..idea(PUT, To::Person(q), Some(x)) }); }
            if self.small_one(q) && self.p[q as usize].carried == NONE { v.push(idea(TAKE, To::Person(q), None)); } if self.p[q as usize].carried == i { v.push(Idea { and: Some(q), ..idea(PUT, To::Here, None) }); }
            if k == 0 || k + 1 == who.len() { if let Some(x) = some(l, &self.p[q as usize].hands) { v.push(idea(TAKE, To::Thing(x), None)); } v.push(Idea { how: l.below(2) as u8, ..idea(PRESS, To::Person(q), used(l)) }); } }
        // what others here are at right now: one could do that too
        if self.how.sees { let at: Vec<&Doing> = self.doing.iter().filter(|y| y.place == p.place && y.who != i).collect(); if !at.is_empty() { let a = l.below(at.len()); for k in 0..at.len().min(SEES) { let y = at[(a + k) % at.len()]; if !v.iter().any(|z| self.same(z, y)) { if let Some(x) = self.joins_in(l, i, y, slot) { v.push(x); } } } } }
        // where one could go: to somebody one knows, to where people are, to what looks best, anywhere
        let mut places: Vec<(u16, u32)> = vec![]; let gone: Vec<&Known> = p.knows.iter().filter(|k| k.place != p.place && self.p[k.who as usize].on && self.apart(k.place, p.place) <= 9.0).collect(); if !gone.is_empty() { let k = gone[l.below(gone.len())]; places.push((k.place, k.who)); }
        let round: Vec<u16> = self.next(p.place).filter(|c| *c != p.place).collect(); let full: Vec<u16> = round.iter().copied().filter(|c| !self.places[*c as usize].people.is_empty()).collect(); if !full.is_empty() { places.push((full[l.below(full.len())], NONE)); } if let Some(w) = wild.iter().find(|w| w.1 != p.place && self.apart(w.1, p.place) <= 9.0) { places.push((w.1, NONE)); } places.push((round[l.below(round.len())], NONE));
        for (c, q) in places { v.push(Idea { hours: (self.apart(p.place, c) / WALKS).max(0.2), ..idea(GO, To::Place(c, q), None) }); }
        v.retain(|x| x.hours <= slot + 1e-3); while v.len() > COMES_TO_MIND - 1 { let k = l.below(v.len()); v.swap_remove(k); } v
    }

    // ---- how it looks ----
    /// The one a deed is about, if there is one.
    pub fn about(&self, x: &Idea) -> Option<u32> { match x.to { To::Person(q) => Some(q), To::Place(_, q) if q != NONE => Some(q), To::Thing(t) => Some(self.holder(t)).filter(|q| *q != NONE), _ => x.and.filter(|_| x.verb == PUT && x.to == To::Here && x.with.is_none()) } }
    /// Which sort of thing a deed is done to, or with.
    pub fn sorts(&self, i: u32, x: &Idea) -> (Option<u16>, Option<u16>) { let of = |t: u32| self.things[t as usize].sort; (match x.to { To::Thing(t) | To::Oven(t) => Some(of(t)), To::Field(f) => Some(self.fields[f as usize].kind as u16), To::Wild(s, w) => Some(self.places[s as usize].wild[w as usize].kind as u16), To::Raw(r) => self.places[self.p[i as usize].place as usize].raw_sorts.get(r as usize).copied(), _ => None }, if x.verb == PUT && x.to == To::Here && x.with.is_none() { None } else { x.with.map(of) }) }
    /// All that somebody sees of it when `by` does it, as numbers. What it is good for isn't among them.
    pub fn deed_looks(&self, i: u32, by: u32, x: &Idea) -> [f32; DEED] {
        let mut v = [0.0f32; DEED]; let p = &self.p[i as usize]; v[x.verb] = 1.0; v[4 + x.to.sort()] = 1.0; let (to, with) = self.sorts(i, x); if let Some(s) = to { v[15..23].copy_from_slice(&self.land.looks(s)); } if let Some(s) = with { v[23..31].copy_from_slice(&self.land.looks(s)); }
        v[31] = match x.to { To::Wild(..) => x.seen, To::Thing(t) => self.things[t as usize].kg, To::Field(f) => self.fields[f as usize].ha, _ => 0.0 }.ln_1p(); v[32] = x.hours / (DAY * DAYS / TURNS as f32); v[34] = x.how as f32; v[35] = [match x.to { To::Thing(t) => Some(t), _ => None }, x.with].iter().flatten().any(|t| self.things[*t as usize].kind != 255) as u8 as f32;
        match x.to { To::Wild(s, w) => { v[33] = self.apart(s, p.place) / 5.0; v[36] = self.places[s as usize].wild[w as usize].large as u8 as f32; } To::Field(f) => v[37] = (self.fields[f as usize].stands > 0.0) as u8 as f32, To::Thing(t) | To::Oven(t) => { v[37] = (self.things[t as usize].edge > 0.0) as u8 as f32; v[38] = (self.things[t as usize].holds > 0.0) as u8 as f32; }
            To::Place(c, _) => { let k = &self.places[c as usize]; v[33] = self.apart(c, p.place) / 5.0; v[54] = (k.people.len() as f32).ln_1p(); v[55] = p.knows.iter().filter(|k| k.place == c).map(|k| k.dear).fold(0.0, f32::max); v[56] = k.fire.min(1.0); let m = self.month_of_year(); v[57] = k.wild.iter().filter(|w| !w.large && w.open[m]).map(|w| self.an_hour(k, w)).sum::<f32>().ln_1p(); } _ => {} }
        if let Some(y) = x.with { let y = &self.things[y as usize]; v[39] = y.kg.ln_1p(); if y.edge > 0.0 { v[58] = 1.0; } if y.holds > 0.0 { v[59] = 1.0; } }
        if let Some(q) = self.about(x) { let k = self.knows(i, q); let o = &self.p[q as usize]; let there = o.place == p.place; v[40] = o.size; v[41] = (o.woman != p.woman) as u8 as f32; if let Some(k) = k { v[42] = k.dear; v[43] = soft(k.came); v[49] = k.grew as u8 as f32; } v[46] = (o.carried == i) as u8 as f32; v[47] = self.small_one(q) as u8 as f32; v[50..54].copy_from_slice(&o.looks); v[60] = 1.0;
            // whom one bore, and who bore one: she knows for sure; he knows whose father he is if he was there when it was small
            v[64] = (o.from == i || o.father == i && k.is_some_and(|k| k.grew)) as u8 as f32; v[65] = (p.from == q || p.father == q && k.is_some_and(|k| k.grew)) as u8 as f32;
            if there { v[44] = soft(self.looks_bad(q, &p.heart)); v[45] = (o.ill > 0.0 || o.hurt > 0.5) as u8 as f32; v[48] = o.hands.iter().map(|x| self.things[*x as usize].kg).sum::<f32>().ln_1p() / 3.0; v[61] = o.hungry.min(2.0); } }
        if self.how.sees { let (mut n, mut dear) = (0.0f32, 0.0f32); for q in self.at_it(by, x) { n += 1.0; dear = dear.max(self.knows(i, q).map_or(0.0, |k| k.dear)); } v[62] = n.ln_1p(); v[63] = dear; }
        v
    }
    fn sees_of(&self, t: Option<u32>) -> Option<(u16, bool)> { t.map(|t| { let y = &self.things[t as usize]; (y.sort, y.edge > 0.0) }) }
    /// Whether that is the same: the same deed, to the same, or with the same sort of thing.
    fn same(&self, x: &Idea, y: &Doing) -> bool { x.verb == y.what.verb && match (x.to, y.what.to) { (To::Place(a, _), To::Place(b, _)) => a == b, (a, b) => a == b && (matches!(a, To::Wild(..) | To::Field(_) | To::Person(_) | To::Raw(_)) || self.sees_of(x.with).map(|s| s.0) == y.with.map(|s| s.0)) } }
    /// Who else from here is at that right now.
    pub fn at_it<'a>(&'a self, i: u32, x: &'a Idea) -> impl Iterator<Item = u32> + 'a { let c = self.p[i as usize].place; self.joining.iter().chain(self.doing.iter().filter(move |y| !self.joining.iter().any(|z| z.who == y.who))).filter(move |y| y.place == c && y.who != i && self.same(x, y)).map(|y| y.who) }
    /// The same as somebody else is doing, for oneself: with what one has oneself. Any deed, not a certain one.
    fn joins_in(&self, l: &mut Luck, i: u32, y: &Doing, slot: f32) -> Option<Idea> {
        let o = &y.what; if o.to == To::Person(i) { return None; } let mine = |s: (u16, bool)| if s.1 { self.sharp(i) } else { self.in_reach(i, true, true).into_iter().find(|x| self.things[*x as usize].sort == s.0 && [i, NONE].contains(&self.holder(*x))) };
        let mut x = Idea { how: o.how, hours: o.hours.min(slot), ..idea(o.verb, o.to, y.with.and_then(mine)) }; if y.with.is_some() && x.with.is_none() && o.verb == PUT { return None; } x.and = y.and.and_then(mine).filter(|t| Some(*t) != x.with);
        if let To::Thing(t) | To::Oven(t) = o.to { if x.with == Some(t) || x.and == Some(t) || o.verb == PUT && x.with.is_some_and(|x| self.things[x as usize].holds > 0.0 || self.things[x as usize].at == At::In(t)) { return None; } }
        if o.to == To::Here && y.with.is_none() { x.and = Some(self.places[self.p[i as usize].place as usize].people.iter().copied().find(|q| self.p[*q as usize].carried == i)?); }
        match o.to { To::Wild(s, w) => { x.seen = self.sight[self.p[i as usize].place as usize].1.iter().find(|k| k.1 == s && k.2 == w)?.0 * rough(l); x.hours = slot; } To::Field(_) => x.hours = slot, To::Place(c, _) => x.to = To::Place(c, y.who), _ => {} } Some(x)
    }
    /// What makes two deeds the same thing in one's memory: the deed, to and with which sort of thing, about whom, and who did it.
    fn deed_key(&self, i: u32, x: &Idea, by: u32, to_me: bool) -> u64 { let (to, with) = self.sorts(i, x); let who = self.about(x).map_or(0, |q| q as u64 + 1); let at = if let To::Place(c, _) = x.to { c as u64 + 1 } else { 0 }; earth::luck::mix((x.verb * 16 + x.to.sort()) as u64 | ((self.how.sees && self.at_it(by, x).next().is_some()) as u64) << 7 | (to.map_or(0, |s| s as u64 + 1)) << 8 | (with.map_or(0, |s| s as u64 + 1)) << 24 | at << 40, who, (by as u64 + 1) << 1 | to_me as u64) }

    // ---- a turn ----
    /// What everybody has in mind this turn, and which of it they do and say. Everybody sees the same and then they act one after the other, whoever is quicker first.
    pub fn acts_out(&mut self, mut all: Vec<(u32, Idea, u8)>) {
        let mut l = self.l.clone(); l.mixup(&mut all); self.l = l; for q in &mut self.p { q.joy = 0.0; q.came_of = [0.0; 2]; }
        // who goes after the same animals at the same time goes together
        self.party.clear(); for (i, x, _) in &all { if let To::Wild(s, w) = x.to { if self.places[s as usize].wild[w as usize].large && self.p[*i as usize].on { let arm = self.arm(*i, x.with); match self.party.iter_mut().find(|p| p.0 == (s, w)) { Some(p) => { p.1 += arm; p.2 += 1.0; } None => self.party.push(((s, w), arm, 1.0)) } } } }
        for (i, x, sound) in all { if !self.p[i as usize].on { continue; } self.says(i, sound); if self.still(i, &x) { self.does_and_minds(i, x); } }
    }
    pub fn says(&mut self, i: u32, sound: u8) { if sound != 0 { self.p[i as usize].said = (sound, self.t * TURNS as i32 + self.which as i32); self.count.said += 1.0; } }
    /// Whether that can still be done: somebody else may have been quicker.
    fn still(&self, i: u32, x: &Idea) -> bool {
        let p = &self.p[i as usize]; if x.hours > self.slot(i) + 0.05 { return false; } let here = |t: u32| { let y = &self.things[t as usize]; y.at != At::Gone && self.place(t) == p.place && [i, NONE].contains(&self.holder(t)) }; if !x.with.is_none_or(here) || !(x.and.is_none() || x.to == To::Here || here(x.and.unwrap())) { return false; }
        match x.to { To::Thing(t) => if x.verb == TAKE { self.things[t as usize].at != At::Gone && self.place(t) == p.place } else { here(t) }, To::Oven(t) => here(t), To::Person(q) => self.p[q as usize].on && self.p[q as usize].place == p.place, To::Field(f) => self.fields[f as usize].on, _ => true }
    }
    fn does_and_minds(&mut self, i: u32, mut x: Idea) {
        if let (PRESS, To::Thing(y)) = (x.verb, x.to) { x.hours = self.shapes(x.with, y, x.how).0.min(self.slot(i)); } let deed = (x.verb * 16 + x.to.sort()) as u8; let looks = self.deed_looks(i, i, &x); let key = self.deed_key(i, &x, i, false); let place = self.p[i as usize].place; let turn = self.t * TURNS as i32 + self.which as i32;
        let own = |w: &World, q: u32| { let p = &w.p[q as usize]; w.bad_if(q, if p.place != place || x.verb == GO { w.alone_at(q, p.place) } else { p.alone }) - p.joy - w.held(q) }; let other = self.about(&x).filter(|q| *q != i && self.p[*q as usize].place == place && x.verb != GO); let (was, had, was_q) = (own(self, i), self.holds(i), other.map(|q| own(self, q)));
        // eyes and ears are there from birth, long before the hands can do anything: whoever grows up among others has seen how they live
        let seers: Vec<u32> = if self.how.sees { let there: Vec<u32> = self.places[place as usize].people.iter().copied().filter(|q| *q != i && Some(*q) != other).collect(); if there.is_empty() { vec![] } else { let a = self.l.below(there.len()); (0..there.len().min(SEES)).map(|k| there[(a + k) % there.len()]).collect() } } else { vec![] };
        let mut keys: Vec<(u32, u64, bool)> = seers.iter().map(|q| (*q, self.deed_key(i, &x, i, false) ^ 0x5EE5, false)).collect(); if let Some(q) = other { keys.push((q, self.deed_key(i, &x, i, true), true)); } let keys: Vec<(u32, u64, bool, [f32; DEED])> = keys.into_iter().map(|(q, key, to_me)| (q, key, to_me, self.deed_looks(q, i, &x))).collect(); // everybody sees it with their own eyes
        self.count.deeds[x.verb] += 1.0; self.p[i as usize].hours += x.hours; self.p[i as usize].did = deed; let (with, and) = (self.sees_of(x.with), if x.to == To::Here { None } else { self.sees_of(x.and) }); self.joining.push(Doing { place, who: i, what: x.clone(), with, and }); self.does(i, &x);
        let got = self.holds(i) - had; if self.p[i as usize].on { let kind = { let (a, b) = self.sorts_key(&looks); earth::luck::mix(deed as u64, a, b) }; if self.p[i as usize].mind.done.insert(kind) { self.p[i as usize].joy += self.p[i as usize].heart[3]; } }
        // what came of it: for whoever did it as it feels, for the others as it looks
        let felt = |w: &World, q: u32, was: f32| if w.p[q as usize].on { was - own(w, q) } else { -DYING }; let mine = felt(self, i, was); let show = |x: f32| crate::memory::shown(0, x); let sound = self.p[i as usize].said; let sound = if sound.1 == turn { sound.0 } else { 0 };
        self.p[i as usize].came_of = [mine, got.max(0.0)]; if self.p[i as usize].on { self.keeps(i, Entry { key, deed: looks, came: [show(mine), crate::memory::shown(1, got.max(0.0)), 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], sound, turn, n: 0.0 }); }
        for (q, key, to_me, looks) in keys { if !self.p[q as usize].on { continue; } let far = rough(&mut self.l); let came = if to_me { felt(self, q, was_q.unwrap()) } else { mine * far }; let (dear, from) = self.knows(q, i).map_or((0.0, 0.0), |k| (k.dear, soft(k.came))); let o = &self.p[i as usize]; self.keeps(q, Entry { key, deed: looks, came: [show(came), crate::memory::shown(1, got.max(0.0)), 0.0, 0.0, to_me as u8 as f32, dear, from, o.size, o.looks[0], o.looks[1]], sound: if self.how.sees { sound } else { 0 }, turn, n: 0.0 }); }
    }
    fn sorts_key(&self, looks: &[f32; DEED]) -> (u64, u64) { let of = |v: &[f32]| v.iter().fold(0u64, |a, x| a.wrapping_mul(1_000_003) ^ x.to_bits() as u64); (of(&looks[15..23]), of(&looks[23..31])) }
    fn keeps(&mut self, i: u32, e: Entry) { let k = self.p[i as usize].mind.keeps(e); self.notes.push(Note::Kept(i, k)); }
    /// Kilograms in one's hands.
    fn holds(&self, i: u32) -> f32 { self.p[i as usize].hands.iter().map(|x| self.weighs(*x)).sum() }

    // ---- what a deed takes ----
    pub fn brings_in(&self, i: u32, f: u32, with: Option<u32>) -> f32 { let y = &self.fields[f as usize]; let k = y.kind as usize; (reaps(&self.n, k, &self.edge(with)) + grinds(&self.n, k)) / self.able(i, 1).max(0.05) }
    /// How much of this food one would give to them: a meal, or all of it, as far as they can take it.
    pub fn given(&self, q: u32, x: u32, how: u8) -> f32 { let f = self.feeds(x); if self.small_one(q) { if self.p[q as usize].size < EATS_FROM { return 0.0; } return f.min(self.belly_left(q)); } f.min(if how == 0 { MEAL * NEED * self.whole(q) / MOMENTS as f32 } else { f32::MAX }) }
    /// Hours to press an edge onto a piece, or to make it hollow; and what comes of it: hours the edge lasts, or litres. `None`: with a stick.
    pub fn shapes(&self, with: Option<u32>, y: u32, how: u8) -> (f32, f32) {
        let z = &self.things[y as usize]; let e = with.map_or(self.stick, |x| self.things[x as usize].stuff); let hard = z.stuff.get(HARD); let vol = z.kg / z.stuff.get(HEAVY);
        if how == 0 { ((5.0e-5 / press_on(&e, hard, WATTS, 1.0).max(1e-9)).max(0.3), edge_lasts(&z.stuff, 1.0)) } else { ((0.5 * vol / press_on(&e, hard, WATTS, 1.0).max(1e-9)).max(1.0), (vol / (5.5 * 0.01)).max(0.0).powf(1.5) * 1000.0) }
    }
    /// All who are striking somebody at the moment, and somebody who would join them: how strong they are together.
    fn side(&self, i: u32, with: Option<u32>, q: u32) -> f32 { self.arm(i, with) + self.struck.iter().filter(|x| x.1 == q && x.0 != i && self.p[x.0 as usize].on && self.p[x.0 as usize].place == self.p[q as usize].place).map(|x| self.arm(x.0, None)).sum::<f32>() }
    pub fn wins(&self, i: u32, with: Option<u32>, q: u32) -> f32 { struggle(1.0, self.side(i, with, q), 1.0, self.side(q, self.sharp(q), i)) }

    // ---- what happens ----
    fn wears(&mut self, x: Option<u32>, hours: f32) { if let Some(x) = x { let y = &mut self.things[x as usize]; if y.edge <= 0.0 { return; } y.edge = (y.edge - hours).max(0.0); if y.edge <= 0.0 { self.renames(x); } } }
    /// Somebody takes something others had a hand in, and they see it. It hurts them as far as they feel its lack.
    fn is_missed(&mut self, i: u32, hands: &[u32], food: f32) { let c = self.p[i as usize].place; let who: Vec<u32> = hands.iter().copied().filter(|q| *q != i && self.p[*q as usize].on && self.p[*q as usize].place == c && self.acts(*q)).collect(); if who.is_empty() { return; } let n = who.len() as f32; for q in who { let r = self.lack(q, food / n); self.is_wronged(q, r, i); } }
    /// The same for something with food in it: whoever had a hand in what is inside misses that.
    fn insides_missed(&mut self, i: u32, x: u32) { for k in self.things[x as usize].inside.clone() { let (hands, food) = (self.things[k as usize].hands.clone(), self.feeds(k)); self.is_missed(i, &hands, food); } }
    /// How bad it is for somebody to lose this food: how much hungrier they would be a month from now with what is left within their reach. Where there is plenty, nothing is lost.
    fn lack(&self, q: u32, food: f32) -> f32 { let p = &self.p[q as usize]; if food <= 0.0 { return p.heart[8] * BARE; } let month = NEED * self.whole(q); let have = self.in_reach(q, true, true).iter().map(|x| self.feeds(*x)).sum::<f32>().max(food) / month; let then = |have: f32| hurts((p.hungry + 1.0 - have).max(0.0), p.size); p.heart[8] * (deep(then((have - food / month).max(0.0))) - deep(then(have))) }
    /// It stills hunger, or makes ill. Whoever had a hand in it: that came from them.
    fn eats(&mut self, i: u32, x: u32, food: f32) {
        let whole = self.whole(i); let y = &self.things[x as usize]; let (hands, kind, bred) = (y.hands.clone(), y.kind, y.bred); let harm = self.land.harms[kind as usize]; let days = food / (NEED * whole) * 30.4; let feeds = if harm > 0.0 { 0.5 } else { 1.0 } * food; let p = &mut self.p[i as usize]; let was = deep(body_feels(p, &p.heart)); p.hungry = (p.hungry - feeds / (NEED * whole)).max(0.0); p.ate += food;
        if harm > 0.0 { p.ill = p.ill.max(POISON.0 * harm * days); p.hurt += POISON.1 * harm * days; self.count.bad_food += food as f64; } let better = was - deep(body_feels(p, &p.heart)); let c = p.place; self.count.ate += food as f64; self.came(i, better, &hands); self.gone(x); self.comes_up(c, kind, bred, SPILLS * food, f32::MAX);
    }
    fn into_hand(&mut self, i: u32, x: u32) { let room = self.room(i); let kg = self.weighs(x); let c = self.p[i as usize].place; if kg <= room { self.moves_to(x, At::Hand(i)); } else if self.things[x as usize].kind != 255 && room > 0.5 { let y = self.part(x, room / kg); self.moves_to(y, At::Hand(i)); self.moves_to(x, At::Place(c)); } else { self.moves_to(x, At::Place(c)); } }
    /// Two against each other. Both can be hurt, the one who loses more. Whoever strikes the same one counts together.
    fn blows(&mut self, i: u32, q: u32, with: Option<u32>, hard: f32) -> bool {
        self.count.blows += 1.0; let c = self.p[i as usize].place as i32; self.tell(3, i, q as i32, c); let won = { let p = self.wins(i, with, q); self.l.chance(p) }; self.struck.push((i, q)); for (a, b, h) in [(i, q, if won { 0.2 } else { 1.0 }), (q, i, if won { 1.0 } else { 0.2 })] { let h = h * hard; let p = &mut self.p[a as usize]; p.hurt += h * HURTS; p.skill[2] += 20.0 * hard; let r = p.heart[7] * h * HURTS; if a == q { self.is_wronged(a, r, b); } else { self.came(a, -r, &[b]); } if self.l.chance(DIES * h * h) { self.dies(a, 0); } } won
    }
    pub fn does(&mut self, i: u32, x: &Idea) {
        let c = self.p[i as usize].place; let m = self.month_of_year(); let hours = x.hours;
        match (x.verb, x.to) {
            (PUT, To::Mouth) => { let y = x.with.unwrap(); let (at, f) = (self.things[y as usize].at, self.feeds(y)); let g = f.min(self.belly_left(i)); if g <= 1e-4 { return; } let hands = self.things[y as usize].hands.clone(); let y = if g < 0.999 * f { self.part(y, g / f) } else { y }; if at != At::Hand(i) { self.is_missed(i, &hands, g); } self.eats(i, y, g); }
            (TAKE, To::Wild(s, w)) => {
                let w = w as usize; let eff = hours * self.far(s, c) * self.able(i, 0); self.p[i as usize].skill[0] += hours; let kind = self.places[s as usize].wild[w].kind; let food = self.n.kinds[kind as usize].food;
                let kg = if self.places[s as usize].wild[w].large { let (arms, many) = self.party.iter().find(|p| p.0 == (s, w as u8)).map_or((self.arm(i, x.with), 1.0), |p| (p.1, p.2)); let hope = self.brings(s, w, eff, arms, many); self.wears(x.with, 0.2 * hours); if !self.l.chance(1.0 - (-hope).exp()) { return; } let k = &mut self.places[s as usize].wild[w]; k.stock.0 = (k.stock.0 - 1.0).max(0.02 * k.stock.1); self.count.kills += 1.0; self.n.kinds[kind as usize].kg * 0.5 }
                    else { let g = self.brings(s, w, eff, 1.0, 1.0); self.places[s as usize].wild[w].hours += eff; g * 1000.0 / food.get(FEEDS).max(50.0) }; if kg < 1e-3 { return; } let y = self.new_thing(food, kg, kind, 0.0, At::Gone, vec![]); self.count.got += self.feeds(y) as f64; self.into_thing(y, i); self.into_hand(i, y); }
            (TAKE, To::Field(f)) => { let per = self.brings_in(i, f, x.with); let y = &mut self.fields[f as usize]; let g = (hours / per).min(y.stands); if g <= 1e-3 { return; } y.stands -= g; y.idle = 0; let (kind, bred, hands, empty) = (y.kind, y.bred, y.hands.clone(), y.stands <= 1e-2); self.count.reaped += g as f64; self.p[i as usize].skill[1] += hours; self.wears(x.with, hours * 0.5); let food = self.n.kinds[kind as usize].food; let z = self.new_thing(food, g * 1000.0 / food.get(FEEDS).max(50.0), kind, bred, At::Gone, hands.clone()); self.into_thing(z, i); self.is_missed(i, &hands, g); self.into_hand(i, z); if empty { self.fields[f as usize].stands = 0.0; self.fields[f as usize].hands.clear(); } }
            (TAKE, To::Raw(r)) => { let s = self.places[c as usize].raw[r as usize]; let y = self.new_thing(s, PIECE, 255, 0.0, At::Gone, vec![i]); self.into_hand(i, y); }
            (TAKE, To::Thing(y)) => { let q = self.holder(y); if q == i { self.moves_to(y, At::Hand(i)); return; } let kg = self.weighs(y); let room = self.room(i); if room < 0.5_f32.min(kg) { return; } let part = (room / kg).min(1.0); if part < 1.0 && self.things[y as usize].kind == 255 { return; } let g = self.feeds(y) * part; let hands = self.things[y as usize].hands.clone();
                if q != NONE { let won = !self.acts(q) || { let p = self.wins(i, None, q); self.l.chance(p) }; if !won { return; } let inside: f32 = self.things[y as usize].inside.iter().map(|k| self.feeds(*k)).sum(); let r = self.lack(q, g + inside); self.is_wronged(q, r, i); self.count.taken += 1.0; self.tell(2, i, q as i32, c as i32); } else { self.is_missed(i, &hands, g); self.insides_missed(i, y); } let z = if part < 1.0 { self.part(y, part) } else { y }; self.into_thing(z, i); self.moves_to(z, At::Hand(i)); }
            (TAKE, To::Person(q)) => { if self.p[q as usize].carried == NONE && self.small_one(q) { self.p[q as usize].carried = i; } }
            (PUT, To::Here) => { if let (None, Some(q)) = (x.with, x.and) { if self.p[q as usize].carried == i { self.p[q as usize].carried = NONE; } return; } if let Some(y) = x.with { self.moves_to(y, At::Place(c)); } }
            (PUT, To::Thing(h)) => { let y = x.with.unwrap(); let z = &self.things[h as usize]; if z.at == At::In(y) || y == h { return; } let full: f32 = z.inside.iter().map(|k| self.things[*k as usize].kg).sum(); let room = (0.7 * z.holds - full).max(0.0); let kg = self.things[y as usize].kg; if room < 0.1 { return; } let y = if kg > room { if self.things[y as usize].kind == 255 { return; } self.part(y, room / kg) } else { y }; self.into_thing(y, i); self.moves_to(y, At::In(h)); }
            (PUT, To::Person(q)) => { let y = x.with.unwrap(); let at = self.things[y as usize].at; let hands = self.things[y as usize].hands.clone(); self.count.gave += 1.0; self.tell(1, i, q as i32, c as i32); let joy = |w: &mut World| w.p[q as usize].joy += w.p[q as usize].heart[9] * BARE; if self.things[y as usize].kind == 255 { if at != At::Hand(i) { self.is_missed(i, &hands, 0.0); self.insides_missed(i, y); } self.into_thing(y, i); self.into_hand(q, y); joy(self); return; }
                let (f, g) = (self.feeds(y), self.given(q, y, x.how)); if g <= 1e-4 { return; } let z = if g < 0.999 * f { self.part(y, g / f) } else { y }; self.into_thing(z, i); if at != At::Hand(i) { self.is_missed(i, &hands, g); } if self.small_one(q) { self.eats(q, z, g); } else { self.into_hand(q, z); joy(self); } }
            (PUT, To::Ground | To::Field(_)) => {
                let y = x.with.unwrap(); let (at, hands, kind, bred) = { let y = &self.things[y as usize]; (y.at, y.hands.clone(), y.kind, y.bred) }; if at != At::Hand(i) { let f = self.feeds(y); self.is_missed(i, &hands, f); } let f = match x.to { To::Field(f) => Some(f), _ => None }; let fits = kind != 255 && SOWN.contains(&(kind as usize)) && f.is_none_or(|f| { let z = &self.fields[f as usize]; z.stands <= 0.0 && (z.sown <= 0.0 || z.kind == kind) });
                if !fits { if let Some(f) = f { let kg = self.things[y as usize].kg * self.things[y as usize].stuff.get(TENDS); let z = &mut self.fields[f as usize]; z.rich = (z.rich + kg / z.ha.max(0.01)).min(200.0); self.into_field(f, i); } self.gone(y); return; } // it only rots there, and leaves in the ground what growing things need
                let k = kind as usize; let time = in_time(m, self.ripe(k), self.stays(k)); let rich = f.map_or(self.places[c as usize].rest, |f| self.fields[f as usize].rich); let per = harvest(&self.n, &self.places[c as usize].c, k, bred, rich); if per <= 0.0 { self.gone(y); return; } let seeds = self.n.kinds[k].seed * per; let a_ha = (400.0 * digs(&self.edge(x.and)) + 20.0) / self.able(i, 1).max(0.05); let open = f.map_or(self.open(c, kind), |f| { let z = &self.fields[f as usize]; (z.ha - z.sown).max(0.0) }); let ha = (hours / a_ha).min(self.feeds(y) / seeds.max(1e-3)).min(if time { open } else { f32::MAX }); if ha <= 1e-4 { return; }
                self.count.sown += ha as f64; self.p[i as usize].skill[1] += hours; self.wears(x.and, hours); let part = (ha * seeds / self.feeds(y).max(1e-6)).min(1.0); let y = if part < 0.999 { self.part(y, part) } else { y }; if !time { let mut hands = hands; hands.retain(|q| *q != i); hands.push(i); self.sleeping.push(Seed { place: c, kind, bred, ha, hands }); self.gone(y); return; }
                let f = match f { Some(f) => f, None => self.patch_for(c, kind, bred) }; self.fields[f as usize].kind = kind; self.grows_on(f, c, ha, bred); for q in hands { self.into_field(f, q); } self.into_field(f, i); self.gone(y); }
            (PUT, To::Fire) if x.with.is_none() => { let k = &mut self.places[c as usize]; let more = hours / (FIRE * DAYS); k.fire = (k.fire + more).min(FED); self.count.fire += more as f64; }
            (PUT, To::Fire | To::Oven(_)) => {
                let y = x.with.unwrap(); let Some(fuel) = self.places[c as usize].burns else { return }; let (heat, air) = match x.to { To::Oven(h) => { let z = &self.things[h as usize]; let heat = fire(&fuel, (z.holds / 1000.0).max(1e-3), Some((&z.stuff, 0.02, 0.1)), 20.0); if heat > z.stuff.get(STANDS) { self.gone(h); return; } (heat, false) } _ => (fire(&fuel, 0.1, None, 20.0), true) };
                let a = self.things[y as usize].stuff; let b = x.and.filter(|b| self.things[*b as usize].at != At::Gone && *b != y); let new = self.n.change.become_(&a, b.map(|b| (&self.things[b as usize].stuff, 0.3)), Done { heat, air, wet: 0.0, press: 0.0 }); self.count.made += 1.0; let (kg, holds, at, hands) = { let y = &self.things[y as usize]; (y.kg, y.holds, y.at, y.hands.clone()) }; if at != At::Hand(i) { self.is_missed(i, &hands, 0.0); } self.gone(y); if let Some(b) = b { self.gone(b); } let z = self.new_thing(new, kg, 255, 0.0, At::Gone, hands); self.things[z as usize].holds = holds; self.renames(z); self.into_thing(z, i); self.into_hand(i, z); }
            (PRESS, To::Thing(y)) => { let (takes, makes) = self.shapes(x.with, y, x.how); if self.things[y as usize].kind != 255 || takes > hours + 1e-3 { return; } let z = &mut self.things[y as usize]; if x.how == 0 { z.edge = makes; } else { z.holds = makes; z.edge = 0.0; } self.renames(y); self.count.made += 1.0; self.into_thing(y, i); self.wears(x.with, hours); }
            (PRESS, To::Person(q)) => { self.wears(x.with, 0.2); self.blows(i, q, x.with, if x.how == 0 { PULLS } else { 1.0 }); }
            (GO, To::Place(to, _)) => self.goes(i, to),
            _ => {} }
    }
}
