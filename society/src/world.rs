//! People on a land, together from the first day. Each turn: everybody foresees what would come of the deeds that come to mind, leans towards
//! the best, sees what those they keep an eye on lean towards, may think again, and then all do it at the same time. Then: feel, be surprised, learn.
use crate::given::*;
use crate::head::*;
use crate::luck::{mix, Luck};
use crate::nature::*;
use crate::watch::Watch;
use std::rc::Rc;

#[path = "days.rs"]
pub mod days;

pub const NOBODY: u32 = u32::MAX;
/// what a body can do. WILD, WORK, GROUND: use the thing in the hand on something wild, on a thing, on the ground
pub const PICK: usize = 3;
pub const GIVE: usize = 4;
pub const TAKE: usize = 5;
pub const STRIKE: usize = 6;
pub const GO: usize = 7;
pub const REST: usize = 8;
/// a season has three months; whoever has time left in a month can do something more, up to so often (a limit of the computer: what time is left then is not lost)
pub const TURNS: usize = 3;
const OFTEN: usize = 6;
/// more people than this don't fit into the computer's plan (told if it is ever reached)
pub const MOST: usize = 1500;
pub const HAND: usize = usize::MAX;

/// How a copy of a world differs. All off: the world as it is.
#[derive(Clone, Copy, Default, Debug)]
pub struct Way { pub mixed: bool, pub undrawn: bool, pub single: bool, pub unhanded: bool, /// a check from outside, no way of living: everybody only takes the wild food that promises most
    pub gather: bool, /// results/fresh-design/TEST1.md: everybody knows what a single deed brings; and they judge by living the year again
    pub knows: bool, pub relive: bool, /// results/together: 0 as in that test, 1 curious but nobody can do anything with others, 2 they can, 3 everything is open to everybody
    pub among: u8 }

#[derive(Clone)]
pub struct Held { pub t: Thing, pub d: [f32; DOES], /// only for looking from outside: 0 by myself, 1 given or lent, 2 it lay there, 3 taken
    pub from: u8 }
#[derive(Clone, Copy, Debug)]
pub struct Eye { pub on: u32, /// how much better than what came to one's own mind was what one saw there
    pub good: f32, pub n: f32 }
/// What one remembers of somebody: how what they did to me felt, how it went when I went along with them.
#[derive(Clone, Copy)]
pub struct Known { pub who: u32, pub felt: f32, pub paid: f32, pub when: u32, /// how often they told what they would do (or did me wrong), and how often it came so
    pub told: f32, pub kept: f32 }
/// A deed as it is seen from outside.
#[derive(Clone, Copy)]
pub struct Done { pub kind: u8, pub a: V, pub bare: bool, pub b: V, pub slot: u8, pub to: u32 }
#[derive(Clone, Copy)]
struct Deed { kind: usize, a: usize, b: usize, to: u32 }
#[derive(Clone)]
struct Lean { d: Done, x: Seen, with: u32, base: Base }
struct Wait { m: Moment, turn: u8, age: u8, with: u32 }
/// How one stands, and how much to eat each thing one has gets one here (0: bare hands).
#[derive(Clone, Copy)]
struct Base { x: Seen, rate: [f32; HOLD + 2] }
impl Base { fn but(&self, k: usize) -> f32 { let mut m = 0.0f32; for (i, r) in self.rate.iter().enumerate() { if k == HAND || i != k + 1 { m = m.max(*r); } } m } }
fn reach(rate: f32) -> f32 { 0.7 * rate.ln_1p() }

pub struct Person {
    pub alive: bool, pub born: u32, /// a number nobody else ever had (only to look at from outside)
    pub name: u32, pub mother: u32, pub place: usize, pub age: f32, pub fed: f32, /// 0 rested, 1 worn out; and how much time one has before the month is over (less than none: still busy with something long)
    pub tired: f32, pub free: f32, /// how tired one was in this season, moment for moment, and how long that is
    weary: [f32; 2], /// what one has seen, and how much new there was in this season for how long
    used: Vec<V>, fun: f32, pub health: f32, pub pain: f32, pub kids: Vec<f32>, pub hold: Vec<Held>,
    pub head: Box<Head>, pub eyes: [Eye; EYES], pub known: Vec<Known>, waits: Vec<Wait>, fresh: Vec<Moment>, pub mind: Option<Rc<Moment>>, strange: f32,
    pub last: Option<Done>, lean: Option<Lean>, pub feels: f32, faces: f32, grief: f32, pub seen_by: u32, pub days: days::Days,
}
pub struct World {
    pub n: Nature, pub places: Vec<Place>, pub p: Vec<Person>, free: Vec<u32>, names: u32, pub way: Way, pub now: u32, l: Luck, kinds: [[f32; DOES]; KINDS],
    counts: Vec<[f32; SLOTS]>, moods: Vec<f32>, pub full: bool, pub w: Watch, /// which month of the season it is, and who just did something
    month: usize, did: Vec<u32>, /// how much of each wild thing there was in each month of the last year (days.rs)
    was: Vec<[[f32; GROWS]; days::MONTHS]>, /// days.rs: what lies open to all in each place, and the best of it for each wild thing; the days people have agreed on
    open: Vec<Vec<V>>, finest: Vec<[Option<V>; GROWS]>, pub told: Vec<days::Told>, gaps: Vec<usize>, /// only for a test: everybody keeps their word
    keep_word: bool,
}
/// wild things, the ground, four ways to go
const SLOTS: usize = GROWS + 1 + 4;

/// a head keeps how much one gets as a logarithm
fn amount(said: f32) -> f32 { (said.min(4.0).exp() - 0.1).max(0.0) }
fn far(a: &V, b: &V) -> f32 { let mut s = 0.0; for k in 0..K { s += (a[k] - b[k]) * (a[k] - b[k]); } s }
const SAME_THING: f32 = 1e-6;

