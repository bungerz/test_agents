//! What there is: things, fields, people, and how time goes round. What people do in a turn stands in deeds.rs, how feelings travel in feel.rs.
use crate::{facts::*, feel::soft, given::*, pull::Hope};
use earth::{body::*, land, luck::*, stuff::*};
use folk::{given::{FIRST, FIRST_NEAR, MILK, BEFORE, CONCEIVES, GROWN, GROWS_UNTIL, STARVES, ACTS, bears, frail, grows_to, lasts, milk, needs}, place::*, world::{Country, SOWN}};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At { Cell(u16), Hand(u32), In(u32), Gone }
/// Anything one can take in one's hand. `kind`: food that came from this kind of living thing (255: none). `edge`: hours until it is blunt. `used`: hours it has been used since. `holds`: litres that go into it. `rots`: part lost in a year where it lies now.
/// `hands`: the last people who had a hand in it. `sort`: what it looks like, for everybody the same.
#[derive(Clone)]
pub struct Thing { pub sort: u16, pub used: f32, pub at: At, pub stuff: Stuff, pub signs: [f32; 7], pub kg: f32, pub kind: u8, pub bred: f32, pub edge: f32, pub holds: f32, pub rots: f32, pub hands: Vec<u32>, pub inside: Vec<u32>, pub touched: i32 }
/// Ground where something was put in. `stands`: thousand kcal that are ripe there now; `new`: since this month.
#[derive(Clone)]
pub struct Field { pub cell: u16, pub kind: u8, pub ha: f32, pub rich: f32, pub bred: f32, pub sown: f32, pub stands: f32, pub hands: Vec<u32>, pub idle: u8, pub on: bool, pub new: bool, /// only for counting: how much of what is in the ground, and of what stands, somebody put there
    pub put: f32, pub by_hand: f32 }
/// Somebody one knows: how close days shared have made us, what came to me from them until now, whether we grew up together, where I saw them last or which way they went, and how bad they felt when I last saw them.
#[derive(Clone)]
pub struct Known { pub who: u32, pub dear: f32, pub came: f32, pub grew: bool, pub place: u16, pub seen: f32 }
impl Known { /// What came from them turns closeness up or down, also into its opposite.
    pub fn warm(&self, much: f32) -> f32 { (self.dear + soft(much * self.came)).clamp(-1.0, 1.0) } }
#[derive(Clone)]
pub struct Person {
    /// what it knows; how many hours a month it has spent of late on each work a thing in the hand can make faster, and this month; what a bit of food was worth this month, moment by moment
    pub head: Head, pub did: [f32; WORKS], pub doing: [f32; WORKS], pub bits: f32,
    pub on: bool, pub born: i32, pub from: u32, pub father: u32, pub woman: bool, pub cell: u16, pub since: i32, pub size: f32, pub bore: i32, pub due: i32, pub by: u32,
    /// who carries it, if it can't do anything yet; milk it gets and gives
    pub carried: u32, pub gets: f32, pub gives: f32,
    pub heart: [f32; HEARTS], pub looks: [f32; 4], pub hungry: f32, pub hurt: f32, pub skill: [f32; 3], pub ate: f32, pub hours: f32,
    pub hands: Vec<u32>, pub knows: Vec<Known>,
    /// who they are, in the same order, only to find them quickly
    pub faces: Vec<u32>,
    /// what it did last, for all to see: with what, and when
    pub busy: (Busy, i32),
    /// how it has lived for the last year, for all to see: hunger, weariness, being alone, pain. And how bad this moment has felt until now.
    pub year: [f32; 4], pub felt: f32,
    /// what is left of the pain of those who died, or whom one has forgotten
    pub grief: f32,
    /// how much an hour of gathering seems to bring here, as last seen
    pub rich: f32,
    /// what I count on to grow, and how it went until now: how often, and how much of it came to me and mine. What part of what lies here others take in a month, as I have lived it.
    pub hopes: Vec<Hope>, pub came: (f32, f32), pub lost: f32, /// the same for what I hold: what was taken out of my hands this month, and the part of it, as I have lived it
    pub torn: f32, pub grabbed: f32, /// what a little more food was worth to me for later when I last looked around
    pub later: f32,
    /// where I last saw food lying that was for me too, how much, and in which month
    pub left: Vec<(u16, f32, i32)> }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Busy { Nothing, Thing(u32), Field(u32), Person(u32), Wild(u16, u8), Place(u16) }

/// Which life.
#[derive(Clone, Copy)]
pub struct How { /// Whether people remember what came of something; and whether they tell it and see it with others.
    pub learns: bool, pub tells: bool, /// Only for testing: so many times as strong a doubt, as much talk, as much curiosity.
    pub doubt: f32, pub talk: f32, pub curious: f32, /// Only for measuring: 1 nobody feels against anybody; 2 more joy in another's harm than the grudge one bears; 4 nothing can be taken out of the hand of somebody who can hold on.
    /// (8: nobody reaps where they had no hand in it.)
    pub try_: u32 }
