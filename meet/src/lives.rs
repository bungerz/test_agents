//! Step 2, people on a land. The same steps as in people.rs, for every single deed: look, foresee, do, be surprised, show.
//! A deed is always "use this on that", or what else a body can do with its hands and feet: pick up, hand over, take, strike, go.
//! Whoever thinks of a deed foresees what will come of it, and how life usually went from there on.
use crate::given::*;
use crate::land::*;
use crate::luck::Luck;
use crate::mind::*;

pub const NOBODY: u32 = u32::MAX;
/// what a body can do; WILD, WORK, GROUND, STRIKE are the same "use a on b" with something wild, a thing, the ground, a person
pub const WILD: u8 = 0;
pub const WORK: u8 = 1;
pub const GROUND_: u8 = 2;
pub const PICK: u8 = 3;
pub const GIVE: u8 = 4;
pub const TAKE: u8 = 5;
pub const STRIKE: u8 = 6;
pub const GO: u8 = 7;
/// as seen from outside: wild food and other wild things apart
pub const SORTS: usize = 9;
/// so many deeds fit into a season
pub const ACTS: usize = 3;
/// so many seasons the first people grow up before anybody can die or be born
pub const YOUNG: u32 = 40;
pub fn young() -> u32 { std::env::var("YOUNG").ok().and_then(|x| x.parse().ok()).unwrap_or(YOUNG) }
/// more people than this don't fit into the computer's plan (told if it is ever reached)
pub const MOST: usize = 900;
const LOOK: usize = 11;
const RAW: usize = 31;
/// how things stand: 1, what I see, and the same mixed
pub const STAND: usize = 64;
const PAIR: usize = 1 + K + 2 * K * K;
const REACH: usize = 40;
const SHOW: usize = 24;
const WHENCE: usize = 16;
const FEEL: usize = 8;
const NEW_THOUGHTS: usize = 5;
const OWN: usize = 6;
const WALK: usize = 3;

#[derive(Clone, Copy, Debug)]
pub struct Can { pub look: bool, pub faces: bool, pub right: bool, pub traces: bool, /// a check from outside: everybody only takes the wild food that promises most
    pub gather: bool }
pub const ALL: Can = Can { look: true, faces: true, right: true, traces: true, gather: false };

#[derive(Clone, Copy, Debug)]
pub struct Inborn { pub feels: f32, pub back: f32, pub ahead: f32, pub curious: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Held { pub t: Thing, pub d: [f32; DOES] }
#[derive(Clone, Copy, Debug)]
pub struct Deed { pub kind: u8, pub a: usize, pub b: usize, pub to: u32 }
pub const HAND: usize = usize::MAX;
/// a deed as one remembers it or sees it: with things like these
#[derive(Clone, Copy, Debug)]
pub struct Done { pub kind: u8, pub a: V, pub b: V, pub to: u32 }
const NOTHING: Done = Done { kind: 255, a: [0.0; K], b: [0.0; K], to: 0 };
#[derive(Clone, Copy, Debug)]
pub struct Eye { pub on: u32, pub use_: f32, pub n: f32 }
#[derive(Clone, Copy)]
struct Worked { a: V, b: V, by: V, there: bool }

#[derive(Clone)]
pub struct Person {
    pub alive: bool, pub place: usize, pub age: f32, pub inborn: Inborn,
    pub health: f32, pub pain: f32, pub fed: f32, pub kids: Vec<f32>, pub hold: Vec<Held>,
    // what one has learned: what comes of a on b; how much one gets; what a thing does to a body; how life goes on; what faces a deed brings; how a thing came about
    pub comes: Foretell<PAIR, K>, pub reach: Foretell<REACH, 1>, pub feel: Foretell<FEEL, DOES>, pub life: Foretell<STAND, { STAND + 2 }>, /// how life goes on from here, on average over the time one looks ahead: one's own foretelling, walked on and on
    pub goes: [[f32; STAND]; 2], felt_most: f32, was: Option<Box<[f32; STAND]>>, pub show: Foretell<SHOW, 1>, pub whence: Foretell<WHENCE, { 2 * K }>, pub catches: Foretell<4, 1>,
    pub fights: Foretell<4, 2>,
    pub lack: f32, pub burnt: f32, pub liked: f32, pub eyes: [Eye; EYES], pub seen_by: f32, been: [[f32; LOOK]; PLACES], known: u32,
    own: [Done; OWN], pub last: Done, worked: Worked, all: f32,
    lesson: Option<Box<([f32; STAND], [f32; STAND + 2])>>,
    shown: f32, times: f32, shows: f32, pub feels: f32, grief: f32, pub deeds: u32, pub reach_now: f32,
}
pub struct World {
    pub n: Nature, pub places: Vec<Place>, pub p: Vec<Person>, free: Vec<u32>, pub can: Can, l: Luck, pub now: u32, young: u32, turn: usize, mixes: Box<[[f32; 32]; 32]>, kinds: [[f32; DOES]; KINDS],
    pub did: [[f32; SORTS]; PLACES], pub deepest: u16, pub made: u64, pub full: bool, pub dead: [u32; 4],
}

fn soft(x: f32) -> f32 { x / (1.0 + x.abs()) }
fn pair(a: &V, b: &V) -> [f32; PAIR] {
    let mut x = [0.0; PAIR]; x[0] = 1.0;
    for q in 0..K { x[1 + q] = b[q]; for p in 0..K { let d = a[p] - b[q]; x[1 + K + p * K + q] = (d > 0.0) as u8 as f32; x[1 + K + K * K + p * K + q] = soft(3.0 * d); } }
    x
}
fn reaching(a: &V, w: &V, winter: bool) -> [f32; REACH] {
    let mut x = [0.0; REACH]; x[0] = 1.0; x[1] = winter as u8 as f32;
    for p in 0..K { x[2 + p] = a[p]; x[2 + K + p] = w[p]; for q in 0..K { x[2 + 2 * K + p * K + q] = a[p] * w[q]; } }
    x
}
fn touch(v: &V) -> [f32; FEEL] { let mut x = [0.0; FEEL]; x[0] = 1.0; x[1..1 + K].copy_from_slice(v); x }
fn far(a: &V, b: &V) -> f32 { let mut s = 0.0; for k in 0..K { s += (a[k] - b[k]) * (a[k] - b[k]); } s }

/// What somebody has, taken together.
#[derive(Clone, Copy)]
struct Has { food: f32, lasts: f32, best: [f32; 4], top: V, reach: f32 }
impl Has {
    fn none() -> Has { Has { food: 0.0, lasts: 0.0, best: [0.0; 4], top: [-1.0; K], reach: 0.0 } }
    #[inline]
    fn add(&mut self, v: &V, much: f32, d: &[f32; DOES]) {
        if d[FEEDS] > 0.0 { let f = d[FEEDS] * much; self.food += f; let k = 1.0 - d[ROTS].clamp(0.0, 1.0); self.lasts += f * k * k; }
        for i in 0..4 { self.best[i] = self.best[i].max(d[WARMS + i]); }
        for k in 0..K { self.top[k] = self.top[k].max(v[k]); }
    }
}
/// What would come of a deed, for me, and if all did it, me too.
struct Seen { me: [f32; RAW], all: [f32; RAW], show: [f32; SHOW] }

impl Person {
    fn new(place: usize, inborn: Inborn) -> Person {
        Person { alive: true, place, age: 14.0, inborn, health: 1.0, pain: 0.0, fed: 1.0, kids: vec![], hold: vec![], comes: Foretell::wide(), reach: Foretell::wide(), feel: Default::default(), life: Foretell::wide(),
            show: Foretell::wide(), whence: Foretell::wide(), catches: Default::default(), fights: Default::default(), lack: 0.0, burnt: 0.0, liked: 0.0, eyes: [Eye { on: NOBODY, use_: 0.0, n: 0.0 }; EYES], seen_by: 0.0, been: [[0.0; LOOK]; PLACES], known: 0,
            own: [NOTHING; OWN], last: NOTHING, worked: Worked { a: [0.0; K], b: [0.0; K], by: [0.0; K], there: false }, all: 0.0, goes: [[0.0; STAND]; 2], felt_most: 1.0, was: None, lesson: None,
            shown: 0.0, times: 0.0, shows: 0.0, feels: 0.0, grief: 0.0, deeds: 0, reach_now: 0.0 }
    }
    fn need(&self) -> f32 { self.inborn.feels * self.lack.min(20.0).exp() }
    fn ahead(&self) -> f32 { self.inborn.ahead.max(2.0) }
    fn say(&self, x: &[f32; STAND]) -> [f32; 2] { [dot(&self.goes[0], x), dot(&self.goes[1], x)] }
    fn strength(&self) -> f32 { self.health + self.hold.iter().fold(0.0, |m, h| f32::max(m, h.d[HURTS])) }
    /// How much I would get here with this.
    fn gets(&self, a: &V, w: &Wild, v: &V, winter: bool) -> f32 { (dot(&self.reach.w[0], &reaching(a, v, winter)).min(4.0).exp() * (w.stock / w.room)).min(w.stock * 0.2) }
}

impl World {
    pub fn new(seed: u64, life: u64, can: Can) -> World {
        let n = Nature::new(seed);
        let mut places = n.places();
        let mut l = Luck(crate::luck::mix(seed, life, 0x71FE));
        let mut fix = Luck(12345);
        let mut mixes = Box::new([[0.0; 32]; 32]);
        for r in mixes.iter_mut() { for x in r.iter_mut() { *x = 0.35 * fix.bell(); } }
        let kinds = std::array::from_fn(|k| n.does(&n.raw[k]));
        let start = Inborn { feels: FEELS, back: BACK, ahead: AHEAD, curious: CURIOUS };
        let mut p = vec![];
        // three small camps, always at the same places of this land
        let mut at = Luck(crate::luck::mix(seed, 5, 5));
        let mut homes: Vec<usize> = (0..PLACES).collect();
        at.mixup(&mut homes);
        for &c in &homes[..3] { for _ in 0..10 { let mut q = Person::new(c, vary(start, start, &mut l)); q.age = 14.0 + 16.0 * l.unit(); places[c].who.push(p.len() as u32); p.push(q); } }
        World { n, places, p, free: vec![], can, l, now: 0, young: young(), turn: 0, mixes, kinds, did: [[0.0; SORTS]; PLACES], deepest: 0, made: 0, full: false, dead: [0; 4] }
    }
    pub fn alive(&self) -> usize { self.places.iter().map(|c| c.who.len()).sum() }

