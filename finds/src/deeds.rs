//! A turn: what comes to mind, how it looks, what draws most, and what then really happens. Every deed is one of four: go, take, put, press.
use crate::{facts::*, given::*, pull::*, world::*};
use earth::{body::*, flow::*, luck::{mix, Luck}, stuff::*};
use folk::{given::{hurts, ACTS, DIES, EATS_FROM, FEAR, HURTS, NEED, TIRED_AT}, place::*, world::SOWN};

/// The four things a hand and two feet can do.
pub const GO: usize = 0; pub const TAKE: usize = 1; pub const PUT: usize = 2; pub const PRESS: usize = 3;
/// With what one does it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum To { Mouth, Here, Thing(u32), Field(u32), Ground, Fire, Oven(u32), Person(u32), Place(u16, u32), Wild(u16, u8), Raw(u8) }
/// Something one could do. `with`: what one puts, or presses with; `and`: a second thing one uses or adds; `how`: which of two ways; `seen`: how much there seems to be; `out`: how much one is out in what one sees of somebody.
#[derive(Clone, Debug)]
pub struct Idea { pub verb: usize, pub to: To, pub with: Option<u32>, pub and: Option<u32>, pub how: u8, pub hours: f32, pub seen: f32, pub out: f32 }
impl To { /// Which sort of thing a deed is done to.
    pub fn sort(&self) -> u8 { match self { To::Mouth => 0, To::Here => 1, To::Thing(_) => 2, To::Field(_) => 3, To::Ground => 4, To::Fire => 5, To::Oven(_) => 6, To::Person(_) => 7, To::Place(..) => 8, To::Wild(..) => 9, To::Raw(_) => 10 } } }
impl Idea { pub fn deed(&self) -> u8 { self.verb as u8 * 16 + self.to.sort() } }
/// Only to look at.
pub fn named(deed: u8) -> String { format!("{} {}", ["go", "take", "put", "press"][deed as usize / 16], ["mouth", "down", "thing", "field", "ground", "fire", "oven", "person", "place", "wild", "raw"][deed as usize % 16]) }
fn idea(verb: usize, to: To, with: Option<u32>) -> Idea { Idea { verb, to, with, and: None, how: 0, hours: 0.1, seen: 0.0, out: 1.0 } }
/// A piece one picks up weighs so much; hours to look for it.
pub const PIECE: f32 = 5.0;
pub const LOOKS_FOR: f32 = 1.5;
/// Hours a fire takes, with looking for what burns (e).
pub const FIRE: f32 = 2.0;
/// How much one is out in what one sees.
/// (One draw of luck in four parts added up is nearly a bell, and much quicker.)
fn rough(l: &mut Luck) -> f32 { let r = l.next(); let sum: u32 = (0..4).map(|k| (r >> (16 * k)) as u32 & 0xffff).sum(); (ROUGHLY * (sum as f32 / 65536.0 - 2.0) * 1.732).exp() }
/// How bad a blow of such a hardness is, with the danger of dying from it, as folk::given says.
pub fn danger(hard: f32) -> f32 { HURTS * hard + DIES * hard * hard * FEAR }

impl World {
    /// How far I am wrong about what there is to be had there: as long as nothing new comes to be seen, in the same way at every look. Each month anew.
    pub fn wrong(&self, i: u32, s: u16, w: usize) -> f32 { rough(&mut Luck(mix(self.n.seed ^ ((i as u64) << 32), (s as u64) << 8 | w as u64, self.month() as u64))) }
    pub fn slot(&self, i: u32) -> f32 { (folk::given::DAY * DAYS - self.p[i as usize].hours).clamp(0.0, folk::given::DAY * DAYS / TURNS as f32) }
    /// How much less hungry so much food (thousand kcal) makes somebody, as they feel it.
    pub fn relief(&self, i: u32, food: f32) -> f32 { let p = &self.p[i as usize]; let less = (food / (NEED * self.whole(i))).min(p.hungry); p.heart[4] * (hurts(p.hungry, p.size) - hurts(p.hungry - less, p.size)) }
    /// How bad the hunger is that this food would keep away.
    pub fn worth(&self, i: u32, food: f32) -> f32 { let p = &self.p[i as usize]; let more = (food / (NEED * self.whole(i))).min(1.0); p.heart[4] * (hurts(p.hungry + more, p.size) - hurts(p.hungry, p.size)) }
    /// How bad it is for somebody to lose this food: the hunger it would keep away, now or later.
    pub fn misses(&self, i: u32, food: f32) -> f32 { self.worth(i, food).max(self.p[i as usize].later * food) }
    pub fn tiring(&self, i: u32, hours: f32) -> f32 { let p = &self.p[i as usize]; let (a, b) = (p.hours / DAYS / TIRED_AT, (p.hours + hours) / DAYS / TIRED_AT); p.heart[5] * (b * b - a * a) / MOMENTS as f32 / self.fresh(i).powi(2) }
    pub fn holds_food(&self, i: u32) -> f32 { self.p[i as usize].hands.iter().map(|x| self.feeds(*x) + self.things[*x as usize].inside.iter().map(|k| self.feeds(*k)).sum::<f32>()).sum() }
    pub fn room(&self, i: u32) -> f32 { (CARRIES * self.p[i as usize].size - self.p[i as usize].hands.iter().map(|x| self.weighs(*x)).sum::<f32>()).max(0.0) }
    pub fn belly(&self, i: u32) -> f32 { (BELLY * NEED * self.whole(i) / MOMENTS as f32 - self.p[i as usize].ate).max(0.0) }
    fn small_one(&self, q: u32) -> bool { self.p[q as usize].size < ACTS }
    /// Hours to loosen a cubic metre with this, or with a stick.
    pub fn edge(&self, x: Option<u32>) -> Stuff { x.map(|x| &self.things[x as usize]).filter(|x| x.edge > 0.0).map_or(self.stick, |x| x.stuff) }

