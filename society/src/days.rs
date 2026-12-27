//! Judging by living it again. A person has a usual year: what they fetch in each month, and how much. To find out whether a change is worth it they
//! live the coming two years in their head, as the last one was, with and without the change, and feel the difference. The same body, the same
//! feelings, the same luck; only the change is different. Nothing in here knows what is good for what: it only tries and feels.
//! In this first test the head knows nature's true laws (results/fresh-design/TEST1.md).
use super::*;

pub(super) const MONTHS: usize = SEASONS as usize * TURNS;
/// so many different things one usually fetches in a month; so many things to do before a change is made
const FETCH: usize = 4;
const FIRSTS: usize = 3;
/// so many times one can begin something in a month (a limit of the computer, the last time is for resting)
const BEGIN: usize = 10;
/// so many changes come to mind each time: things to make; things to fetch otherwise
const MAKE: usize = 20;
const OTHERWISE: usize = 12;

/// fetch so much of a kind of wild thing
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Fetch { pub kind: u8, pub want: f32 }
type Month = [Fetch; FETCH];
pub type Year = [Month; MONTHS];
#[derive(Clone, Copy, Debug)]
pub enum First { None, Fetch(Fetch), Pick(V), Work(Option<V>, V), Go(usize) }
#[derive(Clone, Copy)]
pub struct Change { first: [First; FIRSTS], year: Year }
/// What somebody means to do.
#[derive(Clone)]
pub struct Days { pub year: Year, first: [First; FIRSTS], todo: Month, /// what I would miss least, should my hands be full
    least: V, /// what I foresaw to feel in the next two years (to look at from outside)
    pub hoped: [f32; 2] }
impl Default for Days { fn default() -> Self { Days { year: [[Fetch::default(); FETCH]; MONTHS], first: [First::None; FIRSTS], todo: Default::default(), least: [0.0; K], hoped: [0.0; 2] } } }

#[derive(Clone, Copy)]
struct Item { v: V, d: [f32; DOES], much: f32 }
/// Somebody in somebody's head, mostly oneself.
#[derive(Clone)]
struct Life { /// which month of the year it is; none: the one that is now
    month: Option<usize>, hold: [Item; HOLD + 1], n: usize, b: Body, weary: [f32; 2], free: f32, kids: f32, grief: f32, place: usize, first: [First; FIRSTS], todo: Month, /// what came of the change: the thing made or picked up, else the raw thing fetched for it
    made: Option<V>, sure: bool }

/// the wild thing here that is most like this kind
fn most_like(n: &Nature, p: &Place, kind: usize) -> usize { let mut m = (f32::MAX, 0); for (b, w) in p.wild.iter().enumerate() { let f = far(&n.raw[kind], &n.raw[w.kind]); if f < m.0 { m = (f, b); } } m.1 }
fn best_of(h: &[Item], what: usize) -> f32 { h.iter().fold(0.0, |m, h| f32::max(m, h.d[what])) }

impl Life {
    fn tires(&mut self, time: f32, work: bool) { let to = self.b.after(time, work); self.weary[0] += 0.5 * (self.b.tired + to) * time; self.weary[1] += time; self.b.tired = to; }
    fn have(&self) -> &[Item] { &self.hold[..self.n] }
    fn find(&self, v: &V) -> Option<usize> { self.have().iter().position(|h| far(&h.v, v) < SAME_THING) }
    fn drop(&mut self, k: usize) { self.n -= 1; self.hold[k] = self.hold[self.n]; }
    fn get(&mut self, n: &Nature, v: &V, much: f32, least: &V) {
        if let Some(k) = self.find(v) { self.hold[k].much += much; } else { self.hold[self.n] = Item { v: *v, d: n.does(v), much }; self.n += 1; }
        if self.n > HOLD { let k = self.find(least).unwrap_or_else(|| (0..HOLD).min_by(|&x, &y| self.hold[x].much.total_cmp(&self.hold[y].much)).unwrap()); self.drop(k); }
        let all: f32 = self.have().iter().map(|h| h.much).sum();
        if all > CARRY { let k = (0..self.n).max_by(|&x, &y| self.hold[x].much.total_cmp(&self.hold[y].much)).unwrap(); self.hold[k].much -= (all - CARRY).min(self.hold[k].much * 0.9); }
    }
    fn wear(&mut self, k: usize, part: f32) { let h = &mut self.hold[k]; h.much = worn(h.much, h.d[FEEDS], part); if h.much < 0.15 { self.drop(k); } }
}
fn worn(much: f32, feeds: f32, part: f32) -> f32 { if feeds > 0.0 { much - 0.1 * part } else { much * (1.0 - 0.03 * part) } }

