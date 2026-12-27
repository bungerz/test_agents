//! What people do in a season. Every choice is made the same way: what do I know of it, what have such people done before, and
//! whose word counts for me.
use crate::given::*;
use crate::land::*;
use crate::luck::Luck;
use crate::person::*;
use crate::signs::*;

/// What is done together, or everybody for themselves.
pub const WISHES: usize = TOGETHER + 1;
/// Things there is only one of in a place: three bands, and the big thing.
pub const BIG_THING: u8 = 8;
/// Room for so many different signs in one round; far more than 32 kinds of facts in a few thousand heads ever were.
const KNOWN: usize = 1 << 15;
/// What can be taken away from everybody at once, to see what it was good for. All true in an ordinary world.
#[derive(Clone, Debug)]
pub struct Can { pub reward: bool, pub see_bands: bool, pub show: bool, pub see_named: bool, pub road: bool, pub hear: bool, pub by_sign: bool, pub hit: bool, pub look: bool, pub mixed: bool, /// being hit makes angry, whatever it was for
    pub resent: bool }
impl Default for Can { fn default() -> Self { Can { reward: true, see_bands: true, show: true, see_named: true, road: true, hear: true, by_sign: true, hit: true, look: true, mixed: false, resent: false } } }

#[derive(Clone, Default)]
pub struct Place {
    pub who: Vec<u32>,
    pub stock: [f32; GOODS],
    /// things that lie there and nobody holds
    pub lies: u8,
    /// written words: "whoever took, refused, went against gets hit" (above 0) or not (below)
    pub said: [f32; 4],
    pub felt: f32,
    /// what each thing they could do together would really bring this season
    pub good: [f32; TOGETHER],
    /// those one notices anywhere: who holds something, to whom most listen
    pub seen: Vec<u32>,
    /// blows not forgotten since last season
    old: Vec<Wrong>,
    pub tally: Tally,
}
/// The same as `Seen`, for one place: seasons lived, robberies, robbers hit or made to give back, hit for not doing what somebody wanted, all blows,
/// work with the big thing, and how often the one most listen to got their way against most others.
#[derive(Clone, Copy, Default, Debug)]
pub struct Tally { pub people: f32, pub took: f32, pub back: f32, pub made_to: f32, pub hits: f32, pub worked: f32, pub joint: f32, pub office: [f32; 2], pub starved: f32, pub moved: f32,
    /// how often each thing was done together, and with how many hands
    pub did: [f32; TOGETHER], pub hands: [f32; TOGETHER],
    /// seasons; in which most did the thing most wanted; and how many of all had wanted it
    pub most: [f32; 3] }
/// Somebody was wronged, as they see it.
#[derive(Clone, Copy)]
struct Wrong { who: u32, by: u32, ev: u64, k: usize, n: f32 }
/// Counted for whoever watches; nothing in the world reads it.
#[derive(Clone, Default, Debug)]
pub struct Seen { pub took: u32, pub back: u32, pub hits: u32, pub calls: u32, pub worked: f32, pub rewarded: u32, pub shown: u32, pub swaps: [u32; 2], pub gave: u32, pub refused: u32, pub ate: [f32; GOODS], pub from_far: [f32; GOODS], pub born: u32, pub died: u32, pub starved: u32, pub seasons: u32, pub people: f32, pub made: f32, pub office: [f32; 2], pub joint: f32, pub moved: u32, pub ordered: u32, pub pressed: u32, pub revenge: u32 }

/// See `World::voices`; `persons`: what comes of it by those they know, and how unsure that is.
#[derive(Clone)]
struct Voices { part: [[f32; HEAD]; WISHES], persons: [(f32, f32); WISHES] }

pub struct World {
    pub land: Land,
    pub p: Vec<Person>,
    pub places: Vec<Place>,
    pub now: i32,
    pub l: Luck,
    pub can: Can,
    pub seen: Seen,
    works: Vec<(u32, u32, f32)>,
    /// who showed the craft, and who watched
    shows: Vec<(u32, [(u32, f32); HEAR])>,
    wrongs: Vec<Wrong>,
    /// the eyes of a season: how each kind of person looks, and how many of them want what
    looks: Vec<(u64, [f32; WISHES])>,
    /// what was counted already this round: sign, who of those wants what, round
    known: Vec<std::cell::Cell<(u64, [f32; WISHES], u64)>>,
    round: u64,
    asked: Vec<Voices>,
    /// where each person is and what they want this season
    wants: Vec<(u16, u8)>,
    /// whose day is told aloud
    pub trace: u32,
}

