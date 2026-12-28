//! Everything there is, how it begins, and how a year goes round.
use crate::{deed::*, given::*, place::*};
use earth::{body::*, flow::*, land, luck::*, stuff::*};

/// Seeds and roots: kinds that come up again where one puts some into the ground.
pub const SOWN: std::ops::Range<usize> = 12..26;
pub const NOBODY: u32 = u32::MAX;
/// What this world goes without, to see what it is good for: telling; taking from where others put something.
#[derive(Clone, Copy)]
pub struct Way { pub tells: bool, pub takes: bool }
/// A stuff somebody made: hours to dig a cubic metre with it, how much it adds to a body, and itself for keeping things in.
#[derive(Clone)]
pub struct Made { pub stuff: Stuff, pub digs: f32, pub arm: f32, pub keeps: f32 }
/// A heap: what somebody will bring, what they will take first (carrying away, and eating where their fire is), and what if they are still hungry then.
pub type Flow = (u32, [f32; 12], [f32; 12], [f32; 12]);
#[derive(Clone)]
pub struct Person {
    pub born: i32, pub from: u32, pub father: u32, pub woman: bool, pub dear: Vec<(u32, f32)>, pub cell: u16, pub life: Vec<Deed>, pub on: bool, pub grown: bool, pub kids: Vec<u32>, pub bore: i32,
    /// closeness, faces, being liked, curiosity: how strongly this one feels them
    pub heart: [f32; 4], pub hungry: f32, pub hurt: f32,
    /// hours of practice: gathering, fields, pressing; and with what: for the ground, in the hand, around things
    pub skill: [f32; 3], pub hands: [u32; 3], pub grows: u32, pub bred: [f32; 14],
    /// did what they said, of so many times; went along with them, of so many asked
    pub kept: (f32, f32), pub went: (f32, f32), pub hears: Vec<u32>,
    pub flow: Vec<Flow>, pub part: Vec<[f32; 12]>, pub worth: f32, pub hopes: f32, pub upset: bool, pub felt: f32, pub feels: f32, pub hours: f32, pub worked: f32, pub ate: f32, pub fights: f32,
}
pub struct World {
    pub n: land::World, pub way: Way, pub cells: Vec<Cell>, pub fields: Vec<Field>, pub heaps: Vec<Heap>, pub p: Vec<Person>, pub told: Vec<Told>, pub made: Vec<Made>, pub l: Luck, pub month: i32, pub off: (f32, f32), pub settling: bool,
    pub count: Count, pub gone_fields: Vec<u32>, pub gone_heaps: Vec<u32>,
}
/// Only for looking at from outside.
#[derive(Clone, Copy, Default, Debug)]
pub struct Count { pub ideas: [f32; 13], pub says: f32, pub heard: f32, pub yes: f32, pub fights: f32, pub away: f32, pub took: f32, pub died: [f32; 4], pub born: f32, pub moved: f32 }

