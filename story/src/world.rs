//! What there is: things, fields, people, and how time goes round. What people do in a turn stands in deeds.rs, how feelings travel in feel.rs.
use crate::{given::*, head::*};
use earth::{body::*, land, luck::*, stuff::*};
use folk::{given::{FIRST, FIRST_NEAR, MILK, BEFORE, CONCEIVES, GROWN, GROWS_UNTIL, STARVES, ACTS, bears, frail, grows_to, lasts, milk, needs}, place::*, world::Country};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At { Cell(u16), Hand(u32), In(u32), Gone }
/// Anything one can take in one's hand. `kind`: food that came from this kind of living thing (255: none). `edge`: hours until it is blunt. `holds`: litres that go into it. `rots`: part lost in a year where it lies now.
/// `story`: the last deeds done to it, whoever did them (numbers of `World::deeds`).
#[derive(Clone)]
pub struct Thing { pub at: At, pub stuff: Stuff, pub signs: [f32; 7], pub kg: f32, pub kind: u8, pub bred: f32, pub edge: f32, pub holds: f32, pub rots: f32, pub story: Vec<u32>, pub inside: Vec<u32>, pub touched: i32 }
/// Ground where something was put in. `stands`: thousand kcal that are ripe there now.
#[derive(Clone)]
pub struct Field { pub cell: u16, pub kind: u8, pub ha: f32, pub rich: f32, pub bred: f32, pub sown: f32, pub stands: f32, pub story: Vec<u32>, pub idle: u8, pub on: bool }
/// Something somebody did, until its story is over. `came`: everything they felt from it up to now, less for what came late. `next`: what they did next with the same thing, and how long after. `seen`: who watched.
#[derive(Clone)]
pub struct Deed { pub who: u32, pub verb: u8, pub key: Key, pub looked: f32, pub at: i32, pub came: f32, pub at_once: f32, pub next: Option<Box<(u8, Key, f32)>>, pub seen: [u32; WATCHES], pub saw: [f32; WATCHES], pub held_by: u16, pub over: bool,
    /// only to look at: which sort of deed, and how much learning had added
    pub sort: u8, pub more: f32 }
/// Somebody one knows: how close, how it felt with them until now, how true their words were, what I last did to them, and whether we grew up together.
#[derive(Clone)]
pub struct Known { pub who: u32, pub dear: f32, pub came: f32, pub when: i32, pub truth: f32, pub story: Vec<u32>, pub grew: bool,
    /// where one saw them last, or which way they went
    pub place: u16 }
#[derive(Clone)]
pub struct Person {
    pub on: bool, pub born: i32, pub from: u32, pub father: u32, pub woman: bool, pub cell: u16, pub since: i32, pub size: f32, pub bore: i32, pub due: i32, pub by: u32,
    /// who carries it, if it can't do anything yet; milk it gets and gives
    pub carried: u32, pub gets: f32, pub gives: f32,
    pub heart: [f32; HEARTS], pub looks: [f32; 4], pub hungry: f32, pub hurt: f32, pub skill: [f32; 3], pub ate: f32, pub hours: f32,
    pub hands: Vec<u32>, pub knows: Vec<Known>,
    /// who they are, in the same order, only to find them quickly
    pub faces: Vec<u32>, pub head: Head, pub lately: std::collections::VecDeque<u32>,
    /// what it did last or said it would do, for all to see: with what, and when
    pub busy: (Busy, i32), pub face: f32,
    /// how a deed usually feels; the story of the place where one is: how one came there
    pub usual: f32, pub here: Vec<u32>,
    /// how it usually feels when something comes from somebody; how often one has felt each of the two; everything felt since one's last turn
    pub from_others: f32, pub often: (f32, f32), pub felt: f32,
    /// for measuring only (placed.rs): habits put in by hand, and what one put into the ground: when, how much
    pub habit: u8, pub year: f32, pub tills: Vec<(i32, f32, u32)> }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Busy { Nothing, Thing(u32), Field(u32), Person(u32), Wild(u16, u8), Place(u16) }

/// Which life: do feelings learn; does what one feels travel back through time instead of through the thing; does one learn from others by watching and by words; do words arrive as somebody else's; how many times larger the numbers of learning begin.
#[derive(Clone, Copy)]
pub struct Way { pub learns: bool, pub through_time: bool, pub watches: bool, pub speaks: bool, pub mixed: bool, pub begins: f32 }
impl Default for Way { fn default() -> Way { Way { learns: true, through_time: false, watches: true, speaks: true, mixed: false, begins: 1.0 } } }
/// Only for looking at from outside.
#[derive(Clone, Default, Debug)]
pub struct Count { pub lived: f64, pub died: [f64; 4], pub born: f64, pub good: f64, pub late: f64, pub deeds: [f64; 5], pub sown: f64, pub reaped: f64, pub wild: f64, pub ate: f64, pub gave: f64, pub fed: f64, pub taken: f64, pub blows: f64, pub made: [f64; 3], pub said: f64, pub followed: f64, pub moved: f64, pub kept: f64, pub fits: f64, pub grew: f64 }