    fn row(&self, raw: &[f32; RAW]) -> [f32; STAND] {
        let mut x = [0.0f32; STAND]; x[0] = 1.0; x[1..32].copy_from_slice(raw);
        let mut head = [0.0f32; 32]; head.copy_from_slice(&x[..32]);
        for i in 0..32 { x[32 + i] = soft(dot(&self.mixes[i], &head)); }
        x
    }
    /// What a place looks like.
    fn looks(&self, c: usize) -> [f32; LOOK] {
        let p = &self.places[c];
        let mut o = [0.0; LOOK];
        let (mut food, mut other) = (0.0, 0.0);
        for w in &p.wild { let f = self.kinds[w.kind][FEEDS]; if f > 0.2 { food += f * w.stock; } else { other += w.stock; } }
        o[0] = (food * 0.02).ln_1p(); o[1] = (other * 0.02).ln_1p();
        o[2..2 + K].copy_from_slice(&p.ground);
        let (mut lie, mut fine) = (0.0f32, 0.0f32);
        for t in &p.lying { let d = self.n.does(&t.v); if d[FEEDS] > 0.0 { lie += d[FEEDS] * t.much; } fine = fine.max(d[PLEASES]).max(d[WARMS]); }
        o[7] = lie.ln_1p(); o[8] = soft(fine); o[9] = p.winter; o[10] = (p.who.len() as f32).ln_1p() * 0.5;
        o
    }
    fn raw(&self, me: &Person, h: &Has, look: &[f32; LOOK]) -> [f32; RAW] {
        let mut r = [0.0; RAW];
        r[0] = me.health; r[1] = me.pain; r[2] = me.fed; r[3] = h.food.ln_1p(); r[4] = h.lasts.ln_1p();
        r[5] = h.best[0].min(1.5); r[6] = h.best[1].ln_1p(); r[7] = h.best[2].ln_1p(); r[8] = h.best[3].ln_1p();
        for k in 0..K { r[9 + k] = h.top[k].max(-1.0); }
        r[14] = me.kids.len() as f32 / 3.0; r[15] = me.age / 50.0; r[16] = me.liked; r[17] = h.reach.ln_1p();
        let s = std::f32::consts::TAU * (self.now as f32 + self.turn as f32 / ACTS as f32) / SEASONS as f32;
        r[18] = s.sin(); r[19] = s.cos();
        r[20..31].copy_from_slice(look);
        r
    }
    fn has(&self, me: &Person, without: usize) -> Has {
        let mut h = Has::none();
        for (i, x) in me.hold.iter().enumerate() { if i != without { h.add(&x.t.v, x.t.much, &x.d); } }
        h
    }
    /// The most food I could get here in one go, with the best I have.
    fn best_reach(&self, me: &Person, extra: Option<&V>, only: bool) -> f32 {
        let winter = self.now % SEASONS == 3;
        let mut m = 0.0f32;
        for w in &self.places[me.place].wild { let f = self.kinds[w.kind][FEEDS]; if f > 0.2 {
            if let Some(a) = extra { m = m.max(f * me.gets(a, w, &self.n.raw[w.kind], winter)); }
            if !only { m = m.max(f * me.gets(&[0.0; K], w, &self.n.raw[w.kind], winter)); for h in &me.hold { m = m.max(f * me.gets(&h.t.v, w, &self.n.raw[w.kind], winter)); } }
        } }
        m
    }
    /// What would come of this?
    fn foresee(&self, i: u32, d: &Deed, has: &Has, look: &[f32; LOOK], bold: f32, l: &mut Luck) -> Seen {
        let me = &self.p[i as usize];
        let place = &self.places[me.place];
        let n = place.who.len() as f32;
        let winter = self.now % SEASONS == 3;
        let hand = [0.0; K];
        let a = if d.a == HAND { &hand } else { &me.hold[d.a].t.v };
        let base = self.raw(me, has, look);
        let (mut mine, mut all) = (*has, *has);
        let (mut lm, mut la) = (*look, *look);
        let mut s = [0.0f32; SHOW];
        s[0] = 1.0; s[1 + d.kind as usize] = 1.0;
        let fancy = |v: &V, much: f32, h: &mut Has| -> [f32; DOES] { let e = me.feel.say(&touch(v)); h.add(v, much, &e); e };
        let (mut pain_me, mut pain_all) = (0.0, 0.0);
        match d.kind {
            WILD => {
                let w = &place.wild[d.b]; let v = &self.n.raw[w.kind];
                let m = me.gets(a, w, v, winter);
                let e = &self.kinds[w.kind];
                mine.add(v, m, e); all.add(v, m, e);
                let f = e[FEEDS]; let (at, per) = if f > 0.2 { (0, f) } else { (1, 1.0) };
                let was = look[at].exp_m1() * 50.0;
                lm[at] = ((was - per * m).max(0.0) * 0.02).ln_1p(); la[at] = ((was - per * m * n).max(0.0) * 0.02).ln_1p();
                s[9] = (m * n / (1.0 + w.stock)).min(3.0);
            }
            WORK | GROUND_ => {
                let (b, much, large) = if d.kind == WORK { let b = &me.hold[d.b].t; (b.v, b.much, (b.much / 4.0).max(1.0)) } else { (place.ground, 0.0, GROUND) };
                let x = pair(a, &b);
                let say = me.comes.say(&x);
                let doubt = bold * me.comes.unsure(&x);
                let mut c = b;
                for k in 0..K { c[k] += (say[k] + doubt * me.comes.off[k] * l.bell()) / large; }
                if d.kind == WORK {
                    mine = self.has(me, d.b); mine.reach = has.reach;
                    let e = fancy(&c, much, &mut mine); fancy(&c, much, &mut all);
                    if e[FEEDS] < 0.3 { let r = self.best_reach(me, Some(&c), true); mine.reach = mine.reach.max(r); all.reach = all.reach.max(r); }
                } else { for k in 0..K { lm[2 + k] = c[k]; la[2 + k] = b[k] + (c[k] - b[k]) * n; s[11] += (c[k] - b[k]).abs() * GROUND * 0.2; } }
            }
            PICK => { let t = &place.lying[d.b]; let e = self.n.does(&t.v); mine.add(&t.v, t.much, &e); all.add(&t.v, t.much, &e); if e[FEEDS] > 0.0 { lm[7] = 0.0; la[7] = 0.0; } else { la[8] = 0.0; } }
            GIVE => { let h = &me.hold[d.a]; mine = self.has(me, d.a); mine.reach = has.reach; let left = h.t.much - 2.0; if left > 0.05 { mine.add(&h.t.v, left, &h.d); }
                let o = &self.p[d.to as usize]; s[10] = (h.d[FEEDS].max(0.0) * h.t.much.min(2.0)).ln_1p(); s[12] = soft(h.d[PLEASES].max(h.d[WARMS]).max(0.0)); s[13] = o.pain.min(2.0); s[14] = (1.0 - o.fed).max(0.0); s[15] = s[10] * s[14]; }
            TAKE => {
                let o = &self.p[d.to as usize]; let h = &o.hold[d.b];
                let f = me.fights.say(&[1.0, me.strength(), o.strength(), 0.0]); let win = f[0].clamp(0.0, 1.0);
                mine.add(&h.t.v, h.t.much.min(2.0) * win, &h.d); pain_me = f[1].max(0.0); pain_all = 2.0 * pain_me;
                s[10] = (h.d[FEEDS].max(0.0) * h.t.much.min(2.0)).ln_1p(); s[14] = (1.0 - o.fed).max(0.0); s[16] = win;
            }
            STRIKE => { let hurts = 0.3 + if d.a == HAND { 0.0 } else { me.hold[d.a].d[HURTS].max(0.0) }; pain_all = hurts; s[13] = hurts.min(3.0); }
            _ => { lm = if me.known >> d.b & 1 == 1 { me.been[d.b] } else { let mut x = *look; for v in &mut x { *v += 0.3 * bold * l.bell(); } x }; la = lm; }
        }
        let mut me_ = self.raw(me, &mine, &lm); let mut al = self.raw(me, &all, &la);
        me_[1] += pain_me; al[1] += pain_all;
        // my own view of it, were I not the one who does it, foretells a good deal of what the others will show
        s[17] = me.liked; s[18] = n.ln() * 0.2; s[19] = base[3]; s[20] = look[0];
        Seen { me: me_, all: al, show: s }
    }
    /// All that comes to mind now, and the best of it.
    fn choose(&mut self, i: u32, look: &[f32; LOOK]) -> Option<(Deed, Done, [f32; SHOW], f32, f32, f32, f32)> {
        let mut l = self.l.clone();
        let me = &self.p[i as usize];
        let mut has = self.has(me, HAND);
        has.reach = self.best_reach(me, None, false);
        let need = if self.can.faces { me.need() } else { 0.0 };
        let bold = me.inborn.curious * (-me.burnt).exp();
        let part = 1.0 / (me.ahead() * ACTS as f32);
        if self.can.gather {
            let mut m = (f32::MIN, 0);
            for (k, w) in self.places[me.place].wild.iter().enumerate() { let v = self.kinds[w.kind][FEEDS] * self.n.takes(None, w, self.now); if v > m.0 { m = (v, k); } }
            let d = Deed { kind: WILD, a: HAND, b: m.1, to: NOBODY };
            let s = self.foresee(i, &d, &has, look, 0.0, &mut l); let done = self.done(i, &d);
            return Some((d, done, s.show, 0.0, 0.0, 0.0, part));
        }
        let mut best: Option<(Deed, [f32; SHOW], f32, f32, f32)> = None; // with doubt
        let mut sure = f32::MIN;
        let mut per = [f32::MIN; EYES + 1];
        let mut pick: Vec<(Deed, usize)> = Vec::with_capacity(16);
        for _ in 0..4 { let o = &me.own[l.below(OWN)]; if o.kind != 255 { if let Some(d) = self.like(i, o, &mut l) { pick.push((d, EYES)); } } }
        for (e, y) in me.eyes.iter().enumerate() { if y.on != NOBODY { let o = &self.p[y.on as usize].last; if o.kind != 255 { if let Some(d) = self.like(i, o, &mut l) { pick.push((d, e)); } } } }
        if self.can.traces { if let Some(d) = self.how(i, &mut l) { pick.push((d, EYES)); } }
        for _ in 0..NEW_THOUGHTS { if let Some(d) = self.think(i, &mut l) { pick.push((d, EYES)); } }
        for (d, from) in pick {
            let s = self.foresee(i, &d, &has, look, bold, &mut l);
            let x = self.row(&s.me);
            let v = me.say(&x);
            // before I know how life goes on, what I am unsure of counts for nothing either way
            let known = v[0] + need * (v[1] + part * dot(&me.show.w[0], &s.show).clamp(-3.0, 3.0));
            let doubt = bold * me.life.off[0] * me.life.unsure(&x) * l.bell();
            if known > per[from] { per[from] = known; }
            sure = sure.max(known);
            if best.as_ref().map_or(true, |b| known + doubt > b.2) {
                let y = self.row(&s.all);
                let all = dot(&me.goes[0], &y);
                best = Some((d, s.show, known + doubt, known, all));
            }
        }
        self.l = l;
        // how much better is the best that somebody I look at has brought me to?
        let back = me.inborn.back.max(2.0);
        let me = &mut self.p[i as usize];
        for e in 0..EYES { if me.eyes[e].on != NOBODY { let other = (0..=EYES).filter(|&o| o != e).fold(f32::MIN, |m, o| m.max(per[o])); let g = if per[e] > f32::MIN && other > f32::MIN { (per[e] - other).max(0.0) } else { 0.0 }; let y = &mut me.eyes[e]; y.n += 1.0; y.use_ += (g - y.use_) * (1.0 / y.n).max(1.0 / back); } }
        let (d, s, _, known, all) = best?;
        let done = self.done(i, &d);
        Some((d, done, s, known, sure, all, part))
    }
    fn done(&self, i: u32, d: &Deed) -> Done {
        let me = &self.p[i as usize]; let place = &self.places[me.place];
        let a = if d.a == HAND { [0.0; K] } else { me.hold[d.a].t.v };
        let b = match d.kind { WILD => self.n.raw[place.wild[d.b].kind], WORK => me.hold[d.b].t.v, GROUND_ => place.ground, PICK => place.lying[d.b].v, TAKE => self.p[d.to as usize].hold[d.b].t.v, _ => a };
        Done { kind: d.kind, a, b, to: if d.kind == GO { d.b as u32 } else { d.to } }
    }
    fn someone(&self, i: u32, l: &mut Luck) -> u32 { let w = &self.places[self.p[i as usize].place].who; if w.len() < 2 { return NOBODY; } loop { let o = w[l.below(w.len())]; if o != i { return o; } } }
    /// Something new, by chance.
    fn think(&self, i: u32, l: &mut Luck) -> Option<Deed> {
        let me = &self.p[i as usize]; let place = &self.places[me.place];
        let n = me.hold.len();
        let some = |l: &mut Luck| { let x = l.below(n + 1); if x == n { HAND } else { x } };
        let kind = l.below(8) as u8;
        let mut d = Deed { kind, a: HAND, b: 0, to: NOBODY };
        match kind {
            WILD => { d.a = some(l); d.b = l.below(GROWS); }
            WORK => { if n == 0 { return None; } d.a = some(l); d.b = l.below(n); if d.a == d.b { return None; } }
            GROUND_ => { if n == 0 { return None; } d.a = l.below(n); }
            PICK => { if place.lying.is_empty() { return None; } d.b = l.below(place.lying.len()); }
            GIVE => { if n == 0 { return None; } d.a = l.below(n); d.to = self.someone(i, l); if d.to == NOBODY { return None; } }
            TAKE => { d.to = self.someone(i, l); if d.to == NOBODY { return None; } let h = self.p[d.to as usize].hold.len(); if h == 0 { return None; } d.b = l.below(h); }
            STRIKE => { d.a = some(l); d.to = self.someone(i, l); if d.to == NOBODY { return None; } }
            _ => { d.b = place.near[l.below(place.near.len())]; }
        }
        Some(d)
    }
    fn nearest(&self, i: u32, v: &V, not: usize) -> usize {
        let mut m = (if not == HAND { f32::MAX } else { far(v, &[0.0; K]) }, HAND);
        for (k, h) in self.p[i as usize].hold.iter().enumerate() { if k != not { let f = far(v, &h.t.v); if f < m.0 { m = (f, k); } } }
        m.1
    }
    /// The same as this, with what I have.
    fn like(&self, i: u32, o: &Done, l: &mut Luck) -> Option<Deed> {
        let me = &self.p[i as usize]; let place = &self.places[me.place];
        let mut d = Deed { kind: o.kind, a: HAND, b: 0, to: NOBODY };
        let with = |not: usize| { let mut m = (far(&o.a, &[0.0; K]), HAND); for (k, h) in me.hold.iter().enumerate() { if k != not { let f = far(&o.a, &h.t.v); if f < m.0 { m = (f, k); } } } m.1 };
        let who = |l: &mut Luck| if o.to != NOBODY && o.to != i && self.p[o.to as usize].alive && self.p[o.to as usize].place == me.place { o.to } else { self.someone(i, l) };
        match o.kind {
            WILD => { d.a = with(HAND - 1); let mut m = f32::MAX; for (k, w) in place.wild.iter().enumerate() { let f = far(&o.b, &self.n.raw[w.kind]); if f < m { m = f; d.b = k; } } }
            WORK => { d.b = self.nearest(i, &o.b, HAND); if d.b == HAND { return None; } d.a = with(d.b); }
            GROUND_ => { d.a = with(HAND - 1); if d.a == HAND { return None; } }
            PICK => { if place.lying.is_empty() { return None; } let mut m = f32::MAX; for (k, t) in place.lying.iter().enumerate() { let f = far(&o.b, &t.v); if f < m { m = f; d.b = k; } } }
            GIVE => { d.a = with(HAND - 1); d.to = who(l); if d.a == HAND || d.to == NOBODY { return None; } }
            TAKE => { d.to = who(l); if d.to == NOBODY { return None; } let h = &self.p[d.to as usize].hold; if h.is_empty() { return None; } let mut m = f32::MAX; for (k, t) in h.iter().enumerate() { let f = far(&o.b, &t.t.v); if f < m { m = f; d.b = k; } } }
            STRIKE => { d.a = with(HAND - 1); d.to = who(l); if d.to == NOBODY { return None; } }
            _ => { d.b = o.to as usize; if !place.near.contains(&d.b) { return None; } }
        }
        Some(d)
    }
    /// Here is a thing I see. How may it have come about? The same foretelling, backwards.
    fn how(&self, i: u32, l: &mut Luck) -> Option<Deed> {
        let me = &self.p[i as usize]; let place = &self.places[me.place];
        if me.hold.len() < 2 { return None; }
        let t = if !place.lying.is_empty() && l.chance(0.5) { place.lying[l.below(place.lying.len())] } else { let o = self.someone(i, l); if o == NOBODY { return None; } let h = &self.p[o as usize].hold; if h.is_empty() { return None; } h[l.below(h.len())].t };
        if t.trace == [0.0; TRACE] { return None; }
        let y = me.whence.say(&tell(&t));
        let (mut a, mut b) = ([0.0; K], [0.0; K]); a.copy_from_slice(&y[..K]); b.copy_from_slice(&y[K..]);
        let b = self.nearest(i, &b, HAND); if b == HAND { return None; }
        Some(Deed { kind: WORK, a: self.nearest(i, &a, b), b, to: NOBODY })
    }

