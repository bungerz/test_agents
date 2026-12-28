//! Everything there is, how it begins, and how a month and a year go round.
use crate::{deed::*, given::*, lived::*, mind::*, place::*, relive::*, years::*};
use earth::{body::*, flow::*, land, luck::*, stuff::*};
use std::collections::HashMap;

/// Seeds and roots: kinds that come up again where one puts some into the ground.
pub const SOWN: std::ops::Range<usize> = 12..26;
pub const NOBODY: u32 = u32::MAX;
/// In one's head only: the heap or field one would begin where one would go.
const THERE: u32 = NEW - 1;
/// A stuff somebody made: hours to dig a cubic metre with it, how much it adds to a body, and itself for keeping things in.
#[derive(Clone)]
pub struct Made { pub stuff: Stuff, pub digs: f32, pub arm: f32, pub keeps: f32 }
/// A year, or a part of one, that somebody lived the same way: how it looked when it began, how it felt, how much of a year it was. The number is for remembering nobody's year twice.
#[derive(Clone, Copy)]
pub struct Lesson { pub id: u32, pub x: Year, pub felt: f32, pub months: f32 }
#[derive(Clone)]
pub struct Person {
    pub born: i32, pub from: u32, pub father: u32, pub woman: bool, pub dear: Vec<(u32, f32)>, pub cell: u16, pub life: Vec<Deed>, pub was: Vec<Deed>, pub on: bool,
    /// does things (its body is large enough); how large the body is, 1 is grown; when a woman last bore a child; when the next one comes, and whose it is
    pub acts: bool, pub size: f32, pub bore: i32, pub due: i32, pub by: u32,
    /// who one goes after, and how much looking after those need who go after oneself; milk this month, in parts of a grown body's food: what one gets, what one gives
    pub guide: u32, pub follow: f32, pub gets: f32, pub gives: f32,
    /// how strongly this one feels closeness, faces, being liked, curiosity; how many ideas come to it; how strongly hunger, tiredness, being alone and fear pull
    pub heart: [f32; 9], pub hungry: f32, pub hurt: f32,
    /// hours of practice: gathering, fields, pressing; and with what: for the ground, in the hand, around things
    pub skill: [f32; 3], pub hands: [u32; 3], pub bred: [f32; 14],
    pub head: Years, pub now: Lesson, pub last: Lesson, pub thinks: i32, pub thought: i32, pub hopes: f32, pub burnt: f32, pub upset: bool,
    /// what came of deeds, as far as this one saw it or heard of it; what is being tried; how the year was gone through beforehand, and since when
    pub knows: Knows, pub tries: Vec<Deed>, pub goes: Goes, pub since: i32, pub usual: f32,
    pub feels: f32, pub pain: f32, pub hours: f32, pub felt: f32, pub worked: f32, pub ate: f32,
}
pub struct World {
    pub n: land::World, pub way: Way, pub cells: Vec<Cell>, pub fields: Vec<Field>, pub heaps: Vec<Heap>, pub p: Vec<Person>, pub told: Vec<Told>, pub made: Vec<Made>, pub l: Luck, pub month: i32, pub first: u16,
    /// what is being asked now, and who does it
    pub says: Vec<u32>, pub doers: HashMap<u32, Vec<u32>>, pub lessons: u32, pub count: Count, pub gone_fields: Vec<u32>, pub gone_heaps: Vec<u32>,
    /// hours put in out there: by stretch, by what is gathered, by month of the year (`at_work`); which of these aren't nothing; places where somebody is or stands ready; stretches where somebody gathered, by month
    pub at_work: Vec<f32>, pub worked_at: Vec<u32>, pub busy: Vec<u16>, pub picked: Vec<Vec<u16>>, lying: HashMap<u16, (Vec<Stuff>, f32)>,
}
/// What somebody has looked at while they think: who has to do with which heap, and how it goes there without them.
#[derive(Default)]
struct Seen { fires: Vec<(u32, Vec<One>)>, goes: Vec<(u32, Option<Through>)> }
/// Only for looking at from outside.
#[derive(Clone, Copy, Default, Debug)]
pub struct Count { pub lived: f32, pub felt: f64, pub felt_n: f64, pub thinks: f32, pub changes: f32, pub tries: f32, pub stops: f32, pub hoped: f64, pub came: f64, pub hoped_n: f64, pub fights: f32, pub away: f32, pub died: [f32; 4], pub born: f32, pub moved: f32, pub looked: f64,
    /// only to look at: hours a year of house, wild, fields, carrying; thousand kcal that came from the wild, from fields, were eaten, were needed, rotted
    pub spent: [f64; 4], pub food: [f64; 5] }

/// Whether everybody has ideas as they were born to, or nobody ever has one; do they tell each other things; do they learn from others, or only from their own life; how strongly feelings pull in the middle, 0 is not at all.
#[derive(Clone, Copy)]
pub struct Way { pub thinks: bool, pub tells: bool, pub others: bool, pub pull: f32 }
impl Default for Way { fn default() -> Way { Way { thinks: true, tells: true, others: true, pull: PULL } } }
/// A country without people. `best`: where the leanest month is the least lean; there people begin.
#[derive(Clone)]
pub struct Country { pub n: land::World, pub cells: Vec<Cell>, pub best: u16, pub lean: f64 }
impl Country {
    pub fn new(seed: u64) -> Country {
        let n = land::World::new(seed); let (best, lean) = (0..48 * 48).map(|k| { let (x, y) = (k % 48 * 5, k / 48 * 5); ((x + y * SIDE) as u16, leanest(&n, x as f32, y as f32)) }).fold((0, f64::MIN), |a, b| if b.1 > a.1 { b } else { a });
        let cells: Vec<Cell> = (0..SIDE * SIDE).map(|k| {
            let (x, y) = ((k % SIDE) as f32, (k / SIDE) as f32); let c = n.cell(x, y);
            let mut wild = vec![]; let mut seeds = vec![];
            if stretch_of(k as u16) as usize == k {
                let there: Vec<(usize, f32, [bool; 12], f32, bool)> = (0..40).filter_map(|i| { let k = &n.kinds[i]; let lives: f32 = (0..9).map(|d| { let (x, y) = (x + (d % 3) as f32 - 1.0, y + (d / 3) as f32 - 1.0); n.lives(i, &n.cell(x, y), x, y) }).sum(); if lives < 0.1 { return None; }
                    let open: [bool; 12] = std::array::from_fn(|m| ((m as f32 + 0.5) / 12.0 - k.ripe).rem_euclid(1.0) < k.lasts.max(1.0 / 12.0)); let months = open.iter().filter(|o| **o).count().max(1) as f32; let f = (1.0 - 0.5 * k.food.get(HARMS) / k.food.get(FEEDS)).max(0.0);
                    Some((i, k.wild * lives * f / 1000.0 / months, open, k.hand * f / 1000.0 / (1.0 + grinds(&n, i) * k.hand / 1000.0), lost(&c, &n.kinds[0].rest, &k.food, 800.0) < 0.4)) }).collect();
                seeds = there.iter().map(|t| t.0 as u8).filter(|k| SOWN.contains(&(*k as usize))).collect();
                for t in there.iter().filter(|t| n.kinds[t.0].kg > 0.0) { wild.push(Wild { kind: t.0 as u8, had: t.1, open: t.2, food: n.kinds[t.0].food, curve: vec![[0.0; 24]; 12], last: [0.0; 12], large: true }); }
                for (id, keeps) in [(SOON, false), (KEEPS_WELL, true)] { let of: Vec<_> = there.iter().filter(|t| n.kinds[t.0].kg <= 0.0 && t.4 == keeps).collect(); let Some(most) = of.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
                    wild.push(Wild { kind: id, had: of.iter().map(|t| t.1 * t.2.iter().filter(|o| **o).count() as f32).sum::<f32>() / 12.0, open: std::array::from_fn(|m| of.iter().any(|t| t.2[m])), food: n.kinds[most.0].food, curve: (0..12).map(|m| curve(&of.iter().filter(|t| t.2[m]).map(|t| (t.1, t.3)).collect::<Vec<_>>())).collect(), last: [0.0; 12], large: false }); } }
            Cell { c, wild, year: 1.0, level: c.level * 100.0, used: 0.0, rest: 160.0, people: vec![], heaps: vec![], fields: vec![], seeds, acts: 0, sexes: [0.0; 2], ready: vec![] }
        }).collect(); Country { n, cells, best, lean }
    }
}
/// Where in `at_work` the hours stand that are put in on this stretch, on this, in this month. What people do without naming a spot stands apart.
pub fn at_work(stretch: u16, what: u8, m: usize) -> usize { (number(stretch) * 84 + if what >= ABOUT { 42 + (what - ABOUT) as usize } else { what as usize }) * 12 + m }