pub struct World {
    pub n: land::World, pub cells: Vec<Cell>, pub things: Vec<Thing>, pub fields: Vec<Field>, pub p: Vec<Person>, pub deeds: Vec<Deed>, pub l: Luck, pub t: i32, pub way: Way, pub best: u16, pub count: Count,
    pub free_things: Vec<u32>, pub free_deeds: Vec<u32>, pub free_fields: Vec<u32>, picked: Vec<u16>, small: HashMap<u16, Vec<(u8, f32, [bool; 12], bool)>>, raw: HashMap<u16, Vec<Stuff>>, pub chasing: HashMap<(u16, u8), (i32, f32)>, pub stick: Stuff, pub last_words: Option<(usize, Moment)>,
    /// what an hour brought on each stretch at the beginning of this moment: thousand kcal, for all people alike
    pub sight: Vec<(i32, Vec<f32>)>,
    /// how whoever has the turn feels, and how alone
    pub now: ([f32; 8], f32),
    /// only to look at, if somebody wants to: what was chosen (what, how it looked, what learning added, what came at once), and how deeds ended (what, how it looked, what came)
    pub chosen: Option<Vec<(String, f32, f32, f32, u32)>>, pub ended: Option<Vec<(usize, u8, f32, f32, f32)>> }

/// No place one knows of.
pub const NOWHERE: u16 = u16::MAX;
impl World {
    pub fn on(land: &Country, luck: u64, way: Way) -> World {
        let Country { n, cells, best, .. } = land.clone(); let l = Luck(mix(n.seed, 0x5702, luck)); let stick = n.kinds[0].rest;
        let mut w = World { n, cells, things: vec![], fields: vec![], p: vec![], deeds: vec![], l, t: 0, way, best, count: Count::default(), free_things: vec![], free_deeds: vec![], free_fields: vec![], picked: vec![], small: HashMap::new(), raw: HashMap::new(), chasing: HashMap::new(), stick, last_words: None, sight: vec![(-1, vec![]); SIDE * SIDE], now: ([0.0; 8], 0.0), chosen: None, ended: None }; w.new_year();
        // the first people: with nothing in their hands and nothing in their heads, somewhere within a day's walk of the place whose leanest month is the least lean
        let near: Vec<u16> = (0..SIDE * SIDE).map(|k| k as u16).filter(|k| stretch_of(*k) == *k && apart(*k, best) <= FIRST_NEAR).collect();
        for k in 0..FIRST { let cell = near[w.l.below(near.len())]; let i = w.is_born(NONE, NONE, cell); let age = 15 * 12 + w.l.below(20 * 12) as i32; let p = &mut w.p[i as usize]; p.born = -age * MOMENTS; p.size = grows_to(age); p.woman = k % 2 == 0; p.bore = -100_000; p.carried = NONE; p.skill[0] = 5000.0; }
        w.count = Count::default(); w
    }
    pub fn month(&self) -> i32 { self.t.div_euclid(MOMENTS) }
    pub fn month_of_year(&self) -> usize { self.month().rem_euclid(12) as usize }
    pub fn age(&self, i: u32) -> i32 { (self.t - self.p[i as usize].born) / MOMENTS }
    pub fn acts(&self, i: u32) -> bool { self.p[i as usize].size >= ACTS }
    fn new_year(&mut self) { let y = (self.month() / 12) as u64; for a in (1..SIDE).step_by(3) { for b in (1..SIDE).step_by(3) { self.cells[b + a * SIDE].year = self.n.year(y, b as f32, a as f32, UPS); } } }