impl Default for How { fn default() -> How { How { learns: true, tells: true, doubt: 1.0, talk: 1.0, curious: 1.0, try_: 0 } } }
/// Only for looking at from outside.
#[derive(Clone, Default, Debug)]
pub struct Count { pub lived: f64, pub died: [f64; 4], pub born: f64, pub deeds: [f64; 5], pub sown: f64, pub reaped: f64, pub wild: f64, pub ate: f64, pub gave: f64, pub fed: f64, pub taken: f64, pub blows: f64, pub made: [f64; 3], pub moved: f64, pub kept: f64, pub grew: f64, pub cameup: f64, pub with: f64, /// years lived below 5, from 5 to 14, from 15 on, of women from 15 to 44; how many starved in each
    pub ages: [f64; 4], pub hunger: [f64; 4], pub starved: [f64; 2],
    /// how bad life was, all moments added up, without and with what one feels of others; of small ones by whether their mother goes by what she has learned: years lived, and how many starved
    pub bad: [[f64; 2]; 2], pub kids: [[f64; 2]; 2],
    /// harvest brought in by somebody who had no hand in it; what was hoped for and what of it came
    pub others: f64, pub hoped: f64, pub got: f64, pub grown: [f64; 2], pub together: f64, /// how the chain to a field goes: food put into the ground; put where and when it can come up; something stood there; how many saw that; how many forgot something, and how many that something comes up
    pub chain: [f64; 6], /// what was brought in of what somebody had put there
    pub by_hand: f64 }

/// Seed that somebody put into the ground outside its time: where, what, for how much land, and who had a hand in it.
#[derive(Clone)]
pub struct Seed { pub cell: u16, pub kind: u8, pub bred: f32, pub ha: f32, pub hands: Vec<u32> }

pub struct World {
    /// What was put into the ground and who saw it; who waits to see how somebody answers; what things look like, by number; and what lies about at a place.
    pub traces: Vec<Trace>, pub waits: Vec<Vec<Waits>>, pub sorts: HashMap<([u8; 7], u8), u16>, pub raw_names: HashMap<u16, Vec<u16>>, /// Somebody is answering at this moment.
    pub answering: bool,
    /// Seed in the ground whose time hasn't come yet.
    pub sleeping: Vec<Seed>,
    /// Food that lay there this month, all in all, and who took of it.
    pub lay: HashMap<u16, f32>, pub went: HashMap<u16, Vec<(u32, f32)>>,
    /// Which turn of the moment it is.
    pub which: i32,
    /// Only for looking: whose turns are told.
    pub watch: Vec<u32>,
    pub n: land::World, pub cells: Vec<Cell>, pub things: Vec<Thing>, pub fields: Vec<Field>, pub p: Vec<Person>, pub l: Luck, pub t: i32, pub how: How, pub best: u16, pub count: Count,
    pub free_things: Vec<u32>, pub free_fields: Vec<u32>, picked: Vec<u16>, small: HashMap<u16, Vec<(u8, f32, [bool; 12], bool)>>, raw: HashMap<u16, Vec<Stuff>>, pub chasing: HashMap<(u16, u8), (i32, f32)>, pub stick: Stuff,
    /// who struck whom of late; who is still alive, by number
    pub struck: Vec<(u32, u32, i32)>, pub alive: Vec<bool>,
    /// what an hour brought on each stretch at the beginning of this moment: thousand kcal, for all people alike
    pub sight: Vec<(i32, Vec<f32>)>,
    /// how whoever has the turn feels, and how alone
    pub now: ([f32; 8], f32) }

/// No place one knows of.
pub const NOWHERE: u16 = u16::MAX;
/// Whether that place is part of the country or lies in the water around it.
pub fn dry(best: u16, c: u16) -> bool { let s = SIDE as i32; let from = |x: i32| (x - WIDE / 2).clamp(0, s - WIDE); let (x, y) = (c as i32 % s, c as i32 / s); let (a, b) = (from(best as i32 % s), from(best as i32 / s)); x >= a && x < a + WIDE && y >= b && y < b + WIDE }
impl World {
    pub fn on(land: &Country, luck: u64, how: How) -> World {
        let Country { n, mut cells, best, .. } = land.clone(); for (k, c) in cells.iter_mut().enumerate() { if !dry(best, k as u16) { c.wild.clear(); c.level = 0.0; } } let l = Luck(mix(n.seed, 0x11FE, luck)); let stick = n.kinds[0].rest;
        let mut w = World { traces: vec![], waits: vec![], sleeping: vec![], sorts: HashMap::new(), raw_names: HashMap::new(), answering: false, lay: HashMap::new(), went: HashMap::new(), which: 0, watch: vec![], n, cells, things: vec![], fields: vec![], p: vec![], l, t: 0, how, best, count: Count::default(), free_things: vec![], free_fields: vec![], picked: vec![], small: HashMap::new(), raw: HashMap::new(), chasing: HashMap::new(), stick, struck: vec![], alive: vec![], sight: vec![(-1, vec![]); SIDE * SIDE], now: ([0.0; 8], 0.0) }; w.new_year();
        // the first people: with nothing in their hands and nothing in their heads, somewhere within a day's walk of the place whose leanest month is the least lean
        let near: Vec<u16> = (0..SIDE * SIDE).map(|k| k as u16).filter(|k| stretch_of(*k) == *k && dry(best, *k) && apart(*k, best) <= FIRST_NEAR).collect();
        for k in 0..FIRST { let cell = near[w.l.below(near.len())]; let i = w.is_born(NONE, NONE, cell); let age = 15 * 12 + w.l.below(20 * 12) as i32; let p = &mut w.p[i as usize]; p.born = -age * MOMENTS; p.size = grows_to(age); p.woman = k % 2 == 0; p.bore = -100_000; p.carried = NONE; p.skill[0] = 5000.0; }
        w.count = Count::default(); w
    }
    pub fn month(&self) -> i32 { self.t.div_euclid(MOMENTS) }
    pub fn month_of_year(&self) -> usize { self.month().rem_euclid(12) as usize }
    pub fn age(&self, i: u32) -> i32 { (self.t - self.p[i as usize].born) / MOMENTS }
    pub fn acts(&self, i: u32) -> bool { self.p[i as usize].size >= ACTS }
    fn new_year(&mut self) { let y = (self.month() / 12) as u64; for a in (1..SIDE).step_by(3) { for b in (1..SIDE).step_by(3) { self.cells[b + a * SIDE].year = self.n.year(y, b as f32, a as f32, UPS); } } }