impl World {
    pub fn new(land: Land, seed: u64) -> World {
        let n = land.brings.len();
        World { land, p: vec![], places: vec![Place { stock: [1.0; GOODS], ..Default::default() }; n], now: 0, l: Luck(seed), can: Can::default(), seen: Seen::default(), works: vec![], shows: vec![], wrongs: vec![], looks: vec![], known: vec![Default::default(); KNOWN], round: 0, asked: vec![], wants: vec![], trace: NOBODY }
    }
    pub fn alive(&self) -> usize { self.places.iter().map(|c| c.who.len()).sum() }
    pub fn add(&mut self, place: usize, mother: u32) -> u32 {
        let i = self.p.len() as u32;
        let mut p = Person::new(place as u16, self.now, mother);
        let half = |a: f32, b: f32| (a.max(0.05).ln() * 0.5 + b * DIFFERENT).exp();
        let (ms, me) = if mother == NOBODY { (1.0, 1.0) } else { (self.p[mother as usize].strong, self.p[mother as usize].sight) };
        p.strong = half(ms, self.l.bell());
        p.sight = half(me, self.l.bell());
        p.right = 1.0 / WISHES as f32;
        self.p.push(p);
        self.places[place].who.push(i);
        i
    }
    /// Who I am here, as I see it myself.
    #[inline]
    pub fn role(&self, i: u32) -> u64 { (self.p[i as usize].signs & ROLE) << ME }
    /// How `j` looks to `i`.
    #[inline]
    pub fn look(&self, i: u32, j: u32) -> u64 {
        let (a, b) = (&self.p[i as usize], &self.p[j as usize]);
        b.signs | self.role(i) | if a.mother == j || b.mother == i { MINE } else { 0 } | if a.place != b.place { FAR } else { 0 }
    }
    /// What is expected of doing this to (or because of) somebody.
    #[inline]
    fn expect(&self, i: u32, bits: u64, j: u32) -> f32 { let p = &self.p[i as usize]; p.head.guess(bits | self.look(i, j)) + p.deal(j) }
    fn learn(&mut self, i: u32, bits: u64, j: u32, y: f32, by: f32) {
        let b = bits | self.look(i, j);
        let now = self.now;
        let p = &mut self.p[i as usize];
        if by < 1.0 { let t = p.ties.iter_mut().find(|t| t.who == j).map(|t| (&mut t.deal, &mut t.open)); p.head.learn(b, y, t, by, now, &mut self.l); return; }
        p.tie_mut(j, now);
        let t = p.ties.iter_mut().find(|t| t.who == j).map(|t| (&mut t.deal, &mut t.open));
        p.head.learn(b, y, t, by, now, &mut self.l);
    }
    /// I did this to somebody, and wait what they will do.
    fn did(&mut self, i: u32, j: u32, bits: u64) {
        self.close(i, j);
        let now = self.now;
        let b = bits | self.look(i, j);
        let t = self.p[i as usize].tie_mut(j, now);
        t.bits = b; t.came = 0.0; t.at = now;
    }
    /// Somebody did something to me: it came of what I last did to them.
    fn came(&mut self, i: u32, j: u32, y: f32) { if let Some(t) = self.p[i as usize].ties.iter_mut().find(|t| t.who == j && t.bits != 0) { t.came += y; } }
    fn close(&mut self, i: u32, j: u32) {
        let now = self.now;
        let p = &mut self.p[i as usize];
        let Some(x) = p.ties.iter().position(|t| t.who == j && t.bits != 0) else { return };
        let (bits, y) = (p.ties[x].bits, p.ties[x].came);
        p.ties[x].bits = 0; p.ties[x].came = 0.0;
        let t = &mut p.ties[x];
        p.head.learn(bits, y, Some((&mut t.deal, &mut t.open)), 1.0, now, &mut self.l);
    }
    /// Others see it, and learn a little as if it had happened to them.
    fn witness(&mut self, place: usize, not: [u32; 2], bits: u64, j: u32, y: f32) {
        for _ in 0..2 {
            let c = &self.places[place].who;
            let o = c[self.l.below(c.len())];
            if not.contains(&o) { continue; }
            self.learn(o, bits, j, y, SEEN);
        }
    }
    fn someone(&mut self, place: usize, not: u32) -> Option<u32> {
        let c = &self.places[place].who;
        if c.len() < 2 { return None; }
        let o = c[self.l.below(c.len())];
        if o == not { None } else { Some(o) }
    }

    pub fn season(&mut self) {
        self.seen.seasons += 1;
        for c in 0..self.places.len() {
            for k in 0..GOODS { let s = &mut self.places[c].stock[k]; *s += (1.0 - *s) * 0.5; }
            for s in &mut self.places[c].said { *s *= 0.98; }
            if self.places[c].who.is_empty() { self.places[c].felt = 0.0; continue; }
            let mut who = self.places[c].who.clone();
            self.l.mixup(&mut who);
            self.eyes(c);
            self.together(c, &who);
            for &i in &who { self.day(i, c); }
            self.answers();
            self.complain(c, &who);
            self.lessons(c, &who);
        }
        for c in 0..self.places.len() {
            let who = self.places[c].who.clone();
            if who.is_empty() { continue; }
            let mut f = 0.0;
            for &i in &who { self.body(i, c); f += self.p[i as usize].felt; }
            self.places[c].felt = f / who.len() as f32;
            self.pick_up(c);
        }
        for c in 0..self.places.len() { let who = self.places[c].who.clone(); for i in who { if self.p[i as usize].alive { self.rest(i, c); } } }
        self.now += 1;
    }

    /// Everybody sees everybody: who is strong, who holds what, who is named by many.
    fn eyes(&mut self, c: usize) {
        let who = std::mem::take(&mut self.places[c].who);
        let n = who.len() as f32;
        for &i in &who { self.p[i as usize].named = 0; }
        for &i in &who { let x = self.p[i as usize].names; if x != NOBODY && self.p[x as usize].alive && self.p[x as usize].place as usize == c { self.p[x as usize].named += 1; } else { self.p[i as usize].names = NOBODY; } }
        let wealth = |p: &Person| (0..GOODS).map(|k| p.hold[k] * NEEDS[k].max(p.worth[k])).sum::<f32>();
        let (mut mean, mut strong, mut top) = (0.0, 0.0, (1u16, NOBODY));
        for &i in &who { let p = &self.p[i as usize]; mean += wealth(p) / n; strong += p.strong / n; if p.named > top.0 { top = (p.named, i); } else if p.named == top.0 { top.1 = NOBODY; } }
        // two who are listened to alike: then nobody is the one most listen to
        self.places[c].seen.clear();
        for &i in &who {
            let hid = self.l.chance(self.land.hide);
            let (now, p) = (self.now, &mut self.p[i as usize]);
            let (w, age) = (wealth(p), now - p.born);
            let mut s = 0;
            if p.strong > strong * (1.0 + DIFFERENT) { s |= STRONG; }
            if age > (OLD * DIFFERENT) as i32 { s |= OLDER; }
            if age < YOUNG { s |= NEW; }
            if p.right > 0.5 { s |= RIGHT; }
            if self.can.see_bands { s |= (p.thing as u64 & 7) << 28; }
            if p.thing & BIG_THING != 0 { s |= BIG; }
            if !hid { if w > 2.0 * mean { s |= RICH; } else if w < 0.5 * mean { s |= POOR; } }
            if self.can.see_named { if i == top.1 { s |= TOP; } else if p.named >= 2 { s |= SOME; } }
            if p.skill > 0.5 { s |= MASTER; }
            p.signs = s;
            if s & (TOP | BIG | 7 * BAND) != 0 { self.places[c].seen.push(i); }
        }
        if self.can.mixed { for x in (1..who.len()).rev() { let y = self.l.below(x + 1); let (a, b) = (self.p[who[x] as usize].signs, self.p[who[y] as usize].signs); self.p[who[x] as usize].signs = b; self.p[who[y] as usize].signs = a; } }
        if !self.can.by_sign { for &i in &who { self.p[i as usize].signs = 0; } }
        self.places[c].who = who;
    }