/// What somebody has, taken together, as their body feels it.
struct Has { food: f32, lasts: f32, best: [f32; 4] }
impl Has {
    #[inline]
    fn add(&mut self, d: &[f32; DOES], much: f32) { if d[FEEDS] > 0.0 { let f = d[FEEDS] * much; self.food += f; let k = 1.0 - d[ROTS]; self.lasts += f * k * k; } for i in 0..4 { self.best[i] = self.best[i].max(d[WARMS + i]); } }
    #[inline]
    fn put(&self, x: &mut Seen) { x[FOOD] = 0.7 * self.food.ln_1p(); x[LASTS] = 0.7 * self.lasts.ln_1p(); for i in 0..4 { x[BEST + i] = self.best[i].min(3.0); } }
}
impl Person {
    fn has(&self, without: usize) -> Has { let mut h = Has { food: 0.0, lasts: 0.0, best: [0.0; 4] }; for (i, x) in self.hold.iter().enumerate() { if i != without { h.add(&x.d, x.t.much); } } h }
    fn new(name: u32, mother: u32, place: usize, age: f32, now: u32, head: Box<Head>) -> Person {
        Person { alive: true, born: now, name, mother, place, age, fed: 1.0, tired: 0.0, free: 0.0, weary: [0.0; 2], used: vec![], fun: 0.0, health: 1.0, pain: 0.0, kids: vec![], hold: vec![], head, eyes: [Eye { on: NOBODY, good: 0.0, n: 0.0 }; EYES], known: vec![], waits: vec![], fresh: vec![], mind: None, strange: 0.0,
            last: None, lean: None, feels: 0.0, faces: 0.0, grief: 0.0, seen_by: 0, days: Default::default() }
    }
    fn tires(&mut self, to: f32, time: f32) { self.weary[0] += 0.5 * (self.tired + to) * time; self.weary[1] += time; self.tired = to; }
    pub fn armed(&self) -> f32 { self.hold.iter().fold(0.0, |m, h| f32::max(m, h.d[HURTS])) }
    fn body(&self, cold: f32) -> Body { Body { fed: self.fed, health: self.health, pain: self.pain, tired: self.tired, age: self.age, cold, small: self.kids.iter().filter(|&&k| k < 3.0).count() as f32 } }
    pub fn strength(&self) -> f32 { self.body(0.0).strength() + self.armed() }
    pub fn food(&self) -> f32 { self.hold.iter().map(|h| h.d[FEEDS].max(0.0) * h.t.much).sum() }
    fn best(&self, what: usize) -> f32 { self.hold.iter().fold(0.0, |m, h| f32::max(m, h.d[what])) }
    fn knows(&mut self, who: u32, now: u32) -> &mut Known {
        let i = match self.known.iter().position(|k| k.who == who) { Some(i) => i, None => { let new = Known { who, felt: 0.0, paid: 0.0, when: now, told: 0.0, kept: 0.0 }; if self.known.len() < KNOWN { self.known.push(new); self.known.len() - 1 } else { let i = (0..KNOWN).min_by_key(|&i| self.known[i].when).unwrap(); self.known[i] = new; i } } };
        self.known[i].when = now; &mut self.known[i]
    }
    fn eye(&self, who: u32) -> Option<usize> { self.eyes.iter().position(|e| e.on == who) }
}

impl World {
    pub fn new(seed: u64, life: u64, way: Way) -> World {
        let mut n = Nature::new(seed);
        if way.single { n.force = [1.0; KINDS]; }
        let mut places = n.places();
        let l = Luck(mix(seed, life, 0x50C1));
        let kinds = std::array::from_fn(|k| n.does(&n.raw[k]));
        // five small camps, always at the same places of this land
        let mut at = Luck(mix(seed, 5, 5)); let mut homes: Vec<usize> = (0..PLACES).collect(); at.mixup(&mut homes);
        let mut p: Vec<Person> = vec![];
        for &c in &homes[..5] { for _ in 0..12 { let i = p.len() as u32; places[c].who.push(i); p.push(Person::new(i, NOBODY, c, 14.0 + 16.0 * at.unit(), 0, Head::new())); } }
        let was = places.iter().map(|p| [p.wild.map(|w| w.stock); days::MONTHS]).collect();
        World { was, open: vec![vec![]; PLACES], finest: vec![[None; GROWS]; PLACES], told: vec![], gaps: vec![], keep_word: false, n, places, names: p.len() as u32, p, free: vec![], way, now: 0, l, kinds, counts: vec![[0.0; SLOTS]; PLACES], moods: vec![0.0; PLACES], full: false, w: Watch::default(), month: 0, did: vec![] }
    }
    pub fn alive(&self) -> usize { self.places.iter().map(|c| c.who.len()).sum() }

    // ---- noticing ----
    /// How somebody stands, whatever they think of doing.
    fn base(&self, i: u32) -> Base {
        let me = &self.p[i as usize]; let mut x = [0.0; S];
        x[0] = 1.0; x[FED] = me.fed; x[HEALTH] = me.health; x[PAIN] = me.pain.min(3.0); x[SPENT] = me.tired; x[LEFT] = (me.free + (TURNS - 1 - self.month) as f32) / TURNS as f32; x[KIDS] = me.kids.len() as f32 / 3.0; x[AGE] = me.age / 40.0;
        let t = std::f32::consts::TAU * self.now as f32 / SEASONS as f32; x[SUN] = t.sin(); x[SUN + 1] = t.cos();
        me.has(HAND).put(&mut x); self.here(me.place, 0.0, &mut x);
        let mut b = Base { x, rate: self.rates(me, &x, me.place) }; b.x[REACH] = reach(b.but(HAND)); b
    }
    /// How much to eat would I get in one go in this place, alone, with that in my hand?
    fn rate(&self, h: &Head, x: &Seen, c: usize, v: &V) -> f32 {
        let mut m = 0.0f32; let mut x = *x; x[A..].fill(0.0); x[A..A + K].copy_from_slice(v);
        for w in &self.places[c].wild { let f = self.kinds[w.kind][FEEDS]; if f > 0.05 { x[B..B + K].copy_from_slice(&self.n.raw[w.kind]); x[BM] = w.stock / w.room; m = m.max(f * if self.way.knows { self.n.takes(Some(v), w, self.now) * self.n.hands(w.kind, 1.0) } else { amount(h.gets.say(&h.before(&x))[0]) }); } } m
    }
    fn rates(&self, me: &Person, x: &Seen, c: usize) -> [f32; HOLD + 2] { let mut r = [0.0; HOLD + 2]; r[0] = self.rate(&me.head, x, c, &[0.0; K]); for (k, h) in me.hold.iter().enumerate() { r[k + 1] = self.rate(&me.head, x, c, &h.t.v); } r }
    fn here(&self, c: usize, more: f32, x: &mut Seen) { let p = &self.places[c]; x[CROWD] = 0.4 * (p.who.len() as f32 + more).max(1.0).ln(); x[MOOD] = self.moods[c].clamp(-3.0, 3.0); x[WINTER] = p.winter; let mut s = 0.0; for w in &p.wild { s += self.kinds[w.kind][FEEDS].max(0.0) * w.stock; } x[STOCK] = 0.3 * (0.02 * s).ln_1p(); }
    /// Whoever it is about: what one sees of them and remembers of them.
    fn about(&self, i: u32, j: u32, x: &mut Seen) {
        if j == NOBODY { x[ABOUT..ABOUT + 8].fill(0.0); return; }
        let (me, o) = (&self.p[i as usize], &self.p[j as usize]);
        let k = me.known.iter().find(|k| k.who == j);
        x[ABOUT] = k.map_or(0.0, |k| k.felt); x[ABOUT + 1] = k.map_or(0.0, |k| k.paid); x[ABOUT + 2] = 0.5 * (o.seen_by as f32).ln_1p(); x[ABOUT + 3] = o.fed; x[ABOUT + 4] = o.health; x[ABOUT + 5] = o.armed().ln_1p(); x[ABOUT + 6] = o.age / 40.0; x[ABOUT + 7] = o.best(PLEASES).min(2.0);
    }
    fn with(&self, x: &Seen, a: &V, b: &V, bm: f32, same: f32) -> Seen { let mut x = *x; x[A..A + K].copy_from_slice(a); x[B..B + K].copy_from_slice(b); x[BM] = bm; x[SAME] = 0.6 * same.ln_1p(); x }
    fn slot(&self, c: usize, kind: usize, b: usize) -> Option<usize> { match kind { WILD => Some(b), GROUND => Some(GROWS), GO => Some(GROWS + 1 + self.places[c].near.iter().position(|&n| n == b)?), _ => None } }
    /// How many others are about to do the same (or have just done it).
    fn same(&self, i: u32, d: &Deed) -> f32 {
        let c = self.p[i as usize].place;
        if let Some(s) = self.slot(c, d.kind, d.b) { return self.counts[c][s]; }
        if d.kind == TAKE || d.kind == STRIKE { return self.places[c].who.iter().filter(|&&o| o != i && self.p[o as usize].lean.as_ref().map_or(false, |l| (l.d.kind as usize == TAKE || l.d.kind as usize == STRIKE) && l.d.to == d.to)).count() as f32; }
        0.0
    }