    pub fn is_born(&mut self, from: u32, father: u32, cell: u16) -> u32 {
        let begins = self.way.begins; let l = &mut self.l;
        let heart: [f32; HEARTS] = if from == NONE { std::array::from_fn(|k| MIDDLE[k] * (folk::given::DIFFER * l.bell()).exp() * if OF_LEARNING.contains(&k) { begins } else { 1.0 }) } else { let (a, b) = (self.p[from as usize].heart, self.p[father as usize].heart); std::array::from_fn(|k| if l.chance(0.5) { a[k] } else { b[k] } * (folk::given::SHIFTS * l.bell()).exp()) };
        let looks = if from == NONE { std::array::from_fn(|_| l.unit()) } else { let (a, b) = (self.p[from as usize].looks, self.p[father as usize].looks); std::array::from_fn(|k| (if l.chance(0.5) { a[k] } else { b[k] } + 0.1 * l.bell()).clamp(0.0, 1.0)) }; let woman = l.chance(0.5);
        let i = self.p.len() as u32; self.p.push(Person { on: true, born: self.t, from, father, woman, cell, since: self.t, size: grows_to(0), bore: -100_000, due: i32::MIN, by: NONE, carried: from, gets: 0.0, gives: 0.0, heart, looks, hungry: 0.0, hurt: 0.0, skill: [0.0; 3], ate: 0.0, hours: 0.0, hands: vec![], knows: vec![], faces: vec![], head: Head::default(), lately: Default::default(), busy: (Busy::Nothing, 0), face: 0.0, usual: 0.0, here: vec![], from_others: 0.0, often: (0.0, 0.0), felt: 0.0, habit: if from == NONE { 0 } else { self.p[from as usize].habit }, year: 0.0, tills: vec![] });
        self.cells[cell as usize].people.push(i); if from != NONE { for (a, b) in [(from, i), (i, from)] { if self.p[a as usize].on { let k = self.known(a, b); k.dear = 1.0; k.grew = true; } } } i
    }
    /// Who is this to me? Known from now on.
    pub fn known(&mut self, i: u32, q: u32) -> &mut Known {
        let t = self.t; if let Some(at) = self.p[i as usize].faces.iter().position(|k| *k == q) { return &mut self.p[i as usize].knows[at]; } { let place = self.p[q as usize].cell; let young = self.age(i).min(self.age(q)) < GREW_UP; if self.p[i as usize].knows.len() >= KNOWN { let (at, _) = self.p[i as usize].knows.iter().enumerate().min_by(|a, b| (a.1.dear + a.1.came.abs()).total_cmp(&(b.1.dear + b.1.came.abs()))).unwrap(); self.p[i as usize].faces.swap_remove(at); let gone = self.p[i as usize].knows.swap_remove(at); self.forget(gone.story); }
            self.p[i as usize].knows.push(Known { who: q, dear: 0.0, came: 0.0, when: t, truth: BELIEVES.0, story: vec![], grew: young, place }); self.p[i as usize].faces.push(q); }
        self.p[i as usize].knows.last_mut().unwrap()
    }
    pub fn knows(&self, i: u32, q: u32) -> Option<&Known> { let p = &self.p[i as usize]; p.faces.iter().position(|k| *k == q).map(|k| &p.knows[k]) }
    /// How much of what q feels i feels too: more the closer, and a little for any face one sees.
    pub fn close(&self, i: u32, q: u32) -> f32 { let p = &self.p[i as usize]; (p.heart[0] * self.knows(i, q).map_or(0.0, |k| k.dear) + p.heart[1]).min(1.0) }

    // ---- bodies ----
    /// Food a body needs in a month, in parts of a grown one's: for itself, the milk it gives, the child in it.
    pub fn whole(&self, i: u32) -> f32 { let p = &self.p[i as usize]; needs(p.size) + MILK.1 * p.gives + if p.due > self.month() { BEFORE.1 } else { 0.0 } }
    pub fn fresh(&self, i: u32) -> f32 { let a = self.age(i) as f32 / 12.0; (1.0 - ((a - 45.0) / 45.0).max(0.0)).clamp(0.2, 1.0) / (1.0 + 0.1 * self.p[i as usize].hurt) }
    pub fn able(&self, i: u32, k: usize) -> f32 { let p = &self.p[i as usize]; p.size * practised(p.skill[k], folk::given::PRACTICE.0, folk::given::PRACTICE.1) }
    pub fn arm(&self, i: u32, with: Option<u32>) -> f32 { let edge = with.map_or(1.0, |x| { let x = &self.things[x as usize]; if x.edge > 0.0 { armed(&x.stuff) } else { 1.0 } }); edge * self.p[i as usize].size * self.fresh(i) * practised(self.p[i as usize].skill[2], folk::given::PRACTICE.0, folk::given::PRACTICE.1) }
    /// Being alone: half of it is having nobody around, half is having nobody to love. For a grown body somebody to love is a man or a woman one didn't grow up with, for one that still grows whoever is close.
    pub fn alone_at(&self, i: u32, cell: u16) -> f32 {
        let p = &self.p[i as usize]; let grown = |i: u32| self.age(i) >= GROWN; let me = grown(i); let c = &self.cells[cell as usize]; let n = c.people.len() as f32 - if p.cell == cell { 1.0 } else { 0.0 }; let mut around = folk::given::STRANGER * n; let mut love = 0.0f32;
        for k in &p.knows { let q = &self.p[k.who as usize]; if !q.on || !(q.cell == cell || q.carried == i) { continue; } around += (1.0 - folk::given::STRANGER) * k.dear; if !me { love = love.max(k.dear); } else if q.woman != p.woman && !k.grew && grown(k.who) { love = love.max(folk::given::STRANGER + (1.0 - folk::given::STRANGER) * k.dear); } }
        if me && love <= 0.0 && n > 0.0 && c.people.iter().any(|q| *q != i && self.p[*q as usize].woman != p.woman && grown(*q) && !self.knows(i, *q).is_some_and(|k| k.grew)) { love = folk::given::STRANGER; }
        0.5 * folk::given::ALONE * (1.0 / (1.0 + around) + 1.0 - love)
    }