impl World {
    pub fn new(seed: u64, luck: u64, way: Way) -> World {
        let n = land::World::new(seed); let mut l = Luck(mix(seed, 0xF01C, luck));
        // of a few stretches of this land the one where most grows wild (that belongs to the land, not to the people's luck)
        let grows = |ox: f32, oy: f32| -> f32 { let mut s = 0.0; for k in 0..36 { let (x, y) = (ox + (k % 6) as f32 * 2.0, oy + (k / 6) as f32 * 2.0); let c = n.cell(x, y); s += (0..40).map(|i| n.kinds[i].wild * n.lives(i, &c, x, y)).sum::<f32>(); } s };
        let off = (0..12).map(|k| (60.0 * (k % 4) as f32, 60.0 * (k / 4) as f32)).max_by(|a, b| grows(a.0, a.1).total_cmp(&grows(b.0, b.1))).unwrap();
        let cells: Vec<Cell> = (0..SIDE * SIDE).map(|k| {
            let (x, y) = (off.0 + (k % SIDE) as f32, off.1 + (k / SIDE) as f32); let c = n.cell(x, y);
            let mut wild = vec![]; let mut seeds = vec![];
            if stretch_of(k as u16) as usize == k {
                let there: Vec<(usize, f32, [bool; 12], f32, bool)> = (0..40).filter_map(|i| { let k = &n.kinds[i]; let lives: f32 = (0..9).map(|d| { let (x, y) = (x + (d % 3) as f32 - 1.0, y + (d / 3) as f32 - 1.0); n.lives(i, &n.cell(x, y), x, y) }).sum(); if lives < 0.1 { return None; }
                    let open: [bool; 12] = std::array::from_fn(|m| ((m as f32 + 0.5) / 12.0 - k.ripe).rem_euclid(1.0) < k.lasts.max(1.0 / 12.0)); let months = open.iter().filter(|o| **o).count().max(1) as f32; let f = (1.0 - 0.5 * k.food.get(HARMS) / k.food.get(FEEDS)).max(0.0);
                    Some((i, k.wild * lives * f / 1000.0 / months, open, k.hand * f / 1000.0 / (1.0 + grinds(&n, i) * k.hand / 1000.0), lost(&c, &n.kinds[0].rest, &k.food, 800.0) < 0.4)) }).collect();
                seeds = there.iter().map(|t| t.0 as u8).filter(|k| SOWN.contains(&(*k as usize))).collect();
                for t in there.iter().filter(|t| n.kinds[t.0].kg > 0.0) { wild.push(Wild { kind: t.0 as u8, had: t.1, open: t.2, food: n.kinds[t.0].food, curve: vec![[0.0; 24]; 12], last: [0.0; 12], large: true }); }
                for (id, keeps) in [(SOON, false), (KEEPS_WELL, true)] { let of: Vec<_> = there.iter().filter(|t| n.kinds[t.0].kg <= 0.0 && t.4 == keeps).collect(); let Some(most) = of.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { continue };
                    wild.push(Wild { kind: id, had: of.iter().map(|t| t.1 * t.2.iter().filter(|o| **o).count() as f32).sum::<f32>() / 12.0, open: std::array::from_fn(|m| of.iter().any(|t| t.2[m])), food: n.kinds[most.0].food, curve: (0..12).map(|m| curve(&of.iter().filter(|t| t.2[m]).map(|t| (t.1, t.3)).collect::<Vec<_>>())).collect(), last: [0.0; 12], large: false }); } }
            let mut stuffs: Vec<Stuff> = (0..28).filter(|g| (0..9).any(|d| n.lies(*g, x + (d % 3) as f32 * 3.0 - 3.0, y + (d / 3) as f32 * 3.0 - 3.0))).map(|g| n.ground[g].stuff).collect(); stuffs.extend((0..40).filter(|i| n.lives(*i, &c, x, y) > 0.1).map(|i| n.kinds[i].rest));
            Cell { c, wild, level: c.level * 100.0, used: 0.0, rest: 160.0, people: vec![], heaps: vec![], fields: vec![], seen: vec![], at: 0, stuffs, seeds, grown: 0, sexes: [0.0; 2], ready: vec![] }
        }).collect();
        let mut w = World { n, way, cells, fields: vec![], heaps: vec![], p: vec![], told: vec![Told { by: NOBODY, since: 0, ask: Deed::new(Verb::Stay, 0, Spot::None, Spot::None, 0, 0, 0.0), mine: None, yes: vec![], no: vec![], open: false }], made: vec![], l, month: 0, off, settling: false, count: Count::default(), gone_fields: vec![], gone_heaps: vec![] };
        let stick = w.n.kinds[0].rest; let bare = Made { stuff: stick, digs: digs(&stick), arm: 1.0, keeps: w.keeps(&stick) }; w.made.push(bare);
        // a few people who gather what is there and eat it
        let mut good: Vec<usize> = (0..SIDE * SIDE).filter(|k| stretch_of(*k as u16) as usize == *k).collect(); let food = |c: &Cell| c.wild.iter().filter(|w| !w.large).map(|w| (0..12).map(|m| w.an_hour(500.0, m)).sum::<f32>()).sum::<f32>(); good.sort_by(|a, b| food(&w.cells[*b]).total_cmp(&food(&w.cells[*a])));
        for k in 0..40 { let cell = good[k / 4] as u16; let i = w.is_born(NOBODY, NOBODY, cell); let age = 15 * 12 + w.l.below(20 * 12) as i32; w.p[i as usize].born = -age; w.p[i as usize].grown = true; w.p[i as usize].bore = -100; w.p[i as usize].woman = k % 2 == 0; w.p[i as usize].skill[0] = 5000.0;
            let mut life: Vec<Deed> = vec![]; for x in w.cells[cell as usize].wild.iter().filter(|x| !x.large) { life.push(Deed { till: 2.0 * NEED, ..Deed::new(Verb::Move, x.kind, Spot::Wild(cell), Spot::Heap(NEW), 0, 12, 200.0) }); }
            life.push(Deed::new(Verb::Move, 0, Spot::Heap(NEW), Spot::Body(i), 0, 12, 1.0)); w.lives(i, life, cell); }
        // they have lived here for a while: some years in which they find their way, and nobody is born or dies
        w.settling = true; for _ in 0..8 { w.year(); } w.settling = false; w.month = 0; for p in &mut w.p { p.born -= 0; p.hungry = 0.0; p.hurt = 0.0; } w.count = Count::default(); w
    }
    /// How well something keeps what lies in it: the part of seeds that is left after a year.
    pub fn keeps(&self, s: &Stuff) -> f32 { let c = &self.cells[self.cells.len() / 2].c; 1.0 - lost(c, s, &self.n.kinds[20].food, 800.0) }
    pub fn is_born(&mut self, from: u32, father: u32, cell: u16) -> u32 {
        let i = self.p.len() as u32; let l = &mut self.l;
        let heart = if from == NOBODY { let mid = [CLOSE, FACES, LIKED, CURIOUS]; std::array::from_fn(|k| mid[k] * (DIFFER * l.bell()).exp()) } else { let (h, g) = (self.p[from as usize].heart, self.p[father as usize].heart); std::array::from_fn(|k| if l.chance(0.5) { h[k] } else { g[k] } * (SHIFTS * l.bell()).exp()) }; let woman = l.chance(0.5);
        self.p.push(Person { born: self.month, from, father, woman, dear: vec![], cell, life: vec![], on: true, grown: false, kids: vec![], bore: -1000, heart, hungry: 0.0, hurt: 0.0, skill: [300.0, 0.0, 0.0], hands: [0; 3], grows: 0, bred: [0.0; 14], kept: (0.0, 0.0), went: (0.0, 0.0), hears: vec![], flow: vec![], part: vec![], worth: 0.02, hopes: 0.0, upset: true, felt: 0.0, feels: 0.0, hours: 0.0, worked: 0.0, ate: 0.0, fights: 0.0 });
        self.cells[cell as usize].people.push(i); if from != NOBODY { self.p[from as usize].kids.push(i); for (a, b) in [(from, i), (father, i), (from, father)] { self.grows_close(a, b, 1.0, 1.0); self.grows_close(b, a, 1.0, 1.0); } } i
    }
    pub fn age(&self, i: u32) -> i32 { self.month - self.p[i as usize].born }
    /// Of the same mother or father, or one of them the other's.
    pub fn kin(&self, a: u32, b: u32) -> bool { let (x, y) = (&self.p[a as usize], &self.p[b as usize]); a == b || x.from == b || y.from == a || x.father == b || y.father == a || x.from == y.from && x.from != NOBODY || x.father == y.father && x.father != NOBODY }
    /// How close a is to b, 0 to 1.
    pub fn dear(&self, a: u32, b: u32) -> f32 { if a == b { 1.0 } else { self.p[a as usize].dear.iter().find(|d| d.0 == b).map_or(0.0, |d| d.1) } }
    /// So close that one doesn't raise a hand.
    pub fn near(&self, a: u32, b: u32) -> bool { self.dear(a, b) > DEAR }
    fn grows_close(&mut self, a: u32, b: u32, to: f32, by: f32) { let v = &mut self.p[a as usize].dear; match v.iter_mut().find(|d| d.0 == b) { Some(d) => if d.1 < to { d.1 += (to - d.1) * by; }, None => v.push((b, to * by)) } }
    /// A year of days shared, or not.
    fn days_shared(&mut self) {
        let mut fire = vec![Spot::None; self.p.len()]; for i in 0..self.p.len() { let p = &self.p[i]; if !p.on || !p.grown { continue; } let f = self.eats(i as u32).unwrap_or(Spot::Body(i as u32)); fire[i] = f; for k in &p.kids { if self.p[*k as usize].on && !self.p[*k as usize].grown { fire[*k as usize] = f; } } }
        let on: Vec<bool> = self.p.iter().map(|p| p.on).collect(); for p in self.p.iter_mut().filter(|p| p.on) { p.dear.retain_mut(|d| { d.1 *= 1.0 - FADES; on[d.0 as usize] && d.1 > 0.02 }); }
        for c in 0..self.cells.len() { let who = std::mem::take(&mut self.cells[c].people); for &a in &who { for &b in &who { if a != b { let same = fire[a as usize] != Spot::None && fire[a as usize] == fire[b as usize]; self.grows_close(a, b, if same { 1.0 } else { NEXT }, GROWS); } }
                let v = &mut self.p[a as usize].dear; if v.len() > FRIENDS { v.sort_by(|x, y| y.1.total_cmp(&x.1)); v.truncate(FRIENDS); } } self.cells[c].people = who; }
    }
    /// How a month feels for having nobody around, and nobody to love, if one lived there.
    pub fn alone(&self, i: u32, cell: u16) -> f32 {
        let p = &self.p[i as usize]; let c = &self.cells[cell as usize]; let mut around = STRANGER * (c.people.len() as f32 - (p.cell == cell) as u8 as f32); let mut love = if c.sexes[!p.woman as usize] > 0.0 { STRANGER } else { 0.0 };
        for d in &p.dear { let q = &self.p[d.0 as usize]; if !q.on || q.cell != cell && !(cell != p.cell && p.kids.contains(&d.0)) { continue; } around += (1.0 - STRANGER) * d.1 + if q.cell != cell { STRANGER } else { 0.0 }; if q.woman != p.woman && q.grown && !self.kin(i, d.0) { love = love.max(STRANGER + (1.0 - STRANGER) * d.1); } }
        0.5 * ALONE * (1.0 / (1.0 + around.max(0.0)) + 1.0 - love)
    }
    /// How much those who eat from this heap mean to somebody, for each thousand kcal: their own need for it, and how close one is to them and to the children with them.
    pub fn fond(&self, i: u32, h: u32) -> f32 {
        let p = &self.p[i as usize]; let (mut all, mut sum) = (0.0f32, 0.0f32); for &b in &self.heaps[h as usize].eats { if b == i { continue; } let q = &self.p[b as usize]; let mut one = |k: u32, m: f32| { all += m; sum += m * q.worth * (p.heart[1] + p.heart[0].min(2.0) * self.dear(i, k)).min(1.0); }; one(b, 1.0); for k in &q.kids { if self.p[*k as usize].on && !self.p[*k as usize].grown { one(*k, 0.6); } } } if all > 0.0 { sum / all } else { 0.0 }
    }
    /// How much one is moved by what the other feels.
    pub fn close(&self, a: u32, b: u32) -> f32 { self.p[a as usize].heart[0].min(2.0) * self.dear(a, b) }
    /// How many mouths, counted as grown ones, somebody feeds: themselves and the children with them.
    pub fn mouths(&self, i: u32) -> f32 { 1.0 + self.p[i as usize].kids.iter().filter(|k| self.p[**k as usize].on && !self.p[**k as usize].grown).map(|k| 0.3 + 0.6 * self.age(*k) as f32 / GROWN as f32).sum::<f32>() }
    /// How bad a month of hunger is: the hunger itself, and the fear for oneself and for the children.
    pub fn starving(&self, i: u32, hungry: f32) -> f32 { HUNGER * hungry * hungry + if hungry > STARVES.1 { let kids = self.p[i as usize].kids.iter().filter(|k| self.p[**k as usize].on && !self.p[**k as usize].grown).count() as f32; FEAR * STARVES.2 * ((hungry - STARVES.0).max(0.0) + kids * self.p[i as usize].heart[0].min(1.0) * (hungry - STARVES.1)) } else { 0.0 } }
    pub fn small(&self, i: u32) -> f32 { self.p[i as usize].kids.iter().filter(|k| self.p[**k as usize].on && !self.p[**k as usize].grown && self.age(**k) < 8 * 12).count() as f32 }
    pub fn strong(&self, i: u32) -> f32 { let a = self.age(i) as f32 / 12.0; (1.0 - ((a - 45.0) / 45.0).max(0.0)).clamp(0.2, 1.0) * (1.0 / (1.0 + 0.1 * self.p[i as usize].hurt)) }
    pub fn arm(&self, i: u32) -> f32 { self.made[self.p[i as usize].hands[1] as usize].arm * self.strong(i) * practised(self.p[i as usize].skill[2], PRACTICE.0, PRACTICE.1) }
    pub fn skilled(&self, i: u32, k: usize) -> f32 { practised(self.p[i as usize].skill[k], PRACTICE.0, PRACTICE.1) }
    pub fn ripe(&self, kind: usize) -> usize { (self.n.kinds[kind].ripe * 12.0) as usize % 12 }