    pub fn is_born(&mut self, from: u32, father: u32, cell: u16) -> u32 {
        let l = &mut self.l;
        let heart: [f32; HEARTS] = if from == NONE { std::array::from_fn(|k| MIDDLE[k] * (folk::given::DIFFER * l.bell()).exp()) } else { let (a, b) = (self.p[from as usize].heart, self.p[father as usize].heart); std::array::from_fn(|k| if l.chance(0.5) { a[k] } else { b[k] } * (folk::given::SHIFTS * l.bell()).exp()) };
        let looks = if from == NONE { std::array::from_fn(|_| l.unit()) } else { let (a, b) = (self.p[from as usize].looks, self.p[father as usize].looks); std::array::from_fn(|k| (if l.chance(0.5) { a[k] } else { b[k] } + 0.1 * l.bell()).clamp(0.0, 1.0)) }; let woman = l.chance(0.5);
        let i = self.p.len() as u32; self.alive.push(true); self.p.push(Person { head: Head { most: HOLDS_IN_HEAD, doubts: DOUBTS * self.how.doubt, ..Head::default() }, did: [0.0; WORKS], doing: [0.0; WORKS], bits: 0.0, on: true, born: self.t, from, father, woman, cell, since: self.t, size: grows_to(0), bore: -100_000, due: i32::MIN, by: NONE, carried: from, gets: 0.0, gives: 0.0, heart, looks, hungry: 0.0, hurt: 0.0, skill: [0.0; 3], ate: 0.0, hours: 0.0, hands: vec![], knows: vec![], faces: vec![], busy: (Busy::Nothing, 0), year: if from == NONE { [0.0; 4] } else { self.p[from as usize].year }, felt: 0.0, grief: 0.0, rich: 0.0, hopes: vec![], came: (0.0, 0.0), lost: 0.0, torn: 0.0, grabbed: 0.0, later: 0.0, left: vec![] });
        self.cells[cell as usize].people.push(i); if from != NONE { for (a, b) in [(from, i), (i, from)] { if self.p[a as usize].on { let k = self.known(a, b); k.dear = 1.0; k.grew = true; } } } i
    }
    /// Who is this to me? Known from now on.
    pub fn known(&mut self, i: u32, q: u32) -> &mut Known {
        if let Some(at) = self.p[i as usize].faces.iter().position(|k| *k == q) { return &mut self.p[i as usize].knows[at]; } { let place = self.p[q as usize].cell; let young = self.age(i).min(self.age(q)) < GREW_UP; if self.p[i as usize].knows.len() >= KNOWN { let (at, _) = self.p[i as usize].knows.iter().enumerate().min_by(|a, b| (a.1.dear + a.1.came.abs()).total_cmp(&(b.1.dear + b.1.came.abs()))).unwrap(); self.p[i as usize].faces.swap_remove(at); self.p[i as usize].knows.swap_remove(at); }
            self.p[i as usize].knows.push(Known { who: q, dear: 0.0, came: 0.0, grew: young, place, seen: 0.0 }); self.p[i as usize].faces.push(q); }
        self.p[i as usize].knows.last_mut().unwrap()
    }
    pub fn knows(&self, i: u32, q: u32) -> Option<&Known> { let p = &self.p[i as usize]; p.faces.iter().position(|k| *k == q).map(|k| &p.knows[k]) }
    /// How much of what q feels i feels too: more the closer, a little for any face one sees, nothing for somebody who did one harm.
    pub fn with(&self, i: u32, k: &Known) -> f32 { let p = &self.p[i as usize]; (p.heart[0] * k.warm(p.heart[9]) + p.heart[1]).clamp(0.0, 1.0) }
    /// The same as a pull: a small one touches one more, whoever it is; and with somebody who did one harm one feels the other way round.
    pub fn close(&self, i: u32, q: u32) -> f32 { let p = &self.p[i as usize]; (p.heart[0] * self.knows(i, q).map_or(0.0, |k| k.warm(p.heart[9])) + p.heart[1] + p.heart[2] * (1.0 - self.p[q as usize].size).max(0.0).powi(2)).clamp(if self.how.try_ & 1 != 0 { 0.0 } else { -1.0 }, 1.0) }
    /// What it is to somebody that somebody else suffers so much. Whoever bears a grudge feels better, but only until it is spent: no more than the harm that was done.
    pub fn minds(&self, i: u32, q: u32, harm: f32) -> f32 { let r = -self.close(i, q) * harm; if r > 0.0 && self.how.try_ & 2 == 0 { r.min(self.knows(i, q).map_or(0.0, |k| -k.came).max(0.0)) } else { r } }