    /// What shall we do now? Everybody says what they would like (one of the things done together, or everybody for themselves),
    /// and does what the words that count for them say.
    fn together(&mut self, c: usize, who: &[u32]) {
        let n = who.len();
        let mut good = [0.0f32; TOGETHER];
        for g in &mut good { *g = (DIFFERENT * self.l.bell()).exp(); }
        self.places[c].good = good;
        let mut taste = vec![[0.0f32; TOGETHER]; n];
        self.looks.clear();
        self.round += 1;
        let mut want = [0.0f32; WISHES];
        for (x, &i) in who.iter().enumerate() {
            let own = (0..GOODS).map(|k| self.p[i as usize].good(k, self.makes(i, k, c))).fold(REST, f32::max);
            let sight = self.p[i as usize].sight;
            // what I would expect of each: what it usually brings, and how it looks to me now
            let (mut b, mut w) = (own, TOGETHER as u8);
            for o in 0..TOGETHER {
                taste[x][o] = (DIFFERENT * self.l.bell()).exp();
                let see = self.p[i as usize].usual[o] * good[o] * taste[x][o] * (self.l.bell() / (2.0 * sight)).exp();
                if see > b { b = see; w = o as u8; }
            }
            let p = &mut self.p[i as usize];
            p.wish = w;
            p.pay = own;
            want[p.wish as usize] += 1.0;
            let (s, w) = (p.signs, p.wish as usize);
            match self.looks.iter_mut().find(|y| y.0 == s) { Some(y) => y.1[w] += 1.0, None => { let mut z = [0.0; WISHES]; z[w] = 1.0; self.looks.push((s, z)); } }
        }
        let mut count = [0.0f32; WISHES];
        self.asked.clear();
        for &i in who {
            // so much would come of each, going by who wants it
            let q = self.voices(i, c);
            let p = &self.p[i as usize];
            let mut v = [0.0f32; WISHES];
            for o in 0..WISHES { v[o] = q.persons[o].0; for x in 0..p.head.words.n { v[o] += p.head.words.w[x] * q.part[o][x]; } }
            self.asked.push(q);
            // only what somebody wants is there to choose from; between equals they do as they like
            let a = if self.l.chance(TRY) { self.l.below(WISHES) } else { let own = self.p[i as usize].wish as usize; (0..WISHES).filter(|&o| want[o] > 0.0).fold(own, |b, o| if v[o] > v[b] { o } else { b }) };
            self.p[i as usize].act = a as u8;
            count[a] += 1.0;
        }
        // for whoever watches: does the one who is named by most get what they want, when most others want something else?
        if let Some(t) = who.iter().copied().max_by_key(|&t| self.p[t as usize].named).filter(|&t| { let n = self.p[t as usize].named; n >= 2 && who.iter().filter(|&&o| self.p[o as usize].named == n).count() == 1 }) {
            let w = self.p[t as usize].wish as usize;
            let m = (0..WISHES).max_by(|&a, &b| want[a].total_cmp(&want[b])).unwrap();
            if w != m && want[w] < want[m] { self.seen.office[0] += 1.0; self.places[c].tally.office[0] += 1.0; if (0..WISHES).all(|o| count[o] <= count[w]) && count[w] > 0.0 { self.seen.office[1] += 1.0; self.places[c].tally.office[1] += 1.0; } }
        }
        { let top = |v: &[f32; WISHES]| (0..WISHES).fold(0, |b, o| if v[o] > v[b] { o } else { b }); let (m, d) = (top(&want), top(&count)); let t = &mut self.places[c].tally; t.most[0] += 1.0; t.most[1] += (m == d) as u8 as f32; t.most[2] += want[m] / n as f32; }
        for o in 0..TOGETHER { let t = &mut self.places[c].tally; t.did[o] += count[o]; t.hands[o] += count[o] * count[o]; }
        // what falls to everybody, whether they did it with the others or not
        let all: f32 = (0..TOGETHER).map(|a| good[a] * self.land.many(a, count[a]) * count[a]).sum::<f32>() * self.land.spill / n as f32;
        for (x, &i) in who.iter().enumerate() {
            let a = self.p[i as usize].act as usize;
            let mut y = all;
            if a < TOGETHER { y += good[a] * taste[x][a] * self.land.many(a, count[a]) * (1.0 - self.land.spill); }
            let st = self.places[c].stock;
            let p = &mut self.p[i as usize];
            let b = self.land.brings[c];
            let k = if b[0] * st[0] * p.more(0) >= b[1] * st[1] * p.more(1) { 0 } else { 1 };
            y *= b[k] * st[k];
            self.places[c].stock[k] *= (-y / (self.land.room[c] * 2.0)).exp();
            let v = p.good(k, y);
            p.hold[k] += y;
            if a < TOGETHER { p.pay = v; p.usual[a] += LEARN * (v - p.usual[a]); self.seen.joint += 1.0; self.places[c].tally.joint += 1.0; } else { p.pay += v; p.act = APART; }
        }
    }

    /// Who wants what, as this one sees it: for every sign they go by, which part of those who bear it wants this; and what those want whom they know.
    fn voices(&self, i: u32, c: usize) -> Voices {
        let p = &self.p[i as usize];
        let me = self.role(i);
        let h = &p.head.words;
        let mut q = Voices { part: [[0.0; HEAD]; WISHES], persons: [(0.0, 0.0); WISHES] };
        for x in 0..h.n {
            let s = h.sign[x];
            if s & ALONG == 0 || s & (ROLE << ME) & !me != 0 { continue; }
            let s = s & !(ROLE << ME);
            if s & SELF != 0 { q.part[p.wish as usize][x] = 1.0; continue; }
            if !self.can.hear { continue; }
            let s = s & !ALONG;
            // the same sign looks the same to everybody here: count once
            let mut at = (crate::luck::stir(s) as usize) & (KNOWN - 1);
            let m = loop {
                let z = self.known[at].get();
                if z.0 == s && z.2 == self.round { break z.1; }
                if z.2 != self.round {
                    let mut m = [0.0f32; WISHES];
                    for (l, n) in &self.looks { if s & !l == 0 { for o in 0..WISHES { m[o] += n[o]; } } }
                    let all: f32 = m.iter().sum();
                    if all > 0.0 { for o in 0..WISHES { m[o] /= all; } }
                    self.known[at].set((s, m, self.round));
                    break m;
                }
                at = (at + 1) & (KNOWN - 1);
            };
            for o in 0..WISHES { q.part[o][x] = m[o]; }
        }
        if self.can.hear { for t in &p.ties { if t.known && t.who != NOBODY { let o = &self.p[t.who as usize]; if o.alive && o.place as usize == c { let z = &mut q.persons[o.wish as usize]; z.0 += t.word; z.1 += t.hazy; } } } }
        q
    }

    /// What one piece of a season brings if they do it alone.
    #[inline]
    fn makes(&self, i: u32, k: usize, c: usize) -> f32 {
        let s = self.p[i as usize].skill;
        self.land.brings[c][k] * self.places[c].stock[k] * if k == 3 { s * s } else { 1.0 }
    }