    /// What is near and what one could do with it: a few things one notices by luck, a few deeds with each. Nothing is left out because it would be bad.
    fn comes_to_mind(&mut self, l: &mut Luck, i: u32, raw: usize, knows: Option<&Before>) -> Vec<Idea> {
        let p = &self.p[i as usize]; let m = self.month_of_year(); let slot = self.slot(i); let mut v: Vec<Idea> = Vec::with_capacity(40); if slot <= 0.05 { return v; }
        let some = |l: &mut Luck, from: &[u32]| if from.is_empty() { None } else { Some(from[l.below(from.len())]) }; let few = |l: &mut Luck, from: &[u32], n: usize| -> Vec<u32> { if from.len() <= n { from.to_vec() } else { let a = l.below(from.len()); (0..n).map(|k| from[(a + k) % from.len()]).collect() } };
        let mine = self.in_reach(i, true, false); let lies = self.in_reach(i, false, true); let all: Vec<u32> = mine.iter().chain(&lies).copied().collect(); let food: Vec<u32> = all.iter().copied().filter(|x| self.things[*x as usize].kind != 255).collect(); let others: Vec<u32> = all.iter().copied().filter(|x| self.things[*x as usize].kind == 255).collect(); let hollow: Vec<u32> = others.iter().copied().filter(|x| self.things[*x as usize].holds > 0.0).collect();
        // food into one's own mouth
        for x in few(l, &food, NOTICES) { v.push(idea(PUT, To::Mouth, Some(x))); }
        // what lies about, into one's hand; what one holds, down, into something hollow, into the ground, into the fire
        for x in few(l, &lies, 2) { v.push(idea(TAKE, To::Thing(x), None)); } if let Some(x) = some(l, &mine) { v.push(idea(PUT, To::Here, Some(x))); }
        if let (Some(h), Some(x)) = (some(l, &hollow), some(l, &all)) { if x != h && self.things[x as usize].holds <= 0.0 && self.things[x as usize].at != At::In(h) { v.push(idea(PUT, To::Thing(h), Some(x))); } }
        let near: Vec<u32> = cells_near(p.cell, 1).flat_map(|c| self.cells[c as usize].fields.iter().copied()).collect();
        if let Some(x) = some(l, &all) { let to = some(l, &near).filter(|_| l.chance(0.5)).map_or(To::Ground, To::Field); let hours = slot * l.unit().powi(2).max(0.01); v.push(Idea { and: some(l, &others).filter(|y| *y != x), hours, ..idea(PUT, to, Some(x)) }); }
        if let Some(x) = some(l, &others) { let to = some(l, &hollow).filter(|h| *h != x).map_or(To::Fire, |h| if l.chance(0.5) { To::Oven(h) } else { To::Fire }); if to != To::Oven(x) { v.push(Idea { and: if l.chance(0.5) { some(l, &others).filter(|y| *y != x && to != To::Oven(*y)) } else { None }, hours: FIRE, ..idea(PUT, to, Some(x)) }); } }
        // one thing against another: an edge, or a hollow
        if let Some(y) = some(l, &others) { let with = some(l, &others).filter(|x| *x != y); let how = l.below(2) as u8; v.push(Idea { how, hours: 0.1, ..idea(PRESS, To::Thing(y), with) }); }
        if raw > 0 { v.push(Idea { hours: LOOKS_FOR, ..idea(TAKE, To::Raw(l.below(raw) as u8), None) }); }
        // what grows around, as far as one gets in a day; roughly seen, the two that look best and one by luck; for all the time there is, or for some time by luck
        let able = self.able(i, 0); let mut wild: Vec<(f32, u16, u8, Option<u32>)> = vec![]; for s in near_stretches(p.cell) { let far = (1.0 - 2.0 * roams(s, p.cell) / WALKS / 8.0).max(0.0); for w in 0..self.cells[s as usize].wild.len() { let k = &self.cells[s as usize].wild[w]; if !k.open[m] { continue; } let with = if k.large { let best = knows.and_then(|b| b.best[HUNTS].0); if l.chance(0.5) { best } else { some(l, &others) } } else { None }; let many = if k.large { 1.0 + self.chasing.get(&(s, w as u8)).filter(|c| c.0 == self.t).map_or(0.0, |c| c.1) } else { 1.0 }; let r = if k.large { self.brings(s, w, m, slot * far * able, many, self.arm(i, None)) / slot } else { self.sight[s as usize].1.get(w).copied().unwrap_or(0.0).max(0.0) * far * able } * self.wrong(i, s, w); wild.push((r, s, w as u8, with)); } }
        wild.sort_by(|a, b| b.0.total_cmp(&a.0)); let by_luck = if wild.len() > 2 { 2 + l.below(wild.len() - 2) } else { 0 };
        for (k, (r, s, w, with)) in wild.iter().enumerate().filter(|(k, _)| *k < 2 || *k == by_luck) { if k < 2 { v.push(Idea { hours: slot * l.unit(), seen: *r, ..idea(TAKE, To::Wild(*s, *w), *with) }); } v.push(Idea { hours: slot, seen: *r, how: 1, ..idea(TAKE, To::Wild(*s, *w), *with) }); }
        for f in few(l, &near.iter().copied().filter(|f| self.fields[*f as usize].stands > 0.0 && (self.how.try_ & 8 == 0 || self.fields[*f as usize].hands.contains(&i))).collect::<Vec<_>>(), 2) { v.push(Idea { hours: slot, ..idea(TAKE, To::Field(f), some(l, &others)) }); }
        // people: a few by luck, whoever one carries, and the one whose hunger one feels most
        let there: Vec<u32> = self.cells[p.cell as usize].people.iter().copied().filter(|q| *q != i).collect(); let mut who = few(l, &there, NOTICES); if let Some(q) = p.knows.iter().map(|k| (k.who, k.warm(p.heart[9]) * self.p[k.who as usize].hungry)).filter(|k| k.1 > 0.0 && self.p[k.0 as usize].cell == p.cell && self.p[k.0 as usize].on).max_by(|a, b| a.1.total_cmp(&b.1)).map(|k| k.0) { if !who.contains(&q) { who.push(q); } } for q in p.knows.iter().map(|k| &k.who) { if self.p[*q as usize].on && self.p[*q as usize].carried == i && !who.contains(q) { who.push(*q); } }
        for (k, q) in who.iter().copied().enumerate() { if let Some(x) = some(l, &mine) { v.push(Idea { how: l.below(2) as u8, out: rough(l), ..idea(PUT, To::Person(q), Some(x)) }); }
            if self.small_one(q) && self.p[q as usize].carried == NONE { v.push(idea(TAKE, To::Person(q), None)); } if let Some(x) = some(l, &self.p[q as usize].hands) { v.push(Idea { out: rough(l), ..idea(TAKE, To::Thing(x), None) }); }
            if k == 0 { v.push(Idea { how: l.below(2) as u8, ..idea(PRESS, To::Person(q), some(l, &others)) }); if self.p[q as usize].carried == i { v.push(idea(PUT, To::Here, None)); let x = v.last_mut().unwrap(); x.and = Some(q); } } }
        // whoever did one good or harm, as strongly as it was
        if let Some(q) = p.knows.iter().filter(|k| self.p[k.who as usize].cell == p.cell && self.p[k.who as usize].on).max_by(|a, b| a.came.abs().total_cmp(&b.came.abs())).map(|k| k.who) { if !who.contains(&q) { who.push(q); } if q != who[0] { v.push(Idea { how: l.below(2) as u8, ..idea(PRESS, To::Person(q), some(l, &others)) }); } }
        // where one could go: to somebody one knows, to where people are, to what looks best, anywhere
        let mut places: Vec<(u16, u32)> = vec![]; let gone: Vec<(u16, u32)> = p.knows.iter().filter(|k| k.place != NOWHERE && k.place != p.cell && apart(k.place, p.cell) <= 9.0).map(|k| (k.place, k.who)).collect(); for _ in 0..2 { if !gone.is_empty() { places.push(gone[l.below(gone.len())]); } }
        let c: Vec<u16> = near_stretches(p.cell).collect(); let c = c[l.below(c.len())]; let full: Vec<u16> = cells_near(c, 1).filter(|c| !self.cells[*c as usize].people.is_empty()).collect(); if !full.is_empty() { places.push((full[l.below(full.len())], NONE)); } if let Some(w) = wild.first() { places.push((w.1, NONE)); } places.push((c, NONE)); places.retain(|x| x.0 != p.cell && dry(self.best, x.0));
        // a place draws by what one would take there, against what one would take here: the same look, only that the way costs hours
        let draws = |x: &Idea| self.looks(i, x);
        let sees = |c: u16| -> Option<(f32, u16, u8)> { let mut best: Option<(f32, u16, u8)> = None; for s in near_stretches(c) { let far = (1.0 - 2.0 * roams(s, c) / WALKS / 8.0).max(0.0); if self.sight[s as usize].0 != self.t { continue; } for (w, r) in self.sight[s as usize].1.iter().enumerate() { if *r >= 0.0 { let r = r * far * able * self.wrong(i, s, w); if best.is_none_or(|b| r > b.0) { best = Some((r, s, w as u8)); } } } } best };
        let pull = |c: u16, hours: f32| if let Some(b) = knows { self.place_pulls(i, b, c, hours, sees(c)) } else { sees(c).filter(|_| hours > 0.0).map_or(0.0, |b| draws(&Idea { hours, seen: b.0, how: 1, ..idea(TAKE, To::Wild(b.1, b.2), None) }).max(0.0)) }; let here = pull(p.cell, slot);
        for (c, q) in places { let walk = (apart(p.cell, c) / WALKS).max(0.2); let there = pull(c, slot - walk); v.push(Idea { hours: walk, seen: there - here, ..idea(GO, To::Place(c, q), None) }); }
        if let Some(b) = knows { self.for_the_sake(i, b, slot, &mut v); } v
    }
    // ---- how things look ----
    fn alone_now(&self, i: u32) -> f32 { self.alone_at(i, self.p[i as usize].cell) }
    /// What one feels would come of it at once. That is the inborn pull.
    pub fn looks(&self, i: u32, x: &Idea) -> f32 {
        let p = &self.p[i as usize]; let have = self.holds_food(i); let tired = -self.tiring(i, x.hours); let gets = |g: f32| self.relief(i, have + g) - self.relief(i, have); let loses = |g: f32| self.relief(i, have) - self.relief(i, have - g);
        tired + match (x.verb, x.to) {
            (PUT, To::Mouth) => { let g = self.feeds(x.with.unwrap()).min(self.belly(i)); self.relief(i, g) }
            (_, To::Wild(..)) => gets(x.seen * x.hours),
            (TAKE, To::Field(f)) => { let per = self.brings_in(i, f, x.with); gets((x.hours / per).min(self.fields[f as usize].stands)) }
            (_, To::Field(_) | To::Ground) => -loses(if self.holder(x.with.unwrap()) == i { self.feeds(x.with.unwrap()) } else { 0.0 }),
            (TAKE, To::Thing(t)) => { let q = self.holder(t); let g = self.feeds(t).min(self.room(i) * self.things[t as usize].stuff.get(FEEDS) / 1000.0); let g = if self.things[t as usize].kind == 255 { 0.0 } else { g }; if q == NONE || q == i { gets(g) } else { let lose = 1.0 - self.wins(i, None, q); gets(g) - self.close(i, q) * self.worth(q, g) * x.out - 0.5 * p.heart[7] * lose * danger(PULLS) } }
            (TAKE, To::Person(q)) => self.close(i, q) * p.heart[6] * HOLDS * folk::given::ALONE,
            (PUT, To::Person(q)) => { let x0 = x.with.unwrap(); let g = self.given(q, x0, x.how); self.close(i, q) * self.relief(q, g) * x.out - loses(if self.holder(x0) == i { g } else { 0.0 }) }
            (PRESS, To::Person(q)) => { let lose = 1.0 - self.wins(i, x.with, q); let h = if x.how == 0 { PULLS } else { 1.0 }; -p.heart[7] * (lose * danger(h) + (1.0 - lose) * danger(0.2 * h)) + self.minds(i, q, (1.0 - lose) * danger(h) + lose * danger(0.2 * h)) }
            (_, To::Place(c, _)) => x.seen + p.heart[6] * (self.now.1 - self.alone_from_afar(i, c)),
            _ => 0.0 }
    }
    pub fn raw_seen(&self, cell: u16, r: u8) -> Option<Stuff> { self.raw_there(cell).and_then(|v| v.get(r as usize)).copied() }
    /// Hours a thousand kcal takes from that field into one's hand.
    pub fn brings_in(&self, i: u32, f: u32, with: Option<u32>) -> f32 { self.brings_in_from(i, f, with, self.p[i as usize].cell) }
    pub fn brings_in_from(&self, i: u32, f: u32, with: Option<u32>, from: u16) -> f32 { let y = &self.fields[f as usize]; let k = y.kind as usize; (reaps(&self.n, k, &self.edge(with)) + grinds(&self.n, k)) / self.able(i, 1).max(0.05) + apart(y.cell, from) * bring(1.0) / self.p[i as usize].size * 1000.0 / self.n.kinds[k].food.get(FEEDS).max(50.0) }
    /// How much of this food one would give to them: a meal, or all of it, as far as they can take it.
    pub fn given(&self, q: u32, x: u32, how: u8) -> f32 { let f = self.feeds(x); if self.small_one(q) { if self.p[q as usize].size < EATS_FROM { return 0.0; } return f.min(self.belly(q)); } f.min(if how == 0 { MEAL * NEED * self.whole(q) / MOMENTS as f32 } else { f32::MAX }) }
    /// Hours to press an edge onto a piece, or to make it hollow; and what comes of it: hours the edge lasts, or litres. `None`: with a stick.
    pub fn shapes(&self, with: Option<u32>, y: u32, how: u8) -> (f32, f32) {
        let z = &self.things[y as usize]; self.shapes_of(with.map_or(self.stick, |x| self.things[x as usize].stuff), &z.stuff, z.kg, how)
    }
    pub fn shapes_of(&self, e: Stuff, of: &Stuff, kg: f32, how: u8) -> (f32, f32) {
        let hard = of.get(HARD); let vol = kg / of.get(HEAVY);
        if how == 0 { let h = 5.0e-5 / press_on(&e, hard, WATTS, 1.0).max(1e-9); (h.max(0.3), edge_lasts(of, 1.0)) } else { let thick = 0.01; let v = (vol / (5.5 * thick)).max(0.0).powf(1.5); let h = 0.5 * vol / press_on(&e, hard, WATTS, 1.0).max(1e-9); (h.max(1.0), v * 1000.0) }
    }