    /// Something comes into my hands. What there is no room for, I let go: what I would miss least.
    fn get(&mut self, i: u32, t: Thing, look: &[f32; LOOK]) {
        let c = self.p[i as usize].place;
        let d = self.n.does(&t.v);
        let me = &mut self.p[i as usize];
        me.feel.learn(&touch(&t.v), &d, 1e4);
        if let Some(h) = me.hold.iter_mut().find(|h| far(&h.t.v, &t.v) < 1e-6) { h.t.much += t.much; h.t.steps = h.t.steps.max(t.steps); }
        else { me.hold.push(Held { t, d }); }
        if self.p[i as usize].hold.len() > HOLD {
            let me = &self.p[i as usize];
            let need = if self.can.faces { me.need() } else { 0.0 };
            let mut m = (f32::MIN, 0);
            for k in 0..me.hold.len() { let mut h = self.has(me, k); h.reach = 0.0; for (q, x) in me.hold.iter().enumerate() { if q != k { for w in &self.places[c].wild { let f = self.kinds[w.kind][FEEDS]; if f > 0.2 { h.reach = h.reach.max(f * me.gets(&x.t.v, w, &self.n.raw[w.kind], false)); } } } }
                let v = me.say(&self.row(&self.raw(me, &h, look))); let v = v[0] + need * v[1]; if v > m.0 { m = (v, k); } }
            let x = self.p[i as usize].hold.swap_remove(m.1);
            self.lay(c, x.t);
        }
        let me = &mut self.p[i as usize];
        let all: f32 = me.hold.iter().map(|h| h.t.much).sum();
        if all > CARRY { let k = (0..me.hold.len()).max_by(|&x, &y| me.hold[x].t.much.total_cmp(&me.hold[y].t.much)).unwrap(); let over = (all - CARRY).min(me.hold[k].t.much * 0.9); let mut x = me.hold[k].t; me.hold[k].t.much -= over; x.much = over; self.lay(c, x); }
    }
    fn lay(&mut self, c: usize, t: Thing) { let l = &mut self.places[c].lying; if let Some(x) = l.iter_mut().find(|x| far(&x.v, &t.v) < 1e-6) { x.much += t.much; } else { l.push(t); } }

