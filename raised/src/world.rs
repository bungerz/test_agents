//! What there is: things, fields, people, and how time goes round. What people can do in a turn stands in deeds.rs, how feelings travel in feel.rs, what somebody keeps in mind in memory.rs.
use crate::{given::*, land::*, memory::*};
use earth::{body::*, luck::*, stuff::*};
use folk::{given::{hurts, lasts, milk, needs, bears, frail, grows_to, ACTS, BEFORE, CONCEIVES, DIES, GROWN, GROWS_UNTIL, HURTS, MILK, NEED, STARVES, STRANGER, TIRED_AT}, place::{harvest, in_time}, world::SOWN};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At { Place(u16), Hand(u32), In(u32), Gone }
/// Anything one can take in one's hand. `kind`: food that came from this kind of living thing (255: none). `edge`: hours until it is blunt. `holds`: litres that go into it. `rots`: how fast it is lost where it lies, a year. `hands`: the last people who had a hand in it. `sort`: which of all things that look different it is.
#[derive(Clone)]
pub struct Thing { pub sort: u16, pub at: At, pub stuff: Stuff, pub kg: f32, pub kind: u8, pub bred: f32, pub edge: f32, pub holds: f32, pub rots: f32, pub hands: Vec<u32>, pub inside: Vec<u32>, pub touched: i32 }
/// Ground where something was put in. `stands`: thousand kcal that are ripe there now.
#[derive(Clone)]
pub struct Field { pub place: u16, pub kind: u8, pub ha: f32, pub rich: f32, pub bred: f32, pub sown: f32, pub stands: f32, pub hands: Vec<u32>, pub idle: u8, pub on: bool }
/// Somebody one knows: how close days shared have made us, what came to me from them until now, whether we grew up together, where I saw them last, and how bad they felt when I last saw them.
#[derive(Clone)]
pub struct Known { pub who: u32, pub dear: f32, pub came: f32, pub grew: bool, pub place: u16, pub seen: f32 }
impl Known { pub fn warm(&self, much: f32) -> f32 { let c = much * self.came; (self.dear + c / (1.0 + c.abs())).clamp(-1.0, 1.0) } }
#[derive(Clone)]
pub struct Person {
    pub on: bool, pub born: i32, pub from: u32, pub father: u32, pub woman: bool, pub place: u16, pub since: i32, pub size: f32, pub bore: i32, pub due: i32, pub by: u32, pub carried: u32, pub gets: f32, pub gives: f32,
    pub heart: [f32; HEARTS], pub looks: [f32; 4], /// months of food that are missing; pain; days it will still be ill; hours used this moment; thousand kcal eaten this moment
    pub hungry: f32, pub hurt: f32, pub ill: f32, pub hours: f32, pub ate: f32, pub skill: [f32; 3], pub hands: Vec<u32>, pub knows: Vec<Known>,
    /// how alone, how cold; what is left of having been wronged, of the pain of those who died; what felt good just now; how bad it all is, how that was a turn ago
    pub alone: f32, pub cold: f32, pub wrong: f32, pub grief: f32, pub joy: f32, pub bad: f32, pub was: f32,
    pub mind: Memory, /// what it said last, and when; what it did last
    pub said: (u8, i32), pub did: u8, /// what came of what it just did: how it felt, and kilograms
    pub came_of: [f32; 2], /// which line of the brain it is (batch.rs)
    pub line: u32 }

/// Which life.
#[derive(Clone, Copy, Debug)]
pub struct How { /// Whether one sees and hears what others do.
    pub sees: bool, /// Whether one forgets everything at the end of each month.
    pub forgets: bool }
impl Default for How { fn default() -> How { How { sees: true, forgets: false } } }
/// Only for looking at from outside. `died`: of a blow, hunger, a beast, anything else.
#[derive(Clone, Default, Debug)]
pub struct Count { pub lived: f64, pub grown: f64, pub good: f64, pub died: [f64; 4], pub grown_died: [f64; 4], pub born: f64, pub gave: f64, pub taken: f64, pub blows: f64, pub kills: f64, pub ate: f64, pub bad_food: f64, pub got: f64, pub reaped: f64, pub sown: f64, pub fire: f64, pub ill: f64, pub hours: f64, pub hungry: f64, pub alone: f64, pub cold: f64, pub moved: f64, pub made: f64, pub said: f64, pub deeds: [f64; 5], pub spoiled: f64 }
/// Seed that somebody put into the ground outside its time.
#[derive(Clone)]
pub struct Seed { pub place: u16, pub kind: u8, pub bred: f32, pub ha: f32, pub hands: Vec<u32> }

pub struct World {
    pub n: land::World, pub land: Country, pub places: Vec<Place>, pub things: Vec<Thing>, pub fields: Vec<Field>, pub p: Vec<Person>, pub l: Luck, pub t: i32, /// which turn of the moment it is
    pub which: usize, pub how: How, pub count: Count, pub sleeping: Vec<Seed>, sorts: HashMap<([u8; 7], u8), u16>, free_things: Vec<u32>, /// things that went this turn: their numbers are free again only afterwards
    going: Vec<u32>, free_fields: Vec<u32>, pub stick: Stuff, /// who struck whom this moment
    pub struck: Vec<(u32, u32)>, /// what grows around each camp, as it was when somebody last looked: when, and kg an hour, where, which, whether large; what looks most first
    pub sight: Vec<(i32, Vec<(f32, u16, u8, bool)>)>, /// what people will remember of this turn
    pub notes: Vec<Note>, /// who is at what right now: last turn, and in this one so far 
    pub doing: Vec<crate::deeds::Doing>, pub joining: Vec<crate::deeds::Doing>, /// who hunts together this turn: which animals, how strong all of their arms are, how many they are
    pub party: Vec<((u16, u8), f32, f32)>, /// only for looking at from outside: which turn, what (0 went, 1 gave, 2 took from somebody, 3 struck, 4 died, 5 came from elsewhere), who, whom or from where, where to or where
    pub told: Option<Vec<[i32; 5]>>, /// while fewer than so many can act, a stranger comes by each month and lives where others live; 0: nobody ever comes
    pub room: usize, pub came: f64 }