    // ---- bodies ----
    /// Food a body needs in a month, in parts of a grown one's: for itself, the milk it gives, the child in it.
    pub fn whole(&self, i: u32) -> f32 { let p = &self.p[i as usize]; needs(p.size) + MILK.1 * p.gives + if p.due > self.month() { BEFORE.1 } else { 0.0 } }
    pub fn fresh(&self, i: u32) -> f32 { let a = self.age(i) as f32 / 12.0; (1.0 - ((a - 45.0) / 45.0).max(0.0)).clamp(0.2, 1.0) / (1.0 + 0.1 * self.p[i as usize].hurt) }
    pub fn able(&self, i: u32, k: usize) -> f32 { let p = &self.p[i as usize]; p.size * practised(p.skill[k], folk::given::PRACTICE.0, folk::given::PRACTICE.1) }
    pub fn arm(&self, i: u32, with: Option<u32>) -> f32 { let edge = with.map_or(1.0, |x| { let x = &self.things[x as usize]; if x.edge > 0.0 { armed(&x.stuff) } else { 1.0 } }); edge * self.p[i as usize].size * self.fresh(i) * practised(self.p[i as usize].skill[2], folk::given::PRACTICE.0, folk::given::PRACTICE.1) }
    /// Being alone: half of it is having nobody around, or worse, people who did one harm; half is having nobody to love. For a grown body somebody to love is a man or a woman one didn't grow up with, for one that still grows whoever is close.
    pub fn alone_at(&self, i: u32, cell: u16) -> f32 {
        let p = &self.p[i as usize]; let grown = |i: u32| self.age(i) >= GROWN; let me = grown(i); let c = &self.cells[cell as usize]; let n = c.people.len() as f32 - if p.cell == cell { 1.0 } else { 0.0 }; let mut around = folk::given::STRANGER * n; let mut love = 0.0f32;
        for k in &p.knows { let q = &self.p[k.who as usize]; if !q.on || !(q.cell == cell || q.carried == i) { continue; } let near = k.warm(p.heart[9]).min(k.dear); around += (1.0 - folk::given::STRANGER) * near; if !me { love = love.max(near); } else if q.woman != p.woman && !k.grew && grown(k.who) { love = love.max(folk::given::STRANGER + (1.0 - folk::given::STRANGER) * near); } }
        if me && love <= 0.0 && n > 0.0 && c.people.iter().any(|q| *q != i && self.p[*q as usize].woman != p.woman && grown(*q) && !self.knows(i, *q).is_some_and(|k| k.grew)) { love = folk::given::STRANGER; }
        0.5 * folk::given::ALONE * (if around > 0.0 { 1.0 / (1.0 + around) } else { 1.0 - around.max(-4.0) } + 1.0 - love)
    }

    /// How alone one would be there, as far as one can tell from here: how many fires one sees, and whom one last saw there.
    pub fn alone_from_afar(&self, i: u32, cell: u16) -> f32 {
        let p = &self.p[i as usize]; let me = self.age(i) >= GROWN; let n = self.cells[cell as usize].people.len() as f32; let mut around = folk::given::STRANGER * n; let mut love = if me && n > 0.0 { folk::given::STRANGER } else { 0.0 };
        for k in &p.knows { let q = &self.p[k.who as usize]; if !(k.place == cell || q.carried == i) { continue; } let near = k.warm(p.heart[9]).min(k.dear); around += (1.0 - folk::given::STRANGER) * near; if !me { love = love.max(near); } else if q.woman != p.woman && !k.grew && self.age(k.who) >= GROWN { love = love.max(folk::given::STRANGER + (1.0 - folk::given::STRANGER) * near); } }
        0.5 * folk::given::ALONE * (if around > 0.0 { 1.0 / (1.0 + around) } else { 1.0 - around.max(-4.0) } + 1.0 - love)
    }