    /// How long this takes whoever does it, and how tired they are then. (One knows one's own body.)
    fn takes(&self, me: &Person, d: &Deed) -> (f32, f32) {
        let b = me.body(self.cold(me)); if d.kind == REST { let t = me.free.clamp(SHORT, 1.0); return (t, b.after(t, false)); }
        let size = match d.kind { WILD | GROUND => 1.0, WORK => work_on(me.hold[d.b].t.much), GO => way(me.hold.iter().map(|h| h.t.much).sum()), _ => SHORT };
        let t = size / b.strength(); (t, b.after(t, true))
    }
    fn cold(&self, me: &Person) -> f32 { let w = self.places[me.place].winter * match self.now % SEASONS { 3 => 1.0, 1 => 0.0, _ => 0.3 }; (w - me.best(WARMS)).max(0.0) }

    // ---- foreseeing ----
    /// What would come of this, how would I stand then, and how would life go on from there? Gives what one foresees, how good that is, and how unsure one is of it.
    fn foresee(&self, i: u32, base: &Base, d: &Deed, with: u32, bold: Option<&V>) -> (Seen, f32, f32) {
        let me = &self.p[i as usize]; let h = &me.head; let c = me.place; let place = &self.places[c];
        let hand = [0.0; K]; let a = if d.a == HAND { &hand } else { &me.hold[d.a].t.v };
        let (b, bm) = match d.kind { WILD => { let w = &place.wild[d.b]; (self.n.raw[w.kind], w.stock / w.room) } WORK => { let t = &me.hold[d.b].t; (t.v, 0.7 * t.much.ln_1p()) } GROUND => (place.ground, 1.0), PICK => { let t = &place.lying[d.b]; (t.v, 0.7 * t.much.ln_1p()) }
            TAKE => { let t = &self.p[d.to as usize].hold[d.b].t; (t.v, 0.7 * t.much.ln_1p()) } GO => (self.places[d.b].ground, 1.0), _ => (hand, 0.0) };
        let mut x = self.with(&base.x, a, &b, bm, self.same(i, d));
        self.about(i, if with != NOBODY { with } else { d.to }, &mut x);
        let (time, tired) = self.takes(me, d); x[SPENT] = tired; x[LEFT] -= time / TURNS as f32;
        match d.kind {
            WILD => { let m = if self.way.knows { let w = &place.wild[d.b]; self.n.takes(Some(a), w, self.now) * self.n.hands(w.kind, me.body(0.0).strength() * (1.0 + self.same(i, d))) } else { amount(h.gets.say(&h.before(&x))[0]) }; self.then(me, base, &mut x, HAND, &b, m); }
            WORK | GROUND => {
                let q = h.before(&x); let say = h.becomes.say(&q); let mut by = say; if let Some(m) = bold { let doubt = CURIOUS * h.becomes.unsure(&q); for k in 0..K { by[k] += doubt * m[k]; } }
                if d.kind == WORK { let t = &me.hold[d.b].t; let large = (t.much / 4.0).max(1.0); if self.way.knows { by = self.n.use_on(a, &t.v, large).unwrap_or(t.v); } else { for k in 0..K { by[k] = t.v[k] + by[k] / large; } } self.then(me, base, &mut x, d.b, &by, t.much); } else { if self.way.knows { let v = self.n.use_on(a, &b, SOIL).unwrap_or(b); for k in 0..K { by[k] = (v[k] - b[k]) * SOIL; } } x[C..C + K].copy_from_slice(&by); }
            }
            PICK => { let t = &place.lying[d.b]; self.then(me, base, &mut x, HAND, &t.v, t.much); }
            TAKE => { let t = &self.p[d.to as usize].hold[d.b].t; self.then(me, base, &mut x, HAND, &t.v, t.much.min(2.0)); }
            GIVE => { let t = &me.hold[d.a].t; let left = t.much - 2.0; self.then(me, base, &mut x, d.a, &t.v, if left > 0.05 { left } else { 0.0 }); x[CM] = 0.7 * t.much.min(2.0).ln_1p(); }
            GO => { self.here(d.b, 1.0, &mut x); x[REACH] = reach(self.rates(me, &x, d.b).into_iter().fold(0.0, f32::max)); }
            _ => {}
        }
        (x, h.deed(&x, d.kind), if bold.is_some() { CURIOUS * h.unsure(&x, d.kind) } else { 0.0 })
    }
    /// How I would stand with this in my hands and without that.
    fn then(&self, me: &Person, base: &Base, x: &mut Seen, without: usize, v: &V, much: f32) {
        let mut h = me.has(without); let mut r = base.but(without);
        if much > 0.0 { h.add(&self.n.does(v), much); r = r.max(self.rate(&me.head, &base.x, me.place, v)); }
        h.put(x); x[REACH] = reach(r); x[C..C + K].copy_from_slice(v); x[CM] = 0.7 * much.ln_1p();
    }
    /// What is it worth to somebody, as far as they can tell, to have this as well?
    fn worth(&self, i: u32, base: &Base, t: &Thing) -> f32 { let me = &self.p[i as usize]; let mut x = base.x; self.then(me, base, &mut x, HAND, &t.v, t.much); me.head.how_good(&x) - me.head.how_good(&base.x) }
    /// And what does one lose without it?
    fn lost(&self, i: u32, base: &Base, k: usize) -> f32 { let me = &self.p[i as usize]; let mut x = base.x; me.has(k).put(&mut x); x[REACH] = reach(base.but(k)); me.head.how_good(&base.x) - me.head.how_good(&x) }