use earth::land;

impl World {
    pub fn on(land: Country, luck: u64, how: How) -> World {
        let n = land.n.clone(); let places = land.places.clone(); let stick = n.kinds[0].rest; let l = Luck(mix(n.seed, 0x11FE, luck));
        let mut w = World { n, land, places, things: vec![], fields: vec![], p: vec![], l, t: 0, which: 0, how, count: Count::default(), sleeping: vec![], sorts: HashMap::new(), free_things: vec![], going: vec![], free_fields: vec![], stick, struck: vec![], sight: vec![], notes: vec![], doing: vec![], party: vec![], joining: vec![], told: None, room: 0, came: 0.0 }; w.sight = vec![(-1, vec![]); w.places.len()];
        for k in 0..w.places.len() { let raw = w.places[k].raw.clone(); w.places[k].raw_sorts = raw.iter().map(|s| w.names(255, s, 0.0, 0.0)).collect(); } w.new_year(); w
    }
    pub fn wide(&self) -> usize { self.land.wide }
    pub fn apart(&self, a: u16, b: u16) -> f32 { apart(self.land.wide, a, b) }
    /// The places next to it.
    pub fn next(&self, a: u16) -> impl Iterator<Item = u16> { near(self.land.wide, a, 1) }
    /// All one gets to and back from in a day to gather and hunt: up to some eight kilometres.
    pub fn near(&self, a: u16) -> impl Iterator<Item = u16> { near(self.land.wide, a, REACH) }
    /// The first people of a large country: as many as asked, grown, strangers, with nothing in their hands and nothing in their heads, within a day's walk of the middle.
    pub fn strangers(&mut self, many: usize) { let s = self.land.start; let near: Vec<u16> = (0..self.places.len() as u16).filter(|k| self.apart(*k, s) <= 9.0).collect(); for k in 0..many { let c = near[self.l.below(near.len())]; let age = 15 * 12 + self.l.below(20 * 12) as i32; self.grown_one(c, age, k % 2 == 0); } }
    pub fn grown_one(&mut self, c: u16, age: i32, woman: bool) -> u32 { let i = self.is_born(NONE, NONE, c); let hungry = 0.2 * self.l.unit(); let p = &mut self.p[i as usize]; p.born = self.t - age * MOMENTS; p.size = grows_to(age); p.woman = woman; p.bore = -100_000; p.carried = NONE; p.skill = [150.0 * (age - 60) as f32 / 12.0, 0.0, 0.0]; p.hungry = hungry; i }
    /// A small group to be raised in: some couples with small ones of any age, some on their own.
    pub fn group(&mut self, many: usize) { let c = self.land.start; self.group_at(many, c); }
    pub fn group_at(&mut self, many: usize, c: u16) {
        let mut all: Vec<u32> = vec![]; while all.len() < many { let more = self.family(c, many + 2 - all.len()); all.extend(more); }
        for i in 0..all.len() { for j in 0..all.len() { if i != j && self.knows(all[i], all[j]).is_none() { let d = 0.5 * self.l.unit(); let (a, b) = (self.p[all[i] as usize].from, self.p[all[j] as usize].from); let k = self.known(all[i], all[j]); k.dear = d; if a != NONE && a == b { k.grew = true; } } } } self.count = Count::default();
    }
    /// People who belong together: somebody on their own, or a man and a woman with the children who are still with them; not more than so many.
    fn family(&mut self, c: u16, most: usize) -> Vec<u32> {
        let age = 18 * 12 + self.l.below(30 * 12) as i32; if self.l.chance(0.3) { let w = self.l.chance(0.5); return vec![self.grown_one(c, age, w)]; }
        let a = self.grown_one(c, age, true); let older = (age + self.l.below(60) as i32).min(55 * 12); let b = self.grown_one(c, older, false); for (x, y) in [(a, b), (b, a)] { self.known(x, y).dear = 0.9; } let mut all = vec![a, b];
        let mut old = self.l.below(48) as i32; let mut lap = NONE; let mut last = true; while age - old > 18 * 12 && old < 18 * 12 && all.len() < most { let q = self.is_born(a, b, c); let hungry = 0.1 * self.l.unit(); let p = &mut self.p[q as usize]; p.born = self.t - old * MOMENTS; p.size = grows_to(old); p.hungry = hungry; if p.size >= ACTS || lap != NONE { p.carried = NONE; } else { lap = q; } if last { self.p[a as usize].bore = self.month() - old; last = false; } for (x, y) in [(b, q), (q, b)] { let k = self.known(x, y); k.dear = 1.0; k.grew = true; } all.push(q); old += 24 + self.l.below(36) as i32; } all
    }
    pub fn month(&self) -> i32 { self.t.div_euclid(MOMENTS) }
    pub fn month_of_year(&self) -> usize { self.month().rem_euclid(12) as usize }
    pub fn age(&self, i: u32) -> i32 { (self.t - self.p[i as usize].born) / MOMENTS }
    pub fn acts(&self, i: u32) -> bool { self.p[i as usize].size >= ACTS }
    pub fn acts_as(&self, p: &Person) -> bool { p.size >= ACTS }
    fn new_year(&mut self) { let y = (self.month() / 12) as u64; for k in &mut self.places { k.year = self.n.year(y, k.x, k.y, UPS); } }
    pub fn is_born(&mut self, from: u32, father: u32, place: u16) -> u32 {
        let l = &mut self.l; let two = (from != NONE).then(|| (&self.p[from as usize], &self.p[if father == NONE { from } else { father } as usize]));
        let heart: [f32; HEARTS] = std::array::from_fn(|k| match two { None => MIDDLE[k] * (folk::given::DIFFER * l.bell()).exp(), Some((a, b)) => (if l.chance(0.5) { a.heart[k] } else { b.heart[k] }) * (folk::given::SHIFTS * l.bell()).exp() });
        let looks = std::array::from_fn(|k| match two { None => l.unit(), Some((a, b)) => (if l.chance(0.5) { a.looks[k] } else { b.looks[k] } + 0.1 * l.bell()).clamp(0.0, 1.0) }); let woman = l.chance(0.5);
        let i = self.p.len() as u32; self.p.push(Person { on: true, born: self.t, from, father, woman, place, since: self.t, size: grows_to(0), bore: -100_000, due: i32::MIN, by: NONE, carried: from, gets: 0.0, gives: 0.0, heart, looks, hungry: 0.0, hurt: 0.0, ill: 0.0, hours: 0.0, ate: 0.0, skill: [0.0; 3], hands: vec![], knows: vec![], alone: 0.0, cold: 0.0, wrong: 0.0, grief: 0.0, joy: 0.0, bad: 0.0, was: 0.0, mind: Memory::default(), said: (0, -1), did: 0, came_of: [0.0; 2], line: NONE });
        self.places[place as usize].people.push(i); for q in [from, father] { if q != NONE && self.p[q as usize].on && (q == from || self.p[q as usize].place == place) { for (a, b) in [(q, i), (i, q)] { let k = self.known(a, b); k.dear = 1.0; k.grew = true; } } } i
    }
    /// Who is this to me? Known from now on.
    pub fn known(&mut self, i: u32, q: u32) -> &mut Known {
        if let Some(at) = self.p[i as usize].knows.iter().position(|k| k.who == q) { return &mut self.p[i as usize].knows[at]; } let place = self.p[q as usize].place; let young = self.age(i).min(self.age(q)) < GREW_UP; let v = &mut self.p[i as usize].knows;
        if v.len() >= KNOWN { let (at, _) = v.iter().enumerate().min_by(|a, b| (a.1.dear + a.1.came.abs()).total_cmp(&(b.1.dear + b.1.came.abs()))).unwrap(); v.swap_remove(at); } v.push(Known { who: q, dear: 0.0, came: 0.0, grew: young, place, seen: 0.0 }); v.last_mut().unwrap()
    }
    pub fn knows(&self, i: u32, q: u32) -> Option<&Known> { self.p[i as usize].knows.iter().find(|k| k.who == q) }