impl World {
    pub fn new(seed: u64, luck: u64, way: Way) -> World { World::on(&Country::new(seed), luck, way) }
    pub fn on(land: &Country, luck: u64, way: Way) -> World {
        let Country { n, cells, best, .. } = land.clone(); let l = Luck(mix(n.seed, 0xF01C, luck));
        let mut w = World { n, way, cells, fields: vec![], heaps: vec![], p: vec![], told: vec![Told { by: NOBODY, ask: Deed::new(Verb::Stay, 0, Spot::None, Spot::None, 0, 0, 0.0), to: Spot::None, gone: true }], made: vec![], l, month: 0, first: best, says: vec![], doers: HashMap::new(), lessons: 0, count: Count::default(), gone_fields: vec![], gone_heaps: vec![], at_work: vec![0.0; STRETCHES * 84 * 12], worked_at: vec![], busy: vec![], picked: vec![vec![]; 12], lying: HashMap::new() };
        let stick = w.n.kinds[0].rest; let bare = Made { stuff: stick, digs: digs(&stick), arm: 1.0, keeps: w.keeps(&stick) }; w.made.push(bare); w.new_year();
        // people who gather what is there, eat it, and go somewhere else when they are hungry; each somewhere within a day's walk, by luck, with a fire of their own
        let near: Vec<u16> = (0..SIDE * SIDE).map(|k| k as u16).filter(|k| stretch_of(*k) == *k && apart(*k, best) <= FIRST_NEAR).collect();
        for k in 0..FIRST { let cell = near[w.l.below(near.len())]; let i = w.is_born(NOBODY, NOBODY, cell); let age = 15 * 12 + w.l.below(20 * 12) as i32; let first = w.l.below(12) as i32; let p = &mut w.p[i as usize]; p.born = -age; p.size = grows_to(age); p.acts = true; p.bore = -100; p.woman = k % 2 == 0; p.skill[0] = 5000.0; p.thinks = 1 + first;
            let mut life: Vec<Deed> = [SOON, KEEPS_WELL].iter().map(|x| Deed { till: FIRST_TILL, ..Deed::new(Verb::Move, *x, Spot::Wild(AROUND), Spot::Heap(NEW), 0, 12, FIRST_OUT) }).collect();
            life.push(Deed::new(Verb::Move, 0, Spot::Heap(NEW), Spot::Body(i), 0, 12, 1.0)); life.push(Deed { when: If { see: See::Hungry, above: true, x: FIRST_GOES }, ..Deed::new(Verb::Go, 0, Spot::None, Spot::None, 0, 12, 1.0) }); w.lives(i, life, cell, None); }
        w.count = Count::default(); w.get_ready(); for i in 0..FIRST as u32 { w.begins(i); } w
    }
    /// Good and bad years, for each stretch.
    fn new_year(&mut self) { let y = (self.month / 12) as u64; for a in (1..SIDE).step_by(3) { for b in (1..SIDE).step_by(3) { self.cells[b + a * SIDE].year = self.n.year(y, b as f32, a as f32, UPS); } } }
    /// Stuffs that lie or grow in this square kilometre, and how hot a fire can be made with them. Worked out when somebody first looks.
    fn lying(&mut self, cell: u16) -> (Vec<Stuff>, f32) {
        let (n, c) = (&self.n, &self.cells[cell as usize].c); let (x, y) = ((cell as usize % SIDE) as f32, (cell as usize / SIDE) as f32); self.lying.entry(cell).or_insert_with(|| { let mut stuffs: Vec<Stuff> = (0..28).filter(|g| (0..9).any(|d| n.lies(*g, x + (d % 3) as f32 * 3.0 - 3.0, y + (d / 3) as f32 * 3.0 - 3.0))).map(|g| n.ground[g].stuff).collect(); stuffs.extend((0..40).filter(|i| n.lives(*i, c, x, y) > 0.1).map(|i| n.kinds[i].rest));
            let hot = stuffs.iter().filter(|s| s.get(BURNS) > 3.0).map(|s| fire(s, 0.1, None, 20.0)).fold(100.0, f32::max); (stuffs, hot) }).clone()
    }
    /// How well something keeps what lies in it: the part of seeds that is left after a year.
    pub fn keeps(&self, s: &Stuff) -> f32 { let c = &self.cells[self.first as usize].c; 1.0 - lost(c, s, &self.n.kinds[20].food, 800.0) }
    pub fn is_born(&mut self, from: u32, father: u32, cell: u16) -> u32 {
        let i = self.p.len() as u32; let l = &mut self.l;
        let heart = if from == NOBODY { let mid = [CLOSE, FACES, LIKED, CURIOUS, 0.0, 1.0, 1.0, 1.0, 1.0]; std::array::from_fn(|k| if k == 4 { THINKS.0 * (THINKS.1 / THINKS.0).powf(l.unit()) } else { mid[k] * (DIFFER * l.bell()).exp() }) } else { let (h, g) = (self.p[from as usize].heart, self.p[father as usize].heart); std::array::from_fn(|k| if l.chance(0.5) { h[k] } else { g[k] } * (SHIFTS * l.bell()).exp()) }; let woman = l.chance(0.5); let none = Lesson { id: 0, x: [0.0; YEAR], felt: 0.0, months: 0.0 };
        self.p.push(Person { born: self.month, from, father, woman, dear: vec![], cell, life: vec![], was: vec![], on: true, acts: false, size: grows_to(0), bore: -1000, due: i32::MIN, by: NOBODY, guide: from, follow: 0.0, gets: 0.0, gives: 0.0, heart, hungry: 0.0, hurt: 0.0, skill: [0.0; 3], hands: [0; 3], bred: [0.0; 14], head: Years::default(), now: none, last: none, thought: self.month, thinks: 0, hopes: 0.0, burnt: 0.0, upset: false, knows: Knows::default(), tries: vec![], goes: Goes { months: [0.0; 12], year: 0.0, known: false }, since: 0, usual: 0.0, feels: 0.0, pain: 0.0, hours: 0.0, felt: 0.0, worked: 0.0, ate: 0.0 });
        self.cells[cell as usize].people.push(i); if from != NOBODY { for (a, b) in [(from, i), (father, i), (from, father)] { self.grows_close(a, b, 1.0, 1.0); self.grows_close(b, a, 1.0, 1.0); } } i
    }
    pub fn age(&self, i: u32) -> i32 { self.month - self.p[i as usize].born }
    /// Of the same mother or father, or one of them the other's.
    pub fn kin(&self, a: u32, b: u32) -> bool { let (x, y) = (&self.p[a as usize], &self.p[b as usize]); a == b || x.from == b || y.from == a || x.father == b || y.father == a || x.from == y.from && x.from != NOBODY || x.father == y.father && x.father != NOBODY }
    /// How close a is to b, 0 to 1.
    pub fn dear(&self, a: u32, b: u32) -> f32 { if a == b { 1.0 } else { self.p[a as usize].dear.iter().find(|d| d.0 == b).map_or(0.0, |d| d.1) } }
    fn grows_close(&mut self, a: u32, b: u32, to: f32, by: f32) { let v = &mut self.p[a as usize].dear; match v.iter_mut().find(|d| d.0 == b) { Some(d) => if d.1 < to { d.1 += (to - d.1) * by; }, None => v.push((b, to * by)) } }
    /// A year of days shared, or not.
    fn days_shared(&mut self) {
        let mut fire = vec![Spot::None; self.p.len()]; for (i, f) in fire.iter_mut().enumerate() { let p = &self.p[i]; if !p.on { continue; } let who = if p.guide != NOBODY { p.guide } else { i as u32 }; *f = self.fire(i as u32).unwrap_or(Spot::Body(who)); }
        let on: Vec<bool> = self.p.iter().map(|p| p.on).collect(); for p in self.p.iter_mut().filter(|p| p.on) { p.dear.retain_mut(|d| { d.1 *= 1.0 - FADES; on[d.0 as usize] && d.1 > 0.02 }); }
        for c in 0..self.cells.len() { let who = std::mem::take(&mut self.cells[c].people); for &a in &who { for &b in &who { if a != b { let same = fire[a as usize] != Spot::None && fire[a as usize] == fire[b as usize]; self.grows_close(a, b, if same { 1.0 } else { NEXT }, GROWS); } }
                let v = &mut self.p[a as usize].dear; if v.len() > FRIENDS { v.sort_by(|x, y| y.1.total_cmp(&x.1)); v.truncate(FRIENDS); } } self.cells[c].people = who; }
    }
    /// How a month feels for having nobody around, and nobody to love.
    pub fn alone(&self, i: u32) -> f32 { self.alone_at(i, self.p[i as usize].cell) }
    /// The same, somewhere else, among those who live there now. Those who go after one come along. For a grown body somebody to love is a man or a woman, for one that still grows whoever is close.
    pub fn alone_at(&self, i: u32, cell: u16) -> f32 {
        let p = &self.p[i as usize]; let c = &self.cells[cell as usize]; let here = p.cell == cell; let mine = |q: &Person| q.guide == i; let grown = |i: u32| self.age(i) >= GROWN; let me = grown(i); let mut around = STRANGER * (c.people.len() as f32 - if here { 1.0 } else { 0.0 }); let mut love = if me && c.sexes[!p.woman as usize] > 0.0 { STRANGER } else { 0.0 };
        if !here { around += STRANGER * self.cells[p.cell as usize].people.iter().filter(|k| mine(&self.p[**k as usize])).count() as f32; }
        for d in &p.dear { let q = &self.p[d.0 as usize]; if !q.on || q.cell != cell && !(q.cell == p.cell && mine(q)) { continue; } around += (1.0 - STRANGER) * d.1; if !me { love = love.max(d.1); } else if q.woman != p.woman && grown(d.0) && !self.kin(i, d.0) { love = love.max(STRANGER + (1.0 - STRANGER) * d.1); } }
        0.5 * ALONE * (1.0 / (1.0 + around.max(0.0)) + 1.0 - love)
    }
    /// How much one is moved by what the other feels.
    pub fn close(&self, a: u32, b: u32) -> f32 { (self.p[a as usize].heart[0] * self.dear(a, b)).min(1.0) }
    /// What a body needs in a month, in parts of a grown one's food: for itself, for the milk it gives, for the child in it. And how much of that is food, not milk.
    pub fn whole(&self, i: u32) -> f32 { let p = &self.p[i as usize]; needs(p.size) + MILK.1 * p.gives + if p.due > self.month { BEFORE.1 } else { 0.0 } }
    pub fn mouth(&self, i: u32) -> f32 { let p = &self.p[i as usize]; if p.size < EATS_FROM { 0.0 } else { (self.whole(i) - p.gets).max(0.0) } }
    /// How bad a month of hunger is: the hunger itself, and the fear for one's life.
    pub fn starving(&self, i: u32) -> f32 { let p = &self.p[i as usize]; hurts(p.hungry, p.size) }
    /// How fresh a body still is: age and blows. And how strong: that, as far as its size goes.
    pub fn fresh(&self, i: u32) -> f32 { let a = self.age(i) as f32 / 12.0; (1.0 - ((a - 45.0) / 45.0).max(0.0)).clamp(0.2, 1.0) * (1.0 / (1.0 + 0.1 * self.p[i as usize].hurt)) }
    pub fn strong(&self, i: u32) -> f32 { self.p[i as usize].size * self.fresh(i) }
    /// What an hour of somebody's work is worth: their practice, as far as their size goes.
    pub fn able(&self, i: u32, k: usize) -> f32 { self.p[i as usize].size * self.skilled(i, k) }
    pub fn arm(&self, i: u32) -> f32 { self.made[self.p[i as usize].hands[1] as usize].arm * self.strong(i) * practised(self.p[i as usize].skill[2], PRACTICE.0, PRACTICE.1) }
    pub fn skilled(&self, i: u32, k: usize) -> f32 { practised(self.p[i as usize].skill[k], PRACTICE.0, PRACTICE.1) }
    pub fn ripe(&self, kind: usize) -> usize { (self.n.kinds[kind].ripe * 12.0) as usize % 12 }