impl World {
    /// With what in the hand does one get most of this, and how much in one go?
    fn best_tool(&self, have: &[Item], w: &Wild, season: u32, strong: f32) -> (Option<usize>, f32) {
        let mut m = (None, self.n.takes(None, w, season)); for (k, h) in have.iter().enumerate() { let y = self.n.takes(Some(&h.v), w, season); if y > m.1 { m = (Some(k), y); } }
        (m.0, m.1 * self.n.hands(w.kind, strong))
    }
    fn as_i_am(&self, i: u32) -> Life {
        let p = &self.p[i as usize]; let mut hold = [Item { v: [0.0; K], d: [0.0; DOES], much: 0.0 }; HOLD + 1]; for (k, h) in p.hold.iter().enumerate() { hold[k] = Item { v: h.t.v, d: h.d, much: h.t.much }; }
        Life { month: None, hold, n: p.hold.len(), b: p.body(0.0), weary: p.weary, free: p.free, kids: p.kids.len() as f32, grief: p.grief, place: p.place, first: [First::None; FIRSTS], todo: Default::default(), made: None, sure: false }
    }
    /// The next two years in the head, from now on: what I would feel in each. And what I would have at the start and the end of the second.
    fn relive(&self, me: &Life, c: &Change, least: &V) -> ([f32; 2], Life, Life) {
        let mut l = me.clone(); l.first = c.first; let mut felt = [0.0; 2]; let mut half = l.clone();
        for m in 0..2 * MONTHS {
            if m == MONTHS { half = l.clone(); }
            let at = self.month + m; let season = self.now + (at / TURNS) as u32; let month = (season % SEASONS) as usize * TURNS + at % TURNS;
            // (the first month has already begun)
            let light = self.n.light(season); if m > 0 { l.free = (l.free + light).min(light); }
            l.todo = c.year[month]; l.month = (m > 0).then_some(month);
            for go in 0..BEGIN { if l.free <= 0.0 { break; } l.b.cold = self.chill(l.place, season, best_of(l.have(), WARMS)); if go == BEGIN - 1 || !self.do_next(&mut l, season, least) { let t = l.free; l.free = 0.0; l.tires(t, false); break; } }
            if at % TURNS != TURNS - 1 { continue; }
            // the season ends: eat, freeze, feel, just as the body really does
            let alone = { let w = &self.places[l.place].who; w.len() - (l.place == me.place) as usize == 0 };
            let need = 1.0 + 0.35 * l.kids; let mut want = need + (1.5 - l.b.fed).max(0.0); let mut ate = 0.0;
            let mut last = f32::INFINITY; loop { let mut top: Option<usize> = None; for k in 0..l.n { let h = &l.hold[k]; if h.d[FEEDS] > 0.05 && h.d[ROTS] < last && top.map_or(true, |t| h.d[ROTS] > l.hold[t].d[ROTS]) { top = Some(k); } }
                let Some(k) = top else { break }; let h = &mut l.hold[k]; last = h.d[ROTS]; let e = (want / h.d[FEEDS]).min(h.much); h.much -= e; ate += e * h.d[FEEDS]; want -= e * h.d[FEEDS]; if want < 0.01 { break; } }
            l.b.fed = (l.b.fed + ate - need).clamp(-1.0, 1.5); let warm = best_of(l.have(), WARMS); let cold = self.chill(l.place, season, warm); let hunger = 2.0 * (0.5 - l.b.fed).max(0.0);
            l.b.health = (l.b.health + 0.1 - 0.3 * (-l.b.fed).max(0.0) - 0.08 * cold - 0.1 * l.b.pain).clamp(if season < FIRST { 0.3 } else { 0.01 }, 1.0);
            felt[m / MONTHS] += -hunger - cold - l.b.pain - l.grief + PLEASED * best_of(l.have(), PLEASES).ln_1p() + CHILDREN_PLEASE * l.kids.ln_1p() - ALONE * alone as u8 as f32 - TIRED * l.weary[0] / l.weary[1].max(1e-3); l.weary = [0.0; 2];
            l.grief = 0.0; l.b.pain *= 0.7 / (1.0 + best_of(l.have(), HEALS));
            let mut k = 0; while k < l.n { let h = &mut l.hold[k]; h.much *= if h.d[FEEDS] > 0.0 { 1.0 - h.d[ROTS] } else { 0.99 }; if h.much > 0.05 { k += 1; } else { l.drop(k); } }
            // children: on average
            if season >= FIRST { let die = l.kids * 0.15 * (-l.b.fed).max(0.0); l.kids -= die; l.grief = GRIEF * die; if !alone && l.b.age >= 16.0 && l.b.age < 42.0 && l.b.fed > 0.5 && l.kids < 6.0 { l.kids += 0.03; } }
        }
        (felt, half, l)
    }
    fn chill(&self, place: usize, season: u32, warm: f32) -> f32 { (self.places[place].winter * match season % SEASONS { 3 => 1.0, 1 => 0.0, _ => 0.3 } - warm).max(0.0) }
    /// One thing in the head. False: nothing left to do.
    fn do_next(&self, l: &mut Life, season: u32, least: &V) -> bool {
        for f in 0..FIRSTS { match l.first[f] {
            First::None => continue,
            First::Fetch(mut a) => { if !l.sure { let p = &self.places[l.place]; l.made = Some(self.n.raw[p.wild[most_like(&self.n, p, a.kind as usize)].kind]); } let done = self.fetch_in_head(l, &mut a, season, least); l.first[f] = if done { First::None } else { First::Fetch(a) }; return true; }
            First::Pick(v) => { l.first[f] = First::None; if let Some(x) = self.places[l.place].lying.iter().find(|t| far(&t.v, &v) < SAME_THING) { let t = SHORT / l.b.strength(); l.free -= t; l.tires(t, true); l.made = Some(v); l.sure = true; l.get(&self.n, &v, x.much, least); return true; } }
            First::Work(a, b) => { l.first[f] = First::None; let Some(kb) = l.find(&b) else { continue }; let ka = match a { None => None, Some(a) => match l.find(&a) { Some(k) if k != kb => Some(k), _ => continue } };
                let much = l.hold[kb].much; let t = work_on(much) / l.b.strength(); l.free -= t; l.tires(t, true);
                let new = self.n.use_on(&a.unwrap_or([0.0; K]), &b, (much / 4.0).max(1.0)); if new.is_some() { l.hold[kb].much = 0.0; } if let Some(k) = ka { l.wear(k, 1.0); } let mut k = 0; while k < l.n { if l.hold[k].much > 0.0 { k += 1; } else { l.drop(k); } } if let Some(v) = new { l.made = Some(v); l.sure = true; l.get(&self.n, &v, much, least); } return true; }
            First::Go(c) => { l.first[f] = First::None; let t = way(l.have().iter().map(|h| h.much).sum()) / l.b.strength(); l.free -= t; l.tires(t, true); l.place = c; return true; }
        } }
        for f in 0..FETCH { if l.todo[f].want > 1e-3 { let mut a = l.todo[f]; if self.fetch_in_head(l, &mut a, season, least) { a.want = 0.0; } l.todo[f] = a; return true; } }
        false
    }
    fn fetch_in_head(&self, l: &mut Life, a: &mut Fetch, season: u32, least: &V) -> bool {
        let p = &self.places[l.place]; let b = most_like(&self.n, p, a.kind as usize); let mut w = p.wild[b]; if let Some(m) = l.month { w.stock = self.was[l.place][m][b]; } let w = &w; let s = l.b.strength(); let (k, rate) = self.best_tool(l.have(), w, season, s); if rate < 1e-3 { return true; }
        let part = (a.want / rate).min(1.0); l.free -= part / s; l.tires(part / s, true); let y = (part * rate).min(w.stock * 0.2); a.want -= part * rate; if let Some(k) = k { l.wear(k, part); } if y > 0.01 { l.get(&self.n, &self.n.raw[w.kind], y, least); } a.want < 1e-3
    }