    // ---- a turn ----
    pub fn turn(&mut self, i: u32) {
        self.now.1 = self.alone_now(i); let mut l = self.l.clone(); let raw = self.raw(self.p[i as usize].cell).len(); let b = if self.how.learns { Some(self.before(i)) } else { None }; let mut ideas = self.comes_to_mind(&mut l, i, raw, b.as_ref()); self.p[i as usize].rich = ideas.iter().filter(|x| matches!(x.to, To::Wild(..))).map(|x| x.seen).fold(0.0, f32::max); let slot = self.slot(i); ideas.retain(|x| x.hours <= slot + 1e-3); self.l = l;
        // doing nothing draws with 0
        let mut best: (Option<usize>, f32) = (None, 0.0); let seen: Vec<f32> = ideas.iter().map(|x| b.as_ref().map_or_else(|| self.looks(i, x), |b| self.draws(i, b, x))).collect(); for (k, v) in seen.iter().enumerate() { if *v > best.1 { best = (Some(k), *v); } }
        if self.watch.contains(&i) { let p = &self.p[i as usize]; let mut o: Vec<usize> = (0..ideas.len()).collect(); o.sort_by(|a, b| seen[*b].total_cmp(&seen[*a])); let show = |k: &usize| format!("{} {:.2}h {:.3}", named(ideas[*k].deed()), ideas[*k].hours, seen[*k]); println!("t {} month {} who {i} hungry {:.2} hours {:.0} food {:.2} lost {:.2} trust {:.2} hopes {:.1} | {}", self.t, self.month_of_year(), p.hungry, p.hours, self.holds_food(i) / NEED, p.lost, self.trust(i), p.hopes.iter().map(|h| h.much).sum::<f32>() / NEED, o.iter().take(5).map(&show).collect::<Vec<_>>().join(" / ")); }
        let Some(n) = best.0 else { return }; let mut x = ideas[n].clone(); if let (PRESS, To::Thing(y)) = (x.verb, x.to) { x.seen = self.shapes(x.with, y, x.how).0; x.hours = x.seen.min(slot); } self.count.deeds[x.verb] += 1.0;
        self.p[i as usize].hours += x.hours; self.p[i as usize].busy = (match x.to { To::Thing(t) | To::Oven(t) => Busy::Thing(t), To::Field(f) => Busy::Field(f), To::Person(q) => Busy::Person(q), To::Wild(s, w) => Busy::Wild(s, w), To::Place(c, _) => Busy::Place(c), _ => Busy::Nothing }, self.t);
        self.does(i, &x);
    }
    /// All who are striking somebody at the moment, and somebody who would join them: how strong they are together.
    fn side(&self, i: u32, with: Option<u32>, q: u32) -> f32 { self.arm(i, with) + self.struck.iter().filter(|x| x.1 == q && x.0 != i && self.p[x.0 as usize].on && self.p[x.0 as usize].cell == self.p[q as usize].cell).map(|x| self.arm(x.0, None)).sum::<f32>() }
    /// Chance that i prevails over q, each with those who are striking on their side.
    pub fn wins(&self, i: u32, with: Option<u32>, q: u32) -> f32 { struggle(1.0, self.side(i, with, q), 1.0, self.side(q, None, i)) }
    fn wears(&mut self, i: u32, x: Option<u32>, hours: f32) { if let Some(x) = x { let y = &mut self.things[x as usize]; if y.edge <= 0.0 { return; } y.edge = (y.edge - hours).max(0.0); y.used += hours; let (sort, used, blunt) = (y.sort, y.used, y.edge <= 0.0); self.has_lasted(i, sort, used, blunt); if blunt { self.things[x as usize].used = 0.0; self.names(x); } } }
    /// Somebody takes something others had a hand in, and they see it. It hurts them as far as they feel its lack.
    fn is_missed(&mut self, i: u32, hands: &[u32], food: f32) {
        let cell = self.p[i as usize].cell; let who: Vec<u32> = hands.iter().copied().filter(|q| *q != i && self.p[*q as usize].on && self.p[*q as usize].cell == cell && self.acts(*q)).collect(); if who.is_empty() { return; } self.count.taken += 1.0; let n = who.len() as f32;
        for q in who { let r = self.p[q as usize].heart[8] * if food > 0.0 { self.misses(q, food / n) } else { BARE }; self.feels(q, -r, &[], i); }
    }
    fn eats(&mut self, i: u32, x: u32, food: f32) { let r = self.relief(i, food); let need = NEED * self.whole(i); let p = &mut self.p[i as usize]; p.hungry = (p.hungry - food / need).max(0.0); p.ate += food; let cell = p.cell; self.count.ate += food as f64; let y = &self.things[x as usize]; let (hands, kind, bred) = (y.hands.clone(), y.kind, y.bred); self.feels(i, r, &hands, NONE); self.gone(x); self.comes_up(cell, kind, bred, SPILLS * food, f32::MAX); }
    fn into_hand(&mut self, i: u32, x: u32) { let room = self.room(i); let kg = self.weighs(x); let cell = self.p[i as usize].cell; if kg <= room { self.moves_to(x, At::Hand(i)); } else if self.things[x as usize].kind != 255 && room > 0.5 { let y = self.part(x, room / kg); self.moves_to(y, At::Hand(i)); self.moves_to(x, At::Cell(cell)); } else { self.moves_to(x, At::Cell(cell)); } }
    /// Two against each other. Both can be hurt, the one who loses more. Whoever strikes the same one counts together.
    fn blows(&mut self, i: u32, q: u32, with: Option<u32>, hard: f32) -> bool {
        self.count.blows += 1.0; if self.struck.iter().any(|x| x.1 == q && x.0 != i) { self.count.together += 1.0; } let won = { let p = self.wins(i, with, q); self.l.chance(p) }; self.struck.push((i, q, self.t)); for (a, b, h) in [(i, q, if won { 0.2 } else { 1.0 }), (q, i, if won { 1.0 } else { 0.2 })] { let h = h * hard; self.p[a as usize].hurt += h * HURTS; self.p[a as usize].skill[2] += 20.0 * hard; let r = self.p[a as usize].heart[7] * danger(h); self.feels(a, -r, &[], b); if self.l.chance(DIES * h * h) { self.dies(a, 0); } } won
    }
    /// What really happens.
    pub fn does(&mut self, i: u32, x: &Idea) {
        let cell = self.p[i as usize].cell; let m = self.month_of_year(); let hours = x.hours;
        match (x.verb, x.to) {
            (PUT, To::Mouth) => { let y = x.with.unwrap(); let holder = self.holder(y); let (at, f) = (self.things[y as usize].at, self.feeds(y)); let g = f.min(self.belly(i)); if g <= 0.0 { return; } let hands = self.things[y as usize].hands.clone(); let y = if g < 0.999 * f { self.part(y, g / f) } else { y }; self.into_thing(y, i); if at != At::Hand(i) { if holder == NONE { self.takes_lying(i, cell, g); } self.is_missed(i, &hands, g); } if self.p[i as usize].on { self.eats(i, y, g); } }
            (TAKE, To::Wild(s, w)) => { let far = (1.0 - 2.0 * roams(s, cell) / WALKS / 8.0).max(0.0); let eff = hours * far * self.able(i, 0); let t = self.t; let c = self.chasing.entry((s, w)).or_insert((t, 0.0)); if c.0 != t { *c = (t, 0.0); } c.1 += 1.0; let many = c.1; let k = &self.cells[s as usize].wild[w as usize]; let (large, id, food) = (k.large, k.kind, k.food); let g = self.brings(s, w as usize, m, eff, many, self.arm(i, x.with)); self.pick(s, w as usize, m, eff); self.p[i as usize].skill[0] += hours; if large { self.wears(i, x.with, 0.2 * hours); self.p[i as usize].doing[HUNTS] += hours; self.how_fast(i, HUNTS, id as u16, x.with, g / hours.max(0.01)); } if g <= 1e-3 { return; } self.count.wild += g as f64;
                let (kind, food) = if large { (id, food) } else { let keeps = id == KEEPS_WELL; let of: Vec<(u8, f32)> = self.small(s).iter().filter(|k| k.2[m] && k.3 == keeps).map(|k| (k.0, k.1)).collect(); let mut z = self.l.unit() * of.iter().map(|k| k.1).sum::<f32>(); let mut kind = None; for k in &of { z -= k.1; kind = Some(k.0); if z <= 0.0 { break; } } match kind { Some(k) => (k, self.n.kinds[k as usize].food), None => return } }; let kg = g * 1000.0 / food.get(FEEDS).max(50.0); let y = self.new_thing(food, kg, kind, 0.0, At::Gone, vec![]); self.into_thing(y, i); self.into_hand(i, y); }
            (TAKE, To::Field(f)) => { let per = self.brings_in(i, f, x.with); let y = &mut self.fields[f as usize]; let g = (hours / per).min(y.stands); if g <= 1e-3 { return; } y.stands -= g; y.idle = 0; let (kind, bred, hands, empty) = (y.kind, y.bred, y.hands.clone(), y.stands <= 1e-2); self.count.reaped += g as f64; self.count.by_hand += g as f64 * self.fields[f as usize].by_hand as f64; self.p[i as usize].skill[1] += hours; self.wears(i, x.with, hours * 0.5); self.p[i as usize].doing[REAPS] += hours; self.how_fast(i, REAPS, kind as u16, x.with, 1.0 / per); let food = self.n.kinds[kind as usize].food; self.comes_in(i, f, &hands, g); let z = self.new_thing(food, g * 1000.0 / food.get(FEEDS).max(50.0), kind, bred, At::Gone, hands.clone()); self.into_thing(z, i); self.is_missed(i, &hands, g); if self.p[i as usize].on { self.into_hand(i, z); } if empty { self.fields[f as usize].stands = 0.0; self.fields[f as usize].hands.clear(); } }
            (TAKE, To::Raw(r)) => { if let Some(s) = self.raw_seen(cell, r) { let y = self.new_thing(s, PIECE, 255, 0.0, At::Gone, vec![]); self.into_thing(y, i); self.into_hand(i, y); } }
            (TAKE, To::Thing(y)) => { let q = self.holder(y); if self.things[y as usize].at == At::Gone { return; } if q == i { self.moves_to(y, At::Hand(i)); return; } let room = self.room(i); let kg = self.weighs(y); if room < 0.5_f32.min(kg) { return; } let food = self.feeds(y); let part = (room / kg).min(1.0); if part < 1.0 && self.things[y as usize].kind == 255 { return; } let g = food * part;
                let hands = self.things[y as usize].hands.clone(); if q != NONE { self.will_see(i, q, 0); let lack = self.p[q as usize].heart[8] * if g > 0.0 { self.misses(q, g) } else { BARE }; let won = { let p = self.wins(i, None, q); !self.acts(q) || (self.how.try_ & 4 == 0 && self.l.chance(p)) }; if !won { return; } self.feels(q, -lack, &[], i); self.p[q as usize].torn += g * (1.0 - self.close(q, i).max(0.0)); self.count.taken += 1.0; let z = if part < 1.0 { self.part(y, part) } else { y }; self.into_thing(z, i); self.moves_to(z, At::Hand(i)); if self.acts(q) && !self.answering { self.answering = true; self.turn(q); self.answering = false; } return; } else { self.takes_lying(i, cell, g); self.is_missed(i, &hands, g); }
                if !self.p[i as usize].on { return; } let z = if part < 1.0 { self.part(y, part) } else { y }; self.into_thing(z, i); self.moves_to(z, At::Hand(i)); }
            (TAKE, To::Person(q)) => { if self.p[q as usize].carried == NONE { self.p[q as usize].carried = i; self.count.kept += 1.0; let r = self.p[q as usize].heart[6] * HOLDS * folk::given::ALONE / MOMENTS as f32; self.feels(q, r, &[], i); } }
            (PUT, To::Here) => { if let Some(q) = x.and { if x.with.is_none() { self.p[q as usize].carried = NONE; return; } } if let Some(y) = x.with { self.into_thing(y, i); self.moves_to(y, At::Cell(cell)); } }
            (PUT, To::Thing(h)) => { let y = x.with.unwrap(); let z = &self.things[h as usize]; if z.at == At::Gone || z.at == At::In(y) { return; } let full: f32 = z.inside.iter().map(|k| self.things[*k as usize].kg).sum(); let room = (0.7 * z.holds - full).max(0.0); let kg = self.things[y as usize].kg; if room < 0.1 { return; } let y = if kg > room { if self.things[y as usize].kind == 255 { return; } self.part(y, room / kg) } else { y }; self.into_thing(y, i); self.into_thing(h, i); self.moves_to(y, At::In(h)); }
            (PUT, To::Person(q)) => { let y = x.with.unwrap(); let at = self.things[y as usize].at; self.will_see(i, q, 2); if self.things[y as usize].kind == 255 { let hands = self.things[y as usize].hands.clone(); if at != At::Hand(i) { self.is_missed(i, &hands, 0.0); } self.into_thing(y, i); self.into_hand(q, y); self.count.gave += 1.0; return; }
                let (f, g) = (self.feeds(y), self.given(q, y, x.how)); if g <= 1e-4 { return; } let hands = self.things[y as usize].hands.clone(); let z = if g < 0.999 * f { self.part(y, g / f) } else { y }; self.into_thing(z, i); if at != At::Hand(i) { self.is_missed(i, &hands, g); } self.count.gave += 1.0; self.count.fed += g as f64; if self.small_one(q) { self.eats(q, z, g); } else { self.into_hand(q, z); } }
            (PUT, To::Ground | To::Field(_)) => { let y = x.with.unwrap(); let at = self.things[y as usize].at; let hands = self.things[y as usize].hands.clone(); let (kind, bred) = (self.things[y as usize].kind, self.things[y as usize].bred); let edge = self.edge(x.and); let ripe = |k: u8| self.ripe(k as usize); let f = match x.to { To::Field(f) => { let z = &self.fields[f as usize]; if !z.on { return; } Some(f) } _ => None };
                let grows = kind != 255 && SOWN.contains(&(kind as usize)); let time = grows && in_time(m, ripe(kind), self.stays(kind as usize)); let fits = grows && f.is_none_or(|f| { let z = &self.fields[f as usize]; z.stands <= 0.0 && (z.sown <= 0.0 || z.kind == kind) }); if at != At::Hand(i) { self.is_missed(i, &hands, self.feeds(y)); if !self.p[i as usize].on { return; } }
                if grows { self.count.chain[0] += 1.0; } if !fits { // it only rots there, and leaves in the ground what growing things need
                    let much = if self.things[y as usize].kind == 255 { self.things[y as usize].kg } else { self.feeds(y) }; let sort = self.things[y as usize].sort; self.put_there(i, f.map_or(cell, |f| self.fields[f as usize].cell), sort, much); if let Some(f) = f { let kg = self.things[y as usize].kg * self.things[y as usize].stuff.get(TENDS); let z = &mut self.fields[f as usize]; z.rich = (z.rich + kg / z.ha.max(0.01)).min(200.0); self.into_field(f, i); } self.gone(y); return; }
                let where_ = f.map_or(cell, |f| self.fields[f as usize].cell); let free = (self.cells[where_ as usize].level - self.cells[where_ as usize].used).max(0.0); let open = f.map_or(0.0, |f| (self.fields[f as usize].ha - self.fields[f as usize].sown).max(0.0)); let rich = f.map_or(self.cells[where_ as usize].rest, |f| self.fields[f as usize].rich); let per = harvest(&self.n, &self.cells[where_ as usize].c, kind as usize, bred, rich); if per <= 0.0 { let (much, sort) = (self.feeds(y), self.things[y as usize].sort); self.put_there(i, where_, sort, much); self.gone(y); return; }
                let seeds = self.n.kinds[kind as usize].seed * per; let a_ha = (400.0 * digs(&edge) + 20.0) / self.able(i, 1).max(0.05); let ha = (hours / a_ha).min(self.feeds(y) / seeds.max(1e-3)).min(if time { open + free } else { f32::MAX }); if ha <= 1e-4 { return; } self.count.chain[1] += 1.0; self.count.sown += ha as f64; self.p[i as usize].skill[1] += hours; let took = (ha * a_ha).max(0.05); self.p[i as usize].doing[DIGS] += took; let put = ha * seeds; self.how_fast(i, DIGS, kind as u16, x.and, put / took); self.wears(i, x.and, hours); self.put_there(i, where_, kind as u16, put); let counts_on = self.would_grow(i, kind as u16, put);
                let part = (ha * seeds / self.feeds(y).max(1e-6)).min(1.0); let y = if part < 0.999 { self.part(y, part) } else { y }; if !time { let mut hands = hands; hands.retain(|q| *q != i); hands.push(i); self.sleeping.push(Seed { cell: where_, kind, bred, ha, hands }); self.gone(y); return; }
                let f = f.unwrap_or_else(|| { let near = self.cells[cell as usize].fields.iter().copied().find(|f| { let z = &self.fields[*f as usize]; z.kind == kind && z.stands <= 0.0 }); near.unwrap_or_else(|| { self.new_field(cell, kind, bred) }) });
                self.fields[f as usize].kind = kind; self.grows_on(f, where_, ha, bred); self.fields[f as usize].put += ha; for q in hands { self.into_field(f, q); } self.into_field(f, i); self.gone(y); if let Some((much, wait)) = counts_on.filter(|_| self.how.learns) { self.hopes(i, f, much, wait); } }
            (PUT, To::Fire | To::Oven(_)) => { let y = x.with.unwrap(); if self.things[y as usize].at == At::Gone { return; } let burns = self.raw_there(cell).and_then(|v| v.iter().filter(|s| s.get(BURNS) > 3.0).max_by(|a, b| a.get(BURNS).total_cmp(&b.get(BURNS))).copied()); let Some(fuel) = burns else { return }; let (heat, air) = match x.to { To::Oven(h) => { let z = &self.things[h as usize]; let v = (z.holds / 1000.0).max(1e-3); let heat = fire(&fuel, v, Some((&z.stuff, 0.02, 0.1)), 20.0); if heat > z.stuff.get(STANDS) { self.gone(h); return; } (heat, false) } _ => (fire(&fuel, 0.1, None, 20.0), true) };
                let (was, with) = (self.things[y as usize].sort, match x.to { To::Oven(h) => self.things[h as usize].sort, _ => x.and.map_or(BARE_HAND, |b| self.things[b as usize].sort) }); let what = if let To::Oven(_) = x.to { 3 } else { 2 }; let a = self.things[y as usize].stuff; let b = x.and.filter(|b| self.things[*b as usize].at != At::Gone); let new = self.n.change.become_(&a, b.map(|b| (&self.things[b as usize].stuff, 0.3)), Done { heat, air, wet: 0.0, press: 0.0 }); self.count.made[2] += 1.0; let (kg, holds) = (self.things[y as usize].kg, self.things[y as usize].holds); let hands = self.things[y as usize].hands.clone(); if self.things[y as usize].at != At::Hand(i) { self.is_missed(i, &hands, 0.0); } self.gone(y); let z = self.new_thing(new, kg, 255, 0.0, At::Gone, hands); self.things[z as usize].holds = holds; self.names(z); let out = self.things[z as usize].sort; let who = self.who_sees(i, SEES); self.all_learn(&who, key(BECOMES, what, was, with), 1.0, holds, hours, out); if let Some(b) = b { for q in self.things[b as usize].hands.clone() { self.into_thing(z, q); } self.gone(b); } if let To::Oven(h) = x.to { self.into_thing(h, i); } self.into_thing(z, i); self.into_hand(i, z); }
            (PRESS, To::Thing(y)) => { if self.things[y as usize].at == At::Gone { return; } let (takes, makes) = self.shapes(x.with, y, x.how); let k = key(BECOMES, x.how, self.things[y as usize].sort, x.with.map_or(BARE_HAND, |w| self.things[w as usize].sort)); let who = self.who_sees(i, SEES); if self.things[y as usize].kind != 255 || takes > hours + 1e-3 { self.all_learn(&who, k, 0.0, 0.0, hours, ANY); return; } let z = &mut self.things[y as usize]; if x.how == 0 { z.edge = makes; z.used = 0.0; } else { z.holds = makes; z.edge = 0.0; } self.names(y); let (out, holds) = { let z = &self.things[y as usize]; (z.sort, z.holds) }; self.all_learn(&who, k, 1.0, holds, hours, out); self.count.made[x.how as usize] += 1.0; self.into_thing(y, i); if let Some(w) = x.with { self.into_thing(w, i); self.wears(i, Some(w), hours); } }
            (PRESS, To::Person(q)) => { if self.p[q as usize].on { self.will_see(i, q, 1); self.wears(i, x.with, 0.2); self.blows(i, q, x.with, if x.how == 0 { PULLS } else { 1.0 }); } }
            // whoever knows them minds that they go or come
            (GO, To::Place(c, _)) => { let (old, new) = (cell, c); let seen: Vec<(u32, f32)> = self.cells[old as usize].people.iter().chain(&self.cells[new as usize].people).copied().filter(|q| *q != i && self.p[*q as usize].carried != i && self.acts(*q) && self.knows(*q, i).is_some_and(|k| k.dear > 0.1)).map(|q| (q, self.alone_now(q))).collect(); self.goes(i, c); self.sees_far(c); for (q, was) in seen { if self.p[q as usize].on { let r = self.p[q as usize].heart[6] * (was - self.alone_now(q)); if r.abs() > 1e-3 { self.feels(q, r, &[], i); } } } }
            _ => {} }
    }
}