    /// How alone one would be there, as far as one can tell from here: how many fires one sees, and whom one last saw there.
    pub fn alone_from_afar(&self, i: u32, cell: u16) -> f32 {
        let p = &self.p[i as usize]; let me = self.age(i) >= GROWN; let n = self.cells[cell as usize].people.len() as f32; let mut around = folk::given::STRANGER * n; let mut love = if me && n > 0.0 { folk::given::STRANGER } else { 0.0 };
        for k in &p.knows { let q = &self.p[k.who as usize]; if !(k.place == cell || q.carried == i) { continue; } around += (1.0 - folk::given::STRANGER) * k.dear; if !me { love = love.max(k.dear); } else if q.woman != p.woman && !k.grew && self.age(k.who) >= GROWN { love = love.max(folk::given::STRANGER + (1.0 - folk::given::STRANGER) * k.dear); } }
        0.5 * folk::given::ALONE * (1.0 / (1.0 + around) + 1.0 - love)
    }

    // ---- things ----
    pub fn new_thing(&mut self, stuff: Stuff, kg: f32, kind: u8, bred: f32, at: At, story: Vec<u32>) -> u32 {
        let s = self.n.change.signs(&stuff); let x = Thing { at, stuff, signs: [s[1], s[5], s[6], s[7], s[8], s[9], if kind == 255 { 0.0 } else { (stuff.get(FEEDS) / 6000.0).min(1.0) }], kg, kind, bred, edge: 0.0, holds: 0.0, rots: 0.3, story, inside: vec![], touched: self.t };
        let id = match self.free_things.pop() { Some(k) => { self.things[k as usize] = x; k } None => { self.things.push(x); self.things.len() as u32 - 1 } }; self.lay(id, at); id
    }
    fn lay(&mut self, x: u32, at: At) { self.things[x as usize].at = at; match at { At::Cell(c) => self.cells[c as usize].heaps.push(x), At::Hand(i) => self.p[i as usize].hands.push(x), At::In(h) => self.things[h as usize].inside.push(x), At::Gone => {} } self.how_it_rots(x); }
    fn lift(&mut self, x: u32) { match self.things[x as usize].at { At::Cell(c) => self.cells[c as usize].heaps.retain(|k| *k != x), At::Hand(i) => self.p[i as usize].hands.retain(|k| *k != x), At::In(h) => self.things[h as usize].inside.retain(|k| *k != x), At::Gone => {} } }
    pub fn moves_to(&mut self, x: u32, at: At) { self.lift(x); self.lay(x, at); self.things[x as usize].touched = self.t; if let At::Hand(_) | At::Cell(_) = at { self.joins(x); } }
    /// Food of the same sort in the same place is one heap, and its story is both stories.
    fn joins(&mut self, x: u32) {
        let y = &self.things[x as usize]; if y.kind == 255 { return; } let (kind, at) = (y.kind, y.at); let with = match at { At::Hand(i) => &self.p[i as usize].hands, At::Cell(c) => &self.cells[c as usize].heaps, At::In(h) => &self.things[h as usize].inside, At::Gone => return }.iter().copied().find(|k| *k != x && self.things[*k as usize].kind == kind);
        let Some(z) = with else { return }; let (kg, bred, mut story) = { let y = &mut self.things[x as usize]; (y.kg, y.bred, std::mem::take(&mut y.story)) }; let o = &mut self.things[z as usize]; o.bred = (o.bred * o.kg + bred * kg) / (o.kg + kg).max(1e-6); o.kg += kg; o.touched = self.t; let mut old = std::mem::take(&mut o.story); story.retain(|d| if old.contains(d) { self.deeds[*d as usize].held_by -= 1; false } else { true }); old.extend(story); old.sort_by_key(|d| self.deeds[*d as usize].at); let more = old.len().saturating_sub(DEEDS); let gone: Vec<u32> = old.drain(..more).collect(); self.things[z as usize].story = old; self.forget(gone); self.gone(x); self.how_it_rots(z);
    }
    pub fn gone(&mut self, x: u32) { let at = self.place(x); self.lift(x); for k in std::mem::take(&mut self.things[x as usize].inside) { self.things[k as usize].at = At::Gone; self.lay(k, At::Cell(at)); } let s = std::mem::take(&mut self.things[x as usize].story); self.forget(s); self.things[x as usize].at = At::Gone; self.free_things.push(x); }
    pub fn place(&self, x: u32) -> u16 { match self.things[x as usize].at { At::Cell(c) => c, At::Hand(i) => self.p[i as usize].cell, At::In(h) => self.place(h), At::Gone => 0 } }
    pub fn holder(&self, x: u32) -> u32 { match self.things[x as usize].at { At::Hand(i) => i, At::In(h) => self.holder(h), _ => NONE } }
    /// Thousand kcal in it.
    pub fn feeds(&self, x: u32) -> f32 { let y = &self.things[x as usize]; if y.kind == 255 { 0.0 } else { y.kg * y.stuff.get(FEEDS) / 1000.0 } }
    pub fn how_it_rots(&mut self, x: u32) { if self.things[x as usize].at == At::Gone { return; } let c = &self.cells[self.place(x) as usize].c; let y = &self.things[x as usize]; let hull = match y.at { At::In(h) => self.things[h as usize].stuff, _ => self.stick }; let r = if y.kind == 255 { 0.0 } else { lost(c, &hull, &y.stuff, self.feeds(x)) }; self.things[x as usize].rots = r; }
    /// Everything within reach of somebody: in their hands, lying where they are, and what is in these.
    pub fn in_reach(&self, i: u32, hands: bool, lying: bool) -> Vec<u32> { let p = &self.p[i as usize]; let mut v: Vec<u32> = vec![]; if hands { v.extend(&p.hands); } if lying { v.extend(&self.cells[p.cell as usize].heaps); } for k in 0..v.len() { v.extend(&self.things[v[k] as usize].inside); } v }
    /// Small things that grow wild on a stretch: which, how much a month, when, and whether they keep. Worked out when somebody first gathers there.
    pub fn small(&mut self, s: u16) -> &Vec<(u8, f32, [bool; 12], bool)> {
        let (n, c) = (&self.n, &self.cells[s as usize].c); let (x, y) = ((s as usize % SIDE) as f32, (s as usize / SIDE) as f32); self.small.entry(s).or_insert_with(|| (0..40).filter_map(|i| { let k = &n.kinds[i]; if k.kg > 0.0 { return None; } let lives: f32 = (0..9).map(|d| { let (x, y) = (x + (d % 3) as f32 - 1.0, y + (d / 3) as f32 - 1.0); n.lives(i, &n.cell(x, y), x, y) }).sum(); if lives < 0.1 { return None; }
            let open: [bool; 12] = std::array::from_fn(|m| ((m as f32 + 0.5) / 12.0 - k.ripe).rem_euclid(1.0) < k.lasts.max(1.0 / 12.0)); let months = open.iter().filter(|o| **o).count().max(1) as f32; Some((i as u8, k.wild * lives / 1000.0 / months, open, lost(c, &n.kinds[0].rest, &k.food, 800.0) < 0.4)) }).collect())
    }
    /// Stuffs that lie or grow within a few kilometres.
    pub fn raw(&mut self, cell: u16) -> &Vec<Stuff> { let (n, c) = (&self.n, &self.cells[cell as usize].c); let (x, y) = ((cell as usize % SIDE) as f32, (cell as usize / SIDE) as f32); self.raw.entry(cell).or_insert_with(|| { let mut s: Vec<Stuff> = (0..28).filter(|g| (0..9).any(|d| n.lies(*g, x + (d % 3) as f32 * 3.0 - 3.0, y + (d / 3) as f32 * 3.0 - 3.0))).map(|g| n.ground[g].stuff).collect(); s.extend((0..40).filter(|i| n.lives(*i, c, x, y) > 0.1).map(|i| n.kinds[i].rest)); s }) }
    /// Thousand kcal that so many hours bring there, after what has been put in there this month.
    pub fn brings(&self, s: u16, w: usize, m: usize, hours: f32, many: f32, arm: f32) -> f32 {
        let c = &self.cells[s as usize]; let k = &c.wild[w]; let was = k.last[m]; let all = |h: f32| if h <= 0.0 { 0.0 } else { h * if k.large { let had = k.had * c.year; thins(had, hunts(&self.n.kinds[k.kind as usize], had, many, arm), h) } else { k.an_hour(h / c.year, m) } }; (all(was + hours) - all(was)).max(0.0)
    }
    pub fn pick(&mut self, s: u16, w: usize, m: usize, hours: f32) { if !self.picked.contains(&s) { self.picked.push(s); } self.cells[s as usize].wild[w].last[m] += hours; }
    pub fn ripe(&self, kind: usize) -> usize { (self.n.kinds[kind].ripe * 12.0) as usize % 12 }
    pub fn stays(&self, kind: usize) -> usize { ((self.n.kinds[kind].lasts * 12.0).round() as usize).clamp(1, 8) }
    pub fn new_field(&mut self, cell: u16, kind: u8, bred: f32) -> u32 { let f = Field { cell, kind, ha: 0.0, rich: self.cells[cell as usize].rest, bred, sown: 0.0, stands: 0.0, story: vec![], idle: 0, on: true }; let id = match self.free_fields.pop() { Some(k) => { self.fields[k as usize] = f; k } None => { self.fields.push(f); self.fields.len() as u32 - 1 } }; self.cells[cell as usize].fields.push(id); id }

