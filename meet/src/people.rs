//! People: look, foresee, do, be surprised, show. Everybody in every place goes through the same five steps each season.
use crate::given::*;
use crate::luck::Luck;
use crate::mind::*;
use crate::nature::*;

/// what one goes by to foresee what the others do: 1, what they usually do, what those around lean towards, what those lean towards whom
/// one keeps an eye on, what I do
pub const SEE: usize = 1 + 4 * DEEDS;
const ROUND: usize = 1 + DEEDS;
const EYED: usize = 1 + 2 * DEEDS;
const MINE: usize = 1 + 3 * DEEDS;
/// what one goes by to foresee how it feels and what the place becomes: my deed, also with how the place looks, with my luck and with how many do the same;
/// what the others do, also with how the place looks; and two more for the place
pub const FEEL: usize = 6 * DEEDS + 2;
pub const NOBODY: u32 = u32::MAX;

/// What can be taken away, to see what it is good for.
#[derive(Clone, Copy, Debug)]
pub struct Can { pub look: bool, pub faces: bool, pub right: bool, pub born: bool, pub lean: bool }
pub const ALL: Can = Can { look: true, faces: true, right: true, born: true, lean: true };

#[derive(Clone, Copy, Debug)]
pub struct Inborn { pub feels: f32, pub back: f32, pub ahead: f32, pub curious: f32 }
#[derive(Clone, Copy, Debug)]
pub struct Eye { pub on: u32, pub use_: f32, pub n: f32 }

#[derive(Clone)]
pub struct Person {
    pub alive: bool, pub place: u16, pub age: u32, pub inborn: Inborn,
    pub others: Foretell<SEE, DEEDS>, pub me: Foretell<FEEL, 3>, pub catches: Foretell<4, 1>,
    pub afar: f32, pub heard: f32, /// how much good regard one has gone without in one's life: a need grows as long as it is not met
    pub lack: f32, /// how much trying things has cost one: what hurts, one does less
    pub burnt: f32, pub usually: [f32; DEEDS], pub eyes: [Eye; EYES], 
    pub deed: u8, pub got: f32, pub shown: f32, pub seen_by: f32,
    /// this season, as others can hear of it
    saw: [f32; SEE], did: [f32; FEEL], came: [f32; 3], part: [f32; DEEDS], sight: f32, face: [f32; DEEDS], met: [u32; MET], eyed: [u8; EYES], hoped: f32,
}
pub struct Place { pub spot: Spot, pub who: Vec<u32> }
pub struct Society {
    pub nature: Nature, pub places: Vec<Place>, pub p: Vec<Person>, free: Vec<u32>, pub room: usize, pub can: Can, pub l: Luck, pub now: u32,
    pub part: Vec<[f32; DEEDS]>, wait: Vec<Person>, at: Vec<u32>,
}