    /// The rest of the season, piece by piece.
    fn day(&mut self, i: u32, c: usize) {
        let me = i as usize;
        let mut left = SLOTS as f32 - (self.p[me].act != APART) as u8 as f32 - self.p[me].busy;
        self.p[me].busy = 0.0;
        let mut least = f32::MAX;
        while left >= 1.0 {
            left -= 1.0;
            let ran = self.l.chance(TRY);
            let p = &self.p[me];
            let mut best = (REST, 0u8, 0usize, NOBODY);
            let mut all = [best; 12];
            let mut m = 0;
            let mut offer = |v: f32, what: u8, k: usize, o: u32| { all[m] = (v, what, k, o); m += 1; if v > best.0 { best = (v, what, k, o); } };
            for k in 0..GOODS { offer(p.good(k, self.makes(i, k, c)), 1, k, NOBODY); }
            let holder = self.places[c].seen.iter().copied().find(|&h| self.p[h as usize].thing & BIG_THING != 0);
            if let Some(h) = holder {
                if h == i { offer(self.expect(i, WORK, i) + self.land.hands(1.0 / SLOTS as f32) * p.more(self.land.big_kind), 2, 0, i); }
                else { offer(self.expect(i, WORK, h), 2, 0, h); }
            }
            let me_ = self.role(i);
            offer(p.head.guess(SWAP | me_), 3, 0, NOBODY);
            if self.can.road { offer(p.head.guess(SWAP | FAR | me_), 3, 1, NOBODY); }
            let c2 = &self.places[c].who;
            let t = c2[self.l.below(c2.len())];
            if t != i {
                let q = &self.p[t as usize];
                let k = (0..GOODS).max_by(|&a, &b| p.good(a, q.hold[a].min(self.land.carry)).total_cmp(&p.good(b, q.hold[b].min(self.land.carry)))).unwrap();
                let win = p.strong * p.strong / (p.strong * p.strong + q.strong * q.strong);
                let mut g = p.good(k, q.hold[k].min(self.land.carry)) * (1.0 - self.land.hide);
                let small = g;
                // they live better since they hold it
                let thing = q.thing != 0;
                if thing { g = g.max((q.felt - p.felt) * SINCE as f32); }
                offer(win * g - (1.0 - win) * PAIN + self.expect(i, TAKE, t), 4, if thing && g > small { GOODS } else { k }, t);
            }
            if self.can.show && p.skill > 0.5 {
                let t = c2[self.l.below(c2.len())];
                if t != i && self.p[t as usize].busy == 0.0 && self.p[t as usize].skill < p.skill - 0.2 {
                    let mine = self.look(i, t) & MINE != 0;
                    offer(self.expect(i, SHOW, t) + if mine { KIN * self.gain(t, i, c) } else { 0.0 }, 5, 0, t);
                }
            }
            least = least.min(best.0);
            if ran { best = all[self.l.below(m)]; }
            let (_, what, k, o) = best;
            if i == self.trace { println!("   {} {k} for {:.2} | has {:.2?}", ["rests", "fetches", "works for", "swaps", "takes", "shows"][what as usize], best.0, self.p[me].hold); }
            match what {
                0 => {}
                1 => { let y = self.makes(i, k, c); self.p[me].hold[k] += y; let s = &mut self.places[c].stock[k]; *s *= (-1.0 / (self.land.room[c] * 2.0)).exp(); if k == 3 { let s = &mut self.p[me].skill; *s += DOING * (1.0 - *s); } }
                2 => self.works.push((i, o, 1.0)),
                3 => { let far = k == 1; let mut y = self.swap(i, c, far); if far { left -= self.land.way; y /= 1.0 + self.land.way; } let b = SWAP | me_ | if far { FAR } else { 0 }; let now = self.now; self.p[me].head.learn(b, y, None, 1.0, now, &mut self.l); }
                4 => self.take(i, o, k),
                _ => {
                    // whoever is around and sees more in it than in their own work can watch as well
                    let mut v = [(NOBODY, 0.0); HEAR];
                    for x in 0..HEAR {
                        let q = if x == 0 { o } else { match self.someone(c, i) { Some(q) => q, None => continue } };
                        let g = self.gain(q, i, c);
                        if v.iter().any(|y| y.0 == q) || self.p[q as usize].busy > 0.0 || (x > 0 && g < self.p[q as usize].least) { continue; }
                        v[x] = (q, g);
                        let s = self.p[me].skill;
                        let q = &mut self.p[q as usize];
                        q.skill += SHOWN * (s - q.skill).max(0.0);
                        q.busy += 1.0;
                        self.seen.shown += 1;
                    }
                    self.shows.push((i, v));
                }
            }
            if self.ask(i, c) { left -= HAND; }
        }
        if least < f32::MAX { self.p[me].least = least; }
    }
    /// What being shown the hard craft once is worth to somebody: one step on the way to what the other can do, from now on.
    fn gain(&self, i: u32, from: u32, c: usize) -> f32 { let (p, q) = (&self.p[i as usize], &self.p[from as usize]); SHOWN * (q.skill * q.skill - p.skill * p.skill).max(0.0) * self.land.brings[c][3] * p.more(3) * LATER / (1.0 - LATER) }

    /// Hand to hand: I give you this, and in the same moment you give me that. Only if both would rather have it so.
    fn swap(&mut self, i: u32, c: usize, far: bool) -> f32 {
        let at = if far { let n = self.places.len(); let d = self.l.below(n); if d == c { (d + 1) % n } else { d } } else { c };
        let mut total = 0.0;
        for _ in 0..MEET {
            let Some(j) = self.someone(at, i) else { continue };
            for _ in 0..4 {
                let (a, b) = (&self.p[i as usize], &self.p[j as usize]);
                let (mut ma, mut mb) = ([0.0; GOODS], [0.0; GOODS]);
                for k in 0..GOODS { ma[k] = a.more(k); mb[k] = b.more(k); }
                let mut best = (0.02, 0, 0, 0.0, 0.0);
                for x in 0..GOODS { for y in 0..GOODS {
                    if x == y || a.hold[x] < 0.25 || b.hold[y] < 0.25 { continue; }
                    // a size both like: what they gain is shared alike when the piece lies between what each would give
                    let r = ((ma[x] / ma[y].max(1e-3)) * (mb[x] / mb[y].max(1e-3))).sqrt().clamp(0.1, 10.0);
                    let nx = (0.5f32).min(a.hold[x]).min(b.hold[y] / r);
                    let ny = nx * r;
                    let g = (ny * ma[y] - nx * ma[x]).min(nx * mb[x] - ny * mb[y]);
                    if g > best.0 { best = (g, x, y, nx, ny); }
                } }
                let (_, x, y, nx, ny) = best;
                if nx <= 0.0 { break; }
                total += ny * ma[y] - nx * ma[x];
                // what a thing brought is known by what one got for it: by what that does for the body, or, if it is good for nothing, by what that brings in turn.
                // (Counting what useful things bring as well let hopes feed on hopes, up to millions.)
                let felt = |p: &Person, k: usize, n: f32| { let b = NEEDS[k] * n / (1.0 + p.hold[k] + 0.5 * n); (b, b.max(n * p.plain[k] * LATER)) };
                let (fa, fb) = (felt(a, y, ny), felt(b, x, nx));
                self.gives(i, x, nx, fa);
                self.gives(j, y, ny, fb);
                self.p[i as usize].hold[y] += ny;
                self.p[j as usize].hold[x] += nx;
                self.seen.swaps[far as usize] += 1;
                if far { self.seen.from_far[y] += ny; self.seen.from_far[x] += nx; }
            }
        }
        total
    }
    /// Gives away so much and gets this good for it.
    fn gives(&mut self, i: u32, k: usize, n: f32, (body, good): (f32, f32)) {
        let p = &mut self.p[i as usize];
        p.hold[k] = (p.hold[k] - n).max(0.0);
        p.worth[k] += LEARN * (good / n - p.worth[k]);
        p.plain[k] += LEARN * (body / n - p.plain[k]);
        p.gave[k] += LEARN * n;
    }