    // ---- bodies ----
    /// Food a body needs in a month, in parts of a grown one's: for itself, against the cold, for the milk it gives, for the child in it.
    pub fn whole(&self, i: u32) -> f32 { let p = &self.p[i as usize]; needs(p.size) * (1.0 + WARMS * p.cold) + MILK.1 * p.gives + if p.due > self.month() { BEFORE.1 } else { 0.0 } }
    pub fn fresh(&self, i: u32) -> f32 { let p = &self.p[i as usize]; let a = self.age(i) as f32 / 12.0; (1.0 - ((a - 45.0) / 45.0).max(0.0)).clamp(0.2, 1.0) / (1.0 + 0.1 * p.hurt) * if p.ill > 0.0 { LYING.1 } else { 1.0 } }
    pub fn practice(&self, i: u32, k: usize) -> f32 { practised(self.p[i as usize].skill[k], folk::given::PRACTICE.0, folk::given::PRACTICE.1) }
    pub fn able(&self, i: u32, k: usize) -> f32 { self.p[i as usize].size * self.fresh(i) * self.practice(i, k) }
    pub fn arm(&self, i: u32, with: Option<u32>) -> f32 { let edge = with.map_or(1.0, |x| { let x = &self.things[x as usize]; if x.edge > 0.0 { armed(&x.stuff) } else { 1.0 } }); edge * self.able(i, 2) }
    /// The best edge somebody holds.
    pub fn sharp(&self, i: u32) -> Option<u32> { self.p[i as usize].hands.iter().copied().filter(|x| self.things[*x as usize].edge > 0.0).max_by(|a, b| armed(&self.things[*a as usize].stuff).total_cmp(&armed(&self.things[*b as usize].stuff))) }
    /// Being alone: half of it is having nobody around, or worse, people who did one harm; half is having nobody to love. For a grown body somebody to love is a man or a woman one didn't grow up with, for one that still grows whoever is close.
    pub fn alone_at(&self, i: u32, place: u16) -> f32 {
        let p = &self.p[i as usize]; let me = self.age(i) >= GROWN; let there = &self.places[place as usize].people; let n = there.len() as f32 - if p.place == place { 1.0 } else { 0.0 }; let mut around = STRANGER * n; let mut love = 0.0f32;
        for k in &p.knows { let q = &self.p[k.who as usize]; if !q.on || !(q.place == place || q.carried == i) { continue; } let near = k.warm(p.heart[9]).min(k.dear); around += (1.0 - STRANGER) * near; if !me { love = love.max(near); } else if q.woman != p.woman && !k.grew && self.age(k.who) >= GROWN { love = love.max(STRANGER + (1.0 - STRANGER) * near); } }
        if me && love <= 0.0 && there.iter().any(|q| *q != i && self.p[*q as usize].woman != p.woman && self.age(*q) >= GROWN && !self.knows(i, *q).is_some_and(|k| k.grew)) { love = STRANGER; }
        0.5 * folk::given::ALONE * (if around > 0.0 { 1.0 / (1.0 + around) } else { 1.0 - around.max(-4.0) } + 1.0 - love)
    }