    // ---- what comes to mind ----
    fn someone(&self, i: u32, l: &mut Luck) -> u32 { let w = &self.places[self.p[i as usize].place].who; if w.len() < 2 { return NOBODY; } loop { let o = w[l.below(w.len())]; if o != i { return o; } } }
    /// Something new, by chance.
    fn chance(&self, i: u32, l: &mut Luck) -> Option<Deed> {
        let me = &self.p[i as usize]; let place = &self.places[me.place]; let n = me.hold.len();
        let some = |l: &mut Luck| { let x = l.below(n + 1); if x == n { HAND } else { x } };
        let kind = 1 + l.below(DEEDS - 1); let mut d = Deed { kind, a: HAND, b: 0, to: NOBODY };
        match kind {
            WORK => { if n == 0 { return None; } d.a = some(l); d.b = l.below(n); if d.a == d.b { return None; } }
            GROUND => { if n == 0 { return None; } d.a = l.below(n); }
            PICK => { if place.lying.is_empty() { return None; } d.b = l.below(place.lying.len()); }
            GIVE => { if n == 0 { return None; } d.a = l.below(n); d.to = self.someone(i, l); if d.to == NOBODY { return None; } }
            TAKE => { d.to = self.someone(i, l); if d.to == NOBODY { return None; } let h = self.p[d.to as usize].hold.len(); if h == 0 { return None; } d.b = l.below(h); }
            STRIKE => { d.a = some(l); d.to = self.someone(i, l); if d.to == NOBODY { return None; } }
            REST => {}
            _ => { d.b = place.near[l.below(place.near.len())]; }
        }
        Some(d)
    }
    /// The same as this, with what I have here.
    fn like(&self, i: u32, o: &Done, l: &mut Luck) -> Option<Deed> {
        let me = &self.p[i as usize]; let place = &self.places[me.place];
        let near = |v: &V, not: usize, bare: bool| { let mut m = (if bare { far(v, &[0.0; K]) } else { f32::MAX }, HAND); for (k, h) in me.hold.iter().enumerate() { if k != not { let f = far(v, &h.t.v); if f < m.0 { m = (f, k); } } } m.1 };
        let who = |l: &mut Luck| if o.to != NOBODY && o.to != i && self.p[o.to as usize].alive && self.p[o.to as usize].place == me.place { o.to } else { self.someone(i, l) };
        let mut d = Deed { kind: o.kind as usize, a: HAND, b: 0, to: NOBODY };
        match d.kind {
            WILD => { d.a = near(&o.a, HAND - 1, true); let mut m = f32::MAX; for (k, w) in place.wild.iter().enumerate() { let f = far(&o.b, &self.n.raw[w.kind]); if f < m { m = f; d.b = k; } } }
            WORK => { d.b = near(&o.b, HAND, false); if d.b == HAND { return None; } d.a = near(&o.a, d.b, true); }
            GROUND => { d.a = near(&o.a, HAND, false); if d.a == HAND { return None; } }
            PICK => { if place.lying.is_empty() { return None; } let mut m = f32::MAX; for (k, t) in place.lying.iter().enumerate() { let f = far(&o.b, &t.v); if f < m { m = f; d.b = k; } } }
            GIVE => { d.a = near(&o.a, HAND, false); d.to = who(l); if d.a == HAND || d.to == NOBODY { return None; } }
            TAKE => { d.to = who(l); if d.to == NOBODY { return None; } let h = &self.p[d.to as usize].hold; if h.is_empty() { return None; } let mut m = f32::MAX; for (k, t) in h.iter().enumerate() { let f = far(&o.b, &t.t.v); if f < m { m = f; d.b = k; } } }
            STRIKE => { d.a = near(&o.a, HAND - 1, true); d.to = who(l); if d.to == NOBODY { return None; } }
            REST => {}
            _ => { let s = o.slot as usize; if !place.near.contains(&s) { return None; } d.b = s; }
        }
        Some(d)
    }
    fn done(&self, i: u32, d: &Deed) -> Done {
        let me = &self.p[i as usize]; let place = &self.places[me.place]; let bare = d.a == HAND; let a = if bare { [0.0; K] } else { me.hold[d.a].t.v };
        let b = match d.kind { WILD => self.n.raw[place.wild[d.b].kind], WORK => me.hold[d.b].t.v, GROUND => place.ground, PICK => place.lying[d.b].v, TAKE => self.p[d.to as usize].hold[d.b].t.v, _ => [0.0; K] };
        Done { kind: d.kind as u8, a, bare, b, slot: d.b.min(255) as u8, to: d.to }
    }
    /// The first look: towards what does one lean?
    fn lean(&mut self, i: u32) {
        let mut l = self.l.clone(); let base = self.base(i); let me = &self.p[i as usize];
        let mut best: Option<(Deed, Seen, f32)> = None; let mut per = [f32::MIN; EYES + 1];
        // what one feels like now: how much something new, for each kind of deed, and in what way things may turn out differently from what one thinks
        let keen: [f32; DEEDS] = std::array::from_fn(|_| l.bell()); let mood: V = std::array::from_fn(|_| l.bell());
        let mut take = |s: &World, d: Deed, from: usize, best: &mut Option<(Deed, Seen, f32)>| -> f32 {
            let (x, w, doubt) = s.foresee(i, &base, &d, NOBODY, Some(&mood)); let v = w + doubt * keen[d.kind]; per[from] = per[from].max(w);
            if best.as_ref().map_or(true, |b| v > b.2) { *best = Some((d, x, v)); } w };
        // whoever stands before something wild thinks of everything they could use on it
        for b in 0..GROWS { for a in std::iter::once(HAND).chain(0..me.hold.len()) { take(self, Deed { kind: WILD, a, b, to: NOBODY }, EYES, &mut best); } }
        take(self, Deed { kind: REST, a: HAND, b: 0, to: NOBODY }, EYES, &mut best);
        for _ in 0..NEW { if let Some(d) = self.chance(i, &mut l) { take(self, d, EYES, &mut best); } }
        for _ in 0..OLD { let k = 1 + l.below(DEEDS - 1); let h = &me.head.held[k]; if h.is_empty() || k == GO { continue; }
            let m = &h[l.below(h.len())]; let o = &h[l.below(h.len())]; let m = if o.life > m.life { o } else { m };
            let v = |f: usize| -> V { std::array::from_fn(|q| m.x[f + q]) }; let a = v(A); let to = if l.chance(0.5) { me.eyes[l.below(EYES)].on } else { NOBODY };
            if let Some(d) = self.like(i, &Done { kind: k as u8, a, bare: a == [0.0; K], b: v(B), slot: 0, to }, &mut l) { take(self, d, EYES, &mut best); } }
        if let Some(o) = &me.last { if let Some(d) = self.like(i, o, &mut l) { take(self, d, EYES, &mut best); } }
        for e in 0..EYES { let j = me.eyes[e].on; if j != NOBODY { if let Some(o) = &self.p[j as usize].last { if let Some(d) = self.like(i, o, &mut l) { take(self, d, e, &mut best); } } } }
        if self.way.gather { let c = me.place; let b = (0..GROWS).max_by(|&x, &y| { let f = |b: usize| { let w = &self.places[c].wild[b]; self.kinds[w.kind][FEEDS] * self.n.takes(None, w, self.now) * self.n.hands(w.kind, 1.0) }; f(x).total_cmp(&f(y)) }).unwrap(); let d = Deed { kind: WILD, a: HAND, b, to: NOBODY }; let (x, w, _) = self.foresee(i, &base, &d, NOBODY, None); best = Some((d, x, w)); }
        let (d, x, _) = best.unwrap(); let done = self.done(i, &d); self.l = l;
        let me = &mut self.p[i as usize];
        for e in 0..EYES { if me.eyes[e].on != NOBODY { let other = (0..=EYES).filter(|&o| o != e).fold(f32::MIN, |m, o| m.max(per[o])); let g = if per[e] > f32::MIN && other > f32::MIN { (per[e] - other).clamp(0.0, 5.0) } else { 0.0 }; me.eyes[e].good += g / TURNS as f32; } }
        me.lean = Some(Lean { d: done, x, with: NOBODY, base });
    }
    /// The second look: having seen what the others lean towards, do I stay with it?
    fn again(&mut self, i: u32) {
        let mut l = self.l.clone(); let c = self.p[i as usize].place;
        let me = &self.p[i as usize]; let Some(lean) = &me.lean else { return }; let (own, base) = (lean.d, lean.base);
        if let Some(s) = self.slot(c, own.kind as usize, own.slot as usize) { self.counts[c][s] -= 1.0; }
        let me = &self.p[i as usize];
        // my own, now that I see how many are with me. (Whatever drew me that way, curiosity too, I have already decided on it: only what is clearly better turns me)
        let Some(d) = self.find(i, &own) else { self.p[i as usize].lean = None; return };
        let (x, first, _) = self.foresee(i, &base, &d, NOBODY, None);
        let mut top = (own, x, first, NOBODY);
        if !self.way.gather { for e in 0..EYES { let j = me.eyes[e].on; if j == NOBODY || self.p[j as usize].place != c { continue; } let Some(o) = self.p[j as usize].lean.as_ref().map(|l| l.d) else { continue };
            if let Some(d) = self.like(i, &o, &mut l) { let d = if d.kind == WILD { Deed { b: o.slot as usize, ..d } } else { d }; if d.to == i { continue; }
                let (x, w, _) = self.foresee(i, &base, &d, j, None); if w > top.2 { top = (self.done(i, &d), x, w, j); } } } }
        self.l = l;
        if let Some(s) = self.slot(c, top.0.kind as usize, top.0.slot as usize) { self.counts[c][s] += 1.0; }
        self.w.looked += 1.0;
        if top.3 != NOBODY { let e = self.p[i as usize].eye(top.3).unwrap(); self.p[i as usize].eyes[e].good += (top.2 - first).min(5.0) / TURNS as f32; let (n, y) = (self.p[top.3 as usize].name, self.now); self.w.follows(c, n, y); }
        let me = &mut self.p[i as usize];
        me.lean = Some(Lean { d: top.0, x: top.1, with: top.3, base });
    }
    /// The deed again, with the things as they lie now. None: it can't be done any more.
    fn find(&self, i: u32, o: &Done) -> Option<Deed> {
        let me = &self.p[i as usize]; let place = &self.places[me.place]; let kind = o.kind as usize; let mut d = Deed { kind, a: HAND, b: o.slot as usize, to: o.to };
        if !o.bare { d.a = me.hold.iter().position(|h| far(&h.t.v, &o.a) < SAME_THING)?; }
        match kind { WORK => { d.b = me.hold.iter().position(|h| far(&h.t.v, &o.b) < SAME_THING)?; if d.b == d.a { return None; } } PICK => d.b = place.lying.iter().position(|t| far(&t.v, &o.b) < SAME_THING)?, _ => {} }
        if o.to != NOBODY { let t = &self.p[o.to as usize]; if !t.alive || t.place != me.place { return None; } if kind == TAKE { d.b = t.hold.iter().position(|h| far(&h.t.v, &o.b) < SAME_THING)?; } }
        Some(d)
    }