    fn take(&mut self, i: u32, t: u32, k: usize) {
        let (a, b) = (self.p[i as usize].strong, self.p[t as usize].strong);
        let win = a * a / (a * a + b * b);
        self.did(i, t, TAKE);
        if !self.l.chance(win) { self.p[i as usize].hurt += PAIN; self.came(i, t, 0.0); return; }
        if k == GOODS {
            let x = self.p[t as usize].thing;
            self.p[t as usize].thing = 0;
            self.p[i as usize].thing |= x;
            self.wrongs.push(Wrong { who: t, by: i, ev: TOOK, k, n: x as f32 });
        } else {
            if self.l.chance(self.land.hide) { return; }
            let n = self.p[t as usize].hold[k].min(self.land.carry);
            if n <= 0.0 { return; }
            let v = n * self.p[t as usize].more(k);
            self.p[t as usize].hold[k] -= n;
            self.p[i as usize].hold[k] += n;
            self.came(t, i, -v);
            self.wrongs.push(Wrong { who: t, by: i, ev: TOOK, k, n });
        }
        self.seen.took += 1;
        let c = self.p[i as usize].place as usize; self.places[c].tally.took += 1.0;
    }

    /// "Give me something." The other gives or doesn't.
    fn ask(&mut self, i: u32, c: usize) -> bool {
        let Some(t) = self.someone(c, i) else { return false };
        if self.expect(i, ASK, t) < HAND * REST && !self.l.chance(TRY) { return false; }
        let (a, b) = (&self.p[i as usize], &self.p[t as usize]);
        // what helps me most for what it costs them
        let k = (0..GOODS).max_by(|&x, &y| { let f = |k: usize| if b.hold[k] < 0.25 { 0.0 } else { a.more(k) / b.more(k).max(0.05) }; f(x).total_cmp(&f(y)) }).unwrap();
        let n = b.hold[k].min(0.5);
        let (gain, cost) = (a.good(k, n), n * b.more(k));
        let mine = self.look(t, i) & MINE != 0;
        let yes = self.expect(t, GIVE | ASKED, i) - cost + if mine { KIN * gain } else { 0.0 };
        let no = self.expect(t, NOTHING | ASKED, i);
        let give = n > 0.05 && (yes > no) != self.l.chance(TRY);
        if give {
            self.did(t, i, GIVE | ASKED);
            self.p[t as usize].hold[k] -= n;
            self.p[i as usize].hold[k] += n;
            self.came(i, t, gain);
            self.learn(i, ASK, t, gain, 1.0);
            self.seen.gave += 1;
        } else {
            self.did(t, i, NOTHING | ASKED);
            self.learn(i, ASK, t, 0.0, 1.0);
            self.wrongs.push(Wrong { who: i, by: t, ev: REFUSED, k, n });
            self.seen.refused += 1;
        }
        true
    }

    /// Whoever got something from somebody answers it: with much, with little, or not at all.
    fn answers(&mut self) {
        let works = std::mem::take(&mut self.works);
        let mut w: Vec<(u32, u32, f32)> = vec![];
        for x in works { match w.iter_mut().find(|y| y.0 == x.0 && y.1 == x.1) { Some(y) => y.2 += x.2, None => w.push(x) } }
        let mut hands: Vec<(u32, f32)> = vec![];
        for x in &w { match hands.iter_mut().find(|y| y.0 == x.1) { Some(y) => y.1 += x.2, None => hands.push((x.1, x.2)) } }
        let k = self.land.big_kind;
        for (i, h, n) in w {
            let all = hands.iter().find(|y| y.0 == h).unwrap().1;
            let y = n * self.land.hands(all / SLOTS as f32);
            let v = y * self.p[h as usize].more(k);
            self.p[h as usize].hold[k] += y;
            self.seen.made += y; self.seen.worked += n; { let c = self.p[i as usize].place as usize; self.places[c].tally.worked += n; }
            if i == h { self.learn(i, WORK, i, v / n - self.land.hands(1.0 / SLOTS as f32) * self.p[i as usize].more(k), 1.0); continue; }
            self.came(h, i, v);
            let g = self.reward(h, i, v, WORKED);
            self.learn(i, WORK, h, g / n, 1.0);
            let c = self.p[i as usize].place as usize;
            self.witness(c, [i, h], WORK, h, g / n);
        }
        let shows = std::mem::take(&mut self.shows);
        for (t, v) in shows {
            let mut g = 0.0;
            for (i, v) in v { if i != NOBODY { self.came(i, t, v); g += self.reward(i, t, v, SHOWED); } }
            let i = v[0].0;
            self.learn(t, SHOW, i, g, 1.0);
            let c = self.p[i as usize].place as usize;
            self.witness(c, [i, t], SHOW, i, g);
        }
    }
    fn reward(&mut self, i: u32, j: u32, v: f32, ev: u64) -> f32 {
        let mut best = (self.expect(i, NOTHING | ev, j), NOTHING, 0, 0.0);
        let mut all = [best; 3];
        if self.can.reward {
            for (x, part) in GIFT.iter().enumerate() {
                let (a, b) = (&self.p[i as usize], &self.p[j as usize]);
                // what pleases them most for what it costs me
                let amount = |k: usize| (part * v / a.more(k).max(0.05)).min(a.hold[k]);
                let k = (0..GOODS).max_by(|&x, &y| (amount(x) * b.more(x)).total_cmp(&(amount(y) * b.more(y)))).unwrap();
                let n = amount(k);
                if n < 0.02 { continue; }
                let bits = GIVE | ev | if x == 1 { MUCH } else { 0 };
                all[x + 1] = (self.expect(i, bits, j) - n * a.more(k), bits, k, n);
                if all[x + 1].0 > best.0 { best = all[x + 1]; }
            }
            if self.l.chance(TRY) { best = all[self.l.below(3)]; }
        }
        let (_, bits, k, n) = best;
        self.did(i, j, bits | ev);
        if n <= 0.0 { return 0.0; }
        let g = n * self.p[j as usize].more(k);
        self.p[i as usize].hold[k] -= n;
        self.p[j as usize].hold[k] += n;
        self.seen.rewarded += 1;
        g
    }