impl Person {
    pub fn new(place: u16, inborn: Inborn) -> Person {
        Person { alive: true, place, age: 0, inborn, others: Default::default(), me: Default::default(), catches: Default::default(),
            afar: 1.0, heard: 1.0, lack: 0.0, burnt: 0.0, hoped: 0.0, usually: [1.0 / DEEDS as f32; DEEDS], eyes: [Eye { on: NOBODY, use_: 0.0, n: 0.0 }; EYES],  deed: 0, got: 0.0, shown: 0.0, seen_by: 0.0,
            saw: [0.0; SEE], did: [0.0; FEEL], came: [0.0; 3], part: [0.0; DEEDS], sight: 0.5, face: [0.0; DEEDS], met: [NOBODY; MET], eyed: [0; EYES] }
    }
    fn row(deed: usize, part: &[f32; DEEDS], sight: f32, luck: f32) -> [f32; FEEL] {
        let mut x = [0.0; FEEL];
        let d = DEEDS;
        x[deed] = 1.0; x[d + deed] = sight; x[2 * d + deed] = luck; x[3 * d + deed] = part[deed];
        for k in 0..d { x[4 * d + k] = part[k]; x[5 * d + k] = part[k] * sight; }
        x[6 * d] = sight * sight; x[6 * d + 1] = luck;
        x
    }
    /// What the others would do if I did this.
    fn foresee_others(&self, saw: &[f32; SEE], deed: usize) -> [f32; DEEDS] {
        let mut q = [0.0f32; DEEDS];
        let mut all = 0.0;
        for k in 0..DEEDS { q[k] = (dot(&self.others.w[k], saw) + self.others.w[k][MINE + deed]).max(0.0); all += q[k]; }
        if all > 0.01 { for v in &mut q { *v /= all; } q } else { self.usually }
    }
    /// Feelings grow and fade in parts of themselves, not in fixed steps.
    fn need(&self) -> f32 { self.inborn.feels * self.lack.min(20.0).exp() }
    /// How would life be from now on, if I lived like this and the others like that? One season after the other, as I foretell them:
    /// how it feels, how others look at me, how the place will be then. On average over the time I look ahead. For each deed, with what
    /// the others do then.
    fn life(&self, part: &[[f32; DEEDS]; DEEDS], sight: f32, luck: f32, faces: bool) -> [f32; DEEDS] {
        let d = DEEDS;
        // what I foretell depends on how the place looks: so much anyway, so much by how it looks, so much by its square
        let by = |w: &[f32; FEEL]| {
            let (mut a, mut b) = ([0.0f32; 8], [0.0f32; 8]);
            for o in 0..d {
                a[o] = w[o] + luck * (w[2 * d + o] + w[6 * d + 1]) + part[o][o] * w[3 * d + o];
                b[o] = w[d + o];
                for k in 0..d { a[o] += part[o][k] * w[4 * d + k]; b[o] += part[o][k] * w[5 * d + k]; }
            }
            (a, b, w[6 * d])
        };
        let (mut f, then) = (by(&self.me.w[0]), by(&self.me.w[2]));
        if faces { let g = by(&self.me.w[1]); let need = self.need(); for o in 0..8 { f.0[o] += need * g.0[o]; f.1[o] += need * g.1[o]; } f.2 += need * g.2; }
        let on = 1.0 - 1.0 / self.inborn.ahead.max(1.0);
        let (mut s, mut left, mut sum) = ([sight; 8], 1.0f32, [0.0f32; 8]);
        while left > 0.01 {
            let now = left * (1.0 - on);
            left *= on;
            let mut moves = 0.0f32;
            for o in 0..8 {
                sum[o] += now * (f.0[o] + s[o] * (f.1[o] + s[o] * f.2));
                let next = (then.0[o] + s[o] * (then.1[o] + s[o] * then.2)).max(0.0).min(1.0);
                moves += (next - s[o]).abs() * if o < DEEDS { 1.0 } else { 0.0 };
                s[o] = next;
            }
            if moves < 1e-3 { break; }
        }
        std::array::from_fn(|o| sum[o] + left * (f.0[o] + s[o] * (f.1[o] + s[o] * f.2)))
    }
    /// How good each deed looks to me now.
    fn weigh(&self, saw: &[f32; SEE], sight: f32, luck: f32, faces: bool) -> [f32; DEEDS] {
        self.life(&std::array::from_fn(|k| self.foresee_others(saw, k)), sight, luck, faces)
    }
    /// How good each deed looks if the others do this (to look into people's heads from outside).
    pub fn expects(&self, part: [f32; DEEDS], sight: f32) -> [f32; DEEDS] { self.life(&[part; DEEDS], sight, 1.0, true) }
    /// How would I fare if we all did this, or that, me too?
    pub fn if_all(&self, sight: f32, luck: f32, faces: bool) -> [f32; DEEDS] {
        self.life(&std::array::from_fn(|k| { let mut p = [0.0; DEEDS]; p[k] = 1.0; p }), sight, luck, faces)
    }
}

/// Somebody around me: everybody in turn where few live, else somebody by chance.
#[inline]
fn around(l: &mut Luck, q: usize, m: usize, x: usize, n: usize) -> usize { let y = if m == n - 1 { q } else { l.below(n - 1) }; if y >= x { y + 1 } else { y } }
fn first(v: &[f32; DEEDS]) -> usize { let mut k = 0; for o in 1..DEEDS { if v[o] > v[k] { k = o; } } k }

impl Society {
    pub fn new(nature: Nature, places: usize, room: usize, start: Inborn, can: Can, seed: u64) -> Society {
        let mut l = Luck(seed);
        let mut p = vec![];
        let mut ps = vec![];
        for c in 0..places {
            let who = (0..room).map(|_| { p.push(Person::new(c as u16, vary(start, start, &mut l))); p.len() as u32 - 1 }).collect();
            ps.push(Place { spot: nature.spot(c, 0), who });
        }
        for q in &mut p { q.age = l.below(LIFE as usize) as u32; }
        let at = vec![0; p.len()];
        Society { nature, places: ps, p, at, free: vec![], room, can, l, now: 0, part: vec![[0.0; DEEDS]; places], wait: vec![] }
    }
    pub fn alive(&self) -> usize { self.places.iter().map(|c| c.who.len()).sum() }