    // ---- doing ----
    /// Something comes into my hands. What there is no room for, I let go: what seems worth least to me.
    fn get(&mut self, i: u32, t: Thing) {
        let c = self.p[i as usize].place; let d = self.n.does(&t.v); let me = &mut self.p[i as usize];
        if let Some(h) = me.hold.iter_mut().find(|h| far(&h.t.v, &t.v) < SAME_THING) { h.t.much += t.much; h.t.steps = h.t.steps.max(t.steps); if h.t.drawn.is_none() { h.t.drawn = t.drawn; } } else { me.hold.push(Held { t, d, from: 0 }); }
        if self.p[i as usize].hold.len() > HOLD {
            let base = self.base(i); let me = &self.p[i as usize]; let mut m = (f32::MAX, 0);
            for k in 0..me.hold.len() { let v = self.lost(i, &base, k); if v < m.0 { m = (v, k); } }
            let x = self.p[i as usize].hold.swap_remove(m.1); self.lay(c, x.t, i);
        }
        let me = &mut self.p[i as usize]; let all: f32 = me.hold.iter().map(|h| h.t.much).sum();
        if all > CARRY { let k = (0..me.hold.len()).max_by(|&x, &y| me.hold[x].t.much.total_cmp(&me.hold[y].t.much)).unwrap(); let over = (all - CARRY).min(me.hold[k].t.much * 0.9); let mut x = me.hold[k].t.clone(); me.hold[k].t.much -= over; x.much = over; self.lay(c, x, i); }
    }
    fn lay(&mut self, c: usize, mut t: Thing, i: u32) { t.by = self.p[i as usize].name; let l = &mut self.places[c].lying; if let Some(x) = l.iter_mut().find(|x| far(&x.v, &t.v) < SAME_THING) { x.much += t.much; } else { l.push(t); } }
    /// nature: what is used wears
    fn wear(&mut self, i: u32, a: usize) { if a != HAND { let h = &mut self.p[i as usize].hold; if h[a].d[FEEDS] > 0.0 { h[a].t.much -= 0.1; } else { h[a].t.much *= 0.97; } if h[a].t.much < 0.15 { h.swap_remove(a); } } }
    fn part_with(&mut self, i: u32, k: usize) -> Thing { let h = &mut self.p[i as usize].hold; let mut t = h[k].t.clone(); if t.much > 2.05 { h[k].t.much -= 2.0; t.much = 2.0; } else { h.swap_remove(k); } t }
    /// How it shows what somebody did to somebody: in their face, and a little in the faces of those who keep an eye on them.
    fn face(&mut self, i: u32, to: u32, felt: f32) {
        let f = felt.clamp(-3.0, 3.0); let o = &self.p[to as usize]; let more = 1.0 + WITH * (o.seen_by as f32).min(10.0);
        self.p[i as usize].faces += f * more; let now = self.now; let k = self.p[to as usize].knows(i, now); k.felt += 0.3 * (f - k.felt);
    }