    /// Would they themselves want to see this one hit for what they did?
    fn stance(&self, i: u32, w: &Wrong) -> f32 {
        let l = self.look(i, w.who);
        let r = self.look(i, w.by);
        self.expect(i, HIT | w.ev, w.by) + if l & MINE != 0 { ANGER } else { 0.0 } - if r & MINE != 0 { ANGER } else { 0.0 }
    }
    /// For every sign they go by when somebody is to be hit: what those who bear it say, from no (-1) to yes (1).
    fn verdict(&self, h: u32, own: f32, w: &Wrong, voices: &[(u32, f32)], said: f32) -> [f32; HEAD] {
        let mut q = [0.0; HEAD];
        let me = self.role(h);
        let f = &self.p[h as usize].head.words;
        let mut looks = [0u64; HEAR + 8];
        for (x, &(o, _)) in voices.iter().enumerate() { looks[x] = JUDGE | w.ev | self.look(h, o); }
        for x in 0..f.n {
            let s = f.sign[x];
            if s & JUDGE == 0 { continue; }
            if s & SELF != 0 { if s & !(JUDGE | SELF | me) == 0 { q[x] = own.clamp(-1.0, 1.0); } continue; }
            if s & WRITTEN != 0 { if s & !(JUDGE | WRITTEN | w.ev | me) == 0 { q[x] = said.clamp(-1.0, 1.0); } continue; }
            if !self.can.hear { continue; }
            let (mut m, mut n) = (0.0, 0.0);
            for (x, &(o, y)) in voices.iter().enumerate() { if o != h && s & !looks[x] == 0 { m += y; n += 1.0; } }
            if n > 0.0 { q[x] = m / n; }
        }
        q
    }
    fn complain(&mut self, c: usize, who: &[u32]) {
        let mut wrongs = std::mem::take(&mut self.wrongs);
        for w in std::mem::take(&mut self.places[c].old) { let ok = |i: u32| self.p[i as usize].alive && self.p[i as usize].place as usize == c; if ok(w.who) && ok(w.by) { wrongs.push(w); } }
        // who did something else than I had wanted
        for &i in who { if self.p[i as usize].wish as usize == TOGETHER { continue; } if let Some(j) = self.someone(c, i) { if self.p[j as usize].act != self.p[i as usize].wish { wrongs.push(Wrong { who: i, by: j, ev: AGAINST, k: 0, n: 0.0 }); } } }
        if !self.can.hit { return; }
        let mut next = 0;
        while next < wrongs.len() {
            let w = wrongs[next];
            next += 1;
            let e = match w.ev { TOOK => 0, REFUSED => 1, HURT => 3, _ => 2 };
            let (s, x) = (self.p[w.who as usize].strong, self.p[w.by as usize].strong);
            let alone = PAIN * x * x / (x * x + s * s);
            // calling costs little; hitting alone is a risk
            let angry = if w.ev == TOOK || w.ev == HURT { ANGER } else { 0.0 };
            if (self.stance(w.who, &w) + angry - HAND * REST <= 0.0) != self.l.chance(TRY * LEARN) { continue; }
            self.seen.calls += 1;
            let mut hear: Vec<u32> = (0..HEAR).filter_map(|_| self.someone(c, w.who)).filter(|&h| h != w.by).collect();
            for x in 0..self.places[c].seen.len() { let o = self.places[c].seen[x]; if o != w.who && o != w.by { hear.push(o); } }
            hear.sort_unstable();
            hear.dedup();
            // what those one notices think of it, everybody hears
            let mut voices: Vec<(u32, f32)> = vec![(w.who, 1.0), (w.by, -1.0)];
            for x in 0..self.places[c].seen.len() { let o = self.places[c].seen[x]; if o != w.who && o != w.by { let v = self.stance(o, &w); if v.abs() > HAND { voices.push((o, v.signum())); } } }
            let said = self.places[c].said[e];
            let mut hit: Vec<u32> = vec![];
            let mut went: Vec<(u32, bool, [f32; HEAD])> = vec![];
            let mut ordered = false;
            for &h in &hear {
                let p = &self.p[h as usize];
                let own = self.stance(h, &w);
                // so much would come of hitting, going by who says so
                let q = self.verdict(h, own, &w, &voices, said);
                let v: f32 = (0..p.head.words.n).map(|x| p.head.words.w[x] * q[x]).sum();
                went.push((h, v > HAND, q));
                if v > HAND { hit.push(h); if own <= 0.0 { ordered = true; } }
            }
            // the wronged one listens as well
            let heed = if self.can.resent { let q = self.verdict(w.who, 0.0, &w, &voices[1..], said); let p = &self.p[w.who as usize]; (0..p.head.words.n).map(|x| p.head.words.w[x] * q[x]).sum() } else { 0.0f32 };
            if stance_alone(alone, angry + heed + self.expect(w.who, HIT | w.ev, w.by)) || !hit.is_empty() { hit.push(w.who); }
            if hit.is_empty() { self.did(w.who, w.by, NOTHING | w.ev); continue; }
            let all: f32 = hit.iter().map(|&h| self.p[h as usize].strong.powi(2)).sum();
            let win = all / (all + x * x);
            self.did(w.who, w.by, HIT | w.ev);
            // the blows of many hurt more than those of one
            let pain = PAIN * win * (1.0 + (hit.len() as f32).ln());
            // they see them coming: is it worth more than being hit?
            let lose = if w.k < GOODS { w.n.min(self.p[w.by as usize].hold[w.k]) } else { 0.0 };
            let mut good = 0.0; // for the one who was wronged
            let mut risk = 0.0;
            let price = if w.k == GOODS { self.p[w.by as usize].felt.max(0.0) } else { lose * self.p[w.by as usize].more(w.k) };
            let y;
            if w.ev != AGAINST && w.ev != HURT && pain > price && (lose > 0.0 || w.k == GOODS) {
                if w.k == GOODS { let b = w.n as u8 & self.p[w.by as usize].thing; self.p[w.by as usize].thing &= !b; self.p[w.who as usize].thing |= b; good = price; }
                else { let g = lose * self.p[w.who as usize].more(w.k); self.p[w.by as usize].hold[w.k] -= lose; self.p[w.who as usize].hold[w.k] += lose; self.came(w.who, w.by, g); good = g; }
                y = -price;
                if w.ev == TOOK { self.seen.back += 1; self.places[c].tally.back += 1.0; } else {
                    // whoever had to give because they were hit was robbed as well
                    self.seen.took += 1; self.seen.pressed += 1;
                    wrongs.push(Wrong { who: w.by, by: w.who, ev: TOOK, k: w.k, n: lose });
                }
            } else {
                y = -pain;
                self.p[w.by as usize].hurt += pain;
                risk = PAIN * (1.0 - win) / hit.len() as f32;
                for &h in &hit { self.p[h as usize].hurt += risk; }
                self.came(w.who, w.by, -risk);
                self.seen.hits += 1;
                self.places[c].tally.hits += 1.0;
                if w.ev == TOOK { self.places[c].tally.back += 1.0; }
                if w.ev == AGAINST { self.places[c].tally.made_to += 1.0; }
                if w.ev == HURT { self.seen.revenge += 1; }
                if self.can.resent { let o = hit[self.l.below(hit.len())]; self.places[c].old.push(Wrong { who: w.by, by: o, ev: HURT, k: 0, n: 0.0 }); }
            }
            // whose word on this was worth going along with? What was good for the wronged one counts as far as one feels with others.
            for (h, yes, q) in went {
                let y = SEEN * good - if yes { risk } else { 0.0 };
                let now = self.now;
                let (e, _) = self.p[h as usize].head.words.learn_parts(&q, y, 0.0, 0.0, now);
                if e.abs() > SURPRISE && self.l.chance(e.abs().min(1.0)) {
                    let x = self.l.below(voices.len() + 1);
                    let b = if x == voices.len() { JUDGE | SELF | self.role(h) } else { JUDGE | w.ev | self.look(h, voices[x].0) };
                    self.p[h as usize].head.words.wonder(b, 0.0, now, &mut self.l);
                }
            }
            if ordered { self.seen.ordered += 1; }
            self.came(w.by, w.who, y);
            // it hurt not to go along with them
            if w.ev == AGAINST { self.heard(w.by, w.who, -y); }
            else { let bits = if w.ev == TOOK { TAKE } else if w.ev == HURT { HIT } else { NOTHING | ASKED }; self.witness(c, [w.who, w.by], bits, w.who, y); }
        }
    }