    /// How many months it can stay where it grew and be brought in bit by bit: roots long, seeds only shortly.
    pub fn stays(&self, kind: usize) -> usize { ((self.n.kinds[kind].lasts * 12.0).round() as usize).clamp(1, 8) }

    /// From now on i lives like this, here. What is new in it begins to exist.
    pub fn lives(&mut self, i: u32, mut life: Vec<Deed>, cell: u16) {
        let was = self.p[i as usize].cell; let mut carried = 0.0;
        if was != cell { self.count.moved += 1.0;
            // what one can carry in a few goes, out of what one ate from, no more than one's part of it
            if let Some(Spot::Heap(h)) = self.eats(i) { if h != NEW && self.heaps[h as usize].cell == was { let x = &mut self.heaps[h as usize]; carried = (x.much / x.fires.max(1.0)).min(170.0); x.much -= carried; } }
            let mut go = vec![i]; go.extend(self.p[i as usize].kids.iter().copied().filter(|k| self.p[*k as usize].on && !self.p[*k as usize].grown));
            for d in self.p[i as usize].dear.clone() { let q = &mut self.p[d.0 as usize]; if d.1 > DEAR && q.on && q.cell == was { q.upset = true; } }
            for g in go { self.cells[was as usize].people.retain(|x| *x != g); self.cells[cell as usize].people.push(g); self.p[g as usize].cell = cell; }
            if self.cells[cell as usize].seen.is_empty() { self.cells[cell as usize].seen = self.cells[was as usize].seen.clone(); }
        }
        let mut heap = None; let mut field: Vec<(u8, u32)> = vec![];
        for d in life.iter_mut() {
            for s in [&mut d.from, &mut d.to] {
                if *s == Spot::Heap(NEW) { let h = *heap.get_or_insert_with(|| self.new_heap(i, cell)); *s = Spot::Heap(h); }
                if *s == Spot::Field(NEW) { let f = match field.iter().find(|f| f.0 == d.what) { Some(f) => f.1, None => { let f = self.new_field(i, cell, d.what, d.much); field.push((d.what, f)); f } }; *s = Spot::Field(f); }
            }
            if let Spot::Wild(_) = d.from { d.much = d.much.min(400.0); } if SOWN.contains(&(d.what as usize)) && matches!(d.to, Spot::Field(_)) { self.p[i as usize].grows |= 1 << (d.what as usize - SOWN.start); }
        }
        if carried > 0.0 { let to = heap.or(match life.iter().find(|d| matches!((d.from, d.to), (Spot::Heap(_), Spot::Body(_)))).map(|d| d.from) { Some(Spot::Heap(h)) => Some(h), _ => None }); if let Some(h) = to { let x = &mut self.heaps[h as usize]; x.much += carried; add(&mut x.who, i, carried, 0.0); } }
        life.truncate(DEEDS + 2); self.p[i as usize].life = life;
    }
    /// Where somebody eats: where they go to eat, there is their fire, and if that isn't enough, wherever else they bring something. Everybody takes what they still need, and if it isn't enough for all, all get the same part.
    pub fn meals(&self, i: u32, life: &[Deed]) -> Vec<u32> {
        let mut v = Vec::with_capacity(3); for first in [true, false] { for d in life { if v.len() >= 3 { return v; } if let (Verb::Move, true, Spot::Heap(h), _) | (Verb::Move, false, _, Spot::Heap(h)) = (d.verb, first, d.from, d.to) { if (!first || d.to == Spot::Body(i)) && !v.contains(&h) { v.push(h); } } } } v
    }
    pub fn eats(&self, i: u32) -> Option<Spot> { self.meals(i, &self.p[i as usize].life).first().map(|h| Spot::Heap(*h)) }
    fn new_heap(&mut self, i: u32, cell: u16) -> u32 {
        let hull = self.made[self.p[i as usize].hands[2] as usize].stuff;
        let h = Heap { cell, much: 0.0, rots: 0.3, first: i, hull, inn: [0.0; 12], out: [0.0; 12], late: [0.0; 12], level: [0.0; 12], who: vec![], was: vec![], on: true, idle: 0, ready: vec![], tries: 0.0, mouths: 0.0, fires: 0.0, worth: 0.0, eats: vec![], who_does: vec![] };
        let id = match self.gone_heaps.pop() { Some(k) => { self.heaps[k as usize] = h; k } None => { self.heaps.push(h); self.heaps.len() as u32 - 1 } }; self.cells[cell as usize].heaps.push(id); id
    }
    fn new_field(&mut self, i: u32, cell: u16, kind: u8, ha: f32) -> u32 {
        let c = &mut self.cells[cell as usize]; let ha = (ha * (1.0 + 2.0 * self.l.unit())).min(c.level - c.used).max(0.0); c.used += ha;
        let f = Field { cell, kind, ha, rich: c.rest, bred: self.p[i as usize].bred[kind as usize - SOWN.start], sown: 0.0, stands: 0.0, who: vec![], was: vec![], idle: 0, on: true, ready: vec![], tries: 0.0, grew: 0.0, first: i, plan: (0.0, 0.0, 0.0), who_does: vec![], grows: 0.0 };
        let id = match self.gone_fields.pop() { Some(k) => { self.fields[k as usize] = f; k } None => { self.fields.push(f); self.fields.len() as u32 - 1 } }; self.cells[cell as usize].fields.push(id); id
    }