    /// How many months it can stay where it grew and be brought in bit by bit: roots long, seeds only shortly.
    pub fn stays(&self, kind: usize) -> usize { ((self.n.kinds[kind].lasts * 12.0).round() as usize).clamp(1, 8) }

    /// From now on i lives like this, here. What is new in it begins to exist.
    pub fn lives(&mut self, i: u32, mut life: Vec<Deed>, cell: u16, ask: Option<(Deed, Spot)>) {
        let was = self.p[i as usize].cell; let old = self.fire(i); let with = self.going_after(i); self.does(i, -1.0); if was != cell { self.count.moved += 1.0; self.moves(i, cell); }
        let mut heap = None; let mut field: Vec<(u8, u32)> = vec![]; life.retain(|d| ![d.from, d.to].contains(&Spot::Field(NEW)) || SOWN.contains(&(d.what as usize)));
        let new = life.iter().any(|d| d.told == NEW).then_some(ask).flatten().map(|(ask, to)| { self.told.push(Told { by: i, ask, to, gone: false }); self.told.len() as u32 - 1 });
        for k in 0..life.len() { let mut d = life[k];
            for s in [&mut d.from, &mut d.to] {
                if *s == Spot::Heap(NEW) { let h = *heap.get_or_insert_with(|| self.new_heap(i, cell)); *s = Spot::Heap(h); }
                if *s == Spot::Field(NEW) { let f = match field.iter().find(|f| f.0 == d.what) { Some(f) => f.1, None => { let ha = life.iter().filter(|x| x.to == Spot::Field(NEW) && x.what == d.what).map(|x| x.much).fold(SOWS.0, f32::max); let f = self.new_field(i, cell, d.what, ha); field.push((d.what, f)); f } }; *s = Spot::Field(f); }
            }
            if let Some(t) = new { if d.told == NEW { d.told = t; } for c in [&mut d.when, &mut d.whom] { if c.see == See::Asked(NEW) { c.see = See::Asked(t); } } } life[k] = d; }
        self.p[i as usize].life = life; self.does(i, 1.0);
        // those who go after i come along
        let new = self.fire(i); if was != cell || old != new { for k in with { self.along(k, cell, old, new); } }
    }
    /// Those who live where somebody lives because they go after them.
    fn going_after(&self, i: u32) -> Vec<u32> { self.cells[self.p[i as usize].cell as usize].people.iter().copied().filter(|k| *k != i && self.p[*k as usize].guide == i).collect() }
    /// The life of somebody who comes along: they do there what they did here, and what went to the old fire goes to the new one.
    fn along_life(&self, l: &mut Luck, k: u32, life: &[Deed], from: u16, to: u16, old: Option<Spot>, new: Option<Spot>) -> Vec<Deed> {
        let own = life.iter().any(|d| matches!(d.from, Spot::Heap(_)) && d.to == Spot::Body(k)); let mut v = if from != to { as_mine(self, l, k, k, life, from, to) } else { life.to_vec() }; let old = if from != to { Some(Spot::Heap(NEW)) } else { old };
        if !(own && from != to) { if let (Some(a), Some(b)) = (old, new) { for d in &mut v { for s in [&mut d.from, &mut d.to] { if *s == a { *s = b; } } } } } if from != to { v.retain(|d| ![d.from, d.to].contains(&Spot::Field(NEW))); } v.retain(|d| d.from != d.to || d.from == Spot::None); v
    }
    fn along(&mut self, k: u32, cell: u16, old: Option<Spot>, new: Option<Spot>) {
        let p = &self.p[k as usize]; if !p.on { return; } if !p.acts { self.moves(k, cell); return; } let mut l = self.l.clone(); let life = self.along_life(&mut l, k, &p.life, p.cell, cell, old, new); self.l = l; self.p[k as usize].tries.clear(); self.lives(k, life, cell, None);
    }
    /// What somebody does out in the wild is there to be seen.
    fn does(&mut self, i: u32, sign: f32) { let p = &self.p[i as usize]; if !p.on || !p.acts { return; } let (size, able) = (p.size, self.able(i, 0)); let home = stretch_of(p.cell); for d in &p.life { let Some((c, what)) = work(d, home) else { continue }; for m in 0..12 { if d.at(m) { let k = at_work(c, what, m); if sign > 0.0 { self.worked_at.push(k as u32); } self.at_work[k] += sign * (d.much * size).min(DAY * 30.4) * able; } } } }
    /// How many hours others put in there in that month, counted as those of a grown and practised one.
    pub fn load(&self, i: u32, c: u16, what: u8, m: usize) -> f32 { let (size, able, home) = (self.p[i as usize].size, self.able(i, 0), stretch_of(self.p[i as usize].cell)); let mine: f32 = self.p[i as usize].life.iter().filter(|d| work(d, home) == Some((c, what)) && d.at(m)).map(|d| (d.much * size).min(DAY * 30.4) * able).sum(); (self.at_work[at_work(c, what, m)] - mine).max(0.0) }
    pub fn moves(&mut self, i: u32, cell: u16) { let was = self.p[i as usize].cell; if was == cell { return; } self.cells[was as usize].people.retain(|x| *x != i); self.cells[cell as usize].people.push(i); self.p[i as usize].cell = cell; }
    /// Where somebody eats: where they go to eat, there is their fire; if they don't, then where the one eats whom they go after; and if that isn't enough, wherever else they bring something.
    pub fn meals(&self, i: u32, life: &[Deed]) -> Vec<u32> {
        let mut v = Vec::with_capacity(3); for d in life { if d.verb == Verb::Move && d.to == Spot::Body(i) { if let Spot::Heap(h) = d.from { if h != NEW && !v.contains(&h) && v.len() < 3 { v.push(h); } } } }
        if v.is_empty() { if let Some(Spot::Heap(h)) = self.whom(i, life).and_then(|b| self.fire_by(b, 5)) { v.push(h); } }
        for d in life { if v.len() >= 3 { break; } if let (Verb::Move, Spot::Heap(h)) = (d.verb, d.to) { if h != NEW && !v.contains(&h) { v.push(h); } } } v
    }
    pub fn fire(&self, i: u32) -> Option<Spot> { self.fire_by(i, 6) }
    fn fire_by(&self, i: u32, deep: usize) -> Option<Spot> {
        let life = &self.p[i as usize].life; if let Some(d) = life.iter().find(|d| d.verb == Verb::Move && d.to == Spot::Body(i) && matches!(d.from, Spot::Heap(h) if h != NEW)) { return Some(d.from); }
        if deep > 0 { let g = self.p[i as usize].guide; if g != NOBODY && self.p[g as usize].on { if let Some(f) = self.fire_by(g, deep - 1) { return Some(f); } } } life.iter().find(|d| d.verb == Verb::Move && matches!(d.to, Spot::Heap(h) if h != NEW)).map(|d| d.to)
    }
    /// Whom somebody goes after with this life: whoever it says; else, as long as the body grows and has no fire of its own, whoever it clings to now.
    fn whom(&self, i: u32, life: &[Deed]) -> Option<u32> {
        let m = self.month as usize % 12; let p = &self.p[i as usize]; let b = life.iter().find_map(|d| match d.to { Spot::Body(b) if d.verb == Verb::Go && b != i && self.p[b as usize].on && d.at(m) && (d.when.see == See::Lies || self.now(i, d)) => Some(b), _ => None });
        b.or(if self.clings(i, life) && p.guide != NOBODY && self.p[p.guide as usize].on { Some(p.guide) } else { None })
    }
    fn clings(&self, i: u32, life: &[Deed]) -> bool { !self.p[i as usize].acts || self.age(i) < GROWN && !life.iter().any(|d| d.verb == Verb::Move && matches!(d.from, Spot::Heap(_)) && d.to == Spot::Body(i)) }
    fn new_heap(&mut self, i: u32, cell: u16) -> u32 {
        let hull = self.made[self.p[i as usize].hands[2] as usize].stuff; let h = Heap { cell, much: 0.0, rots: 0.3, first: i, hull, who: vec![], was: vec![], on: true, idle: 0, ready: vec![], fires: 0.0, mouths: 0.0, small: 0.0 };
        let id = match self.gone_heaps.pop() { Some(k) => { self.heaps[k as usize] = h; k } None => { self.heaps.push(h); self.heaps.len() as u32 - 1 } }; self.cells[cell as usize].heaps.push(id); id
    }
    fn new_field(&mut self, i: u32, cell: u16, kind: u8, ha: f32) -> u32 {
        let c = &mut self.cells[cell as usize]; let ha = (ha * (1.0 + 2.0 * self.l.unit())).min(c.level - c.used).max(0.0); c.used += ha;
        let f = Field { cell, kind, ha, rich: c.rest, bred: self.p[i as usize].bred[kind as usize - SOWN.start], sown: 0.0, stands: 0.0, grew: 0.0, who: vec![], was: vec![], idle: 0, on: true, first: i, ready: vec![] };
        let id = match self.gone_fields.pop() { Some(k) => { self.fields[k as usize] = f; k } None => { self.fields.push(f); self.fields.len() as u32 - 1 } }; self.cells[cell as usize].fields.push(id); id
    }
    pub fn where_is(&self, s: Spot) -> u16 { match s { Spot::Heap(h) if h < THERE => self.heaps[h as usize].cell, Spot::Field(f) if f < THERE => self.fields[f as usize].cell, Spot::Wild(c) | Spot::Place(c) => c, Spot::Body(b) => self.p[b as usize].cell, _ => u16::MAX } }