    /// So much better it went, or would have gone, as this one said.
    fn heard(&mut self, i: u32, j: u32, y: f32) {
        let (b, now) = (ALONG | self.look(i, j), self.now);
        let p = &mut self.p[i as usize];
        p.tie_mut(j, now).known = true;
        let t = p.ties.iter_mut().find(|t| t.who == j).map(|t| (&mut t.word, &mut t.hazy));
        p.head.learn(b, y, t, 1.0, now, &mut self.l);
    }
    /// What was done together is over, and everybody sees what the others brought home: whose word was worth going along with?
    fn lessons(&mut self, c: usize, who: &[u32]) {
        let n = who.len() as f32;
        let (mut got, mut did, mut all) = ([0.0f32; WISHES], [0.0f32; WISHES], 0.0);
        self.wants.resize(self.p.len(), (u16::MAX, 0));
        for &i in who { let p = &self.p[i as usize]; self.wants[i as usize] = (c as u16, p.wish); let a = p.act.min(TOGETHER as u8) as usize; got[a] += p.pay; did[a] += 1.0; all += p.pay / n; }
        // which of the things that were done was the best one to want?
        let best = (0..WISHES).filter(|&o| did[o] > 0.0).max_by(|&a, &b| (got[a] / did[a]).total_cmp(&(got[b] / did[b]))).unwrap() as u8;
        for (x, &i) in who.iter().enumerate() {
            let me = i as usize;
            {
                let p = &mut self.p[me];
                p.right += LEARN * ((p.wish == best) as u8 as f32 - p.right);
                for o in 0..TOGETHER { if did[o] > 0.0 && p.act != o as u8 { p.usual[o] += LEARN * SEEN * (got[o] / did[o] - p.usual[o]); } }
            }
            let act = self.p[me].act.min(TOGETHER as u8);
            let pay = self.p[me].pay;
            let came = |w: u8| if w == act { Some(pay - all) } else if did[w as usize] > 0.0 { Some(got[w as usize] / did[w as usize] - all) } else { None };
            let (now, role, wish) = (self.now, self.role(i), self.p[me].wish);
            for o in 0..WISHES {
                let Some(y) = came(o as u8) else { continue };
                // it was wanted by these: how much came of it, against what I thought?
                let q = &self.asked[x];
                let p = &mut self.p[me];
                let (e, d) = p.head.words.learn_parts(&q.part[o], y, q.persons[o].0, q.persons[o].1, now);
                if !self.can.hear { continue; }
                for t in &mut p.ties { if t.known && t.who != NOBODY && self.wants[t.who as usize] == (c as u16, o as u8) { t.word += d * t.hazy; t.hazy = (t.hazy * (1.0 - t.hazy / (1.0 + q.persons[o].1))).max(crate::mind::SURE); } }
                // what was it about those who wanted it? one of their signs, or that one person
                if e.abs() > SURPRISE && self.l.chance(e.abs().min(1.0)) {
                    let s = &self.places[c].seen;
                    let j = if !s.is_empty() && self.l.chance(0.5) { s[self.l.below(s.len())] } else { who[self.l.below(who.len())] };
                    if self.p[j as usize].wish as usize != o { continue; }
                    if j == i { self.p[me].head.words.wonder(ALONG | SELF | role, 0.0, now, &mut self.l); continue; }
                    if self.l.chance(0.5) { self.p[me].tie_mut(j, now).known = true; } else { let b = ALONG | self.look(i, j); self.p[me].head.words.wonder(b, 0.0, now, &mut self.l); }
                }
            }
            // they did what I wanted, after what I had done to them
            if wish < TOGETHER as u8 { for t in 0..TIES { let j = self.p[me].ties[t].who; if j != NOBODY && self.p[me].ties[t].bits != 0 && self.p[j as usize].alive && self.p[j as usize].place as usize == c && self.p[j as usize].act == wish { self.came(i, j, pay / n); } } }
        }
    }