    // ---- once a month ----
    /// So many years in which what comes of it still counts: as long as I can expect to live, and what I made to last.
    fn years(&self, i: u32, half: &Life, end: &Life) -> f32 {
        let me = &self.p[i as usize]; let stay = (1.0 - 4.0 * (0.0015 + 0.0004 * ((me.age - 40.0) / 9.0).exp())).clamp(0.0, 1.0);
        let lasts = match half.made { None => f32::INFINITY, Some(v) => match (half.find(&v), end.find(&v)) { (Some(x), Some(y)) => { let r = end.hold[y].much / half.hold[x].much; if r >= 0.999 { f32::INFINITY } else { ((end.hold[y].much / 0.15).max(1.0).ln() / -r.ln()) + 1.0 } } (Some(_), None) => 1.0, _ => 0.0 } };
        let mut s = 0.0; let mut p = 1.0; let mut y = 0.0; while y < lasts && y < 60.0 { s += p * (lasts - y).min(1.0); p *= stay; y += 1.0; } s
    }
    fn imagine(&mut self, i: u32) {
        let mut l = self.l.clone(); let me = &self.p[i as usize]; let life = self.as_i_am(i); let mine = &me.days; let place = &self.places[me.place]; let month = (self.now % SEASONS) as usize * TURNS + self.month;
        let as_now = Change { first: mine.first, year: mine.year }; let mut least = mine.least;
        // hands full: what would I miss least?
        if me.hold.len() >= HOLD { let mut m = f32::MIN; for k in 0..me.hold.len() { let mut x = life.clone(); let v = x.hold[k].v; x.drop(k); let (f, mut h, e) = self.relive(&x, &as_now, &v); h.made = None; let f = f[0] + self.years(i, &h, &e) * f[1]; if f > m { m = f; least = v; } } }
        let (now, _, _) = self.relive(&life, &as_now, &least); let mut best = (1e-3, as_now, now);
        // (another usual year stays, however long the thing lasts that I am still busy with)
        let mut hear = |c: Change, only_year: bool| { let (f, mut h, e) = self.relive(&life, &c, &least); if only_year { h.made = None; } let g = f[0] - now[0] + if f[1] == now[1] { 0.0 } else { self.years(i, &h, &e) * (f[1] - now[1]) }; if g > best.0 { best = (g, c, f); } };
        let nothing = [First::None; FIRSTS]; let busy = !matches!(mine.first, [First::None, First::None, First::None]);
        if !busy {
            // make something
            for _ in 0..MAKE {
                let mut first = nothing; let mut n = 0; let mut some = |l: &mut Luck, bare: bool| -> Option<V> { let h = life.n; let k = l.below(h + GROWS + bare as usize); if k < h { Some(life.hold[k].v) } else if k < h + GROWS { let w = place.wild[k - h].kind; let v = self.n.raw[w]; if life.find(&v).is_none() { first[n] = First::Fetch(Fetch { kind: w as u8, want: 1.0 }); n += 1; } Some(v) } else { None } };
                let b = some(&mut l, false).unwrap(); let a = some(&mut l, true); if a.map_or(false, |a| far(&a, &b) < SAME_THING) || self.n.use_on(&a.unwrap_or([0.0; K]), &b, 1.0).is_none() { continue; }
                first[n] = First::Work(a, b); hear(Change { first, year: mine.year }, false);
            }
            for w in &place.wild { hear(Change { first: [First::Fetch(Fetch { kind: w.kind as u8, want: 1.0 }), First::None, First::None], year: mine.year }, false); }
            for _ in 0..place.lying.len().min(3) { hear(Change { first: [First::Pick(place.lying[l.below(place.lying.len())].v), First::None, First::None], year: mine.year }, false); }
            for _ in 0..2 { let c = place.near[l.below(place.near.len())]; let mut year = mine.year; if l.chance(0.5) { let k = self.places[c].wild[l.below(GROWS)].kind as u8; let from = l.below(FETCH); for m in &mut year { m[from].kind = k; } } hear(Change { first: [First::Go(c), First::None, First::None], year }, false); }
        }
        // fetch something else, more, less
        for _ in 0..OTHERWISE {
            let mut year = mine.year; let (from, to) = match l.below(3) { 0 => (month, month + 1), 1 => (month / TURNS * TURNS, month / TURNS * TURNS + TURNS), _ => (0, MONTHS) }; let e = l.below(FETCH);
            match l.below(4) { 0 => { let f = Fetch { kind: place.wild[l.below(GROWS)].kind as u8, want: 0.3 * 40f32.powf(l.unit()) }; for m in &mut year[from..to] { m[e] = f; } } 1 => for m in &mut year[from..to] { m[e].want = 0.0; }, _ => { let by = 4f32.powf(2.0 * l.unit() - 1.0); for m in &mut year[from..to] { m[e].want *= by; } } }
            hear(Change { first: mine.first, year }, true);
        }
        if place.who.len() > 1 { let o = place.who[l.below(place.who.len())]; if o != i { hear(Change { first: mine.first, year: self.p[o as usize].days.year }, true); } }
        let (_, c, hoped) = best; self.l = l; let d = &mut self.p[i as usize].days; *d = Days { year: c.year, first: c.first, todo: c.year[month], least, hoped };
    }
    /// A month of everybody: change what is worth changing, then live it.
    pub(super) fn a_month(&mut self) {
        let month = (self.now % SEASONS) as usize * TURNS + self.month; for c in 0..PLACES { self.was[c][month] = self.places[c].wild.map(|w| w.stock); }
        for c in 0..PLACES { for i in self.places[c].who.clone() { self.imagine(i); } }
        self.live_month();
    }
    fn live_month(&mut self) {
        for go in 0..BEGIN {
            let mut who: Vec<u32> = (0..PLACES).flat_map(|c| self.places[c].who.iter().copied()).filter(|&i| self.p[i as usize].free > 0.0).collect(); if who.is_empty() { break; } self.l.mixup(&mut who);
            for i in who { if go == BEGIN - 1 || !self.really(i) { let b = self.p[i as usize].body(self.cold(&self.p[i as usize])); let me = &mut self.p[i as usize]; let t = me.free; me.tires(b.after(t, false), t); self.w.did[REST] += 1.0; self.w.took[REST] += me.free; me.free = 0.0; } }
        }
    }
    fn spend(&mut self, i: u32, kind: usize, size: f32) { let b = self.p[i as usize].body(self.cold(&self.p[i as usize])); let t = size / b.strength(); let me = &mut self.p[i as usize]; me.free -= t; me.tires(b.after(t, true), t); self.w.did[kind] += 1.0; self.w.took[kind] += t; }
    /// The next thing one meant to do, really.
    fn really(&mut self, i: u32) -> bool {
        let c = self.p[i as usize].place;
        for f in 0..FIRSTS { let first = self.p[i as usize].days.first[f]; match first {
            First::None => continue,
            First::Fetch(mut a) => { let done = self.fetch(i, &mut a); self.p[i as usize].days.first[f] = if done { First::None } else { First::Fetch(a) }; return true; }
            First::Pick(v) => { self.p[i as usize].days.first[f] = First::None; if let Some(k) = self.places[c].lying.iter().position(|t| far(&t.v, &v) < SAME_THING) { let t = self.places[c].lying.swap_remove(k); self.spend(i, PICK, SHORT); self.receive(i, t); return true; } }
            First::Work(a, b) => { self.p[i as usize].days.first[f] = First::None; let me = &self.p[i as usize]; let at = |v: &V| me.hold.iter().position(|h| far(&h.t.v, v) < SAME_THING); let Some(kb) = at(&b) else { continue }; let ka = match &a { None => HAND, Some(a) => match at(a) { Some(k) if k != kb => k, _ => continue } };
                let t = me.hold[kb].t.clone(); let steps = if ka == HAND { 0 } else { me.hold[ka].t.steps }; let new = self.n.use_on(&a.unwrap_or([0.0; K]), &t.v, (t.much / 4.0).max(1.0)); self.spend(i, WORK, work_on(t.much));
                if new.is_some() { self.p[i as usize].hold[kb].t.much = 0.0; } self.wear(i, ka); self.p[i as usize].hold.retain(|h| h.t.much > 0.0); if let Some(v) = new { self.receive(i, Thing { v, much: t.much, drawn: None, steps: t.steps.max(steps).saturating_add(1) }); } return true; }
            First::Go(to) => { self.p[i as usize].days.first[f] = First::None; let load = self.p[i as usize].hold.iter().map(|h| h.t.much).sum(); self.spend(i, GO, way(load)); self.places[c].who.retain(|&x| x != i); self.places[to].who.push(i); self.p[i as usize].place = to; self.out_of_sight(i, c); return true; }
        } }
        for f in 0..FETCH { let mut a = self.p[i as usize].days.todo[f]; if a.want > 1e-3 { if self.fetch(i, &mut a) { a.want = 0.0; } self.p[i as usize].days.todo[f] = a; return true; } }
        false
    }
    fn fetch(&mut self, i: u32, a: &mut Fetch) -> bool {
        let life = self.as_i_am(i); let c = life.place; let b = most_like(&self.n, &self.places[c], a.kind as usize); let w = self.places[c].wild[b]; let s = self.p[i as usize].body(0.0).strength(); let (k, rate) = self.best_tool(life.have(), &w, self.now, s); if rate < 1e-3 { return true; }
        let part = (a.want / rate).min(1.0); let y = (part * rate).min(w.stock * 0.2); self.spend(i, WILD, part); self.places[c].wild[b].stock -= y; a.want -= part * rate; let feeds = self.kinds[w.kind][FEEDS];
        if feeds > 0.2 { let bare = self.places[c].wild.iter().filter(|w| self.n.force[w.kind] <= 1.0).map(|w| self.kinds[w.kind][FEEDS].max(0.0) * self.n.takes(None, w, self.now)).fold(0.0, f32::max); self.w.gather(feeds * y, part * bare, false); }
        if let Some(k) = k { let h = &mut self.p[i as usize].hold; h[k].t.much = worn(h[k].t.much, h[k].d[FEEDS], part); if h[k].t.much < 0.15 { h.swap_remove(k); } }
        if y > 0.01 { self.receive(i, Thing { v: self.n.raw[w.kind], much: y, drawn: None, steps: 0 }); } a.want < 1e-3
    }
    fn receive(&mut self, i: u32, t: Thing) {
        let c = self.p[i as usize].place; let d = self.n.does(&t.v); let me = &mut self.p[i as usize]; let least = me.days.least;
        if let Some(h) = me.hold.iter_mut().find(|h| far(&h.t.v, &t.v) < SAME_THING) { h.t.much += t.much; } else { me.hold.push(Held { t, d }); }
        if me.hold.len() > HOLD { let k = me.hold.iter().position(|h| far(&h.t.v, &least) < SAME_THING).unwrap_or_else(|| (0..HOLD).min_by(|&x, &y| me.hold[x].t.much.total_cmp(&me.hold[y].t.much)).unwrap()); let x = me.hold.swap_remove(k); self.lay(c, x.t); }
        let me = &mut self.p[i as usize]; let all: f32 = me.hold.iter().map(|h| h.t.much).sum();
        if all > CARRY { let k = (0..me.hold.len()).max_by(|&x, &y| me.hold[x].t.much.total_cmp(&me.hold[y].t.much)).unwrap(); let over = (all - CARRY).min(me.hold[k].t.much * 0.9); let mut x = me.hold[k].t.clone(); me.hold[k].t.much -= over; x.much = over; self.lay(c, x); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Somebody alone, whose wild things don't run out: what they foresee for a year is what then comes, if they stay with what they meant to do.
    #[test]
    fn what_is_foreseen_comes() {
        for seed in 1..=12 {
            let mut w = World::new(seed, 1, Way { relive: true, ..Default::default() }); for _ in 0..FIRST + 8 { w.season(); }
            let i = (0..w.p.len() as u32).find(|&i| w.p[i as usize].alive && w.p[i as usize].kids.is_empty()).unwrap(); let c = w.p[i as usize].place;
            for q in &mut w.places { q.who.clear(); } w.places[c].who.push(i);
            let stock = w.places[c].wild; let me = &mut w.p[i as usize]; me.days.first = [First::None; FIRSTS]; me.faces = 0.0; for e in &mut me.eyes { e.on = NOBODY; }
            w.was[c] = [stock.map(|w| w.stock); MONTHS]; // four seasons, a month at a time, without changing one's mind
            let light = w.n.light(w.now); w.month = 0; w.p[i as usize].free = (w.p[i as usize].free + light).min(light);
            let year = w.p[i as usize].days.year; let least = w.p[i as usize].days.least; let (f, _, _) = w.relive(&w.as_i_am(i), &Change { first: [First::None; FIRSTS], year }, &least);
            let mut really = 0.0;
            for m in 0..MONTHS { let at = m % TURNS; w.month = at; let light = w.n.light(w.now); if m > 0 { let p = &mut w.p[i as usize]; p.free = (p.free + light).min(light); }
                w.p[i as usize].days.todo = year[(w.now % SEASONS) as usize * TURNS + at]; w.live_month(); w.places[c].wild = stock;
                if at == TURNS - 1 { w.body(i, c); really += w.p[i as usize].feels; w.now += 1; } }
            println!("{seed}: foreseen {:.3}, came {really:.3}", f[0]); assert!((f[0] - really).abs() < 0.02 * really.abs().max(1.0), "{seed}: foreseen {} came {really}", f[0]);
        }
    }
    /// The same with nothing held still: wild things get fewer and more, no year is like the last one. How far off is one, by last year's land and by today's?
    #[test]
    fn how_well_a_real_year_is_foreseen() {
        let mut off = [vec![], vec![]];
        for seed in 1..=24 {
            let mut w = World::new(seed, 1, Way { relive: true, ..Default::default() }); for _ in 0..FIRST { w.season(); }
            let Some(i) = (0..w.p.len() as u32).find(|&i| w.p[i as usize].alive && w.p[i as usize].kids.is_empty()) else { continue }; let c = w.p[i as usize].place;
            for q in &mut w.places { q.who.clear(); } w.places[c].who.push(i); for e in &mut w.p[i as usize].eyes { e.on = NOBODY; }
            let mut said = [0.0; 2]; let mut came = 0.0; let mut year = Year::default(); let mut least = [0.0; K];
            for m in 0..3 * MONTHS {
                let at = m % TURNS; w.month = at; let month = m % MONTHS; let light = w.n.light(w.now); { let p = &mut w.p[i as usize]; p.free = (p.free + light).min(light); p.kids.clear(); }
                if m < 2 * MONTHS { w.a_month(); } else {
                    w.was[c][month] = w.places[c].wild.map(|w| w.stock);
                    if m == 2 * MONTHS { let me = &mut w.p[i as usize]; me.days.first = [First::None; FIRSTS]; me.faces = 0.0; year = me.days.year; least = me.days.least; let ch = Change { first: [First::None; FIRSTS], year };
                        said[0] = w.relive(&w.as_i_am(i), &ch, &least).0[0]; let keep = w.was[c]; w.was[c] = [w.places[c].wild.map(|w| w.stock); MONTHS]; said[1] = w.relive(&w.as_i_am(i), &ch, &least).0[0]; w.was[c] = keep; }
                    w.p[i as usize].days.todo = year[month]; w.live_month();
                }
                if at == TURNS - 1 { w.body(i, c); if m >= 2 * MONTHS { came += w.p[i as usize].feels; } let now = w.now; for p in &mut w.places { w.n.season(p, now); } w.now += 1; }
            }
            println!("{seed}: by last year's land {:.2}, by today's {:.2}, came {came:.2}", said[0], said[1]); for k in 0..2 { off[k].push((said[k] - came).abs()); }
        }
        let m = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); (v[v.len() / 2], v.iter().sum::<f32>() / v.len() as f32) };
        println!("off by (median, mean): last year's land {:?}, today's {:?}", m(&mut off[0]), m(&mut off[1]));
    }
}
impl World {
    /// Only for looking from outside: which making would get this person most food in one go, and what do they think of it?
    pub fn why_not(&self, i: u32) -> String {
        let me = &self.p[i as usize]; let life = self.as_i_am(i); let place = &self.places[me.place]; let as_now = Change { first: [First::None; FIRSTS], year: me.days.year }; let least = me.days.least; let (now, _, _) = self.relive(&life, &as_now, &least);
        let rate = |v: &V| place.wild.iter().map(|w| self.kinds[w.kind][FEEDS].max(0.0) * self.n.takes(Some(v), w, 0) * self.n.hands(w.kind, 1.0)).fold(0.0, f32::max); let bare = rate(&[0.0; K]); let have = life.have().iter().map(|h| rate(&h.v)).fold(bare, f32::max);
        let raw: Vec<(V, u8)> = place.wild.iter().map(|w| (self.n.raw[w.kind], w.kind as u8)).collect(); let mut all: Vec<(V, Option<u8>)> = life.have().iter().map(|h| (h.v, None)).collect(); for (v, k) in &raw { if life.find(v).is_none() { all.push((*v, Some(*k))); } }
        let mut o = vec![]; for (b, kb) in &all { for (a, ka) in all.iter().map(|x| (Some(x.0), x.1)).chain([(None, None)]) { if a.map_or(false, |a| far(&a, b) < SAME_THING) { continue; } if let Some(v) = self.n.use_on(&a.unwrap_or([0.0; K]), b, 1.0) { let mut first = [First::None; FIRSTS]; let mut n = 0; for k in [ka, *kb].into_iter().flatten() { first[n] = First::Fetch(Fetch { kind: k, want: 1.0 }); n += 1; } first[n] = First::Work(a, *b);
            let c = Change { first, year: as_now.year }; let (f, h, e) = self.relive(&life, &c, &least); o.push((rate(&v) / bare, f[0] - now[0], f[1] - now[1], self.years(i, &h, &e), self.n.does(&v)[FEEDS])); } } }
        o.sort_by(|x, y| y.0.total_cmp(&x.0)); let uses: Vec<String> = me.days.year.iter().step_by(3).map(|m| m.iter().filter(|f| f.want > 0.05).map(|f| format!("{}:{:.1}", f.kind, f.want)).collect::<Vec<_>>().join("+")).collect();
        format!("bare {bare:.2}, has {:.2} times that; tired {:.2}, fed {:.1}, food {:.1}; fetches {uses:?} (feeds {:?})\n   the best makings (times bare, first year, later year, years, feeds): {}", have / bare, me.tired, me.fed, me.food(), place.wild.map(|w| (w.kind, (self.kinds[w.kind][FEEDS] * 10.0) as i32, self.n.force[w.kind] as i32)), o.iter().take(4).map(|x| format!("{:.2} {:+.2} {:+.2} {:.0} {:.1}", x.0, x.1, x.2, x.3, x.4)).collect::<Vec<_>>().join(" | "))
    }
}