    // ---- things ----
    pub fn new_thing(&mut self, stuff: Stuff, kg: f32, kind: u8, bred: f32, at: At, hands: Vec<u32>) -> u32 {
        let s = self.n.change.signs(&stuff); let x = Thing { at, stuff, signs: [s[1], s[5], s[6], s[7], s[8], s[9], if kind == 255 { 0.0 } else { (stuff.get(FEEDS) / 6000.0).min(1.0) }], kg, kind, bred, sort: 0, used: 0.0, edge: 0.0, holds: 0.0, rots: 0.3, hands, inside: vec![], touched: self.t };
        let id = match self.free_things.pop() { Some(k) => { self.things[k as usize] = x; k } None => { self.things.push(x); self.things.len() as u32 - 1 } }; self.names(id); self.lay(id, at); id
    }
    /// What it looks like: food by what it grew from, everything else by how it feels and looks, and whether it has an edge or a hollow.
    pub fn names(&mut self, x: u32) { let y = &self.things[x as usize]; let s = if y.kind != 255 { y.kind as u16 } else { let looks = (y.signs.map(|s| (s * 10.0).round() as u8), if y.holds > 0.0 { 2 } else { (y.edge > 0.0) as u8 }); let n = 64 + self.sorts.len() as u16; *self.sorts.entry(looks).or_insert(n) }; self.things[x as usize].sort = s; }
    /// What lies about at a place, by what it looks like.
    pub fn raw_sorts(&mut self, cell: u16) -> Vec<u16> { if let Some(v) = self.raw_names.get(&cell) { return v.clone(); } let raw = self.raw(cell).clone(); let v: Vec<u16> = raw.iter().map(|s| { let x = self.new_thing(*s, 1.0, 255, 0.0, At::Gone, vec![]); let n = self.things[x as usize].sort; self.free_things.push(x); n }).collect(); self.raw_names.insert(cell, v.clone()); v }
    fn lay(&mut self, x: u32, at: At) { self.things[x as usize].at = at; match at { At::Cell(c) => self.cells[c as usize].heaps.push(x), At::Hand(i) => self.p[i as usize].hands.push(x), At::In(h) => self.things[h as usize].inside.push(x), At::Gone => {} } self.how_it_rots(x); }
    fn lift(&mut self, x: u32) { match self.things[x as usize].at { At::Cell(c) => self.cells[c as usize].heaps.retain(|k| *k != x), At::Hand(i) => self.p[i as usize].hands.retain(|k| *k != x), At::In(h) => self.things[h as usize].inside.retain(|k| *k != x), At::Gone => {} } }
    pub fn moves_to(&mut self, x: u32, at: At) { if let At::Cell(c) = at { let f = self.feeds(x); if f > 0.0 { *self.lay.entry(c).or_default() += f; } } self.lift(x); self.lay(x, at); self.things[x as usize].touched = self.t; if let At::Hand(_) | At::Cell(_) = at { self.joins(x); } }
    /// Food of the same sort in the same place is one heap, and everybody who had a hand in either had a hand in it.
    fn joins(&mut self, x: u32) {
        let y = &self.things[x as usize]; if y.kind == 255 { return; } let (kind, at) = (y.kind, y.at); let with = match at { At::Hand(i) => &self.p[i as usize].hands, At::Cell(c) => &self.cells[c as usize].heaps, At::In(h) => &self.things[h as usize].inside, At::Gone => return }.iter().copied().find(|k| *k != x && self.things[*k as usize].kind == kind);
        let Some(z) = with else { return }; let (kg, bred, hands) = { let y = &mut self.things[x as usize]; (y.kg, y.bred, std::mem::take(&mut y.hands)) }; let o = &mut self.things[z as usize]; o.bred = (o.bred * o.kg + bred * kg) / (o.kg + kg).max(1e-6); o.kg += kg; o.touched = self.t; for q in hands { self.into_thing(z, q); } self.gone(x); self.how_it_rots(z);
    }
    pub fn gone(&mut self, x: u32) { let at = self.place(x); self.lift(x); for k in std::mem::take(&mut self.things[x as usize].inside) { self.things[k as usize].at = At::Gone; self.lay(k, At::Cell(at)); } self.things[x as usize].hands.clear(); self.things[x as usize].at = At::Gone; self.free_things.push(x); }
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
    pub fn new_field(&mut self, cell: u16, kind: u8, bred: f32) -> u32 { let f = Field { cell, kind, ha: 0.0, rich: self.cells[cell as usize].rest, bred, sown: 0.0, stands: 0.0, hands: vec![], idle: 0, on: true, new: false, put: 0.0, by_hand: 0.0 }; let id = match self.free_fields.pop() { Some(k) => { self.fields[k as usize] = f; k } None => { self.fields.push(f); self.fields.len() as u32 - 1 } }; self.cells[cell as usize].fields.push(id); id }