    // ---- time ----
    pub fn year(&mut self) { for _ in 0..12 * MOMENTS { self.moment(); } }
    pub fn moment(&mut self) {
        let mut who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on).collect();
        for &i in &who { let p = &mut self.p[i as usize]; p.hours = KEEP * DAYS * p.size; p.ate = 0.0; p.face = 0.0; } for &i in &who { let c = self.p[i as usize].carried; if c != NONE { let more = CARRYING * DAYS * (1.0 - self.p[i as usize].size); self.p[c as usize].hours += more; } }
        let mut full: Vec<u16> = who.iter().map(|i| self.p[*i as usize].cell).collect(); full.sort(); full.dedup(); for c in full { self.sees_far(c); }
        let mut l = self.l.clone(); l.mixup(&mut who); self.l = l; for _ in 0..TURNS { for &i in &who { if self.p[i as usize].on && self.acts(i) { self.turn(i); } } }
        self.bodies(&who); self.t += 1; if self.t % MOMENTS == 0 { self.month_ends(); }
    }
    /// Hunger comes, milk flows, blows heal. What is missing adds up; one dies of it as folk::given says.
    fn bodies(&mut self, who: &[u32]) {
        let month = self.month(); let mut wants: Vec<(u32, u32, f32)> = vec![]; for &i in who { let p = &mut self.p[i as usize]; p.gets = 0.0; p.gives = 0.0; } for &i in who { let p = &self.p[i as usize]; if !p.on || p.carried == NONE { continue; } let q = &self.p[p.carried as usize]; if q.woman && milk(month - q.bore) > 0.0 { wants.push((p.carried, i, needs(p.size) * milk((self.t - p.born) / MOMENTS))); } }
        for (g, i, much) in &wants { let all: f32 = wants.iter().filter(|x| x.0 == *g).map(|x| x.2).sum(); let part = much * (MILK.0 * (1.0 - self.p[*g as usize].hungry).max(0.0) / all.max(1e-6)).min(1.0); self.p[*i as usize].gets = part; self.p[*g as usize].gives += part; }
        for &i in who { if !self.p[i as usize].on { continue; } let whole = self.whole(i); let age = self.age(i); let p = &mut self.p[i as usize]; p.hungry += (1.0 - p.gets / whole).max(0.0) / MOMENTS as f32; p.hurt *= 0.99; if age < GROWS_UNTIL { p.size += (grows_to(age + 1) - p.size).max(0.0) / MOMENTS as f32 * (1.0 - p.hungry).max(0.0); } self.count.lived += 1.0 / (12 * MOMENTS) as f64;
            p.year += (p.hungry - p.year) / (12 * MOMENTS) as f32; let (hungry, size) = (p.hungry, p.size); if self.l.chance(STARVES.1 / MOMENTS as f32 * (hungry - lasts(size)).max(0.0)) { self.dies(i, 1); } else if self.p[i as usize].carried != NONE && size >= ACTS { self.p[i as usize].carried = NONE; } }
    }
    fn month_ends(&mut self) {
        let m = self.month_of_year(); if m == 0 { self.year_ends(); } for s in std::mem::take(&mut self.picked) { for w in &mut self.cells[s as usize].wild { w.last = [0.0; 12]; } } self.chasing.clear();
        for x in 0..self.things.len() { let y = &mut self.things[x]; if y.at == At::Gone { continue; } if y.kind != 255 { y.kg *= (1.0 - y.rots.clamp(0.0, 0.9999)).powf(1.0 / 12.0); if y.kg < 0.05 { self.gone(x as u32); continue; } } if let At::Cell(_) = self.things[x].at { if self.t - self.things[x].touched > 36 * MOMENTS { self.gone(x as u32); } } }
        for d in 0..self.deeds.len() { let x = &self.deeds[d]; if x.held_by > 0 && !x.over && self.t - x.at > OVER { self.ends(d as u32); } }
        self.grows_in_fields(m); self.days_shared(); let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on).collect();
        for i in who { let p = &self.p[i as usize]; if !p.on { continue; } let (age, hungry, size, month) = (self.age(i), p.hungry, p.size, self.month());
            if p.due == month { let by = p.by; let cell = p.cell; self.p[i as usize].bore = month; self.is_born(i, by, cell); self.count.born += 1.0; }
            else if p.woman && p.due < month && month - p.bore > 2 && bears(age) > 0.0 { let nurses = if p.gives > 0.0 { milk(month - p.bore) } else { 0.0 }; if self.l.chance(CONCEIVES * bears(age) * (1.0 - hungry).max(0.0) * (1.0 - nurses)) { if let Some(f) = self.meets(i) { let p = &mut self.p[i as usize]; p.due = month + BEFORE.0; p.by = f; } } }
            let ill = self.n.ill(self.cells[self.p[i as usize].cell as usize].people.len() as f32); if self.l.chance(frail(age) / 12.0 + ill * 0.01 * (2.0 - size)) { let k = if self.acts(i) { 2 } else { 3 }; self.dies(i, k); } }
    }
    /// A man from the same place she didn't grow up with. One is drawn to somebody as much as they would keep one from being alone.
    fn meets(&mut self, i: u32) -> Option<u32> { let men: Vec<(u32, f32)> = self.cells[self.p[i as usize].cell as usize].people.iter().filter(|q| { let p = &self.p[**q as usize]; !p.woman && self.age(**q) >= GROWN }).filter_map(|q| match self.knows(i, *q) { Some(k) if k.grew => None, k => Some((*q, folk::given::STRANGER + (1.0 - folk::given::STRANGER) * k.map_or(0.0, |k| k.dear))) }).collect(); let mut x = self.l.unit() * men.iter().map(|m| m.1).sum::<f32>(); for m in &men { x -= m.1; if x <= 0.0 { return Some(m.0); } } men.last().map(|m| m.0) }
    /// Days shared make people close, whoever they are; days apart let it fade.
    fn days_shared(&mut self) {
        let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on).collect(); let on: Vec<bool> = self.p.iter().map(|p| p.on).collect();
        for &i in &who { for k in &mut self.p[i as usize].knows { k.dear *= 1.0 - FADES / 12.0; k.came *= 1.0 - PALES; } let (gone, stay): (Vec<Known>, Vec<Known>) = std::mem::take(&mut self.p[i as usize].knows).into_iter().partition(|k| !on[k.who as usize]); self.p[i as usize].faces = stay.iter().map(|k| k.who).collect(); self.p[i as usize].knows = stay; for g in gone { self.forget(g.story); }
            let cell = self.p[i as usize].cell; let there = self.cells[cell as usize].people.clone(); if there.len() < 2 { continue; } let by = GROWS / 12.0 * (10.0 / there.len() as f32).min(1.0); let few = there.len() - 1 <= KNOWN; for &q in &there { if q != i && (few || self.l.chance(KNOWN as f32 / there.len() as f32) || self.knows(i, q).is_some()) { let k = self.known(i, q); k.dear += (1.0 - k.dear) * by; } } }
    }
    fn grows_in_fields(&mut self, m: usize) {
        for f in 0..self.fields.len() { if !self.fields[f].on { continue; } let x = &self.fields[f]; let kind = x.kind as usize; let r = self.ripe(kind);
            if r == m && x.sown > 0.0 { let (px, py) = ((x.cell as usize % SIDE) as f32, (x.cell as usize / SIDE) as f32); let rich = x.rich * (x.ha / x.sown.max(0.01)).max(1.0); let good = self.n.year((self.month() / 12) as u64, px, py, UPS); let grew = harvest(&self.n, &self.cells[x.cell as usize].c, kind, x.bred, rich) * good * x.sown; let (takes, shifts) = (self.n.kinds[kind].takes, self.n.kinds[kind].shifts.ln()); self.count.grew += grew as f64; let x = &mut self.fields[f]; x.stands = grew; x.rich = (x.rich - 0.6 * grew / 1000.0 * takes / x.ha.max(0.01)).max(0.0); x.bred = (x.bred + 0.0035 / shifts).min(1.0); x.sown = 0.0; x.idle = 0; }
            else if x.stands > 0.0 && (m + 12 - r) % 12 == self.stays(kind) { self.fields[f].stands = 0.0; let s = std::mem::take(&mut self.fields[f].story); self.forget(s); } }
    }
    fn year_ends(&mut self) {
        self.new_year(); for f in 0..self.fields.len() { if !self.fields[f].on { continue; } let gives = self.cells[self.fields[f].cell as usize].c.gives; let x = &mut self.fields[f]; x.rich = (x.rich + gives).min(160.0); x.idle += 1; if x.idle > 2 { x.on = false; let (c, ha, rich) = (x.cell as usize, x.ha, x.rich); let s = std::mem::take(&mut x.story); let c = &mut self.cells[c]; let free = (c.level - c.used).max(0.0); c.rest = (c.rest * free + rich * ha) / (free + ha).max(1e-3); c.used -= ha; c.fields.retain(|k| *k != f as u32); self.forget(s); self.free_fields.push(f as u32); } }
        for c in &mut self.cells { c.rest = (c.rest + c.c.gives).min(160.0); } let f = forgets(1.0); for p in self.p.iter_mut().filter(|p| p.on) { for s in &mut p.skill { *s *= f; } }
    }
    /// `of`: 0 a blow, 1 hunger, 2 anything else, 3 the same for a small one. What they held falls to the ground, and whom they carried lies there.
    pub fn dies(&mut self, i: u32, of: usize) {
        if !self.p[i as usize].on { return; } self.count.died[of] += 1.0; let cell = self.p[i as usize].cell; self.p[i as usize].on = false; self.cells[cell as usize].people.retain(|q| *q != i); for x in self.p[i as usize].hands.clone() { self.moves_to(x, At::Cell(cell)); } for q in 0..self.p.len() { if self.p[q].carried == i { self.p[q].carried = NONE; } }
        self.p[i as usize].faces = vec![]; for k in std::mem::take(&mut self.p[i as usize].knows) { self.forget(k.story); } let v: Vec<u32> = std::mem::take(&mut self.p[i as usize].lately).into(); self.forget(v); let v = std::mem::take(&mut self.p[i as usize].here); self.forget(v); self.p[i as usize].head = Head::default();
    }
    /// Somebody lives somewhere else from now on. Along comes what they can carry, what they last touched first, and whom they carry.
    pub fn goes(&mut self, i: u32, to: u16) {
        let from = self.p[i as usize].cell; if from == to { return; } self.count.moved += 1.0; let mut v = self.p[i as usize].hands.clone(); v.sort_by_key(|x| -self.things[*x as usize].touched); let mut left = CARRIES * self.p[i as usize].size; for x in v { let kg = self.weighs(x); if kg <= left { left -= kg; } else if self.things[x as usize].kind != 255 && left > 0.5 { let y = self.part(x, left / kg); left = 0.0; self.moves_to(x, At::Cell(from)); self.moves_to(y, At::Hand(i)); } else { self.moves_to(x, At::Cell(from)); } }
        let with: Vec<u32> = std::iter::once(i).chain(self.cells[from as usize].people.iter().copied().filter(|q| self.p[*q as usize].carried == i)).collect(); for q in with { self.cells[from as usize].people.retain(|k| *k != q); self.cells[to as usize].people.push(q); let p = &mut self.p[q as usize]; p.cell = to; p.since = self.t; }
        // who is there sees them go or come; who isn't there any more, one doesn't find
        let movers: Vec<u32> = self.cells[to as usize].people.iter().copied().filter(|q| self.p[*q as usize].since == self.t && (*q == i || self.p[*q as usize].carried == i)).collect(); for c in [from, to] { for q in self.cells[c as usize].people.clone() { for m in &movers { if q == *m { continue; } for (a, b, at) in [(q, *m, to), (*m, q, c)] { let p = &mut self.p[a as usize]; if let Some(k) = p.faces.iter().position(|k| *k == b) { p.knows[k].place = at; } } } } }
        let there = self.cells[to as usize].people.clone(); for m in movers { for k in &mut self.p[m as usize].knows { if k.place == to && !there.contains(&k.who) { k.place = NOWHERE; } } }
    }
    pub fn weighs(&self, x: u32) -> f32 { let y = &self.things[x as usize]; y.kg + y.inside.iter().map(|k| self.weighs(*k)).sum::<f32>() }
    /// A part of it becomes a thing of its own, with the same story. It is nowhere yet.
    pub fn part(&mut self, x: u32, part: f32) -> u32 { let y = &mut self.things[x as usize]; let kg = y.kg * part; y.kg -= kg; let (stuff, kind, bred, story) = (y.stuff, y.kind, y.bred, y.story.clone()); for d in &story { self.deeds[*d as usize].held_by += 1; } self.new_thing(stuff, kg, kind, bred, At::Gone, story) }
    pub fn people(&self) -> usize { self.p.iter().filter(|p| p.on).count() }
}
impl World {
    /// What comes from a place carries its story on: how I came here.
    pub fn from_here(&mut self, i: u32) -> Vec<u32> { let v = self.p[i as usize].here.clone(); for d in &v { self.deeds[*d as usize].held_by += 1; } v }
    /// What there is to be had within reach, seen as it was at the beginning of this moment.
    pub fn sees(&mut self, cell: u16) { let (t, m) = (self.t, self.month_of_year()); for s in near_stretches(cell) { if self.sight[s as usize].0 == t { continue; } let v = (0..self.cells[s as usize].wild.len()).map(|w| if self.cells[s as usize].wild[w].open[m] { self.brings(s, w, m, 7.0, 1.0, 1.0) / 7.0 } else { -1.0 }).collect(); self.sight[s as usize] = (t, v); } }
    /// And what there is around the places one can get to in a turn.
    pub fn sees_far(&mut self, cell: u16) { for c in near_stretches(cell).collect::<Vec<_>>() { self.sees(c); } }
    pub fn raw_there(&self, cell: u16) -> Option<&Vec<Stuff>> { self.raw.get(&cell) } }