    /// Whoever has left a place sees nobody there any more, and nobody there sees them.
    fn out_of_sight(&mut self, i: u32, c: usize) {
        for e in &mut self.p[i as usize].eyes { e.on = NOBODY; }
        for x in 0..self.places[c].who.len() { let o = self.places[c].who[x] as usize; for e in &mut self.p[o].eyes { if e.on == i { *e = Eye { on: NOBODY, good: 0.0, n: 0.0 }; } } }
    }
    fn act(&mut self, i: u32, turn: u8, strong: &[f32; GROWS], many: &[u32; GROWS]) {
        let Some(lean) = self.p[i as usize].lean.clone() else { return }; let c = self.p[i as usize].place;
        self.p[i as usize].last = Some(lean.d);
        let Some(d) = self.find(i, &lean.d) else { return };
        let mut m = Moment::new(d.kind, lean.x, self.p[i as usize].name, self.now);
        let a = lean.d.a; let steps = if d.a == HAND { 0 } else { self.p[i as usize].hold[d.a].t.steps };
        let (time, tired) = self.takes(&self.p[i as usize], &d); let me = &mut self.p[i as usize]; me.free -= time; me.tires(tired, time); self.w.did[d.kind] += 1.0; self.w.took[d.kind] += time;
        match d.kind {
            WILD => {
                let w = self.places[c].wild[d.b]; let alone = self.n.takes(if d.a == HAND { None } else { Some(&a) }, &w, self.now); let y = (alone * self.n.hands(w.kind, strong[d.b])).min(w.stock * 0.2);
                self.places[c].wild[d.b].stock -= y; let v = self.n.raw[w.kind]; m.much = (y + 0.1).ln();
                let feeds = self.kinds[w.kind][FEEDS];
                if feeds > 0.2 { let bare = self.places[c].wild.iter().filter(|w| self.n.force[w.kind] <= 1.0).map(|w| self.kinds[w.kind][FEEDS].max(0.0) * self.n.takes(None, w, self.now)).fold(0.0, f32::max); self.w.gather(feeds * y, bare, self.n.force[w.kind] > 1.0 && many[d.b] >= 3 && strong[d.b] >= self.n.force[w.kind]); }
                self.w.tell(0, m.much, self.p[i as usize].head.gets.say(&self.p[i as usize].head.before(&m.x))[0]);
                self.wear(i, d.a); if y > 0.01 { self.get(i, Thing { v, much: y, by: 0, drawn: None, steps: 0 }); }
            }
            WORK => {
                let b = self.p[i as usize].hold[d.b].t.clone(); let large = (b.much / 4.0).max(1.0);
                let new = self.n.use_on(&a, &b.v, large); let v = new.unwrap_or(b.v);
                for k in 0..K { m.came[k] = (v[k] - b.v[k]) * large; }
                { let h = &self.p[i as usize].head; let s = h.becomes.say(&h.before(&m.x)); for k in 0..K { self.w.tell(1, m.came[k], s[k]); } }
                if new.is_some() {
                    let drawn = if self.way.undrawn { None } else { self.p[i as usize].mind.clone() };
                    let t = Thing { v, much: b.much, by: 0, drawn, steps: b.steps.max(steps).saturating_add(1) };
                    self.p[i as usize].hold[d.b].t.much = 0.0; self.wear(i, d.a); self.p[i as usize].hold.retain(|h| h.t.much > 0.0); self.get(i, t);
                } else { self.wear(i, d.a); }
            }
            GROUND => {
                let b = self.places[c].ground; if let Some(v) = self.n.use_on(&a, &b, SOIL) { for k in 0..K { m.came[k] = (v[k] - b[k]) * SOIL; } self.places[c].ground = v; }
                self.wear(i, d.a);
            }
            PICK => { let t = self.places[c].lying.swap_remove(d.b); self.get(i, t); }
            GIVE => { let base = self.base(d.to); let t = self.part_with(i, d.a); let w = self.worth(d.to, &base, &t); self.w.given += w; self.get(d.to, t); self.face(i, d.to, w); }
            TAKE => {
                let help: f32 = self.places[c].who.iter().filter(|&&o| o != i).map(|&o| &self.p[o as usize]).filter(|o| o.lean.as_ref().map_or(false, |l| (l.d.kind as usize == TAKE || l.d.kind as usize == STRIKE) && l.d.to == d.to)).map(|o| o.strength()).sum();
                let (x, y) = (self.p[i as usize].strength(), self.p[d.to as usize].strength());
                let win = self.l.chance(1.0 / (1.0 + (-1.5 * (x + help - y)).exp())); let hurt = 0.3 * self.l.unit();
                let mine = if win { hurt } else { hurt + 0.4 * y }; let theirs = if win { hurt + 0.2 * x } else { hurt };
                self.p[i as usize].pain += mine; self.p[d.to as usize].pain += theirs;
                let mut w = -theirs;
                if win { let base = self.base(d.to); w -= self.lost(d.to, &base, d.b).max(0.0); let t = self.part_with(d.to, d.b); self.get(i, t); }
                self.face(i, d.to, w);
            }
            STRIKE => { let hurts = 0.3 + if d.a == HAND { 0.0 } else { self.p[i as usize].hold[d.a].d[HURTS].max(0.0) }; self.p[d.to as usize].pain += hurts; self.wear(i, d.a); self.face(i, d.to, -2.0 * hurts); }
            REST => {}
            _ => {
                self.places[c].who.retain(|&x| x != i); self.places[d.b].who.push(i); self.p[i as usize].place = d.b; self.out_of_sight(i, c);
            }
        }
        let me = &mut self.p[i as usize]; me.head.see(&m, Head::own()); me.waits.push(Wait { m, turn, age: 0, with: lean.with }); self.did.push(i);
    }