    // ---- things ----
    pub fn new_thing(&mut self, stuff: Stuff, kg: f32, kind: u8, bred: f32, at: At, hands: Vec<u32>) -> u32 { let sort = self.names(kind, &stuff, 0.0, 0.0); let x = Thing { at, stuff, kg, kind, bred, sort, edge: 0.0, holds: 0.0, rots: 0.0, hands, inside: vec![], touched: self.t }; let id = match self.free_things.pop() { Some(k) => { self.things[k as usize] = x; k } None => { self.things.push(x); self.things.len() as u32 - 1 } }; self.lay(id, at); id }
    /// Which of all things that look different it is: food by what it grew from, everything else by how it feels and looks, and whether it has an edge or a hollow.
    pub fn names(&mut self, kind: u8, stuff: &Stuff, edge: f32, holds: f32) -> u16 { if kind != 255 { return kind as u16; } let s = self.n.change.signs(stuff); let feel = [s[1], s[5], s[6], s[7], s[8], s[9], 0.0].map(|s| (s * 10.0).round() as u8); let n = 64 + self.sorts.len() as u16; *self.sorts.entry((feel, if holds > 0.0 { 2 } else { (edge > 0.0) as u8 })).or_insert(n) }
    pub fn renames(&mut self, x: u32) { let y = self.things[x as usize].clone(); self.things[x as usize].sort = self.names(y.kind, &y.stuff, y.edge, y.holds); }
    fn lay(&mut self, x: u32, at: At) { self.things[x as usize].at = at; match at { At::Place(c) => self.places[c as usize].heaps.push(x), At::Hand(i) => self.p[i as usize].hands.push(x), At::In(h) => self.things[h as usize].inside.push(x), At::Gone => {} } self.how_it_rots(x); }
    fn lift(&mut self, x: u32) { match self.things[x as usize].at { At::Place(c) => self.places[c as usize].heaps.retain(|k| *k != x), At::Hand(i) => self.p[i as usize].hands.retain(|k| *k != x), At::In(h) => self.things[h as usize].inside.retain(|k| *k != x), At::Gone => {} } }
    pub fn moves_to(&mut self, x: u32, at: At) { self.lift(x); self.lay(x, at); self.things[x as usize].touched = self.t; self.joins(x); }
    /// Food of the same sort in the same place is one heap, and everybody who had a hand in either had a hand in it.
    fn joins(&mut self, x: u32) {
        let y = &self.things[x as usize]; if y.kind == 255 { return; } let (kind, at) = (y.kind, y.at); let with = match at { At::Hand(i) => &self.p[i as usize].hands, At::Place(c) => &self.places[c as usize].heaps, At::In(h) => &self.things[h as usize].inside, At::Gone => return }.iter().copied().find(|k| *k != x && self.things[*k as usize].kind == kind);
        let Some(z) = with else { return }; let (kg, bred, hands) = { let y = &mut self.things[x as usize]; (y.kg, y.bred, std::mem::take(&mut y.hands)) }; let o = &mut self.things[z as usize]; o.bred = (o.bred * o.kg + bred * kg) / (o.kg + kg).max(1e-6); o.kg += kg; o.touched = self.t; for q in hands { self.into_thing(z, q); } self.gone(x); self.how_it_rots(z);
    }
    pub fn gone(&mut self, x: u32) { if self.things[x as usize].at == At::Gone && self.going.contains(&x) { return; } let at = self.place(x); self.lift(x); for k in std::mem::take(&mut self.things[x as usize].inside) { self.things[k as usize].at = At::Gone; self.lay(k, At::Place(at)); } self.things[x as usize].hands.clear(); self.things[x as usize].at = At::Gone; self.going.push(x); }
    pub fn place(&self, x: u32) -> u16 { match self.things[x as usize].at { At::Place(c) => c, At::Hand(i) => self.p[i as usize].place, At::In(h) => self.place(h), At::Gone => 0 } }
    pub fn holder(&self, x: u32) -> u32 { match self.things[x as usize].at { At::Hand(i) => i, At::In(h) => self.holder(h), _ => NONE } }
    /// Thousand kcal in it.
    pub fn feeds(&self, x: u32) -> f32 { let y = &self.things[x as usize]; if y.kind == 255 { 0.0 } else { y.kg * y.stuff.get(FEEDS) / 1000.0 } }
    pub fn how_it_rots(&mut self, x: u32) { let y = &self.things[x as usize]; if y.at == At::Gone || y.kind == 255 { return; } let hull = match y.at { At::In(h) => self.things[h as usize].stuff, _ => self.stick }; let r = rots(&self.places[self.place(x) as usize].c, &hull, &y.stuff, y.kg); self.things[x as usize].rots = r; }
    pub fn weighs(&self, x: u32) -> f32 { let y = &self.things[x as usize]; y.kg + y.inside.iter().map(|k| self.weighs(*k)).sum::<f32>() }
    /// A part of it becomes a thing of its own, from the same hands. It is nowhere yet.
    pub fn part(&mut self, x: u32, part: f32) -> u32 { let y = &mut self.things[x as usize]; let kg = y.kg * part; y.kg -= kg; let (stuff, kind, bred, hands) = (y.stuff, y.kind, y.bred, y.hands.clone()); self.new_thing(stuff, kg, kind, bred, At::Gone, hands) }
    /// Everything within reach of somebody: in their hands, lying where they are, and what is in these.
    pub fn in_reach(&self, i: u32, hands: bool, lying: bool) -> Vec<u32> { let p = &self.p[i as usize]; let mut v: Vec<u32> = vec![]; if hands { v.extend(&p.hands); } if lying { v.extend(&self.places[p.place as usize].heaps); } for k in 0..v.len() { v.extend(&self.things[v[k] as usize].inside); } v }
    pub fn into_thing(&mut self, x: u32, i: u32) { had_a_hand(&mut self.things[x as usize].hands, i); }
    pub fn into_field(&mut self, f: u32, i: u32) { had_a_hand(&mut self.fields[f as usize].hands, i); }