    // ---- time ----
    pub fn year(&mut self) { for _ in 0..12 * MOMENTS { self.moment(); } }
    pub fn moment(&mut self) {
        let mut who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on).collect();
        for &i in &who { let p = &mut self.p[i as usize]; p.hours = KEEP * DAYS * p.size; p.ate = 0.0; } for &i in &who { let c = self.p[i as usize].carried; if c != NONE { let more = CARRYING * DAYS * (1.0 - self.p[i as usize].size); self.p[c as usize].hours += more; } }
        let mut full: Vec<u16> = who.iter().map(|i| self.p[*i as usize].cell).collect(); full.sort(); full.dedup(); for c in full { self.sees_far(c); }
        let mut l = self.l.clone(); l.mixup(&mut who); self.l = l; for k in 0..TURNS { self.which = k as i32; for &i in &who { if self.p[i as usize].on && self.acts(i) { self.turn(i); } } }
        self.bodies(&who); for &i in &who { if self.p[i as usize].on && self.p[i as usize].from != NONE && self.age(i) < 60 { self.count.kids[0][0] += 1.0 / (12 * MOMENTS) as f64; } } self.moment_ends(&who); self.answers_seen(); let t = self.t; self.struck.retain(|x| t - x.2 < 1); self.t += 1; if self.t % MOMENTS == 0 { self.month_ends(); }
    }
    /// Hunger comes, milk flows, blows heal. What is missing adds up; one dies of it as folk::given says.
    fn bodies(&mut self, who: &[u32]) {
        let month = self.month(); let mut wants: Vec<(u32, u32, f32)> = vec![]; for &i in who { let p = &mut self.p[i as usize]; p.gets = 0.0; p.gives = 0.0; } for &i in who { let p = &self.p[i as usize]; if !p.on || p.carried == NONE { continue; } let q = &self.p[p.carried as usize]; if q.woman && milk(month - q.bore) > 0.0 { wants.push((p.carried, i, needs(p.size) * milk((self.t - p.born) / MOMENTS))); } }
        for (g, i, much) in &wants { let all: f32 = wants.iter().filter(|x| x.0 == *g).map(|x| x.2).sum(); let part = much * (MILK.0 * (1.0 - self.p[*g as usize].hungry).max(0.0) / all.max(1e-6)).min(1.0); self.p[*i as usize].gets = part; self.p[*g as usize].gives += part; }
        for &i in who { if !self.p[i as usize].on { continue; } let whole = self.whole(i); let age = self.age(i); let alone = if (self.t + i as i32) % 4 == 0 { self.alone_at(i, self.p[i as usize].cell) } else { self.p[i as usize].year[2] }; let bit = self.a_bit(i); let p = &mut self.p[i as usize]; p.hungry += (1.0 - p.gets / whole).max(0.0) / MOMENTS as f32; p.hurt *= 0.99; p.bits += bit; if age < GROWS_UNTIL { p.size += (grows_to(age + 1) - p.size).max(0.0) / MOMENTS as f32 * (1.0 - p.hungry).max(0.0); } self.count.lived += 1.0 / (12 * MOMENTS) as f64; self.count.ages[(age >= 60) as usize + (age >= 180) as usize] += 1.0 / (12 * MOMENTS) as f64; if p.woman && (180..540).contains(&age) { self.count.ages[3] += 1.0 / (12 * MOMENTS) as f64; }
            let now = [folk::given::hurts(p.hungry, p.size).min(20.0), (p.hours / DAYS / folk::given::TIRED_AT).powi(2), alone, p.hurt]; for (y, x) in p.year.iter_mut().zip(now) { *y += (x - *y) / (12 * MOMENTS) as f32; } p.felt += now.iter().zip(&p.heart[4..8]).map(|(a, b)| a * b).sum::<f32>(); let (hungry, size) = (p.hungry, p.size); if self.l.chance(STARVES.1 / MOMENTS as f32 * (hungry - lasts(size)).max(0.0)) { self.dies(i, 1); } else if self.p[i as usize].carried != NONE && size >= ACTS { self.p[i as usize].carried = NONE; } }
    }
    /// What the month was like, and what one did in it.
    fn month_in_mind(&mut self) { let m = (self.month_of_year() + 11) % 12; for i in 0..self.p.len() as u32 { if !self.p[i as usize].on || !self.acts(i) { continue; } if self.how.learns { self.what_stayed(i); } let p = &mut self.p[i as usize]; let worth = p.bits / MOMENTS as f32; p.head.a_month(m, worth); p.bits = 0.0; for (a, b) in p.did.iter_mut().zip(&mut p.doing) { *a += (*b - *a) / 6.0; *b = 0.0; } } }
    fn month_ends(&mut self) {
        let m = self.month_of_year(); if m == 0 { self.year_ends(); } self.looks_back(); self.month_in_mind(); for s in std::mem::take(&mut self.picked) { for w in &mut self.cells[s as usize].wild { w.last = [0.0; 12]; } } self.chasing.clear();
        for x in 0..self.things.len() { let y = &mut self.things[x]; if y.at == At::Gone { continue; } if y.kind != 255 { let was = y.kg; y.kg *= (1.0 - y.rots.clamp(0.0, 0.9999)).powf(1.0 / 12.0); if let At::Cell(c) = y.at { let (kind, bred, lost) = (y.kind, y.bred, (was - y.kg) * y.stuff.get(FEEDS) / 1000.0); self.comes_up(c, kind, bred, lost, f32::MAX); } let y = &mut self.things[x]; if y.kg < 0.05 { self.gone(x as u32); continue; } } if let At::Cell(_) = self.things[x].at { if self.t - self.things[x].touched > 36 * MOMENTS { self.gone(x as u32); } } }
        self.seasons(m); if self.how.learns { self.what_came(); self.talk(); } self.days_shared(); let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on).collect();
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
        for &i in &who { for k in &mut self.p[i as usize].knows { k.dear *= 1.0 - FADES / 12.0; k.came *= 1.0 - PALES; k.seen *= 1.0 - PALES; } self.p[i as usize].grief *= 1.0 - PALES; let more: f32 = self.p[i as usize].knows.iter().filter(|k| !on[k.who as usize]).map(|k| self.with(i, k) * k.seen).fold(0.0, f32::max); let p = &mut self.p[i as usize]; p.grief = p.grief.max(more); if p.knows.iter().any(|k| !on[k.who as usize]) { p.knows.retain(|k| on[k.who as usize]); p.faces = p.knows.iter().map(|k| k.who).collect(); }
            let cell = self.p[i as usize].cell; let there = self.cells[cell as usize].people.clone(); if there.len() < 2 { continue; } let by = GROWS / 12.0 * (10.0 / there.len() as f32).min(1.0); let few = there.len() - 1 <= KNOWN; for &q in &there { if q != i && (few || self.l.chance(KNOWN as f32 / there.len() as f32) || self.knows(i, q).is_some()) { let k = self.known(i, q); k.dear += (1.0 - k.dear) * by; } } }
    }
    /// Seed in the ground lies there until its time comes, and a part of it is lost meanwhile.
    fn seed_wakes(&mut self, m: usize) {
        let v = std::mem::take(&mut self.sleeping); for mut s in v { let k = s.kind as usize; if !in_time(m, self.ripe(k), self.stays(k)) { s.ha *= SLEEPS.powf(1.0 / 12.0); if s.ha > 1e-5 { self.sleeping.push(s); } continue; }
            let c = &self.cells[s.cell as usize]; let free = (c.level - c.used).max(0.0); let near = c.fields.iter().copied().find(|f| { let z = &self.fields[*f as usize]; z.kind == s.kind && z.stands <= 0.0 }); let open = near.map_or(0.0, |f| (self.fields[f as usize].ha - self.fields[f as usize].sown).max(0.0)); let ha = s.ha.min(open + free); if ha <= 1e-5 { continue; }
            let f = near.unwrap_or_else(|| self.new_field(s.cell, s.kind, s.bred)); self.grows_on(f, s.cell, ha, s.bred); self.fields[f as usize].put += ha; let put = { let k = &self.n.kinds[k]; ha * k.seed * harvest(&self.n, &self.cells[s.cell as usize].c, s.kind as usize, s.bred, self.cells[s.cell as usize].rest) }; if let Some(q) = s.hands.last().copied().filter(|q| self.how.learns && self.p[*q as usize].on) { if let Some((much, wait)) = self.would_grow(q, s.kind as u16, put) { self.hopes(q, f, much, wait); } } for q in s.hands { if self.p[q as usize].on { self.into_field(f, q); } } }
    }
    pub fn seasons(&mut self, m: usize) { self.grows_in_fields(m); self.seed_wakes(m); }
    fn grows_in_fields(&mut self, m: usize) {
        for f in 0..self.fields.len() { if !self.fields[f].on { continue; } let x = &self.fields[f]; let kind = x.kind as usize; let r = self.ripe(kind);
            if r == m && x.sown > 0.0 { let (px, py) = ((x.cell as usize % SIDE) as f32, (x.cell as usize / SIDE) as f32); let rich = x.rich * (x.ha / x.sown.max(0.01)).max(1.0); let good = self.n.year((self.month() / 12) as u64, px, py, UPS); let grew = harvest(&self.n, &self.cells[x.cell as usize].c, kind, x.bred, rich) * good * x.sown; let (takes, shifts) = (self.n.kinds[kind].takes, self.n.kinds[kind].shifts.ln()); self.count.grew += grew as f64; let x = &mut self.fields[f]; x.stands = grew; x.new = true; x.by_hand = (x.put / x.sown.max(1e-9)).min(1.0); x.put = 0.0; x.rich = (x.rich - 0.6 * grew / 1000.0 * takes / x.ha.max(0.01)).max(0.0); x.bred = (x.bred + 0.0035 / shifts).min(1.0); x.sown = 0.0; x.idle = 0; }
            else if x.stands > 0.0 && (m + 12 - r) % 12 == self.stays(kind) { // what nobody brought in falls, and some of it comes up again
                let x = &mut self.fields[f]; let (cell, kind, bred, falls) = (x.cell, x.kind, x.bred, x.stands); let most = (1.0 - WEEDS) * x.ha; x.stands = 0.0; x.hands.clear(); self.comes_up(cell, kind, bred, falls, most); } }
    }
    fn year_ends(&mut self) {
        self.new_year(); for f in 0..self.fields.len() { if !self.fields[f].on { continue; } let gives = self.cells[self.fields[f].cell as usize].c.gives; let x = &mut self.fields[f]; x.rich = (x.rich + gives).min(160.0); x.idle += 1; if x.idle > 2 { x.on = false; let (c, ha, rich) = (x.cell as usize, x.ha, x.rich); x.hands.clear(); let c = &mut self.cells[c]; let free = (c.level - c.used).max(0.0); c.rest = (c.rest * free + rich * ha) / (free + ha).max(1e-3); c.used -= ha; c.fields.retain(|k| *k != f as u32); self.free_fields.push(f as u32); } }
        for c in &mut self.cells { c.rest = (c.rest + c.c.gives).min(160.0); } let f = forgets(1.0); for p in self.p.iter_mut().filter(|p| p.on) { for s in &mut p.skill { *s *= f; } }
    }
    /// `of`: 0 a blow, 1 hunger, 2 anything else, 3 the same for a small one. What they held falls to the ground, and whom they carried lies there.
    pub fn dies(&mut self, i: u32, of: usize) {
        if !self.p[i as usize].on { return; } self.count.died[of] += 1.0; if of == 1 { let age = self.age(i); if age < 60 && self.p[i as usize].from != NONE { self.count.kids[0][1] += 1.0; } self.count.hunger[(age >= 60) as usize + (age >= 180) as usize] += 1.0; } if of == 1 && self.acts(i) { self.count.starved[0] += 1.0; } let cell = self.p[i as usize].cell; self.p[i as usize].on = false; self.cells[cell as usize].people.retain(|q| *q != i); for x in self.p[i as usize].hands.clone() { self.moves_to(x, At::Cell(cell)); } for q in 0..self.p.len() { if self.p[q].carried == i { self.p[q].carried = NONE; } } self.is_mourned(i, cell); self.alive[i as usize] = false;
        let p = &mut self.p[i as usize]; p.faces = vec![]; p.knows = vec![]; p.hopes = vec![]; p.head = Head::default();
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
    /// A part of it becomes a thing of its own, from the same hands. It is nowhere yet.
    pub fn part(&mut self, x: u32, part: f32) -> u32 { let y = &mut self.things[x as usize]; let kg = y.kg * part; y.kg -= kg; let (stuff, kind, bred, hands) = (y.stuff, y.kind, y.bred, y.hands.clone()); self.new_thing(stuff, kg, kind, bred, At::Gone, hands) }
    pub fn people(&self) -> usize { self.p.iter().filter(|p| p.on).count() }
}
impl World {
    /// Food that is lost on open ground, whether it lay there, was spilled or fell where it stood: if its kind grows from such, and it is the time of the year, a little of it comes up. (Thousand kcal.)
    pub fn comes_up(&mut self, cell: u16, kind: u8, bred: f32, lost: f32, most: f32) {
        let k = kind as usize; let m = self.month_of_year(); if kind == 255 || !SOWN.contains(&k) || !in_time(m, self.ripe(k), self.stays(k)) { return; } let c = &self.cells[cell as usize]; let per = harvest(&self.n, &c.c, k, bred, c.rest); let free = c.level - c.used; if per <= 0.0 { return; }
        let near = c.fields.iter().copied().find(|f| { let z = &self.fields[*f as usize]; z.kind == kind && z.stands <= 0.0 }); let open = near.map_or(0.0, |f| (self.fields[f as usize].ha - self.fields[f as usize].sown).max(0.0)); let mut ha = COMES_UP * lost / (self.n.kinds[k].seed * per).max(1e-3); if ha < PATCH { if !self.l.chance(ha / PATCH) { return; } ha = PATCH; } let ha = ha.min(open + free).min(most); if ha <= 1e-4 { return; }
        let f = near.unwrap_or_else(|| self.new_field(cell, kind, bred)); self.grows_on(f, cell, ha, bred); self.count.cameup += ha as f64;
    }
    /// So much more of a patch has seed in it.
    pub fn grows_on(&mut self, f: u32, cell: u16, ha: f32, bred: f32) { let rest = self.cells[cell as usize].rest; let z = &mut self.fields[f as usize]; let more = (z.sown + ha - z.ha).max(0.0); z.bred = z.bred.max(bred); z.sown += ha; z.idle = 0; z.rich = (z.rich * z.ha + rest * more) / (z.ha + more).max(1e-6); z.ha += more; self.cells[cell as usize].used += more; }
    /// What there is to be had within reach, seen as it was at the beginning of this moment.
    pub fn sees(&mut self, cell: u16) { let (t, m) = (self.t, self.month_of_year()); for s in near_stretches(cell) { if self.sight[s as usize].0 == t { continue; } let v = (0..self.cells[s as usize].wild.len()).map(|w| if self.cells[s as usize].wild[w].open[m] { self.brings(s, w, m, 7.0, 1.0, 1.0) / 7.0 } else { -1.0 }).collect(); self.sight[s as usize] = (t, v); } }
    /// And what there is around the places one can get to in a turn.
    pub fn sees_far(&mut self, cell: u16) { for c in near_stretches(cell).collect::<Vec<_>>() { self.sees(c); } }
    pub fn raw_there(&self, cell: u16) -> Option<&Vec<Stuff>> { self.raw.get(&cell) } }