    // ---- what one can see of how things stand, and of somebody ----
    /// Months of food that lie there for all who eat there.
    pub fn lies(&self, s: Spot) -> f32 { match s { Spot::Heap(h) if h < THERE => { let x = &self.heaps[h as usize]; x.much / (NEED * x.mouths.max(1.0)) } _ => 0.0 } }
    /// Do things stand so that i does this now?
    pub fn now(&self, i: u32, d: &Deed) -> bool {
        let seen = match d.when.see { See::Hungry => self.p[i as usize].hungry, See::Lies => { let s = [d.from, d.to].into_iter().find(|s| matches!(s, Spot::Heap(_))).or_else(|| self.fire(i)); s.map_or(0.0, |s| self.lies(s)) }
            See::People => { let c = [self.where_is(d.from), self.where_is(d.to)].into_iter().find(|c| *c != u16::MAX).unwrap_or(self.p[i as usize].cell); self.cells[c as usize].people.len() as f32 } See::Asked(t) => self.doers.get(&t).map_or(0.0, |v| v.len() as f32), _ => return true }; d.when.holds(seen)
    }
    /// Is q somebody against whom i does this, there?
    pub fn against(&self, i: u32, c: &If, q: u32, at: Spot) -> bool {
        let at = match at { Spot::Heap(_) | Spot::Field(_) => Some(at), _ => self.fire(i) };
        let seen = match c.see { See::Close => self.dear(i, q), See::PutIn => at.map_or(0.0, |s| self.put_in(q, s)), See::Here => { let c = at.map_or(self.p[i as usize].cell, |s| self.where_is(s)); (self.p[q as usize].cell == c) as u8 as f32 } See::Asked(t) => self.doers.get(&t).is_some_and(|v| v.contains(&q)) as u8 as f32, _ => return true }; c.holds(seen)
    }
    /// How much somebody put in there for each part they took, this year and last.
    pub fn put_in(&self, q: u32, s: Spot) -> f32 { let (a, b) = match s { Spot::Heap(h) if h < THERE => { let x = &self.heaps[h as usize]; (of(&x.who, q), of(&x.was, q)) } Spot::Field(f) if f < THERE => { let x = &self.fields[f as usize]; (of(&x.who, q), of(&x.was, q)) } _ => return 0.0 }; (a.0 + b.0) / (a.1 + b.1).max(1.0) }