    // ---- time ----
    /// A moment begins.
    pub fn begins(&mut self) { for k in 0..self.p.len() { if self.p[k].on { let p = &mut self.p[k]; p.hours = KEEP * DAYS * p.size; p.ate = 0.0; } } for k in 0..self.p.len() { let c = self.p[k].carried; if self.p[k].on && c != NONE { let more = CARRYING * DAYS * (1.0 - self.p[k].size); self.p[c as usize].hours += more; } } self.which = 0; self.looks_around(); }
    /// What there is to be had around each camp at the beginning of a moment, for all eyes alike.
    fn looks_around(&mut self) {
        let m = self.month_of_year(); for c in 0..self.places.len() { if self.places[c].people.is_empty() || self.sight[c].0 == self.t { continue; } let mut v = vec![]; for s in self.near(c as u16) { let far = self.far(s, c as u16); let k = &self.places[s as usize]; for (w, x) in k.wild.iter().enumerate() { if x.open[m] { let kg = if x.large { self.n.kinds[x.kind as usize].kg * x.stock.0 / 100.0 } else { self.an_hour(k, x) }; v.push((kg * far, s, w as u8, x.large)); } } } v.sort_by(|a, b| b.0.total_cmp(&a.0)); self.sight[c] = (self.t, v); }
    }
    /// Kilograms an hour that somebody grown and practised finds of it, as much as is left.
    pub fn an_hour(&self, k: &Place, x: &Wild) -> f32 { x.hand * (-x.hand * x.hours / (x.had * k.year).max(1e-3)).exp() * 1000.0 / self.n.kinds[x.kind as usize].food.get(FEEDS).max(50.0) }
    /// A turn is over: how it felt. The last of a moment lets time go on.
    pub fn turn_ends(&mut self) { self.free_things.append(&mut self.going); self.doing = std::mem::take(&mut self.joining); self.which += 1; if self.which == TURNS { self.moment_ends(); } self.feels_now(); }
    fn moment_ends(&mut self) {
        let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on).collect(); self.fires_burn(); self.beasts_come(); self.bodies(&who); self.food_rots(); self.struck.clear(); self.t += 1; if self.t % MOMENTS == 0 { self.month_ends(); } self.free_things.append(&mut self.going);
    }
    /// A fire warms all who sit there, and is a moment nearer to going out.
    fn fires_burn(&mut self) { let m = self.month_of_year(); for k in 0..self.places.len() { let w = &mut self.places[k]; if w.people.is_empty() { w.fire = (w.fire - 1.0).max(0.0); continue; } let cold = nights(&w.c, m) * (1.0 - (1.0 - BESIDE) * w.fire.min(1.0)); w.fire = (w.fire - 1.0).max(0.0); for q in w.people.clone() { self.p[q as usize].cold = cold; } } }
    /// A beast finds a camp of one as often as a camp of twenty. It goes for one of those there; all who are there and well stand against it.
    fn beasts_come(&mut self) {
        for c in 0..self.places.len() { if self.places[c].people.is_empty() || !self.l.chance(self.land.beasts / (12 * MOMENTS) as f32) { continue; } let there = self.places[c].people.clone(); let q = there[self.l.below(there.len())]; let side: f32 = there.iter().filter(|q| self.acts(**q)).map(|q| self.arm(*q, self.sharp(*q))).sum::<f32>() * if self.places[c].fire > 0.0 { BY_FIRE } else { 1.0 };
            if !self.l.chance(struggle(BEAST.0, 1.0, side, 1.0)) { continue; } self.p[q as usize].hurt += HURTS * BEAST.2 * 0.5; if self.l.chance(DIES * BEAST.2 * BEAST.2 / self.p[q as usize].size.max(0.3)) { self.dies(q, 2); } }
    }
    /// Hunger comes, milk flows, blows heal, illness comes and goes. What is missing adds up; one dies of it as folk::given says.
    fn bodies(&mut self, who: &[u32]) {
        let month = self.month(); let mut wants: Vec<(u32, u32, f32)> = vec![]; for &i in who { let p = &mut self.p[i as usize]; p.gets = 0.0; p.gives = 0.0; } for &i in who { let p = &self.p[i as usize]; if !p.on || p.carried == NONE { continue; } let q = &self.p[p.carried as usize]; if q.woman && milk(month - q.bore) > 0.0 { wants.push((p.carried, i, needs(p.size) * milk((self.t - p.born) / MOMENTS))); } }
        for &i in who { let c = self.p[i as usize].carried; if self.p[i as usize].on && c != NONE { self.came(i, HOLDS / MOMENTS as f32, &[c]); } } for (g, i, much) in &wants { let all: f32 = wants.iter().filter(|x| x.0 == *g).map(|x| x.2).sum(); let part = much * (MILK.0 * (1.0 - self.p[*g as usize].hungry).max(0.0) / all.max(1e-6)).min(1.0); self.p[*i as usize].gets = part; self.p[*g as usize].gives += part; }
        for &i in who { if !self.p[i as usize].on { continue; } let whole = self.whole(i); let age = self.age(i); let fails = self.l.chance(FAILS.0 / (12 * MOMENTS) as f32); let days = if fails { FAILS.1 * (FAILS.2 * self.l.bell()).exp() } else { 0.0 };
            let p = &mut self.p[i as usize]; p.hungry += (1.0 - p.gets / whole).max(0.0) / MOMENTS as f32; p.hurt *= HEALS; p.wrong *= FORGIVES; p.ill = (p.ill - DAYS).max(0.0).max(days); if age < GROWS_UNTIL { p.size += (grows_to(age + 1) - p.size).max(0.0) / MOMENTS as f32 * (1.0 - p.hungry).max(0.0); }
            let year = 1.0 / (12 * MOMENTS) as f64; let c = &mut self.count; c.lived += year; if age >= 180 { c.grown += year; c.ill += year * (p.ill > 0.0) as u8 as f64; c.hours += year * (p.hours / DAYS) as f64; c.hungry += year * p.hungry as f64; c.alone += year * p.alone as f64; c.cold += year * p.cold as f64; }
            let (hungry, size) = (p.hungry, p.size); if self.l.chance(STARVES.1 / MOMENTS as f32 * (hungry - lasts(size)).max(0.0)) { self.dies(i, 1); } else if self.p[i as usize].carried != NONE && size >= ACTS { self.p[i as usize].carried = NONE; } }
    }
    fn food_rots(&mut self) { for x in 0..self.things.len() { let y = &mut self.things[x]; if y.at == At::Gone || y.kind == 255 { continue; } let lost = y.kg * (1.0 - (-y.rots / (12 * MOMENTS) as f32).exp()); y.kg -= lost; let (kind, bred, much, at, kg) = (y.kind, y.bred, lost * y.stuff.get(FEEDS) / 1000.0, y.at, y.kg); self.count.spoiled += much as f64; if let At::Place(c) = at { self.comes_up(c, kind, bred, much, f32::MAX); } if kg < 0.05 { self.gone(x as u32); } } }
    fn month_ends(&mut self) {
        let m = self.month_of_year(); if m == 0 { self.year_ends(); } for c in &mut self.places { for w in &mut c.wild { w.hours = 0.0; if w.large { w.stock.0 = (w.stock.0 + 0.3 / 12.0 * w.stock.0 * (1.0 - w.stock.0 / w.stock.1)).max(0.02 * w.stock.1); } } }
        for x in 0..self.things.len() { let y = &self.things[x]; if let At::Place(_) = y.at { if self.t - y.touched > 36 * MOMENTS { self.gone(x as u32); } } } self.grows_in_fields(m); self.seed_wakes(m); self.days_shared();
        for i in 0..self.p.len() as u32 { let p = &self.p[i as usize]; if !p.on { continue; } let (age, hungry, size, month) = (self.age(i), p.hungry, p.size, self.month());
            if p.due == month { let (by, place) = (p.by, p.place); self.p[i as usize].bore = month; self.is_born(i, by, place); self.count.born += 1.0; }
            else if p.woman && p.due < month && month - p.bore > 2 && bears(age) > 0.0 { let nurses = if p.gives > 0.0 { milk(month - p.bore) } else { 0.0 }; if self.l.chance(CONCEIVES * bears(age) * (1.0 - hungry).max(0.0) * (1.0 - nurses)) { if let Some(f) = self.meets(i) { let p = &mut self.p[i as usize]; p.due = month + BEFORE.0; p.by = f; } } }
            let ill = self.n.ill(self.places[self.p[i as usize].place as usize].people.len() as f32); if self.l.chance(frail(age) / 12.0 + ill * 0.01 * (2.0 - size)) { self.dies(i, 3); continue; } if self.how.forgets { self.p[i as usize].mind = Memory::default(); self.notes.push(Note::Empty(i)); } }
        if self.room > 0 { self.strangers_come(); }
    }
    /// People move about, on Earth as here, and with those who belong to them: where there is room again, somebody from elsewhere comes to where others live, alone or as a family, knowing nothing of this country.
    fn strangers_come(&mut self) {
        let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on && self.acts_as(&self.p[*i as usize])).collect(); if who.is_empty() || who.len() >= self.room { return; }
        let c = self.p[who[self.l.below(who.len())] as usize].place; let all = self.family(c, 6); for &x in &all { for &y in &all { if x != y && self.p[x as usize].from != NONE && self.p[x as usize].from == self.p[y as usize].from { let k = self.known(x, y); k.dear = 1.0; k.grew = true; } } } for i in all { if self.age(i) >= GROWN { self.tell(5, i, c as i32, 0); } self.came += 1.0; }
    }
    /// A man from the same place she didn't grow up with. One is drawn to somebody as much as they would keep one from being alone.
    fn meets(&mut self, i: u32) -> Option<u32> { let men: Vec<(u32, f32)> = self.places[self.p[i as usize].place as usize].people.iter().filter(|q| !self.p[**q as usize].woman && self.age(**q) >= GROWN).filter_map(|q| match self.knows(i, *q) { Some(k) if k.grew => None, k => Some((*q, STRANGER + (1.0 - STRANGER) * k.map_or(0.0, |k| k.dear))) }).collect(); let mut x = self.l.unit() * men.iter().map(|m| m.1).sum::<f32>(); for m in &men { x -= m.1; if x <= 0.0 { return Some(m.0); } } men.last().map(|m| m.0) }
    /// Days shared make people close, whoever they are; days apart let it fade.
    fn days_shared(&mut self) {
        for i in 0..self.p.len() as u32 { if !self.p[i as usize].on { continue; } for k in &mut self.p[i as usize].knows { k.dear *= 1.0 - FADES / 12.0; k.came *= 1.0 - PALES; k.seen *= 1.0 - PALES; } self.p[i as usize].grief *= 1.0 - PALES;
            let dead: f32 = self.p[i as usize].knows.iter().filter(|k| !self.p[k.who as usize].on).map(|k| self.with(i, k) * k.seen).fold(0.0, f32::max); let gone: Vec<u32> = self.p[i as usize].knows.iter().filter(|k| !self.p[k.who as usize].on).map(|k| k.who).collect(); let p = &mut self.p[i as usize]; p.grief = p.grief.max(dead); if !gone.is_empty() { p.knows.retain(|k| !gone.contains(&k.who)); }
            let there = self.places[self.p[i as usize].place as usize].people.clone(); if there.len() < 2 { continue; } let by = GROWS / 12.0 * (10.0 / there.len() as f32).min(1.0); let few = there.len() - 1 <= KNOWN; for &q in &there { if q != i && (few || self.l.chance(KNOWN as f32 / there.len() as f32) || self.knows(i, q).is_some()) { let k = self.known(i, q); k.dear += (1.0 - k.dear) * by; } } }
    }
    /// `of`: 0 a blow, 1 hunger, 2 a beast, 3 anything else. What they held falls to the ground, and whom they carried lies there.
    pub fn dies(&mut self, i: u32, of: usize) {
        if !self.p[i as usize].on { return; } self.count.died[of] += 1.0; if self.age(i) >= 180 { self.count.grown_died[of] += 1.0; } let c = self.p[i as usize].place; self.tell(4, i, of as i32, c as i32); self.p[i as usize].on = false; self.places[c as usize].people.retain(|q| *q != i); for x in self.p[i as usize].hands.clone() { self.moves_to(x, At::Place(c)); } for q in 0..self.p.len() { if self.p[q].carried == i { self.p[q].carried = NONE; } } self.is_mourned(i, c); let p = &mut self.p[i as usize]; p.knows = vec![]; p.mind = Memory::default();
    }
    /// Somebody lives somewhere else from now on. Along comes what they can carry, what they last touched first, and whom they carry.
    pub fn goes(&mut self, i: u32, to: u16) {
        let from = self.p[i as usize].place; if from == to { return; } self.count.moved += 1.0; let mut v = self.p[i as usize].hands.clone(); v.sort_by_key(|x| -self.things[*x as usize].touched); let mut left = CARRIES * self.p[i as usize].size; for x in v { let kg = self.weighs(x); if kg <= left { left -= kg; } else if self.things[x as usize].kind != 255 && left > 0.5 { let y = self.part(x, left / kg); left = 0.0; self.moves_to(x, At::Place(from)); self.moves_to(y, At::Hand(i)); } else { self.moves_to(x, At::Place(from)); } }
        let with: Vec<u32> = std::iter::once(i).chain(self.places[from as usize].people.iter().copied().filter(|q| self.p[*q as usize].carried == i)).collect(); for &q in &with { self.tell(0, q, from as i32, to as i32); self.places[from as usize].people.retain(|k| *k != q); self.places[to as usize].people.push(q); let p = &mut self.p[q as usize]; p.place = to; p.since = self.t; }
        // whoever is there sees them go or come
        for c in [from, to] { for q in self.places[c as usize].people.clone() { for m in &with { if q == *m { continue; } for (a, b, at) in [(q, *m, to), (*m, q, c)] { if let Some(k) = self.p[a as usize].knows.iter_mut().find(|k| k.who == b) { k.place = at; } } } } }
    }
    pub fn tell(&mut self, what: i32, who: u32, a: i32, b: i32) { let t = self.t * TURNS as i32 + self.which as i32; if let Some(v) = &mut self.told { v.push([t, what, who as i32, a, b]); } }
    pub fn people(&self) -> usize { self.p.iter().filter(|p| p.on).count() }

    // ---- what grows ----
    pub fn ripe(&self, kind: usize) -> usize { (self.n.kinds[kind].ripe * 12.0) as usize % 12 }
    pub fn stays(&self, kind: usize) -> usize { ((self.n.kinds[kind].lasts * 12.0).round() as usize).clamp(1, 8) }
    pub fn new_field(&mut self, place: u16, kind: u8, bred: f32) -> u32 { let f = Field { place, kind, ha: 0.0, rich: self.places[place as usize].rest, bred, sown: 0.0, stands: 0.0, hands: vec![], idle: 0, on: true }; let id = match self.free_fields.pop() { Some(k) => { self.fields[k as usize] = f; k } None => { self.fields.push(f); self.fields.len() as u32 - 1 } }; self.places[place as usize].fields.push(id); id }
    /// Seed in the ground lies there until its time comes, and a part of it is lost meanwhile.
    fn seed_wakes(&mut self, m: usize) {
        for mut s in std::mem::take(&mut self.sleeping) { let k = s.kind as usize; if !in_time(m, self.ripe(k), self.stays(k)) { s.ha *= SLEEPS.powf(1.0 / 12.0); if s.ha > 1e-5 { self.sleeping.push(s); } continue; } let ha = s.ha.min(self.open(s.place, s.kind)); if ha <= 1e-5 { continue; }
            let f = self.patch_for(s.place, s.kind, s.bred); self.grows_on(f, s.place, ha, s.bred); for q in s.hands { if self.p[q as usize].on { self.into_field(f, q); } } }
    }
    /// A patch of the same kind that hasn't ripened yet, or a new one; and how much land there is for it.
    fn unripe(&self, place: u16, kind: u8) -> Option<u32> { self.places[place as usize].fields.iter().copied().find(|f| { let z = &self.fields[*f as usize]; z.kind == kind && z.stands <= 0.0 }) }
    pub fn patch_for(&mut self, place: u16, kind: u8, bred: f32) -> u32 { match self.unripe(place, kind) { Some(f) => f, None => self.new_field(place, kind, bred) } }
    pub fn open(&self, place: u16, kind: u8) -> f32 { let c = &self.places[place as usize]; (c.level - c.used).max(0.0) + self.unripe(place, kind).map_or(0.0, |f| (self.fields[f as usize].ha - self.fields[f as usize].sown).max(0.0)) }
    fn grows_in_fields(&mut self, m: usize) {
        for f in 0..self.fields.len() { if !self.fields[f].on { continue; } let x = &self.fields[f]; let kind = x.kind as usize; let r = self.ripe(kind);
            if r == m && x.sown > 0.0 { let c = &self.places[x.place as usize]; let rich = x.rich * (x.ha / x.sown.max(0.01)).max(1.0); let grew = harvest(&self.n, &c.c, kind, x.bred, rich) * c.year * x.sown; let (takes, shifts) = (self.n.kinds[kind].takes, self.n.kinds[kind].shifts.ln()); let x = &mut self.fields[f]; x.stands = grew; x.rich = (x.rich - 0.6 * grew / 1000.0 * takes / x.ha.max(0.01)).max(0.0); x.bred = (x.bred + 0.0035 / shifts).min(1.0); x.sown = 0.0; x.idle = 0; }
            else if x.stands > 0.0 && (m + 12 - r) % 12 == self.stays(kind) { // what nobody brought in falls, and some of it comes up again
                let x = &mut self.fields[f]; let (place, kind, bred, falls) = (x.place, x.kind, x.bred, x.stands); let most = (1.0 - WEEDS) * x.ha; x.stands = 0.0; x.hands.clear(); self.comes_up(place, kind, bred, falls, most); } }
    }
    fn year_ends(&mut self) {
        self.new_year(); for f in 0..self.fields.len() { if !self.fields[f].on { continue; } let gives = self.places[self.fields[f].place as usize].c.gives; let x = &mut self.fields[f]; x.rich = (x.rich + gives).min(160.0); x.idle += 1; if x.idle > 2 { x.on = false; let (c, ha, rich) = (x.place as usize, x.ha, x.rich); x.hands.clear(); let c = &mut self.places[c]; let free = (c.level - c.used).max(0.0); c.rest = (c.rest * free + rich * ha) / (free + ha).max(1e-3); c.used -= ha; c.fields.retain(|k| *k != f as u32); self.free_fields.push(f as u32); } }
        for c in &mut self.places { c.rest = (c.rest + c.c.gives).min(160.0); } let f = forgets(1.0); for p in self.p.iter_mut().filter(|p| p.on) { for s in &mut p.skill { *s *= f; } }
    }
    /// Food that is lost on open ground: if its kind grows from such, and it is the time of the year, a little of it comes up. (Thousand kcal.)
    pub fn comes_up(&mut self, place: u16, kind: u8, bred: f32, lost: f32, most: f32) {
        let k = kind as usize; let m = self.month_of_year(); if kind == 255 || !SOWN.contains(&k) || !in_time(m, self.ripe(k), self.stays(k)) { return; } let c = &self.places[place as usize]; let per = harvest(&self.n, &c.c, k, bred, c.rest); if per <= 0.0 { return; }
        let mut ha = COMES_UP * lost / (self.n.kinds[k].seed * per).max(1e-3); if ha < PATCH { if !self.l.chance(ha / PATCH) { return; } ha = PATCH; } let ha = ha.min(self.open(place, kind)).min(most); if ha <= 1e-4 { return; } let f = self.patch_for(place, kind, bred); self.grows_on(f, place, ha, bred);
    }
    /// So much more of a patch has seed in it.
    pub fn grows_on(&mut self, f: u32, place: u16, ha: f32, bred: f32) { let rest = self.places[place as usize].rest; let z = &mut self.fields[f as usize]; let more = (z.sown + ha - z.ha).max(0.0); z.bred = z.bred.max(bred); z.sown += ha; z.idle = 0; z.rich = (z.rich * z.ha + rest * more) / (z.ha + more).max(1e-6); z.ha += more; self.places[place as usize].used += more; }
}
fn had_a_hand(hands: &mut Vec<u32>, i: u32) { hands.retain(|q| *q != i); hands.push(i); if hands.len() > HANDS { hands.remove(0); } }
/// However bad something is, it can get worse and it can get better, and either is always felt: small things as they are, large ones closer together, never quite as bad as this times itself: dying.
pub fn deep(x: f32) -> f32 { x / (1.0 + x / DYING) }
/// How bad a body feels by itself: hunger, tiredness, pain and illness, cold.
pub fn body_feels(p: &Person, heart: &[f32; HEARTS]) -> f32 { heart[4] * hurts(p.hungry, p.size) + heart[5] * (p.hours / DAYS / TIRED_AT).powi(2) + heart[7] * (p.hurt + if p.ill > 0.0 { ILL } else { 0.0 }) + heart[11] * COLD * p.cold * p.cold }
/// Months of food that a body can eat in a moment.
pub fn belly(whole: f32) -> f32 { BELLY * NEED * whole / MOMENTS as f32 }