    pub fn season(&mut self) {
        // numbers too small to matter count as nothing: the processor is many times slower with them
        #[cfg(target_arch = "x86_64")]
        #[allow(deprecated)]
        unsafe { std::arch::x86_64::_mm_setcsr(std::arch::x86_64::_mm_getcsr() | 0x8040); }
        for c in 0..self.places.len() { if !self.places[c].who.is_empty() { self.live(c); } }
        for c in 0..self.places.len() { if !self.places[c].who.is_empty() { self.learn(c); } }
        self.born_and_die();
        self.now += 1;
    }

    fn live(&mut self, c: usize) {
        let mut who = std::mem::take(&mut self.places[c].who);
        let n = who.len();
        self.l.mixup(&mut who);
        let looks = self.nature.looks(&self.places[c].spot);
        let luck: Vec<f32> = (0..n).map(|_| if self.l.chance(self.nature.bad) { self.nature.left } else { 1.0 }).collect();
        for &i in &who { self.p[i as usize].seen_by = 0.0; }
        for &i in &who { for e in 0..EYES { let o = self.p[i as usize].eyes[e].on; if o != NOBODY { self.p[o as usize].seen_by += 1.0 / n as f32; } } }
        // what each leans towards at the moment
        let mut deed = vec![0u8; n];
        // what comes to mind first, before anybody has moved: as if all were like me
                if self.can.lean { for (x, &i) in who.iter().enumerate() {
            let me = &self.p[i as usize];
            let v = me.if_all(looks, luck[x], self.can.faces);
            deed[x] = first(&v) as u8;
        } } else { for (x, &i) in who.iter().enumerate() { deed[x] = self.p[i as usize].deed; } }
        for (x, &i) in who.iter().enumerate() { self.at[i as usize] = x as u32; }
        for moment in 1..MOMENTS { for (x, &i) in who.iter().enumerate() {
            // look: what do those around lean towards, and those I keep an eye on, each as much as it has helped me so far?
            let me = &self.p[i as usize];
            let mut saw = [0.0f32; SEE];
            saw[0] = 1.0;
            saw[1..1 + DEEDS].copy_from_slice(&me.usually);
            if self.can.lean { let m = MET.min(n - 1); for q in 0..m { saw[ROUND + deed[around(&mut self.l, q, m, x, n)] as usize] += 1.0 / m as f32; } }
            let mut all = 0.0;
            let mut eyed = [0u8; EYES];
            for e in &me.eyes { if e.on != NOBODY { all += e.use_.max(0.0) + 1e-6; } }
            if self.can.look && all > 0.0 { for (e, s) in me.eyes.iter().zip(&mut eyed) { if e.on != NOBODY { *s = deed[self.at[e.on as usize] as usize]; saw[EYED + *s as usize] += (e.use_.max(0.0) + 1e-6) / all; } } }
            // foresee, and lean towards what looks best
            let (sight, last) = (looks, moment == MOMENTS - 1);
            if !last && !self.can.lean { continue; }
            let mut v = me.weigh(&saw, sight, luck[x], self.can.faces);
            let mut k = first(&v);
            if !last { deed[x] = k as u8; continue; }
            // what one is unsure of draws one
            let sure = v;
            for o in 0..DEEDS { v[o] += me.inborn.curious * (-me.burnt).exp() * me.me.off[0] * me.me.unsure(&Person::row(o, &me.foresee_others(&saw, o), sight, luck[x])) * self.l.bell(); }
            k = first(&v);
            // what others' deeds mean to me: if we all did like this, me too, how would I fare, against the best I can think of?
            let me = &mut self.p[i as usize];
            let mut face = me.if_all(sight, luck[x], false);
            let best = face[first(&face)];
            // only as far as I am sure of it; and what I know nothing of may turn out better than all I know
            for (o, f) in face.iter_mut().enumerate() { let mut p = [0.0; DEEDS]; p[o] = 1.0; *f = (*f - best + me.me.off[0] * me.me.unsure(&Person::row(o, &p, sight, luck[x]))).clamp(-3.0, 3.0); }
            saw[MINE + k] = 1.0;
            me.saw = saw; me.face = face; me.sight = sight; me.deed = k as u8; me.eyed = eyed;
            me.hoped = if first(&sure) == k { f32::INFINITY } else { sure[first(&sure)] };
            deed[x] = k as u8;
        } }
        let mut got = vec![];
        self.part[c] = self.nature.season(&mut self.places[c].spot, &deed, &luck, &mut got, &mut self.l);
        let next = self.nature.looks(&self.places[c].spot);
        let faces: Vec<[f32; DEEDS]> = who.iter().map(|&i| self.p[i as usize].face).collect();
        // run into others: see what they did, and what my deed means to them
        for (x, &i) in who.iter().enumerate() {
            let k = deed[x] as usize;
            let mut part = [0.0f32; DEEDS];
            let mut shown = 0.0;
            let mut met = [NOBODY; MET];
            let m = (MET * MOMENTS).min(n - 1);
            for q in 0..m {
                let y = around(&mut self.l, q, m, x, n);
                if q < MET { met[q] = who[y]; }
                part[deed[y] as usize] += 1.0 / m as f32;
                shown += faces[y][k] / m as f32;
            }
            let me = &mut self.p[i as usize];
            if m == 0 { part = me.usually; }
            me.got = got[x]; me.shown = shown; me.part = part; me.met = met;
            me.did = Person::row(k, &part, me.sight, luck[x]);
            me.came = [feels(got[x]), shown, next];
        }
        if !self.can.right && n > 1 { let turn = 1 + self.l.below(n - 1); let s: Vec<f32> = who.iter().map(|&i| self.p[i as usize].shown).collect(); for x in 0..n { let me = &mut self.p[who[x] as usize]; me.shown = s[(x + turn) % n]; me.came[1] = me.shown; } }
        self.places[c].who = who;
    }