    pub fn year(&mut self) {
        for m in 0..12 { self.get_ready(); self.think_now(); self.get_ready(); self.live_month(m); self.month += 1; }
        self.year_ends();
    }
    /// Who is there to press if something is touched, as everybody can see. Gone through twice: how much there is for each out there depends on how many others go.
    pub fn get_ready(&mut self) { self.looks_ahead(); self.looks_ahead(); }
    fn looks_ahead(&mut self) {
        for h in &mut self.heaps { h.ready.clear(); h.mouths = 0.0; h.fires = 0.0; h.worth = 0.0; h.eats.clear(); } for f in &mut self.fields { f.ready.clear(); } for c in &mut self.cells { c.ready.clear(); c.grown = 0; c.sexes = [0.0; 2]; }
        for i in 0..self.p.len() as u32 { let p = &self.p[i as usize]; if !p.on || !p.grown { continue; } let cell = p.cell; self.cells[cell as usize].grown += 1; self.cells[cell as usize].sexes[p.woman as usize] += 1.0; let m = self.mouths(i); let life = p.life.clone(); let worth = p.worth; if let Some(Spot::Heap(h)) = self.eats(i) { let x = &mut self.heaps[h as usize]; x.mouths += m; x.fires += 1.0; x.worth += worth; x.eats.push(i); }
            for d in &life {
                
                if d.verb == Verb::Press && d.when == If::Touched { let there = there(&life, d.from, cell, self.where_is(d.from)); if there > 0.0 { match d.from { Spot::Heap(h) => self.heaps[h as usize].ready.push((i, d.much, there)), Spot::Field(f) => self.fields[f as usize].ready.push((i, d.much, there)), Spot::Place(c) => self.cells[c as usize].ready.push((i, d.much, there)), _ => {} } } }
            } }
        for h in &mut self.heaps { if h.fires > 0.0 { h.worth /= h.fires; } }
        // how everybody lives, everybody can see: what goes into each heap and out of it, how many are out in the wild, and what is sown
        for h in self.heaps.iter_mut() { h.inn = [0.0; 12]; h.out = [0.0; 12]; h.late = [0.0; 12]; h.who_does.clear(); } for f in &mut self.fields { f.plan = (0.0, 0.0, f.sown); f.who_does.clear(); }
        let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on && self.p[*i as usize].grown).collect();
        for &i in &who { for k in 0..self.p[i as usize].life.len() { let d = self.p[i as usize].life[k]; if d.verb != Verb::Move || !self.does(&d) { continue; } match (d.from, d.to) {
            (_, Spot::Field(f)) => { let ha = self.sows(&d); let soon = self.sows_until(&d); let x = &mut self.fields[f as usize]; x.plan.0 += ha; x.plan.2 += soon; add(&mut x.who_does, i, ha, 0.0); }
            (Spot::Field(f), _) => add(&mut self.fields[f as usize].who_does, i, 0.0, d.much), _ => {} } } }
        // whoever would be sent away there gets only what they can take while nobody is there
        for f in 0..self.fields.len() { let x = &self.fields[f]; if !x.on { continue; } let all: f32 = x.who_does.iter().map(|w| w.1).sum::<f32>().max(1e-3); let mut who = std::mem::take(&mut self.fields[f].who_does); for w in &mut who { let put = w.1 / all; w.1 = put; w.2 *= self.let_in(w.0, Spot::Field(f as u32), put / w.2.max(1e-3), NOBODY, None); } self.fields[f].plan.1 = who.iter().map(|w| w.2).sum(); self.fields[f].who_does = who; }
        for f in 0..self.fields.len() { let x = &self.fields[f]; if !x.on { continue; } let c = &self.cells[x.cell as usize]; let ha = x.plan.2.min(x.ha); let g = harvest(&self.n, &c.c, x.kind as usize, x.bred, (x.rich + c.c.gives) * (x.ha / ha.max(0.01)).max(1.0)) * ha; self.fields[f].grows = g; }
        // the coming twelve months, as they will go if everybody goes on like this. `out` is what they would eat if there were enough: whoever eats from the same heap gets the same part of it
        struct Brings { n: usize, k: usize, h: usize, much: [f32; 12], till: f32, wild: Option<(usize, usize, f32)> }
        fn at(flow: &mut Vec<Flow>, h: u32) -> &mut Flow { let k = match flow.iter().position(|f| f.0 == h) { Some(k) => k, None => { flow.push((h, [0.0; 12], [0.0; 12], [0.0; 12])); flow.len() - 1 } }; &mut flow[k] }
        let now = self.month as usize % 12; let cap = DAY * 30.4; let mut all: Vec<Vec<Flow>> = Vec::with_capacity(who.len()); let mut parts: Vec<Vec<[f32; 12]>> = Vec::with_capacity(who.len()); let mut lie: Vec<f32> = self.heaps.iter().map(|h| h.much).collect();
        let mut brings: Vec<Brings> = vec![]; let mut moves: Vec<(usize, Deed, u32)> = vec![]; let mut lacks: Vec<[f32; 12]> = Vec::with_capacity(who.len()); let mut out_there: Vec<Vec<[f32; 12]>> = self.cells.iter().map(|c| vec![[0.0; 12]; c.wild.len()]).collect();
        for (n, &i) in who.iter().enumerate() { let p = &self.p[i as usize]; let mut flow: Vec<Flow> = vec![]; let mut part = vec![[1.0f32; 12]; p.life.len()]; let need = NEED * self.mouths(i); let mut mouth = [0.0f32; 12];
            let mut out = [1.0f32; 12]; for d in &p.life { if d.verb == Verb::Move && matches!(d.from, Spot::Wild(_)) { for m in 0..12 { if d.at(m) { out[m] += d.much; } } } } let free = cap - 30.4 * (ORDER + FIRE * 0.5 + MOUTH);
            for (k, d) in p.life.iter().enumerate() { if d.verb != Verb::Move || !self.does(d) || !matches!(d.to, Spot::Heap(_) | Spot::Body(_)) { continue; } let mut gives = [0.0f32; 12]; let mut wild = None; match d.from {
                Spot::Wild(c) => { let h = d.much * (1.0 - 2.0 * roams(c, p.cell) / WALKS / 8.0).max(0.0) * self.skilled(i, 0); if let Some(x) = self.cells[c as usize].wild.iter().position(|w| w.kind == d.what) { let w = &self.cells[c as usize].wild[x]; wild = Some((c as usize, x, h)); for m in 0..12 { if d.at(m) && w.open[m] { let can = (free / out[m]).min(1.0) * h; let all = w.last[m].max(0.2 * can); gives[m] = can * if w.large { thins(w.had, hunts(&self.n.kinds[w.kind as usize], w.had, 1.0, self.arm(i)), all) } else { w.an_hour(all, m) }; } } } }
                Spot::Field(f) => { let x = &self.fields[f as usize]; let kind = x.kind as usize; let r = self.ripe(kind); let since = (now + 12 - r) % 12; let mut part = d.much / x.plan.1.max(1.0); if !x.ready.is_empty() || !self.cells[x.cell as usize].ready.is_empty() { let put = of(&x.who_does, i).0; part *= self.let_in(i, d.from, put / d.much.max(1e-3), NOBODY, None); } for e in 0..self.stays(kind) { let m = (r + e) % 12; if d.at(m) { gives[m] = part * if e >= since && since < self.stays(kind) { (x.grew / d.lasts.max(1) as f32).min(x.stands * x.plan.1.max(1.0) / (self.stays(kind) - since) as f32) } else { x.grows / d.lasts.max(1) as f32 }; } } }
                _ => continue }; match d.to { Spot::Heap(h) => brings.push(Brings { n, k, h: h as usize, much: gives, till: d.till, wild }), Spot::Body(b) if b == i => for m in 0..12 { if gives[m] <= 0.0 { continue; } let x = ((need - mouth[m]) / gives[m]).clamp(0.0, 1.0); mouth[m] += gives[m] * x; part[k][m] = x; if let Some(w) = wild { out_there[w.0][w.1][m] += w.2 * x; } }, _ => if let Some(w) = wild { for m in 0..12 { if d.at(m) { out_there[w.0][w.1][m] += w.2; } } } } }
            for d in &p.life { if d.verb != Verb::Move || !self.does(d) || d.to == Spot::Body(i) { continue; } if let Spot::Heap(h) = d.from { moves.push((n, Deed { much: d.much * self.will_let(i, h, need), ..*d }, h)); } }
            all.push(flow); parts.push(part); lacks.push(mouth.map(|x| (need - x).max(0.0))); }
        let meals: Vec<Vec<(u32, f32)>> = who.iter().map(|i| self.meals(*i, &self.p[*i as usize].life).into_iter().map(|h| (h, self.will_let(*i, h, NEED * self.mouths(*i)))).collect()).collect(); let mut wants = vec![0.0f32; self.heaps.len()];
        brings.sort_by_key(|b| b.h); let mut group: Vec<(f32, f32, f32)> = vec![];
        for t in 0..12 { let m = (now + t) % 12; let mut s = 0; while s < brings.len() { let h = brings[s].h; let mut e = s; group.clear(); while e < brings.len() && brings[e].h == h { group.push((brings[e].much[m], brings[e].till, 0.0)); e += 1; } fill(lie[h], &mut group);
                for (b, g) in brings[s..e].iter().zip(&group) { parts[b.n][b.k][m] = g.2; let much = g.0 * g.2; if much > 0.0 { lie[h] += much; self.heaps[h].inn[m] += much; at(&mut all[b.n], h as u32).1[m] += much; if let Some(w) = b.wild { out_there[w.0][w.1][m] += w.2 * g.2; } } } s = e; }
            for (n, d, h) in &moves { if !d.at(m) { continue; } let much = match d.to { Spot::Body(_) => d.much * NEED, Spot::Heap(t) => d.much.min((d.till - lie[t as usize]).max(0.0)), _ => d.much }.min(lie[*h as usize]); if much <= 0.0 { continue; } lie[*h as usize] -= much; at(&mut all[*n], *h).2[m] += much; self.heaps[*h as usize].out[m] += much; if let Spot::Heap(t) = d.to { lie[t as usize] += much; at(&mut all[*n], t).1[m] += much; self.heaps[t as usize].inn[m] += much; } }
            for round in 0..3 { wants.fill(0.0); for (v, l) in meals.iter().zip(&lacks) { if let Some((h, lets)) = v.get(round) { wants[*h as usize] += l[m] * lets; } } for (h, w) in wants.iter_mut().enumerate() { *w = if *w > 0.0 { (lie[h] / *w).min(1.0) } else { 0.0 }; }
                for (n, (v, l)) in meals.iter().zip(&mut lacks).enumerate() { let Some((h, lets)) = v.get(round) else { continue }; let want = l[m] * lets; if want <= 0.0 { continue; } let much = want * wants[*h as usize]; l[m] -= much; let h = *h as usize; lie[h] -= much; let f = at(&mut all[n], h as u32); if round == 0 { f.2[m] += want; self.heaps[h].out[m] += want; } else { f.3[m] += want; self.heaps[h].late[m] += want; } } }
            for (h, x) in self.heaps.iter().enumerate() { if x.on { lie[h] = lie[h].max(0.0) * (1.0 - x.rots.clamp(0.0, 0.9999)).powf(1.0 / 12.0); } } }
        for (c, o) in self.cells.iter_mut().zip(out_there) { for (w, o) in c.wild.iter_mut().zip(o) { for m in 0..12 { w.last[m] = 0.5 * (w.last[m] + o[m]); } } }
        for (i, flow) in who.iter().zip(&all) { for f in flow { add(&mut self.heaps[f.0 as usize].who_does, *i, f.1.iter().sum(), f.2.iter().chain(&f.3).sum()); } }
        for ((i, flow), part) in who.into_iter().zip(all).zip(parts) { self.p[i as usize].flow = flow; self.p[i as usize].part = part; }
    }
    /// What part of the time can somebody take there, who has put in `ratio` times what they take? `but` left out, and with `own` there instead (who, on whom, how long).
    pub fn let_in(&self, j: u32, s: Spot, ratio: f32, but: u32, own: Option<(u32, f32, f32)>) -> f32 {
        let (ready, cell) = match s { Spot::Field(f) if f != NEW => (&self.fields[f as usize].ready, self.fields[f as usize].cell), Spot::Heap(h) if h != NEW => (&self.heaps[h as usize].ready, self.heaps[h as usize].cell), _ => return 1.0 };
        ready.iter().chain(&self.cells[cell as usize].ready).filter(|r| r.0 != but).chain(own.iter()).filter(|r| r.1 > ratio && !self.near(r.0, j)).map(|r| 1.0 - r.2).product()
    }
    /// The same for a heap, going by what somebody has put in and taken until now and what they are going to bring.
    fn will_let(&self, i: u32, h: u32, need: f32) -> f32 { let x = &self.heaps[h as usize]; if x.ready.is_empty() && self.cells[x.cell as usize].ready.is_empty() { return 1.0; } let a = self.account(i, h); let will = self.p[i as usize].flow.iter().find(|f| f.0 == h).map_or(0.0, |f| f.1.iter().sum::<f32>()); self.let_in(i, Spot::Heap(h), (a.0 + will) / (a.1 + 12.0 * need), NOBODY, None) }
    /// Would this deed happen now? One that waits for others does only if somebody told that does theirs.
    pub fn does(&self, d: &Deed) -> bool { match d.when { If::Does(t) => !self.told[t as usize].yes.is_empty(), _ => true } }
    pub fn where_is(&self, s: Spot) -> u16 { match s { Spot::Heap(h) if h != NEW => self.heaps[h as usize].cell, Spot::Field(f) if f != NEW => self.fields[f as usize].cell, Spot::Wild(c) | Spot::Place(c) => c, Spot::Body(b) => self.p[b as usize].cell, _ => u16::MAX } }

    pub fn year_ends(&mut self) {
        // what was seen this year goes round in the place
        for h in 0..self.heaps.len() { if !self.heaps[h].on { continue; } let x = &self.heaps[h]; let inn: f32 = x.who.iter().map(|w| w.1).sum(); if inn > 1.0 { let net: f32 = x.who.iter().filter(|w| !self.near(w.0, x.first)).map(|w| (w.2 - w.1).max(0.0)).sum(); let s = Seen { x: self.like(Spot::Heap(h as u32), self.strength(Spot::Heap(h as u32), NOBODY), inn), gone: (net / inn).min(1.0), tries: x.tries }; let c = x.cell; self.saw(c, s); }
            let used = self.heaps[h].who.iter().any(|w| w.1 + w.2 > 0.0); let x = &mut self.heaps[h]; x.was = std::mem::take(&mut x.who); x.tries = 0.0; x.idle = if used { 0 } else { x.idle + 1 };
            if x.idle > 2 { x.on = false; let c = x.cell as usize; self.cells[c].heaps.retain(|k| *k != h as u32); self.gone_heaps.push(h as u32); } }
        for f in 0..self.fields.len() { if !self.fields[f].on { continue; } let x = &self.fields[f]; let gives = self.cells[x.cell as usize].c.gives; let used = x.sown > 0.0 || x.grew > 0.0; let x = &mut self.fields[f]; x.rich = (x.rich + gives).min(160.0); x.idle = if used { 0 } else { x.idle + 1 };
            if x.idle > 1 { x.on = false; let (c, ha, rich) = (x.cell as usize, x.ha, x.rich); let c = &mut self.cells[c]; let free = (c.level - c.used).max(0.0); c.rest = (c.rest * free + rich * ha) / (free + ha).max(1e-3); c.used -= ha; c.fields.retain(|k| *k != f as u32); self.gone_fields.push(f as u32); } }
        for c in &mut self.cells { c.rest = (c.rest + c.c.gives).min(160.0); if c.at > 40 { c.at = 0; } }
        // did those who told something do their part, and those who said yes theirs?
        for t in 1..self.told.len() { if !self.told[t].open { continue; } let (by, mine, yes) = { let x = &self.told[t]; (x.by, x.mine, x.yes.clone()) }; let does = |w: &World, i: u32| w.p[i as usize].on && w.p[i as usize].life.iter().any(|d| d.told == t as u32);
            let (stay, stop): (Vec<u32>, Vec<u32>) = yes.into_iter().filter(|i| self.p[*i as usize].on).partition(|i| does(self, *i)); let teller = self.p[by as usize].on; if mine.is_some() && teller { let d = does(self, by); let k = &mut self.p[by as usize].kept; k.1 += 1.0; if d { k.0 += 1.0; } }
            let hard = matches!(mine, Some(Deed { when: If::Not(_), .. })) && does(self, by); let x = &mut self.told[t]; x.yes = stay; x.no.extend(stop); if !teller || x.yes.is_empty() && !hard { x.open = false; } }
        let told = std::mem::take(&mut self.told); for p in self.p.iter_mut().filter(|p| p.on) { p.hears.retain(|t| told[*t as usize].open); p.kept = (p.kept.0 * 0.9, p.kept.1 * 0.9); p.went = (p.went.0 * 0.9, p.went.1 * 0.9); p.felt = p.feels; p.feels = 0.0; p.hours = p.worked; p.worked = 0.0; p.hurt *= 0.3; let f = forgets(1.0); for s in &mut p.skill { *s *= f; } } self.told = told;
        // what is gone can't be done any more
        let (heaps, fields) = (&self.heaps, &self.fields); let gone = |s: &Spot| match s { Spot::Heap(h) => !heaps[*h as usize].on, Spot::Field(f) => !fields[*f as usize].on, _ => false };
        let sick: Vec<bool> = self.told.iter().map(|t| t.open && (gone(&t.ask.from) || gone(&t.ask.to))).collect(); let on: Vec<bool> = self.p.iter().map(|p| p.on).collect(); let dead = |s: &Spot| matches!(s, Spot::Body(b) if !on[*b as usize]);
        for p in self.p.iter_mut().filter(|p| p.on) { p.life.retain(|d| !gone(&d.from) && !gone(&d.to) && !dead(&d.to)); } for (t, s) in self.told.iter_mut().zip(sick) { if s { t.open = false; } }
        self.days_shared(); self.tries_things();
    }
    /// The harvest is over: what was left is gone, and what became of it was seen.
    pub fn field_year(&mut self, f: usize) {
        let x = &self.fields[f]; if x.grew > 1.0 { let net: f32 = x.who.iter().filter(|w| !self.near(w.0, x.first)).map(|w| (w.2 - w.1).max(0.0)).sum(); let s = Seen { x: self.like(Spot::Field(f as u32), self.strength(Spot::Field(f as u32), NOBODY), x.grew), gone: (net / x.grew).min(1.0), tries: x.tries }; let c = x.cell; self.saw(c, s); }
        let x = &mut self.fields[f]; x.stands = 0.0; x.was = std::mem::take(&mut x.who); x.tries = 0.0;
    }
    fn saw(&mut self, cell: u16, s: Seen) { let c = &mut self.cells[cell as usize]; if c.seen.len() < 40 { c.seen.push(s); } else { let k = c.at % 40; c.seen[k] = s; c.at = k + 1; } }
    /// One tries something for no reason: puts some seed into the ground, or some stuff into the fire. And one takes over what is better, from somebody one lives with.
    fn tries_things(&mut self) {
        let best_fuel: Vec<f32> = self.cells.iter().map(|c| c.stuffs.iter().filter(|s| s.get(BURNS) > 3.0).map(|s| fire(s, 0.1, None, 20.0)).fold(100.0, f32::max)).collect();
        for i in 0..self.p.len() { if !self.p[i].on || !self.p[i].grown { continue; } let cell = self.p[i].cell as usize;
            if self.l.chance((self.p[i].heart[3] * 0.1).min(0.5)) { let at = stretch_of(cell as u16) as usize; let k = self.l.below(self.cells[at].seeds.len().max(1)); if let Some(k) = self.cells[at].seeds.get(k) { self.p[i].grows |= 1 << (*k as usize - SOWN.start); } }
            if self.l.chance(self.p[i].heart[3].min(1.0)) && !self.cells[cell].stuffs.is_empty() { let hull = self.made[self.p[i].hands[2] as usize].stuff; let own: Vec<Stuff> = self.p[i].hands.iter().map(|h| self.made[*h as usize].stuff).collect(); let l = &mut self.l; let raw = &self.cells[cell].stuffs;
                let pick = |l: &mut Luck| if l.chance(0.6) { raw[l.below(raw.len())] } else { own[l.below(3)] }; let a = pick(l); let b = if l.chance(0.5) { Some(pick(l)) } else { None };
                let top = if hull.get(STANDS) > 700.0 { let f = raw.iter().filter(|s| s.get(BURNS) > 3.0).max_by(|x, y| x.get(BURNS).total_cmp(&y.get(BURNS))); f.map_or(100.0, |f| fire(f, 0.1, Some((&hull, 0.1, 0.05)), 20.0)).max(best_fuel[cell]) } else { best_fuel[cell] };
                let heat = if l.chance(0.3) { 15.0 } else { 60.0 * (top / 60.0).powf(l.unit()) }; let new = if heat < 20.0 && b.is_none() { a } else { self.n.change.become_(&a, b.as_ref().map(|b| (b, 0.3)), earth::stuff::Done { heat, air: l.chance(0.5), wet: 0.0, press: 0.0 }) };
                let m = Made { stuff: new, digs: digs(&new), arm: armed(&new), keeps: self.keeps(&new) }; let id = self.made.len() as u32; let mut good = false; for k in 0..3 { if self.better(&m, self.p[i].hands[k], k) { self.p[i].hands[k] = id; good = true; } } if good { self.made.push(m); } }
            let c = &self.cells[cell].people; let q = c[self.l.below(c.len())] as usize; if self.p[q].grown { for k in 0..3 { let theirs = self.p[q].hands[k]; if theirs != self.p[i].hands[k] && self.better(&self.made[theirs as usize], self.p[i].hands[k], k) { self.p[i].hands[k] = theirs; } } } }
    }
    fn better(&self, m: &Made, than: u32, k: usize) -> bool { let o = &self.made[than as usize]; match k { 0 => m.digs < 0.99 * o.digs, 1 => m.arm > 1.01 * o.arm, _ => m.keeps > o.keeps + 0.005 } }
}
/// What part of the day somebody with this life is at that spot.
pub fn there(life: &[Deed], s: Spot, lives: u16, at: u16) -> f32 {
    let mut t = if lives != at { 0.0 } else { match s { Spot::Field(_) => AT_FIELD, _ => AT_HOME } }; for d in life { if d.verb == Verb::Stay && (d.to == s || d.to == Spot::Place(at)) { t += d.much / 24.0; } } t.min(1.0)
}