    fn act(&mut self, i: u32) {
        let c = self.p[i as usize].place;
        let look = self.looks(c);
        let Some((d, done, show, known, sure, all, part)) = self.choose(i, &look) else { return };
        let winter = self.now % SEASONS == 3;
        let me = &self.p[i as usize];
        let a = if d.a == HAND { [0.0; K] } else { me.hold[d.a].t.v };
        let steps = if d.a == HAND { 0 } else { me.hold[d.a].t.steps };
        let back = me.inborn.back;
        // before: how do those around stand? (the one it is done to feels what it really does)
        let to = d.to;
        let before = if to != NOBODY { self.stands(to, &look) } else { 0.0 };
        let mut sort = d.kind as usize + 1;
        // it takes place
        match d.kind {
            WILD => {
                let w = self.places[c].wild[d.b];
                let m = self.n.takes(if d.a == HAND { None } else { Some(&a) }, &w, self.now);
                self.places[c].wild[d.b].stock -= m;
                let v = self.n.raw[w.kind];
                if self.kinds[w.kind][FEEDS] > 0.2 { sort = 0; }
                if m > 0.01 { let y = (m / (w.stock / w.room).max(1e-3)).ln(); self.p[i as usize].reach.learn(&reaching(&a, &v, winter), &[y], 1e4); self.wear(i, d.a); self.get(i, Thing { v, much: m, trace: [0.0; TRACE], steps: 0 }, &look); }
            }
            WORK => {
                let b = self.p[i as usize].hold[d.b].t; let large = (b.much / 4.0).max(1.0);
                let r = self.n.use_on(&a, &b.v, large);
                let mut by = [0.0; K];
                if let Some(v) = r {
                    for k in 0..K { by[k] = (v[k] - b.v[k]) * large; }
                    let t = Thing { v, much: b.much, trace: if self.can.traces { self.n.trace(&a, &b.v) } else { [0.0; TRACE] }, steps: b.steps.max(steps) + 1 };
                    self.deepest = self.deepest.max(t.steps); self.made += 1;
                    let me = &mut self.p[i as usize];
                    let mut y = [0.0; 2 * K]; y[..K].copy_from_slice(&a); y[K..].copy_from_slice(&b.v);
                    if self.can.traces { me.whence.learn(&tell(&t), &y, 1e4); }
                    me.hold[d.b].t.much = 0.0;
                    self.wear(i, d.a);
                    self.p[i as usize].hold.retain(|h| h.t.much > 0.0);
                    self.get(i, t, &look);
                } else { self.wear(i, d.a); }
                let me = &mut self.p[i as usize];
                me.comes.learn(&pair(&a, &b.v), &by, 1e4); me.worked = Worked { a, b: b.v, by, there: true };
            }
            GROUND_ => {
                let b = self.places[c].ground;
                let mut by = [0.0; K];
                if let Some(v) = self.n.use_on(&a, &b, GROUND) { for k in 0..K { by[k] = (v[k] - b[k]) * GROUND; } self.places[c].ground = v; }
                self.wear(i, d.a);
                let me = &mut self.p[i as usize];
                me.comes.learn(&pair(&a, &b), &by, 1e4); me.worked = Worked { a, b, by, there: true };
            }
            PICK => { let t = self.places[c].lying.swap_remove(d.b); self.get(i, t, &look); }
            GIVE => { let t = self.part_with(i, d.a); self.get(to, t, &look); }
            TAKE => {
                let (x, y) = (self.p[i as usize].strength(), self.p[to as usize].strength());
                let win = self.l.chance(1.0 / (1.0 + (-1.5 * (x - y)).exp()));
                let hurt = 0.3 * self.l.unit();
                let mine = if win { hurt } else { hurt + 0.4 * y };
                self.p[i as usize].fights.learn(&[1.0, x, y, 0.0], &[win as u8 as f32, mine], back);
                self.p[i as usize].pain += mine; self.p[to as usize].pain += if win { hurt + 0.2 * x } else { hurt };
                if win { let t = self.part_with(to, d.b); self.get(i, t, &look); }
            }
            STRIKE => { let hurts = 0.3 + if d.a == HAND { 0.0 } else { self.p[i as usize].hold[d.a].d[HURTS].max(0.0) }; self.p[to as usize].pain += hurts; self.wear(i, d.a); }
            _ => {
                sort = 8;
                self.p[i as usize].been[c] = look; self.p[i as usize].known |= 1 << c;
                self.places[c].who.retain(|&x| x != i); self.places[d.b].who.push(i);
                let me = &mut self.p[i as usize]; me.place = d.b;
                for e in &mut me.eyes { e.on = NOBODY; }
                for x in 0..self.p.len() { if self.p[x].alive && self.p[x].place == c { for e in &mut self.p[x].eyes { if e.on == i { *e = Eye { on: NOBODY, use_: 0.0, n: 0.0 }; } } } }
            }
        }
        self.did[c][sort] += 1.0;
        // those around see it, and show what it means to them
        let n = self.places[c].who.len();
        let scale = self.p[i as usize].inborn.ahead.max(2.0) * ACTS as f32;
        let (mut shown, mut m) = (0.0, 0.0);
        if to != NOBODY { let now = self.looks(c); let f = ((self.stands(to, &now) - before) * scale).clamp(-3.0, 3.0); shown += f; m += 1.0; }
        if d.kind != GO && n > 1 {
            for _ in 0..5.min(n - 1) { let o = self.places[c].who[self.l.below(n)]; if o == i || o == to { continue; } shown += self.means(o, &done, &d, &look, scale); m += 1.0; }
        }
        if m > 0.0 { shown /= m; }
        let me = &mut self.p[i as usize];
        me.shown += shown; me.times += 1.0; me.liked += USUAL / ACTS as f32 * (shown - me.liked);
        if m > 0.0 { me.show.learn(&show, &[shown], back); }
        me.all = all; me.last = done; me.deeds += 1;
        let k = self.l.below(OWN); me.own[k] = done;
        // was it worth trying, against the best I was sure of?
        if known < sure { let now = self.looks(self.p[i as usize].place); let v = self.stands(i, &now) + if self.can.faces { self.p[i as usize].need() * part * shown } else { 0.0 }; let me = &mut self.p[i as usize]; me.burnt = (me.burnt + sure - v).max(0.0); }
    }
    /// How life looks to somebody now.
    fn stands(&self, i: u32, look: &[f32; LOOK]) -> f32 { let me = &self.p[i as usize]; let mut h = self.has(me, HAND); h.reach = self.best_reach(me, None, false); let need = if self.can.faces { me.need() } else { 0.0 }; let v = me.say(&self.row(&self.raw(me, &h, look))); v[0] + need * v[1] }
    /// What does it mean to me, who only sees it? If we all did like this, me too, against what I did last, and what I don't know may turn out well.
    fn means(&mut self, o: u32, seen: &Done, d: &Deed, look: &[f32; LOOK], scale: f32) -> f32 {
        let me = &self.p[o as usize];
        let has = self.has(me, HAND);
        let place = &self.places[me.place];
        let n = place.who.len() as f32;
        let (mut h, mut l) = (has, *look);
        let winter = self.now % SEASONS == 3;
        h.reach = 1.0; // the same on both sides
        let mut pain = 0.0;
        match d.kind {
            WILD => { let w = &place.wild[d.b]; let v = &self.n.raw[w.kind]; let m = me.gets(&seen.a, w, v, winter); let e = &self.kinds[w.kind]; h.add(v, m, e); let f = e[FEEDS]; let (at, per) = if f > 0.2 { (0, f) } else { (1, 1.0) }; l[at] = ((look[at].exp_m1() * 50.0 - per * m * n).max(0.0) * 0.02).ln_1p(); }
            WORK => { let y = me.comes.say(&pair(&seen.a, &seen.b)); let mut c = seen.b; for k in 0..K { c[k] += y[k]; } let e = me.feel.say(&touch(&c)); h.add(&c, 1.0, &e); }
            GROUND_ => { let y = me.comes.say(&pair(&seen.a, &seen.b)); for k in 0..K { l[2 + k] += y[k] / GROUND * n; } }
            PICK => { let e = self.n.does(&seen.b); h.add(&seen.b, 1.0, &e); if e[FEEDS] > 0.0 { l[7] = 0.0; } else { l[8] = 0.0; } }
            TAKE => { pain = 2.0 * me.fights.say(&[1.0, me.strength(), me.strength(), 0.0])[1].max(0.0); }
            STRIKE => { let e = me.feel.say(&touch(&seen.a)); pain = 0.3 + if d.a == HAND { 0.0 } else { e[HURTS].max(0.0) }; }
            _ => {}
        }
        let mut r = self.raw(me, &h, &l); r[1] += pain;
        let x = self.row(&r);
        let v = dot(&me.goes[0], &x) - me.all;
        (v * scale).clamp(-3.0, 3.0)
    }
    fn wear(&mut self, i: u32, a: usize) { if a != HAND { let h = &mut self.p[i as usize].hold; if h[a].d[FEEDS] > 0.0 { h[a].t.much -= 0.1; } else { h[a].t.much *= 0.97; } if h[a].t.much < 0.15 { h[a].t.much = 0.0; } } }
    fn part_with(&mut self, i: u32, k: usize) -> Thing { let h = &mut self.p[i as usize].hold; let mut t = h[k].t; if t.much > 2.05 { h[k].t.much -= 2.0; t.much = 2.0; } else { h.swap_remove(k); } t }