    fn learn(&mut self, c: usize) {
        let who = std::mem::take(&mut self.places[c].who);
        let n = who.len();
        for &i in &who {
            // whose life do I hear of? Somebody I met or keep an eye on, now and then somebody from another place
            let me = &self.p[i as usize];
            let j = if self.l.chance(FAR) { let o = self.l.below(self.places.len()); let w = if o == c { &who } else { &self.places[o].who }; if w.is_empty() { i } else { w[self.l.below(w.len())] } }
                else { let q = self.l.below(MET + EYES); let j = if q < MET { me.met[q] } else { me.eyes[q - MET].on }; if j == NOBODY { i } else { j } };
            let o = &self.p[j as usize];
            let (saw, part, did, came, far) = (o.saw, o.part, o.did, o.came, o.place as usize != c);
            let eye = me.eyed;
            let me = &mut self.p[i as usize];
            let back = me.inborn.back;
            if self.can.look {
                // how much did it help me to see each of them?
                let say = me.others.say(&me.saw);
                for e in 0..EYES { if me.eyes[e].on != NOBODY {
                    let mut h = 0.0;
                    for k in 0..DEEDS { let off = me.part[k] - say[k]; let w = me.others.w[k][EYED + eye[e] as usize] - (0..DEEDS).map(|o| me.others.w[k][EYED + o] * me.usually[o]).sum::<f32>(); let without = off + w / EYES as f32; h += without * without - off * off; }
                    let y = &mut me.eyes[e];
                    y.n += 1.0; y.use_ += (h - y.use_) * (1.0 / y.n).max(1.0 / back.max(2.0));
                } }
            }
            if me.hoped.is_finite() { me.burnt += (me.hoped - me.came[0] - if self.can.faces { me.need() * me.came[1] } else { 0.0 }).max(0.0); }
            me.lack = (me.lack - me.came[1]).max(0.0); // nobody is more than full
            // be surprised: what I lived, and what I heard
            let (a, b) = (me.saw, me.did);
            me.others.learn(&a, &me.part.clone(), back);
            me.me.learn(&b, &me.came.clone(), back);
            if j != i {
                // a life from another place counts as much as such lives have fitted mine so far
                let mut sure = 1.0;
                if far {
                    let miss = came[0] - dot(&me.me.w[0], &did);
                    me.heard = me.heard * (1.0 - 1.0 / back.max(2.0)) + 1.0;
                    me.afar = (me.afar * me.afar * (1.0 - 1.0 / me.heard) + miss * miss / me.heard).sqrt();
                    sure = (me.me.off[0] / me.afar.max(1e-6)).powi(2).min(1.0);
                }
                me.others.take(&saw, &part, back, sure); me.me.take(&did, &came, back, sure);
            }
            for k in 0..DEEDS { me.usually[k] += USUAL * (me.part[k] - me.usually[k]); }
            if self.can.look { self.look(i, n); }
        }
        self.places[c].who = who;
    }