    // ---- a season ----
    pub fn season(&mut self) {
        #[cfg(target_arch = "x86_64")]
        #[allow(deprecated)]
        unsafe { std::arch::x86_64::_mm_setcsr(std::arch::x86_64::_mm_getcsr() | 0x8040); }
        for t in 0..TURNS {
            self.month = t; let light = self.n.light(self.now); for p in &mut self.p { if p.alive { p.free = (p.free + light).min(light); } }
            if self.way.relive { self.a_month(); continue; }
            for _ in 0..OFTEN { if !self.turn(t as u8) { break; } }
            self.stands(t as u8);
        }
        for c in 0..PLACES { for i in self.places[c].who.clone() { self.body(i, c); } }
        for c in 0..PLACES { let w = &self.places[c].who; self.moods[c] = if w.is_empty() { 0.0 } else { w.iter().map(|&i| self.p[i as usize].feels).sum::<f32>() / w.len() as f32 }; }
        if !self.way.relive { self.look_back(); self.learn_from_others(); }
        if !self.way.relive { for c in 0..PLACES { for i in self.places[c].who.clone() { self.whom(i, c); if self.l.chance(THINK) { let mut l = self.l.clone(); let now = self.now; if self.p[i as usize].head.think(now, &mut l) { self.w.ideas += 1.0; } self.l = l; } } } }
        for p in &mut self.p { p.seen_by = 0; }
        for c in 0..PLACES { for &i in &self.places[c].who { for e in 0..EYES { let o = self.p[i as usize].eyes[e].on; if o != NOBODY { self.p[o as usize].seen_by += 1; } } } }
        let now = self.now; for p in &mut self.places { self.n.season(p, now); }
        self.born_and_die(); self.now += 1;
    }
    /// Everybody who has time does one thing. False: nobody has.
    fn turn(&mut self, turn: u8) -> bool {
        let mut any = false;
        // at the first look one goes by what was done here just before
        for c in 0..PLACES {
            for k in 0..self.places[c].who.len() { let i = self.places[c].who[k] as usize; self.p[i].lean = None; }
            self.counts[c] = [0.0; SLOTS];
            let mut who: Vec<u32> = self.places[c].who.iter().copied().filter(|&i| self.p[i as usize].free > 0.0).collect(); if who.is_empty() { continue; } any = true; self.l.mixup(&mut who);
            for &i in &who { self.lean(i); }
            for &i in &who { if let Some(l) = &self.p[i as usize].lean { if let Some(s) = self.slot(c, l.d.kind as usize, l.d.slot as usize) { self.counts[c][s] += 1.0; } } }
            for &i in &who { self.again(i); }
        }
        let mut went: Vec<u32> = vec![];
        for c in 0..PLACES {
            let mut who: Vec<u32> = self.places[c].who.iter().copied().filter(|i| self.p[*i as usize].lean.is_some() && !went.contains(i)).collect(); if who.is_empty() { continue; } self.l.mixup(&mut who);
            let (mut strong, mut many) = ([0.0f32; GROWS], [0u32; GROWS]);
            for &i in &who { if let Some(l) = &self.p[i as usize].lean { if l.d.kind as usize == WILD { strong[l.d.slot as usize] += self.p[i as usize].body(0.0).strength(); many[l.d.slot as usize] += 1; } } }
            for &i in &who { self.act(i, turn, &strong, &many); if self.p[i as usize].place != c { went.push(i); } }
        }
        // how those who did something really stand now
        for w in 0..self.did.len() { let i = self.did[w]; if !self.p[i as usize].alive { continue; } let b = self.base(i); let me = &mut self.p[i as usize]; if let Some(w) = me.waits.last_mut() { w.m.real = std::array::from_fn(|k| b.x[k]); me.head.at_once(&w.m, 1.0); } }
        self.did.clear(); any
    }
    /// How everybody stands at the end of a month, for whatever they did in this month a season and a year ago.
    fn stands(&mut self, turn: u8) {
        for c in 0..PLACES { for k in 0..self.places[c].who.len() { let i = self.places[c].who[k]; let b = self.base(i); let st: Stand = std::array::from_fn(|k| b.x[k]);
            let me = &mut self.p[i as usize]; for w in &mut me.waits { if w.turn == turn { match w.age { 1 => w.m.next = st, LATER => w.m.then = st, _ => {} } } } } }
    }
    /// The body: eats what is there when hungry, freezes, heals. And what it feels.
    fn body(&mut self, i: u32, c: usize) {
        let least = if self.now < FIRST { 0.3 } else { -1.0 };
        let cold = self.cold(&self.p[i as usize]); let alone = self.places[c].who.len() < 2;
        let (mut s, mut n) = (0.0, 0.0); for e in self.p[i as usize].eyes { if e.on != NOBODY { s += self.p[e.on as usize].feels; n += 1.0; } }
        let with = if n > 0.0 { WITH * (s / n).clamp(-5.0, 5.0) } else { 0.0 };
        let me = &mut self.p[i as usize]; let need = 1.0 + 0.35 * me.kids.len() as f32; let mut want = need + (1.5 - me.fed).max(0.0); let mut ate = 0.0;
        let mut order: Vec<usize> = (0..me.hold.len()).filter(|&k| me.hold[k].d[FEEDS] > 0.05).collect(); order.sort_by(|&x, &y| me.hold[y].d[ROTS].total_cmp(&me.hold[x].d[ROTS]));
        for k in order { let h = &mut me.hold[k]; let m = (want / h.d[FEEDS]).min(h.t.much); h.t.much -= m; ate += m * h.d[FEEDS]; want -= m * h.d[FEEDS]; if want < 0.01 { break; } }
        me.fed = (me.fed + ate - need).clamp(-1.0, 1.5);
        let hunger = 2.0 * (0.5 - me.fed).max(0.0);
        me.health = (me.health + 0.1 - 0.3 * (-me.fed).max(0.0) - 0.08 * cold - 0.1 * me.pain).clamp(least, 1.0);
        // hunger, cold, pain, grief, pleasing things, children, alone, those I look at, faces, tired
        let parts = [-hunger, -cold, -me.pain, -std::mem::take(&mut me.grief), PLEASED * me.best(PLEASES).ln_1p() + NEW_PLEASES * std::mem::take(&mut me.fun) / me.weary[1].max(1e-3), CHILDREN_PLEASE * (me.kids.len() as f32).ln_1p(), -ALONE * alone as u8 as f32, with, FACES * std::mem::take(&mut me.faces).clamp(-3.0, 3.0), -TIRED * me.weary[0] / me.weary[1].max(1e-3)]; me.weary = [0.0; 2];
        me.feels = parts.iter().sum(); for k in 0..10 { self.w.parts[k] += parts[k]; } for k in 0..4 { self.w.best[k] += me.best(WARMS + k); }
        me.pain *= 0.7 / (1.0 + me.best(HEALS));
        for h in &mut me.hold { self.n.rot(&mut h.t); } me.hold.retain(|h| h.t.much > 0.05);
        self.w.felt += self.p[i as usize].feels; self.w.lives += 1.0;
    }
    /// What did my deeds of a year ago bring? Be surprised.
    fn look_back(&mut self) {
        for i in 0..self.p.len() {
            if !self.p[i].alive { continue; }
            let mut l = self.l.clone(); let me = &mut self.p[i]; me.fresh.clear(); me.strange *= 0.9;
            for w in &mut me.waits { if w.age == 0 { w.m.felt = me.feels; } if w.age < LATER { w.m.rest += ON.powi(w.age as i32) * me.feels; } w.age += 1; }
            while me.waits.first().map_or(false, |w| w.age > LATER) {
                let mut w = me.waits.remove(0); self.w.tell(2, w.m.felt, me.head.next.say(&me.head.stand(&w.m.real))[0]);
                me.head.went_on(&w.m, 1.0); let s = me.head.lived(&mut w.m, 1.0, &mut l);
                if w.with != NOBODY { let now = self.now; let k = me.knows(w.with, now); k.paid += 0.3 * (s.clamp(-3.0, 3.0) - k.paid); }
                if w.m.strange > me.strange { me.strange = w.m.strange; me.mind = Some(Rc::new(w.m.clone())); }
                me.fresh.push(w.m);
            }
            me.head.imagine(); self.l = l;
        }
    }
    /// See what those one keeps an eye on did, and what came of it; what is on their mind; what is drawn on a thing here.
    fn learn_from_others(&mut self) {
        for c in 0..PLACES { for i in self.places[c].who.clone() {
            let mut l = self.l.clone(); let mut seen: Vec<(Moment, f32)> = vec![]; let me = &self.p[i as usize];
            for e in &me.eyes { if e.on != NOBODY { for m in &self.p[e.on as usize].fresh { seen.push((m.blurred(SEEN, &mut l), SEEN)); } } }
            let j = me.eyes[l.below(EYES)].on; if j != NOBODY { if let Some(m) = &self.p[j as usize].mind { seen.push((m.blurred(SHOWN, &mut l), SHOWN)); } }
            // one thing among those that lie here, that I have, or that somebody has whom I look at
            let j = if j == NOBODY { i } else { j }; let at = l.below(3); let t = match at { 0 => { let t = &self.places[c].lying; if t.is_empty() { None } else { t[l.below(t.len())].drawn.as_ref() } } _ => { let t = &self.p[if at == 1 { i } else { j } as usize].hold; if t.is_empty() { None } else { t[l.below(t.len())].t.drawn.as_ref() } } };
            if let Some(m) = t { if m.who != me.name { self.w.read += 1.0; if self.now > m.when + 160 { self.w.read_old += 1.0; } seen.push((m.blurred(SHOWN, &mut l), SHOWN)); } }
            let me = &mut self.p[i as usize];
            for (mut m, by) in seen { me.head.see(&m, sure(by)); let once = if by == SEEN { 1.0 } else { 0.5 }; me.head.at_once(&m, once); me.head.went_on(&m, once); me.head.lived(&mut m, once, &mut l); if m.strange > me.strange { me.strange = m.strange; me.mind = Some(Rc::new(m)); } }
            self.l = l;
        } }
    }
    /// Whom to keep an eye on: those who brought me something. Somebody new counts as much as those I have, on average.
    fn whom(&mut self, i: u32, c: usize) {
        let w = &self.places[c].who; let n = w.len(); if n < 2 { return; }
        let someone = |l: &mut Luck| loop { let o = w[l.below(n)]; if o != i { return o; } };
        if self.way.mixed { let new: [u32; EYES] = std::array::from_fn(|_| someone(&mut self.l)); let me = &mut self.p[i as usize]; for e in 0..EYES { me.eyes[e] = Eye { on: if new[..e].contains(&new[e]) { NOBODY } else { new[e] }, good: 0.0, n: 0.0 }; } return; }
        let me = &self.p[i as usize]; let o = someone(&mut self.l); if me.eye(o).is_some() { let me = &mut self.p[i as usize]; for e in &mut me.eyes { e.n += 1.0; } return; }
        let rate = |e: &Eye| e.good / e.n.max(1.0);
        let have: Vec<usize> = (0..EYES).filter(|&e| me.eyes[e].on != NOBODY).collect();
        let slot = match (0..EYES).find(|&e| me.eyes[e].on == NOBODY) { Some(e) => Some(e), None => { let mean = have.iter().map(|&e| rate(&me.eyes[e])).sum::<f32>() / EYES as f32; have.iter().copied().filter(|&e| me.eyes[e].n >= 6.0 && rate(&me.eyes[e]) <= mean).min_by(|&x, &y| rate(&me.eyes[x]).total_cmp(&rate(&me.eyes[y]))) } };
        let me = &mut self.p[i as usize]; for e in &mut me.eyes { e.n += 1.0; }
        if let Some(e) = slot { me.eyes[e] = Eye { on: o, good: 0.0, n: 0.0 }; }
    }
    /// nature: bodies are born, grow up, age and die
    fn born_and_die(&mut self) {
        if self.now < FIRST { return; }
        let mut grown = vec![];
        for c in 0..PLACES { let others = self.places[c].who.len() > 1; for i in self.places[c].who.clone() {
            let me = &mut self.p[i as usize]; me.age += 0.25; let hunger = (0.0 - me.fed).max(0.0); let mut k = 0;
            while k < me.kids.len() { me.kids[k] += 0.25; let small = if me.kids[k] < 3.0 { 0.02 } else { 0.003 }; if self.l.chance(small + 0.15 * hunger) { me.kids.swap_remove(k); me.grief += GRIEF; continue; } if me.kids[k] >= GROWN { me.kids.swap_remove(k); grown.push((i, c)); continue; } k += 1; }
            if others && me.age >= 16.0 && me.age < 42.0 && me.fed > 0.5 && me.kids.len() < 6 && self.l.chance(0.03) { me.kids.push(0.0); }
        } }
        let mut gone = vec![];
        for c in 0..PLACES { for &i in &self.places[c].who { let me = &self.p[i as usize]; if me.health <= 0.0 { self.w.died[if me.fed < 0.0 { 1 } else { 2 }] += 1; gone.push((i, c)); } else if self.l.chance(0.0015 + 0.0004 * ((me.age - 40.0) / 9.0).exp()) { self.w.died[0] += 1; gone.push((i, c)); } } }
        for (i, c) in grown { self.grow_up(i, c); }
        for (i, c) in gone {
            // children old enough go on alone; what one had stays where it is
            for a in self.p[i as usize].kids.clone() { if a >= 9.0 { self.grow_up(i, c); } }
            self.places[c].who.retain(|&x| x != i);
            for h in std::mem::take(&mut self.p[i as usize].hold) { self.lay(c, h.t, i); }
            let me = &mut self.p[i as usize]; me.alive = false; me.kids.clear(); me.lean = None; me.waits.clear(); me.fresh.clear(); me.mind = None; self.forget_told(i);
            for x in 0..self.places[c].who.len() { let o = self.places[c].who[x] as usize; if let Some(e) = self.p[o].eye(i) { self.p[o].eyes[e] = Eye { on: NOBODY, good: 0.0, n: 0.0 }; self.p[o].grief += GRIEF * WITH; } }
            for q in &mut self.p { q.known.retain(|k| k.who != i); if q.last.map_or(false, |d| d.to == i) { q.last = None; } }
            self.free.push(i);
        }
    }
    fn grow_up(&mut self, i: u32, c: usize) {
        if self.alive() >= MOST { self.full = true; return; }
        let mut l = self.l.clone(); let now = self.now;
        let head = if self.way.unhanded { Head::new() } else { Head::child(&self.p[i as usize].head, now, &mut l) }; self.l = l;
        let mut k = Person::new(self.names, i, c, GROWN, now, head); self.names += 1; k.eyes[0].on = i; k.days.year = self.p[i as usize].days.year; k.used = self.p[i as usize].used.clone();
        let x = if let Some(x) = self.free.pop() { self.p[x as usize] = k; x } else { self.p.push(k); self.p.len() as u32 - 1 };
        self.places[c].who.push(x); self.w.born += 1;
    }
}
impl World {
    /// Only to look at from outside: how does somebody stand, and what do they foresee of the deeds before them?
    pub fn ask(&self, i: u32) -> String {
        let me = &self.p[i as usize]; let h = &me.head; let base = self.base(i); let c = me.place;
        let mut o = format!("-- {} place {c} with {} age {:.0} fed {:.2} food {:.2} feels {:.2} kids {}; next season {:.2}; stands {:.2};", me.name, self.places[c].who.len(), me.age, me.fed, me.food(), me.feels, me.kids.len(), h.next.say(&h.stand(&base.x))[0], h.how_good(&base.x));
        for (n, k, by) in [("fed", FED, 1.0f32), ("health", HEALTH, 0.3), ("food", FOOD, 0.7), ("lasts", LASTS, 0.5), ("reach", REACH, 0.3), ("pain", PAIN, 1.0), ("tired", SPENT, 0.27), ("warms", BEST, 1.0), ("pleases", BEST + 3, 1.0), ("crowd", CROWD, 0.4), ("kids", KIDS, 0.33)] { let mut y = base.x; y[k] += by; o += &format!(" {n}+{by}: {:+.2}", h.how_good(&y) - h.how_good(&base.x)); }
        o += "\n";
        let mut all: Vec<Deed> = (0..GROWS).map(|b| Deed { kind: WILD, a: HAND, b, to: NOBODY }).collect(); all.push(Deed { kind: REST, a: HAND, b: 0, to: NOBODY }); for &b in &self.places[c].near { all.push(Deed { kind: GO, a: HAND, b, to: NOBODY }); } for a in std::iter::once(HAND).chain(0..me.hold.len()) { for b in 0..me.hold.len() { if a != b { all.push(Deed { kind: WORK, a, b, to: NOBODY }); } } }
        for d in all { let (x, w, _) = self.foresee(i, &base, &d, NOBODY, None); let g = h.how_good(&x);
            let (cr, re) = (x[CROWD] - base.x[CROWD], x[MOOD]); o += &format!("     {:6} {} crowd {cr:+.2} mood {re:.2} food {:.2}>{:.2} reach {:.2}>{:.2} pleases {:.2}>{:.2}; good {:+.2} and besides {:+.2}, unsure {:.2}\n", ["wild", "work", "ground", "pick", "give", "take", "strike", "go", "rest"][d.kind], if d.kind == WILD { let k = self.places[c].wild[d.b].kind; format!("feeds {:.1} force {:.0}", self.kinds[k][FEEDS], self.n.force[k]) } else if d.kind == WORK { let a = if d.a == HAND { [0.0; K] } else { me.hold[d.a].t.v }; let b = &me.hold[d.b].t; let v = self.n.use_on(&a, &b.v, (b.much / 4.0).max(1.0)).unwrap_or(b.v); format!("(really pleases {:.2})", self.n.does(&v)[PLEASES]) } else { String::new() }, base.x[FOOD], x[FOOD], base.x[REACH], x[REACH], base.x[BEST + 3], x[BEST + 3], g - h.how_good(&base.x), w - g, h.unsure(&x, d.kind)); }
        o
    }
}