    pub fn season(&mut self) {
        #[cfg(target_arch = "x86_64")]
        #[allow(deprecated)]
        unsafe { std::arch::x86_64::_mm_setcsr(std::arch::x86_64::_mm_getcsr() | 0x8040); }
        for turn in 0..ACTS {
            self.turn = turn;
            let mut who: Vec<u32> = self.places.iter().flat_map(|p| p.who.iter().copied()).collect();
            self.l.mixup(&mut who);
            for i in who { self.p[i as usize].hold.retain(|h| h.t.much > 0.0); self.act(i); self.p[i as usize].hold.retain(|h| h.t.much > 0.0); if i as usize % ACTS == turn { self.live(i); } }
        }
        if !self.can.right { for c in 0..PLACES { let w = self.places[c].who.clone(); if w.len() > 1 { let t = 1 + self.l.below(w.len() - 1); let s: Vec<_> = w.iter().map(|&i| self.p[i as usize].shown).collect(); for x in 0..w.len() { self.p[w[x] as usize].shown = s[(x + t) % w.len()]; } } } }
        for c in 0..PLACES { for i in self.places[c].who.clone() { self.body(i, c); } }
        for c in 0..PLACES { for i in self.places[c].who.clone() { self.learn(i, c); } }
        for c in 0..PLACES { let mut p = std::mem::replace(&mut self.places[c], Place { wild: [Wild { kind: 0, stock: 1.0, room: 1.0 }; GROWS], ground: [0.0; K], was: [0.0; K], winter: 0.0, lying: vec![], who: vec![], near: vec![] }); self.n.season(&mut p, self.now); self.places[c] = p; }
        if self.now >= self.young { self.born_and_die(); }
        self.now += 1;
    }
    /// The body: eats what is there when hungry, freezes, heals.
    fn body(&mut self, i: u32, c: usize) {
        let least = if self.now < self.young { 0.3 } else { -1.0 };
        let winter = self.places[c].winter * match self.now % SEASONS { 3 => 1.0, 1 => 0.0, _ => 0.3 };
        let alone = self.places[c].who.len() < 2;
        let me = &mut self.p[i as usize];
        let need = 1.0 + 0.35 * me.kids.len() as f32;
        let mut want = need + (1.5 - me.fed).max(0.0);
        let mut ate = 0.0;
        let mut order: Vec<usize> = (0..me.hold.len()).filter(|&k| me.hold[k].d[FEEDS] > 0.05).collect();
        // what rots first is eaten first
        order.sort_by(|&x, &y| me.hold[y].d[ROTS].total_cmp(&me.hold[x].d[ROTS]));
        for k in order { let h = &mut me.hold[k]; let m = (want / h.d[FEEDS]).min(h.t.much); h.t.much -= m; ate += m * h.d[FEEDS]; want -= m * h.d[FEEDS]; if want < 0.01 { break; } }
        me.fed = (me.fed + ate - need).clamp(-1.0, 1.5);
        let best = |f: usize| me.hold.iter().fold(0.0f32, |m, h| m.max(h.d[f]));
        let (warm, heal, fine) = (best(WARMS), best(HEALS), best(PLEASES));
        let hunger = 2.0 * (0.5 - me.fed).max(0.0);
        let cold = (winter - warm).max(0.0);
        me.health = (me.health + 0.1 - 0.3 * (-me.fed).max(0.0) - 0.08 * cold - 0.1 * me.pain).clamp(least, 1.0);
        let grief = std::mem::take(&mut me.grief);
        me.feels = -hunger - cold - me.pain - grief + 0.5 * fine.ln_1p() + 0.3 * (me.kids.len() as f32).ln_1p() - alone as u8 as f32;
        me.pain *= 0.7 / (1.0 + heal);
        for h in &mut me.hold { self.n.rot(&mut h.t); }
        me.hold.retain(|h| h.t.much > 0.05);
    }
    /// A season later: how did it feel, and how do things stand now? Be surprised; then walk on from there in one's head.
    fn live(&mut self, i: u32) {
        let look = self.looks(self.p[i as usize].place);
        let me = &self.p[i as usize];
        let mut h = self.has(me, HAND); h.reach = self.best_reach(me, None, false);
        let row = self.row(&self.raw(me, &h, &look));
        let me = &mut self.p[i as usize];
        if let Some(x) = me.was.take() {
            let mut y = [0.0; STAND + 2]; y[0] = me.feels; y[1] = me.shows; y[2..].copy_from_slice(&row);
            let back = me.inborn.back;
            me.life.learn(&x, &y, back);
            me.lesson = Some(Box::new((*x, y)));
        }
        me.was = Some(Box::new(row)); me.reach_now = h.reach;
        let on = 1.0 - 1.0 / me.ahead();
        for f in 0..2 { for _ in 0..WALK {
            let mut g = me.life.w[f];
            for v in &mut g { *v *= 1.0 - on; }
            for o in 0..STAND { let k = on * me.goes[f][o]; let w = &me.life.w[2 + o]; for j in 0..STAND { g[j] += k * w[j]; } }
            // nobody can imagine that life on average feels stronger than the strongest one has felt
            let v = dot(&g, &row).abs(); let most = if f == 0 { me.felt_most } else { 3.0 };
            if v > most { for x in &mut g { *x *= most / v; } }
            me.goes[f] = g;
        } }
    }
    fn learn(&mut self, i: u32, c: usize) {
        // how things stand now, to be remembered with what comes of it
        let look = self.looks(c);
        let me = &self.p[i as usize];
        let w = &self.places[c].who;
        // whom do I watch and listen to? One of those I keep an eye on, or somebody else
        let mut j = if self.can.look { me.eyes[self.l.below(EYES)].on } else { NOBODY };
        if j == NOBODY || self.l.chance(NEW) { j = if w.len() > 1 { w[self.l.below(w.len())] } else { i }; }
        if self.l.chance(FAR) { let near = &self.places[c].near; let o = &self.places[near[self.l.below(near.len())]].who; if !o.is_empty() { j = o[self.l.below(o.len())]; } }
        let heard = if j != i { let o = &self.p[j as usize]; Some((o.worked, o.lesson.clone(), { let q = self.l.below(PLACES); (q, o.known >> q & 1 == 1, o.been[q]) }, self.l.below(OWN), o.last)) } else { None };
        let me = &mut self.p[i as usize];
        let back = me.inborn.back;
        let shown = if me.times > 0.0 { me.shown / me.times } else { 0.0 };
        me.shown = 0.0; me.times = 0.0;
        me.lack = (me.lack - shown / me.ahead()).max(0.0);
        me.shows = shown; me.felt_most = me.felt_most.max(me.feels.abs());
        me.been[c] = look; me.known |= 1 << c;
        if let Some((w, lesson, (q, there, been), k, last)) = heard {
            if w.there { me.comes.learn(&pair(&w.a, &w.b), &w.by, 1e4); }
            if let Some(b) = lesson { me.life.learn(&b.0, &b.1, back); }
            if there && q != c && me.known >> q & 1 == 0 { me.been[q] = been; me.known |= 1 << q; }
            if last.kind != 255 { me.own[k] = last; }
        }
        self.look(i, c);
    }
    /// Whom to keep an eye on: who has brought me to something good; and who looks like those who did.
    fn look(&mut self, i: u32, c: usize) {
        let w = &self.places[c].who; let n = w.len();
        if n < 2 { return; }
        let someone = |l: &mut Luck| loop { let o = w[l.below(n)]; if o != i { return o; } };
        if !self.can.look { let new: [u32; EYES] = std::array::from_fn(|_| someone(&mut self.l)); for e in 0..EYES { self.p[i as usize].eyes[e] = Eye { on: new[e], use_: 0.0, n: 0.0 }; } return; }
        let fine = |p: &Person| [1.0, p.seen_by, soft(p.hold.iter().fold(0.0f32, |m, h| m.max(h.d[PLEASES]))) + p.fed, (p.age / 40.0).min(2.0)];
        let me = &self.p[i as usize];
        let e = self.l.below(EYES); let y = me.eyes[e];
        let lesson = if y.on != NOBODY && y.n >= 6.0 { Some((fine(&self.p[y.on as usize]), y.use_)) } else { None };
        let mut worst = 0;
        for e in 1..EYES { if me.eyes[worst].on != NOBODY && (me.eyes[e].on == NOBODY || me.eyes[e].use_ < me.eyes[worst].use_) { worst = e; } }
        let mut pick = (f32::MIN, NOBODY);
        let blind = me.eyes[worst].on == NOBODY || self.l.chance(NEW);
        for _ in 0..6 { let o = someone(&mut self.l); if me.eyes.iter().any(|y| y.on == o) { continue; } let v = if blind { f32::MAX } else { me.catches.say(&fine(&self.p[o as usize]))[0] }; if v > pick.0 { pick = (v, o); } }
        let back = me.inborn.back;
        let swap = pick.1 != NOBODY && (blind || (me.eyes[worst].n >= 6.0 && pick.0 > me.eyes[worst].use_));
        let me = &mut self.p[i as usize];
        if let Some((x, y)) = lesson { me.catches.learn(&x, &[y], back); }
        if swap { me.eyes[worst] = Eye { on: pick.1, use_: if blind { 0.0 } else { pick.0.max(0.0) }, n: 0.0 }; }
    }
    fn born_and_die(&mut self) {
        let mut grown = vec![];
        for c in 0..PLACES { for i in self.places[c].who.clone() {
            let others = self.places[c].who.len() > 1;
            let me = &mut self.p[i as usize];
            me.age += 0.25;
            let hunger = (0.0 - me.fed).max(0.0);
            let mut k = 0;
            while k < me.kids.len() {
                me.kids[k] += 0.25;
                let small = if me.kids[k] < 3.0 { 0.02 } else { 0.003 };
                if self.l.chance(small + 0.15 * hunger) { me.kids.swap_remove(k); me.grief += 2.0; continue; }
                if me.kids[k] >= 14.0 { me.kids.swap_remove(k); grown.push((i, c)); continue; }
                k += 1;
            }
            if others && me.age >= 16.0 && me.age < 42.0 && me.fed > 0.5 && me.kids.len() < 6 && self.l.chance(0.03) { me.kids.push(0.0); }
        } }
        let mut gone = vec![];
        for c in 0..PLACES { for &i in &self.places[c].who { let me = &self.p[i as usize]; if me.health <= 0.0 { self.dead[if me.fed < 0.0 { 1 } else { 2 }] += 1; gone.push((i, c)); } else if self.l.chance(0.0015 + 0.0004 * ((me.age - 40.0) / 9.0).exp()) { self.dead[0] += 1; gone.push((i, c)); } } }
        for (i, c) in grown { self.grow_up(i, c); }
        for (i, c) in gone {
            // children old enough go on alone; what one had stays where it is
            for a in self.p[i as usize].kids.clone() { if a >= 9.0 { self.grow_up(i, c); } }
            self.places[c].who.retain(|&x| x != i);
            for h in std::mem::take(&mut self.p[i as usize].hold) { self.lay(c, h.t); }
            let me = &mut self.p[i as usize]; me.alive = false; me.kids.clear();
            for x in 0..self.places[c].who.len() { let o = self.places[c].who[x] as usize; for e in &mut self.p[o].eyes { if e.on == i { *e = Eye { on: NOBODY, use_: 0.0, n: 0.0 }; } } }
            self.free.push(i);
        }
        for p in &mut self.p { p.seen_by = 0.0; }
        for c in 0..PLACES { let n = self.places[c].who.len() as f32; for &i in &self.places[c].who { for e in 0..EYES { let o = self.p[i as usize].eyes[e].on; if o != NOBODY { self.p[o as usize].seen_by += 1.0 / n; } } } }
    }
    fn grow_up(&mut self, i: u32, c: usize) {
        if self.alive() >= MOST { self.full = true; return; }
        let f = self.places[c].who[self.l.below(self.places[c].who.len())];
        let inborn = vary(self.p[i as usize].inborn, self.p[f as usize].inborn, &mut self.l);
        let m = &self.p[i as usize];
        let mut k = Person::new(c, inborn);
        // it knows what its mother knows, less surely
        k.comes = m.comes.clone(); k.reach = m.reach.clone(); k.feel = m.feel.clone(); k.life = m.life.clone(); k.goes = m.goes; k.felt_most = m.felt_most; k.show = m.show.clone(); k.whence = m.whence.clone(); k.catches = m.catches.clone(); k.fights = m.fights.clone();
        k.comes.less_sure(); k.reach.less_sure(); k.feel.less_sure(); k.life.less_sure(); k.show.less_sure(); k.whence.less_sure(); k.catches.less_sure(); k.fights.less_sure();
        k.lack = m.lack / TOLD; k.burnt = m.burnt / TOLD; k.been = m.been; k.known = m.known; k.own = m.own; k.eyes[0].on = i;
        let x = if let Some(x) = self.free.pop() { for q in 0..self.p.len() { for e in &mut self.p[q].eyes { if e.on == x { e.on = NOBODY; } } } self.p[x as usize] = k; x } else { self.p.push(k); self.p.len() as u32 - 1 };
        self.places[c].who.push(x);
    }
}
fn tell(t: &Thing) -> [f32; WHENCE] { let mut x = [0.0; WHENCE]; x[0] = 1.0; x[1..1 + K].copy_from_slice(&t.v); x[1 + K..1 + K + TRACE].copy_from_slice(&t.trace); x }
/// A child takes after both, and is a little different.
pub fn vary(a: Inborn, b: Inborn, l: &mut Luck) -> Inborn {
    let mut f = |x: f32, y: f32| (x * y).sqrt() * (DIFFER * l.bell()).exp();
    Inborn { feels: f(a.feels, b.feels), back: f(a.back, b.back), ahead: f(a.ahead, b.ahead), curious: f(a.curious, b.curious) }
}