    pub fn year(&mut self) { for _ in 0..12 { self.month_goes(); } }
    pub fn month_goes(&mut self) {
        let m = self.month as usize % 12; if m == 0 { self.new_year(); } self.get_ready(); self.goes(m); self.think_now(); self.get_ready(); self.live_month(m); self.month += 1; self.learns(); if self.month % 12 == 0 { self.year_ends(); }
    }
    /// Who lives where, who goes after whom, who eats where, who stands ready where, who asks and does what: as everybody can see.
    pub fn get_ready(&mut self) {
        for k in std::mem::take(&mut self.worked_at) { self.at_work[k as usize] = 0.0; } for i in 0..self.p.len() as u32 { self.does(i, 1.0); }
        for c in std::mem::take(&mut self.busy) { let c = &mut self.cells[c as usize]; c.ready.clear(); c.acts = 0; c.sexes = [0.0; 2]; } for h in &mut self.heaps { h.ready.clear(); h.fires = 0.0; h.mouths = 0.0; h.small = 0.0; } for f in &mut self.fields { f.ready.clear(); } self.says.clear(); self.doers.clear(); for p in &mut self.p { p.follow = 0.0; }
        self.who_after(); self.milk_flows();
        for i in 0..self.p.len() as u32 { let p = &self.p[i as usize]; if !p.on { continue; } let (size, acts, guide, looks) = (p.size, p.acts, p.guide, care(p.size)); let mouth = self.mouth(i);
            if guide != NOBODY { self.p[guide as usize].follow += looks; } if let Some(Spot::Heap(h)) = self.fire(i) { let x = &mut self.heaps[h as usize]; x.mouths += mouth; if acts { x.fires += size * size; } x.small += looks; }
            let p = &self.p[i as usize]; if !p.acts { continue; } let (cell, woman) = (p.cell, p.woman); self.busy.push(cell); self.cells[cell as usize].acts += 1; if self.age(i) >= GROWN { self.cells[cell as usize].sexes[woman as usize] += 1.0; } let p = &self.p[i as usize];
            for d in &p.life { if d.verb == Verb::Say { if !self.told[d.told as usize].gone { self.says.push(d.told); } } else if d.told != 0 { let v = self.doers.entry(d.told).or_default(); if !v.contains(&i) { v.push(i); } } } }
        let m = self.month as usize % 12; let mut stands: Vec<(Spot, (u32, If, f32))> = vec![]; for i in 0..self.p.len() as u32 { let p = &self.p[i as usize]; if !p.on || !p.acts { continue; } for d in &p.life { if d.verb == Verb::Press && d.from != Spot::None && d.at(m) && self.now(i, d) { let t = there(&p.life, d.from, p.cell, self.where_is(d.from)); if t > 0.0 { stands.push((d.from, (i, d.whom, t))); } } } }
        for (s, r) in stands { match s { Spot::Heap(h) => self.heaps[h as usize].ready.push(r), Spot::Field(f) => self.fields[f as usize].ready.push(r), Spot::Place(c) => { self.busy.push(c); self.cells[c as usize].ready.push(r); } _ => {} } }
    }
    /// Who goes after whom. A body that clings goes after whoever is close and larger than itself, a sucking one rather to who gives milk. Nobody goes after somebody who goes after them.
    fn who_after(&mut self) {
        let n = self.p.len(); for i in 0..n as u32 { let p = &self.p[i as usize]; if !p.on { continue; } let m = self.month as usize % 12;
            let says = p.life.iter().find_map(|d| match d.to { Spot::Body(b) if d.verb == Verb::Go && b != i && self.p[b as usize].on && d.at(m) && (d.when.see == See::Lies || self.now(i, d)) => Some(b), _ => None });
            let to = says.or_else(|| if !self.clings(i, &p.life) { None } else { p.dear.iter().filter(|d| { let q = &self.p[d.0 as usize]; q.on && q.acts && q.size > p.size }).max_by(|a, b| { let g = |d: &(u32, f32)| { let q = &self.p[d.0 as usize]; d.1 * q.size * if !p.acts && q.woman && milk(self.month - q.bore) > 0.0 { 2.0 } else { 1.0 } }; g(a).total_cmp(&g(b)) }).map(|d| d.0) }); self.p[i as usize].guide = to.unwrap_or(NOBODY); }
        for i in 0..n as u32 { if !self.p[i as usize].on { continue; } let mut at = self.p[i as usize].guide; for _ in 0..8 { if at == NOBODY || at == i { break; } at = self.p[at as usize].guide; } if at != NOBODY { self.p[i as usize].guide = NOBODY; } }
        for i in 0..n as u32 { let p = &self.p[i as usize]; if !p.on || p.guide == NOBODY { continue; } let (mut top, mut deep) = (p.guide, 0); while self.p[top as usize].guide != NOBODY && deep < 9 { top = self.p[top as usize].guide; deep += 1; } let to = self.p[top as usize].cell; if to != p.cell { let g = p.guide; self.p[i as usize].guide = NOBODY; let old = self.fire(i); let new = self.fire(g); self.p[i as usize].guide = g; self.along(i, to, old, new); } }
    }
    /// Milk flows for whoever sucks: small ones who don't do anything yet and go after a woman whose body makes it.
    fn milk_flows(&mut self) {
        for p in &mut self.p { p.gets = 0.0; p.gives = 0.0; } let mut wants: Vec<(u32, u32, f32)> = vec![]; for (i, p) in self.p.iter().enumerate() { if p.on && !p.acts && p.guide != NOBODY { let q = &self.p[p.guide as usize]; if q.woman && milk(self.month - q.bore) > 0.0 { wants.push((p.guide, i as u32, needs(p.size) * milk(self.month - p.born))); } } }
        for (g, i, much) in &wants { let all: f32 = wants.iter().filter(|x| x.0 == *g).map(|x| x.2).sum(); let q = &self.p[*g as usize]; let part = much * (MILK.0 * (1.0 - q.hungry).max(0.0) / all.max(1e-6)).min(1.0); self.p[*i as usize].gets = part; self.p[*g as usize].gives += part; }
    }
    /// Those whose life has it that they go somewhere else now, or who are drawn there, go, and live there as they did here. Who goes after somebody goes where that one goes.
    fn goes(&mut self, m: usize) {
        for i in 0..self.p.len() as u32 { let p = &self.p[i as usize]; if !p.on || !p.acts || p.guide != NOBODY { continue; } let from = p.cell; let mut l = self.l.clone(); let to = self.where_to(&mut l, i, m).unwrap_or(from);
            if to != from { let life = as_mine(self, &mut l, i, i, &self.p[i as usize].life, from, to); self.lives(i, life, to, None); } self.l = l; }
        self.get_ready();
    }