    /// Whom to keep an eye on: those who helped me to foresee what comes; and who looks like those who did.
    fn look(&mut self, i: u32, n: usize) {
        if n < 2 { return; }
        let see = |p: &Person| [1.0, p.seen_by, p.got / (1.0 + p.got), (p.age as f32 / LIFE).min(3.0)];
        let me = &self.p[i as usize];
        let e = self.l.below(EYES);
        let y = me.eyes[e];
        let lesson = if y.on != NOBODY && y.n >= 5.0 { Some((see(&self.p[y.on as usize]), y.use_)) } else { None };
        let mut worst = 0;
        for e in 1..EYES { if me.eyes[e].on == NOBODY || (me.eyes[worst].on != NOBODY && me.eyes[e].use_ < me.eyes[worst].use_) { worst = e; } }
        let known = |o: u32| o == NOBODY || o == i || me.eyes.iter().any(|y| y.on == o);
        let mut pick = (f32::MIN, NOBODY);
        if me.eyes[worst].on == NOBODY || self.l.chance(NEW) { let o = me.met[self.l.below(MET.min(n - 1))]; if !known(o) { pick = (f32::MAX, o); } }
        else { for &o in &me.met { if !known(o) { let v = me.catches.say(&see(&self.p[o as usize]))[0]; if v > pick.0 { pick = (v, o); } } } }
        let back = me.inborn.back;
        let swap = pick.1 != NOBODY && (pick.0 == f32::MAX || (me.eyes[worst].n >= 5.0 && pick.0 > me.eyes[worst].use_));
        let me = &mut self.p[i as usize];
        if let Some((x, y)) = lesson { me.catches.learn(&x, &[y], back); }
        if swap { me.eyes[worst] = Eye { on: pick.1, use_: if pick.0 == f32::MAX { 0.0 } else { pick.0.max(0.0) }, n: 0.0 }; }
    }

    fn born_and_die(&mut self) {
        // everybody who has enough may have a child; there is only so much room, first at home, then anywhere
        self.wait.clear();
        for c in 0..self.places.len() {
            let who = self.places[c].who.clone();
            for &i in &who {
                self.p[i as usize].age += 1;
                let g = self.p[i as usize].got;
                if self.l.chance(CHILDREN / LIFE * g / (1.0 + g)) {
                    let f = who[self.l.below(who.len())];
                    let m = &self.p[i as usize];
                    let mut k = Person::new(c as u16, vary(m.inborn, self.p[f as usize].inborn, &mut self.l));
                    if !self.can.born { k.inborn = m.inborn; }
                    // it knows what its mother knows, less surely, and looks where she looks
                    k.others = m.others.clone(); k.me = m.me.clone(); k.catches = m.catches.clone();
                    k.others.less_sure(); k.me.less_sure(); k.catches.less_sure();
                    k.usually = m.usually; k.afar = m.afar; k.heard = (m.heard / TOLD).max(1.0); k.lack = m.lack / TOLD; k.burnt = m.burnt / TOLD;
                    for e in 0..EYES { k.eyes[e] = Eye { on: if e == 0 { i } else { m.eyes[e - 1].on }, use_: 0.0, n: 0.0 }; }
                    self.wait.push(k);
                }
            }
        }
        for i in 0..self.p.len() { if self.p[i].alive && self.l.chance(1.0 / LIFE) {
            self.p[i].alive = false;
            let c = self.p[i].place as usize;
            self.places[c].who.retain(|&j| j as usize != i);
            self.free.push(i as u32);
        } }
        // nobody keeps an eye on the dead
        for i in 0..self.p.len() { for e in 0..EYES { let o = self.p[i].eyes[e].on; if o != NOBODY && !self.p[o as usize].alive { self.p[i].eyes[e] = Eye { on: NOBODY, use_: 0.0, n: 0.0 }; } } }
        let mut wait = std::mem::take(&mut self.wait);
        self.l.mixup(&mut wait);
        for home in [true, false] { let mut left = vec![]; for mut k in wait {
            let h = k.place as usize;
            let c = if home { h } else { self.l.below(self.places.len()) };
            if self.places[c].who.len() >= self.room { if home { left.push(k); } continue; }
            let Some(x) = self.free.pop() else { continue };
            for e in 0..EYES { let o = k.eyes[e].on; if o != NOBODY && (!self.p[o as usize].alive || o == x || self.p[o as usize].place as usize != c) { k.eyes[e].on = NOBODY; } }
            k.place = c as u16;
            self.p[x as usize] = k;
            self.places[c].who.push(x);
        } wait = left; }
    }
}
/// A child takes after both, and is a little different.
pub fn vary(a: Inborn, b: Inborn, l: &mut Luck) -> Inborn {
    let mut f = |x: f32, y: f32| (x * y).sqrt() * (DIFFER * l.bell()).exp();
    Inborn { feels: f(a.feels, b.feels), back: f(a.back, b.back), ahead: f(a.ahead, b.ahead), curious: f(a.curious, b.curious) }
}