    /// The end of a season: the body feels what it has; things wear; some are born and some die.
    fn body(&mut self, i: u32, c: usize) {
        let me = i as usize;
        let now = self.now;
        for x in 0..TIES { let t = self.p[me].ties[x]; if t.bits != 0 && now - t.at >= SINCE { self.close(i, t.who); } }
        let p = &mut self.p[me];
        let mut felt = -p.hurt;
        p.hurt = 0.0;
        for k in 0..GOODS { felt += NEEDS[k] * (1.0 + p.hold[k]).ln(); }
        let had = p.hold[0] + p.hold[1];
        if i == self.trace { println!("   eats {had:.2}"); }
        for k in 0..2 { self.seen.ate[k] += p.hold[k]; }
        for k in 2..GOODS { self.seen.ate[k] += p.hold[k]; }
        p.felt += LEARN * (felt - p.felt);
        for k in 0..GOODS { p.hold[k] *= self.land.keeps[k]; p.gave[k] *= 1.0 - LEARN; }
        self.seen.people += 1.0; self.places[c].tally.people += 1.0;
        let hungry = (1.0 - had / WELL).max(0.0);
        let age = (now - self.p[me].born) as f32;
        let old = ((age - OLD) / (OLD * 0.25)).max(0.0);
        let (starve, other) = (STARVE * hungry * hungry, DEATH * (1.0 + 10.0 * old * old));
        if self.l.chance(starve + other) {
            self.seen.died += 1;
            if starve > other { self.seen.starved += 1; self.places[c].tally.starved += 1.0; }
            self.places[c].who.retain(|&j| j != i);
            self.places[c].lies |= self.p[me].thing;
            self.p[me].alive = false;
            self.p[me].thing = 0;
            self.p[me].ties = Default::default();
            self.p[me].head = Default::default();
            return;
        }
        if age > YOUNG as f32 * 0.25 && age < OLD && self.l.chance(BIRTH * (2.0 * had / WELL - 1.0).clamp(0.0, 1.0)) { self.child(i, c); }
    }
    /// A child has what its mother thinks, some of it wrongly, and some of what others around it think.
    fn child(&mut self, i: u32, c: usize) {
        self.seen.born += 1;
        let other = self.someone(c, i);
        let j = self.add(c, i) as usize;
        let mut h = self.p[i as usize].head.clone();
        let now = self.now;
        if let Some(o) = other { let q = self.p[o as usize].head.clone(); self.take_over(&mut h, &q, 0.5); }
        for h in h.shelves_mut() { for x in 0..h.n { h.last[x] = now; if self.l.chance(WRONG) { h.w[x] = if self.l.chance(0.5) { 0.0 } else { h.w[x] * (1.0 + self.l.bell()) }; } } }
        self.p[j].head = h;
        self.p[j].usual = self.p[i as usize].usual;
        self.p[j].worth = self.p[i as usize].worth;
        self.p[j].plain = self.p[i as usize].plain;
        self.p[j].felt = self.p[i as usize].felt;
    }
    fn take_over(&mut self, h: &mut crate::mind::Head, q: &crate::mind::Head, part: f32) {
        for (h, q) in h.shelves_mut().into_iter().zip(q.shelves()) {
            for x in 0..q.n {
                if !self.l.chance(part) { continue; }
                let was = (0..h.n).find(|&y| h.sign[y] == q.sign[x]).map(|y| h.w[y]);
                h.put(q.sign[x], was.map_or(q.w[x], |w| 0.5 * (w + q.w[x])), self.now);
            }
        }
    }
    /// What lies around gets picked up by whoever comes first.
    fn pick_up(&mut self, c: usize) {
        for b in 0..4 { if self.places[c].lies >> b & 1 == 1 { if let Some(o) = self.someone(c, NOBODY) { self.p[o as usize].thing |= 1 << b; self.places[c].lies &= !(1 << b); } } }
    }

    /// To whom they listen; now and then a look at how others live, somewhere else.
    fn rest(&mut self, i: u32, c: usize) {
        let me = i as usize;
        if self.l.chance(LEARN) {
            // to whom do I listen most? Others can see that.
            let mut best = (f32::MIN, NOBODY);
            for x in 0..TIES + MEET {
                let o = if x < TIES { self.p[me].ties[x].who } else { self.someone(c, i).unwrap_or(NOBODY) };
                if o == NOBODY || !self.p[o as usize].alive || self.p[o as usize].place as usize != c { continue; }
                let p = &self.p[me];
                let v = p.head.guess(ALONG | self.look(i, o)) + p.tie(o).map_or(0.0, |t| if t.known { t.word } else { 0.0 });
                if v > best.0 { best = (v, o); }
            }
            self.p[me].names = best.1;
        }
        // now and then somebody writes down what they think should happen to such people
        if self.l.chance(TRY * LEARN) {
            let role = self.role(i);
            for (e, ev) in [TOOK, REFUSED, AGAINST, HURT].into_iter().enumerate() { let g = self.p[me].head.guess(HIT | ev | role) - self.p[me].head.guess(NOTHING | ev | role); if g.abs() > SURPRISE { let s = &mut self.places[c].said[e]; *s = (*s + g.signum()).clamp(-2.0, 2.0); } }
        }
        if !self.can.look || !self.l.chance(LOOK) || self.places.len() < 2 || !self.can.road { return; }
        let d = self.l.below(self.places.len());
        if d == c { return; }
        let here = self.p[me].felt;
        if self.places[d].who.is_empty() {
            // nobody there: what would the ground give me?
            let there: f32 = (0..3).map(|k| NEEDS[k] * (1.0 + self.land.brings[d][k] * SLOTS as f32 / 3.0).ln()).sum();
            if there > here + self.land.move_ { self.go(i, c, d); }
            return;
        }
        let there = self.places[d].felt;
        if there > self.places[c].felt + REST {
            // they live better there: do as somebody there does, without knowing why
            let o = self.places[d].who[self.l.below(self.places[d].who.len())];
            let q = self.p[o as usize].head.clone();
            let mut h = self.p[me].head.clone();
            self.take_over(&mut h, &q, 0.5);
            self.p[me].head = h;
        }
        if there > here + self.land.move_ { self.go(i, c, d); }
    }
    fn go(&mut self, i: u32, c: usize, d: usize) {
        self.places[c].who.retain(|&j| j != i);
        self.places[c].lies |= self.p[i as usize].thing;
        let p = &mut self.p[i as usize];
        p.thing = 0; p.place = d as u16; p.names = NOBODY;
        self.places[d].who.push(i);
        self.seen.moved += 1; self.places[d].tally.moved += 1.0;
    }
}
fn stance_alone(risk: f32, good: f32) -> bool { good > risk }