    // ---- thinking and learning ----
    /// Whoever has lived a year, or had a worse month than expected, thinks their life over. Who was trying something and has a bad month stops it first.
    fn think_now(&mut self) { for i in 0..self.p.len() as u32 { let p = &mut self.p[i as usize]; if !p.on || !p.acts { continue; } if p.upset && !p.tries.is_empty() { let t = std::mem::take(&mut p.tries); p.life.retain(|d| !t.contains(d)); self.count.stops += 1.0; } let p = &self.p[i as usize]; if p.upset || self.month >= p.thinks { self.thinks(i); } } }
    /// What one lived stands against how one had gone through it: the difference is what one learns. Only where everything in it had been seen before; else there was nothing to be surprised about.
    fn ends(&mut self, i: u32) {
        let p = &mut self.p[i as usize]; let n = p.now.months; if n < 1.0 { return; } let mut x = p.now; p.now.months = 0.0; let c = &mut self.count; c.hoped += p.hopes as f64; c.came += (x.felt / n * 12.0) as f64; c.hoped_n += 1.0; if !p.goes.known { return; }
        x.felt = (x.felt - p.goes.months.iter().take(n as usize).sum::<f32>()) / n * 12.0; p.head.learn_of(x.id, &x.x, x.felt, n / 12.0); p.last = x;
    }
    fn begins(&mut self, i: u32) { let (life, cell) = (self.p[i as usize].life.clone(), self.p[i as usize].cell); let g = self.goes_through(i, cell, &life, &Supposes::new(&self.p[i as usize].knows), &mut Seen::default()); let fire = self.meals(i, &life).first().map(|h| Spot::Heap(*h)); let near = self.near(i, cell, fire, None); let x = year(&self.as_life(i, cell, &life), &self.sees(i, cell, &life), &self.around(&near, i, cell, fire, &life)); self.sets_out(i, x, g, 0.0); }
    fn sets_out(&mut self, i: u32, x: Year, goes: Goes, more: f32) { self.lessons += 1; let (id, month) = (self.lessons, self.month); let p = &mut self.p[i as usize]; p.now = Lesson { id, x, felt: 0.0, months: 0.0 }; p.goes = goes; p.since = month; p.hopes = goes.year + more; }
    /// How glad one is of those who go along with what one said.
    pub fn liked(&self, i: u32, life: &[Deed]) -> f32 { self.p[i as usize].heart[2] * life.iter().filter(|d| d.verb == Verb::Say).filter_map(|d| self.doers.get(&d.told)).map(|v| v.len() as f32).sum::<f32>() }
    /// Somebody, as far as others can see them, with this life in this place, eating there.
    fn as_seen(&self, o: u32, life: Vec<Deed>, cell: u16, fire: Option<Spot>) -> One { let p = &self.p[o as usize]; let at = fire.map_or(cell, |f| if matches!(f, Spot::Heap(h) if h >= THERE) { cell } else { self.where_is(f) }); One { i: o, life, cell, fire, mouth: self.mouth(o), whole: self.whole(o), milk: p.gets, acts: p.acts, size: p.size, able: [self.able(o, 0), self.able(o, 1)], after: p.guide, way: apart(at, cell) / WALKS, hungry: p.hungry } }
    /// Those who go after somebody, with them wherever they go.
    fn after(&self, l: &mut Luck, o: u32, cell: u16, fire: Option<Spot>, v: &mut Vec<One>) { let was = self.p[o as usize].cell; let old = self.fire(o); for k in self.going_after(o) { if v.iter().any(|x| x.i == k) { continue; } let q = &self.p[k as usize]; let same = was == cell && old == fire; let life = if !q.acts { vec![] } else if same { q.life.clone() } else { self.along_life(l, k, &q.life, was, cell, old, fire) }; let at = if same { self.fire(k) } else { fire }; v.push(self.as_seen(k, life, cell, at)); self.after(l, k, cell, at, v); } }
    /// The others who have to do with a fire: who eats there, brings something or takes something.
    fn at_fire(&self, i: u32, h: u32) -> Vec<One> {
        let at = self.heaps[h as usize].cell; let s = SIDE as i32; let (x, y) = (at as i32 % s, at as i32 / s); let f = Spot::Heap(h); let mut v = vec![];
        for y in (y - KNOWS).max(0)..=(y + KNOWS).min(s - 1) { for x in (x - KNOWS).max(0)..=(x + KNOWS).min(s - 1) { for &o in &self.cells[(x + y * s) as usize].people { if o == i { continue; } let p = &self.p[o as usize]; let fire = self.fire(o); if fire != Some(f) && !p.life.iter().any(|d| d.from == f || d.to == f) { continue; } v.push(self.as_seen(o, p.life.clone(), p.cell, fire)); } } } v
    }
    /// What everybody in it would go through at these heaps.
    fn through(&self, i: u32, all: &[&One], moved: &[One], heaps: &[Spot], cell: u16, s: &Supposes) -> Through {
        let fires: Vec<Fire> = heaps.iter().map(|f| match f { Spot::Heap(h) if *h < THERE => { let x = &self.heaps[*h as usize]; Fire { at: *f, lies: x.much, rots: x.rots } } _ => Fire { at: *f, lies: 0.0, rots: self.fire(i).map_or(0.3, |s| if let Spot::Heap(h) = s { self.heaps[h as usize].rots } else { 0.3 }) } }).collect();
        let mut plots: Vec<Plot> = vec![]; for (o, d) in all.iter().copied().chain(moved).flat_map(|o| o.life.iter().map(move |d| (o, d))) { let cell = if o.i == i { o.cell } else { cell }; for f in [d.from, d.to] { let Spot::Field(x) = f else { continue }; if plots.iter().any(|q| q.f == f) { continue; } plots.push(if x >= THERE { Plot { f, at: cell, what: d.what, stands: 0.0, sown: 0.0 } } else { let x = &self.fields[x as usize]; Plot { f, at: x.cell, what: x.kind, stands: x.stands, sown: x.sown } }); } }
        let first = all[0].i; relive(all, moved, &fires, self.month, s, &plots, |at, from| (1.0 - 2.0 * roams(at, from) / WALKS / 8.0).max(0.0), apart, stretch_of, |at, what, m| self.load(first, at, what, m), |i, d| self.now(i, d))
    }
    /// The coming year with this life, in this place, as far as i has seen or heard what comes of it, and how it would feel: with those in it who have to do with the same heaps, and with everybody one is close to.
    fn goes_through(&self, i: u32, cell: u16, life: &[Deed], s: &Supposes, seen: &mut Seen) -> Goes {
        let mut l = Luck(mix(self.month as u64, 0x60E5, i as u64));
        // whoever goes after somebody lives where that one lives
        let whom = self.whom(i, life); let there; let (cell, life) = match whom { Some(b) if self.p[b as usize].cell != cell => { let to = self.p[b as usize].cell; there = self.along_life(&mut l, i, life, cell, to, None, self.fire(b)); (to, &there[..]) } _ => (cell, life) };
        // where one would eat (a heap that doesn't exist yet is one of its own), and every other heap that this life touches, also by feeding somebody who eats there
        let fire = life.iter().find(|d| matches!(d.from, Spot::Heap(_)) && d.to == Spot::Body(i)).map(|d| d.from).or_else(|| whom.and_then(|b| self.fire(b))).or_else(|| life.iter().find(|d| matches!(d.to, Spot::Heap(_))).map(|d| d.to)); let mut heaps: Vec<Spot> = fire.into_iter().collect();
        for x in life.iter().filter(|d| d.verb == Verb::Move).flat_map(|d| [d.from, d.to]) { let h = match x { Spot::Heap(_) => Some(x), Spot::Body(b) if b != i => self.fire(b), _ => None }; if let Some(h) = h { if !heaps.contains(&h) { heaps.push(h); } } }
        for h in &heaps { if let Spot::Heap(h) = h { if *h != NEW && !seen.fires.iter().any(|f| f.0 == *h) { seen.fires.push((*h, self.at_fire(i, *h))); } } }
        let mut own = vec![self.as_seen(i, life.to_vec(), cell, fire)]; self.after(&mut l, i, cell, fire, &mut own); let mut all: Vec<&One> = own.iter().collect(); for h in &heaps { if let Spot::Heap(h) = h { if let Some(f) = seen.fires.iter().find(|f| f.0 == *h) { for o in &f.1 { if !all.iter().any(|a| a.i == o.i) { all.push(o); } } } } }
        // if one would go somewhere else: how one would live there
        let mut moved = vec![]; let mut there_alone = 0.0; if let Some(d) = life.iter().find(|d| d.verb == Verb::Go && !d.after() && d.to != Spot::Place(cell)).filter(|_| whom.is_none()) { let to = match d.to { Spot::Place(c) => c, _ if self.way.pull > 0.0 && cell == self.p[i as usize].cell => self.drawn(&mut l, i, self.month as usize % 12, true).map_or(cell, |x| x.0), _ => self.nearby(&mut l, cell, KNOWS) }; if to != cell { let mut v = as_mine(self, &mut l, i, i, life, cell, to); for d in &mut v { for s in [&mut d.from, &mut d.to] { if *s == Spot::Heap(NEW) { *s = Spot::Heap(THERE); } if *s == Spot::Field(NEW) { *s = Spot::Field(THERE); } } }
            let fire = v.iter().any(|d| d.from == Spot::Heap(THERE) || d.to == Spot::Heap(THERE)).then_some(Spot::Heap(THERE)); heaps.extend(fire); moved.push(self.as_seen(i, v, to, fire)); self.after(&mut l, i, to, fire, &mut moved); there_alone = self.alone_at(i, to); } }
        let t = self.through(i, &all, &moved, &heaps, cell, s); let in_it: Vec<u32> = all.iter().filter(|o| o.fire.is_some_and(|f| heaps.contains(&f))).map(|o| o.i).collect();
        // whoever is close: at a fire this life touches, or at one that goes as it goes without me, or too far away to be seen
        let mut with = [0.0f32; 24]; for d in &self.p[i as usize].dear { let q = &self.p[d.0 as usize]; if !q.on { continue; } let close = self.close(i, d.0); let there = |t: &Through| t.hungry.iter().find(|x| x.0 == d.0).map(|x| x.1);
            let at = self.fire(d.0); let goes = in_it.contains(&d.0).then(|| there(&t)).flatten().or_else(|| { let Some(Spot::Heap(h)) = at else { return None }; if apart(self.heaps[h as usize].cell, self.p[i as usize].cell) > KNOWS as f32 + 0.5 { return None; }
                if !seen.goes.iter().any(|g| g.0 == h) { if !seen.fires.iter().any(|f| f.0 == h) { seen.fires.push((h, self.at_fire(i, h))); } let v = &seen.fires.iter().find(|f| f.0 == h).unwrap().1; let v: Vec<&One> = v.iter().collect(); let t = if v.is_empty() { None } else { Some(self.through(i, &v, &[], &[Spot::Heap(h)], cell, s)) }; seen.goes.push((h, t)); } seen.goes.iter().find(|g| g.0 == h).unwrap().1.as_ref().and_then(there) }).unwrap_or([q.hungry; 24]);
            for (w, h) in with.iter_mut().zip(goes) { *w += close * hurts(h, q.size); } }
        let (fresh, alone, liked) = (self.fresh(i), self.alone_at(i, cell), self.liked(i, life)); let mut out = Goes { months: [0.0; 12], year: 0.0, known: t.known }; for m in 0..24 { let f = a_month(t.hungry[0].1[m], self.p[i as usize].size, t.hours[m], fresh, if (m as i32) < t.gone { alone } else { there_alone }, with[m], liked); if m < 12 { out.months[m] = f; } out.year += 0.5 * f; } out
    }
    /// After a year what came of it is known first. After a bad month one thinks with what one knew before; the year goes on, unless one changes one's life now.
    fn thinks(&mut self, i: u32) {
        let over = self.month >= self.p[i as usize].thinks; if over { self.ends(i); self.p[i as usize].tries.clear(); } self.count.thinks += 1.0; let mut head = std::mem::take(&mut self.p[i as usize].head); head.settle(); let mut l = self.l.clone(); let p = &self.p[i as usize]; let (cell, life) = (p.cell, p.life.clone());
        let mut seen: Vec<((u16, Option<Spot>), crate::see::Near)> = vec![]; let born = p.heart[4]; let since = (self.month - p.thought) as f32 / 12.0; let mine = if self.way.thinks { let k = born * since.clamp(0.0, 1.0); k as usize + l.chance(k.fract()) as usize } else { 0 }; let w = &*self; let mut as_year = |cell: u16, life: &[Deed]| -> Year { let fire = w.meals(i, life).first().map(|h| Spot::Heap(*h)); let k = match seen.iter().position(|s| s.0 == (cell, fire)) { Some(k) => k, None => { seen.push(((cell, fire), w.near(i, cell, fire, None))); seen.len() - 1 } }; year(&w.as_life(i, cell, life), &w.sees(i, cell, life), &w.around(&seen[k].1, i, cell, fire, life)) };
        // how the year would go, and how much better or worse such years turned out than one had gone through them
        let s = Supposes::new(&w.p[i as usize].knows); let mut others = Seen::default(); let mut value = |cell: u16, life: &[Deed]| { let g = w.goes_through(i, cell, life, &s, &mut others); let x = as_year(cell, life); let more = head.say(&x); (g, more, x) };
        let mut best = value(cell, &life); let stay = best.0.year + best.1; let (at, _) = think(w, &mut l, i, cell, &p.was, mine, w.way.tells, stay, |x| { let v = value(x.cell, &x.life); v.0.year + v.1 }); let at = at.filter(|x| x.life != life || x.cell != cell); if let Some(x) = &at { best = value(x.cell, &x.life); }
        // once a year, perhaps, something new, small
        let mut new = None; if over && w.way.thinks && l.chance((p.heart[3] * (-p.burnt).exp()).min(1.0)) { let from = at.as_ref().map_or(&life, |x| &x.life); if at.as_ref().is_none_or(|x| x.cell == cell && x.ask.is_none()) { new = small(w, &mut l, i, cell, &p.was, w.way.tells).filter(|n| from.len() + n.0.len() <= DEEDS); } }
        self.l = l; let p = &mut self.p[i as usize]; p.head = head; p.upset = false; p.thought = self.month; if at.is_none() && new.is_none() && !over { return; } if !over { self.ends(i); } self.p[i as usize].thinks = self.month + 12;
        if at.is_some() { self.count.changes += 1.0; self.p[i as usize].was = life.clone(); } let (mut life, cell, mut ask) = at.map_or((life, cell, None), |x| (x.life, x.cell, x.ask)); let n = new.as_ref().map_or(0, |n| n.0.len()); if let Some((deeds, a)) = new { self.count.tries += 1.0; life.splice(0..0, deeds); ask = ask.or(a); }
        self.lives(i, life, cell, ask); let p = &mut self.p[i as usize]; p.tries = p.life[..n.min(p.life.len())].to_vec(); self.sets_out(i, best.2, best.0, best.1);
    }
    /// A month is over: everybody has felt it, meets somebody and hears how the last year went for them. What one thinks of how the other lives shows in one's face.
    fn learns(&mut self) {
        let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on && self.p[*i as usize].acts).collect(); let mut l = self.l.clone(); let mut faces = vec![0.0f32; self.p.len()];
        if self.way.others { for &i in &who { let cell = self.p[i as usize].cell; let far = if l.chance(AFAR) { KNOWS } else { 0 }; let Some(o) = self.somebody(&mut l, i, cell, far) else { continue }; let at = self.p[o as usize].cell;
            if at == cell && !self.p[i as usize].head.is_empty() { let p = &self.p[i as usize]; let fire = self.fire(i); let seen = |only| { let near = self.near(i, cell, fire, only); let mut x = p.now.x; x[LIFE + SEES + 1..].copy_from_slice(&self.around(&near, i, cell, fire, &p.life)); p.head.say(&x) }; faces[o as usize] += (seen(Some(o)) - seen(None)) / 12.0; }
            let x = self.p[o as usize].last; if x.id > 0 { self.hears(i, x); } let theirs = std::mem::take(&mut self.p[o as usize].knows); self.p[i as usize].knows.hears(&theirs); self.p[o as usize].knows = theirs; } }
        self.l = l; for i in who { let p = &mut self.p[i as usize]; p.feels += p.heart[1] * faces[i as usize]; p.now.felt += p.feels; p.now.months += 1.0; p.felt = 0.9 * p.felt + 0.1 * p.feels; let t = p.now.months as usize; let expects = if p.goes.known && (1..=12).contains(&t) { p.goes.months[t - 1] + (p.hopes - p.goes.year) / 12.0 } else { p.usual }; p.upset = p.feels < expects - UPSET; if p.upset && !p.tries.is_empty() { p.burnt += (expects - p.feels) / 12.0; } p.usual = 0.9 * p.usual + 0.1 * p.feels; let f = p.feels; self.count.felt += f as f64; self.count.felt_n += 1.0; }
    }
    pub fn hears(&mut self, i: u32, x: Lesson) { let h = &mut self.p[i as usize].head; if !h.knows(x.id) { h.learn_of(x.id, &x.x, x.felt, x.months / 12.0); } }
    /// Large enough now to do something: begins with what the one does whom it goes after, as small as it is, with the same things and at the same spots, and goes on going after them. The rest comes with living.
    pub fn starts(&mut self, k: u32) {
        let g = self.p[k as usize].guide; self.p[k as usize].acts = true; self.p[k as usize].thought = self.month; self.p[k as usize].thinks = self.month + 1; if g == NOBODY || !self.p[g as usize].on { return; } let q = &self.p[g as usize]; let me = [Spot::Body(g), Spot::Body(k)];
        let mut life = vec![Deed::new(Verb::Go, 0, Spot::None, Spot::Body(g), 0, 12, 1.0)]; life.extend(q.life.iter().filter(|d| (d.verb != Verb::Say && !d.after()) && !me.contains(&d.to) && !matches!(d.when.see, See::Asked(_)) && !matches!(d.whom.see, See::Asked(_))).map(|d| Deed { told: 0, ..*d })); life.truncate(DEEDS); let mut l = self.l.clone(); slips(&mut l, &mut life); self.l = l;
        let (hands, bred) = (self.p[g as usize].hands, self.p[g as usize].bred); let p = &mut self.p[k as usize]; p.hands = hands; p.bred = bred; p.was = life.clone(); let cell = p.cell; self.lives(k, life, cell, None);
    }
    pub fn dies(&mut self, i: u32, of: usize) {
        if !self.p[i as usize].on { return; } self.count.died[of] += 1.0; let cell = self.p[i as usize].cell; if self.p[i as usize].acts { let p = &mut self.p[i as usize]; p.now.felt += p.feels; p.now.months += 1.0; self.ends(i); let x = self.p[i as usize].last; if self.way.others && x.id == self.p[i as usize].now.id { for o in self.cells[cell as usize].people.clone() { if o != i && self.p[o as usize].acts { self.hears(o, x); } } } }
        self.p[i as usize].on = false; self.cells[cell as usize].people.retain(|x| *x != i); let p = &mut self.p[i as usize]; p.life = vec![]; p.was = vec![]; p.dear = vec![]; p.tries = vec![]; p.head = Years::default(); p.knows = Knows::default();
    }

    pub fn year_ends(&mut self) {
        for h in 0..self.heaps.len() { if !self.heaps[h].on { continue; } let used = self.heaps[h].who.iter().any(|w| w.1 + w.2 > 0.0); let x = &mut self.heaps[h]; x.was = std::mem::take(&mut x.who); x.idle = if used { 0 } else { x.idle + 1 };
            if x.idle > 2 { x.on = false; let c = x.cell as usize; self.cells[c].heaps.retain(|k| *k != h as u32); } }
        for f in 0..self.fields.len() { if !self.fields[f].on { continue; } let x = &self.fields[f]; let gives = self.cells[x.cell as usize].c.gives; let used = x.sown > 0.0 || x.grew > 0.0; let x = &mut self.fields[f]; x.rich = (x.rich + gives).min(160.0); x.idle = if used { 0 } else { x.idle + 1 };
            if x.idle > 1 { x.on = false; let (c, ha, rich) = (x.cell as usize, x.ha, x.rich); let c = &mut self.cells[c]; let free = (c.level - c.used).max(0.0); c.rest = (c.rest * free + rich * ha) / (free + ha).max(1e-3); c.used -= ha; c.fields.retain(|k| *k != f as u32); } }
        for c in &mut self.cells { c.rest = (c.rest + c.c.gives).min(160.0); }
        for p in self.p.iter_mut().filter(|p| p.on) { p.hurt *= 0.3; let f = forgets(1.0); for s in &mut p.skill { *s *= f; } p.worked = 0.0; }
        // what is gone can't be done any more, nor asked for, nor remembered as a thing to do
        let (heaps, fields) = (&self.heaps, &self.fields); let on: Vec<bool> = self.p.iter().map(|p| p.on).collect(); let gone = |s: &Spot| match s { Spot::Heap(h) if *h != NEW => !heaps[*h as usize].on, Spot::Field(f) if *f != NEW => !fields[*f as usize].on, Spot::Body(b) => !on[*b as usize], _ => false }; let bad = |d: &Deed| gone(&d.from) || gone(&d.to);
        for p in self.p.iter_mut().filter(|p| p.on) { p.life.retain(|d| !bad(d)); p.was.retain(|d| !bad(d)); p.knows.went.retain(|w| !gone(&w.from)); } for t in &mut self.told { t.gone |= bad(&t.ask) || gone(&t.to) || !on[t.by.min(on.len() as u32 - 1) as usize]; }
        for (h, x) in self.heaps.iter().enumerate() { if !x.on && !self.gone_heaps.contains(&(h as u32)) { self.gone_heaps.push(h as u32); } } for (f, x) in self.fields.iter().enumerate() { if !x.on && !self.gone_fields.contains(&(f as u32)) { self.gone_fields.push(f as u32); } }
        self.days_shared(); self.tries_things();
    }
    /// The harvest is over: what was left is gone.
    pub fn field_year(&mut self, f: usize) { let x = &mut self.fields[f]; x.stands = 0.0; x.was = std::mem::take(&mut x.who); }
    /// One tries some stuff for no reason, also in the fire. And one takes over what is better, from somebody one lives with.
    fn tries_things(&mut self) {
        for i in 0..self.p.len() { if !self.p[i].on || !self.p[i].acts { continue; } let cell = self.p[i].cell as usize;
            let (raw, hot) = if self.l.chance(self.p[i].heart[3].min(1.0)) { self.lying(cell as u16) } else { (vec![], 0.0) }; if !raw.is_empty() { let hull = self.made[self.p[i].hands[2] as usize].stuff; let own: Vec<Stuff> = self.p[i].hands.iter().map(|h| self.made[*h as usize].stuff).collect(); let l = &mut self.l;
                let pick = |l: &mut Luck| if l.chance(0.6) { raw[l.below(raw.len())] } else { own[l.below(3)] }; let a = pick(l); let b = if l.chance(0.5) { Some(pick(l)) } else { None };
                let top = if hull.get(STANDS) > 700.0 { let f = raw.iter().filter(|s| s.get(BURNS) > 3.0).max_by(|x, y| x.get(BURNS).total_cmp(&y.get(BURNS))); f.map_or(100.0, |f| fire(f, 0.1, Some((&hull, 0.1, 0.05)), 20.0)).max(hot) } else { hot };
                let heat = if l.chance(0.3) { 15.0 } else { 60.0 * (top / 60.0).powf(l.unit()) }; let new = if heat < 20.0 && b.is_none() { a } else { self.n.change.become_(&a, b.as_ref().map(|b| (b, 0.3)), earth::stuff::Done { heat, air: l.chance(0.5), wet: 0.0, press: 0.0 }) };
                let m = Made { stuff: new, digs: digs(&new), arm: armed(&new), keeps: self.keeps(&new) }; let id = self.made.len() as u32; let mut good = false; for k in 0..3 { if self.better(&m, self.p[i].hands[k], k) { self.p[i].hands[k] = id; good = true; } } if good { self.made.push(m); } }
            let c = &self.cells[cell].people; let q = c[self.l.below(c.len())] as usize; if self.p[q].acts { for k in 0..3 { let theirs = self.p[q].hands[k]; if theirs != self.p[i].hands[k] && self.better(&self.made[theirs as usize], self.p[i].hands[k], k) { self.p[i].hands[k] = theirs; } } } }
    }
    fn better(&self, m: &Made, than: u32, k: usize) -> bool { let o = &self.made[than as usize]; match k { 0 => m.digs < 0.99 * o.digs, 1 => m.arm > 1.01 * o.arm, _ => m.keeps > o.keeps + 0.005 } }
}
/// Which stretch this deed goes to and what it takes there, for somebody who lives in that one.
fn work(d: &Deed, home: u16) -> Option<(u16, u8)> { match d.from { Spot::Wild(AROUND) => Some((home, d.what | ABOUT)), Spot::Wild(c) => Some((c, d.what)), _ => None } }
/// What part of the day somebody with this life is at that spot.
pub fn there(life: &[Deed], s: Spot, lives: u16, at: u16) -> f32 {
    let mut t = if lives != at { 0.0 } else { match s { Spot::Field(_) => AT_FIELD, _ => AT_HOME } }; for d in life { if d.verb == Verb::Stay && (d.to == s || d.to == Spot::Place(at)) { t += d.much / 24.0; } } t.min(1.0)
}
