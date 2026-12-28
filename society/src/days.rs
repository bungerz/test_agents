//! Judging by living it again. A person has a usual year: what they fetch in each month, and how much. To find out whether a change is worth it they
//! live the coming two years in their head, as the last one was, with and without the change, and feel the difference. The same body, the same
//! feelings, the same luck; only the change is different. Nothing in here knows what is good for what: it only tries and feels.
//! In this first test the head knows nature's true laws (results/fresh-design/TEST1.md).
//! Among others (results/together/README.md): one can tell somebody a row of deeds, "you do this, I do that", once or every month. To find out whether
//! they would want it one lives their year in one's head as well. If both like it, both mean to do it. Nothing binds anybody: before giving something out
//! of one's hands one asks oneself again. What a row is good for, or that anything should come back, stands nowhere.
use super::*;
#[path = "others.rs"]
mod others;

pub(super) const MONTHS: usize = SEASONS as usize * TURNS;
/// so many different things one usually fetches in a month; so many things to do before a change is made
const FETCH: usize = 4;
const FIRSTS: usize = 3;
/// so many times one can begin something in a month (a limit of the computer, the last time is for resting)
const BEGIN: usize = 10;
/// among others: the same limit, and so many times one can think again in a month when one has nothing to do
const BEGINS: usize = 40;
const AGAIN: usize = 6;
/// so many deeds in a row one tells; so many such rows one is in at a time (and one more that one thinks of); so many come to mind each time, with so many people
const ACTS: usize = 7;
const ROWS: usize = 4;
const TELLS: usize = 12;
const ASKS: usize = 3;
/// so many things one remembers having seen; so many of others' things one looks at in a season
const SEEN_THINGS: usize = 64;
const LOOKS: usize = 4;
/// what fits into a hand, and is given in one go
const HANDFUL: f32 = 2.0;
/// so many changes come to mind each time: things to make; things to fetch otherwise
const MAKE: usize = 20;
const OTHERWISE: usize = 12;

/// fetch so much of a kind of wild thing
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Fetch { pub kind: u8, pub want: f32 }
type Month = [Fetch; FETCH];
pub type Year = [Month; MONTHS];
#[derive(Clone, Copy, Debug)]
pub enum First { None, Fetch(Fetch), Pick(V), Work(Option<V>, V), Go(usize), Give(V), Take(V, u32) }
/// One deed in a row that was told: does the one do it who told it, or the other?
#[derive(Clone, Copy, Debug)]
pub struct Act { pub teller: bool, pub what: First }
#[derive(Clone, Copy, Debug)]
pub struct Row { pub acts: [Act; ACTS], pub n: u8, /// every month again
    pub again: bool }
/// A row both liked, and how far they are with it.
#[derive(Clone, Debug)]
pub struct Told { pub on: bool, pub a: u32, pub b: u32, pub row: Row, next: u8, cur: First, rested: bool, waits: u8, pub since: u32, pub times: u32, /// how much gladder each looked at the coming year when they agreed
    glad: [f32; 2] }
/// How much of what is given really comes, the first, the second and every later time, as far as both can see now. Nothing: there the row ends.
type Comes = [[f32; ACTS]; 3];
/// The same as one of the two sees it. they: do they do their part?
#[derive(Clone, Copy)]
struct Part { id: usize, row: Row, teller: bool, other: u32, next: u8, cur: First, rested: bool, they: bool, comes: Comes, /// how much gladder the other is for it in a year
    glad: f32 }
impl Part { /// what shows on the other's face when I give what I said
    fn thanks(&self) -> f32 { if self.row.again { self.glad / MONTHS as f32 } else { self.glad } } }
type Parts = [Option<Part>; ROWS];
#[derive(Clone, Copy)]
pub struct Change { first: [First; FIRSTS], year: Year, rows: Parts }
/// What somebody means to do.
#[derive(Clone)]
pub struct Days { pub year: Year, first: [First; FIRSTS], todo: Month, /// what I would miss least, should my hands be full
    least: V, /// what I foresaw to feel in the next two years (to look at from outside)
    pub hoped: [f32; 2], pub rows: Vec<usize>, /// the usual things of this month are begun; how often one has thought again
    begun: bool, thoughts: u8 }
impl Default for Days { fn default() -> Self { Days { year: [[Fetch::default(); FETCH]; MONTHS], first: [First::None; FIRSTS], todo: Default::default(), least: [0.0; K], hoped: [0.0; 2], rows: vec![], begun: false, thoughts: 0 } } }

#[derive(Clone, Copy)]
struct Item { v: V, d: [f32; DOES], much: f32 }
/// Somebody in somebody's head, mostly oneself.
#[derive(Clone)]
struct Life { /// which month of the year it is; none: the one that is now
    month: Option<usize>, hold: [Item; HOLD + 1], n: usize, b: Body, weary: [f32; 2], free: f32, kids: f32, grief: f32, place: usize, first: [First; FIRSTS], todo: Month, /// what came of the change: the thing made or picked up, else the raw thing fetched for it
    made: Option<V>, sure: bool, /// what I gave last, and how much of it; how far I am with each row; which wild things are new to me, and how much new there was
    gone: Option<V>, faces: f32, over: [bool; ROWS], round: [u8; ROWS], next: [u8; ROWS], cur: [First; ROWS], rested: [bool; ROWS], who: u32, begun: bool, old: bool, news: [f32; KINDS], fun: f32 }
/// how new something is to somebody who has seen these: 0 known, towards 1 unlike anything. The yardstick is how different wild things are from each other
fn newness(v: &V, seen: &[V]) -> f32 { let mut m = f32::MAX; for k in seen { m = m.min(far(v, k)); } if seen.is_empty() { 1.0 } else { 1.0 - (-m.max(0.0).sqrt() / 0.5).exp() } }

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
    fn best_tool(&self, i: u32, c: usize, b: usize, have: &[Item], w: &Wild, season: u32, strong: f32) -> (Option<usize>, f32, Option<V>) {
        let mut m = (None, self.n.takes(None, w, season)); let mut open = None; for (k, h) in have.iter().enumerate() { let y = self.n.takes(Some(&h.v), w, season); if y > m.1 { m = (Some(k), y); } }
        if self.way.among > 0 { let mine = |v: &V| self.way.among == 3 && self.p[i as usize].place == c && !have.iter().any(|h| h.v == *v) && self.p[i as usize].hold.iter().any(|h| h.t.v == *v); let finest = match self.finest[c][b] { Some(v) if mine(&v) => self.finest_but(i, c, w), f => f }; if let Some(v) = &finest { let y = self.n.takes(Some(v), w, season); if y > m.1 { m = (None, y); open = Some(*v); } } }
        (m.0, m.1 * self.n.hands(w.kind, strong), open)
    }
    fn as_i_am(&self, i: u32) -> Life { let mut l = self.hands(i); if self.way.among > 0 { let u = &self.p[i as usize].used; l.news = std::array::from_fn(|k| newness(&self.n.raw[k], u)); } l }
    fn hands(&self, i: u32) -> Life {
        let p = &self.p[i as usize]; let mut hold = [Item { v: [0.0; K], d: [0.0; DOES], much: 0.0 }; HOLD + 1]; for (k, h) in p.hold.iter().enumerate() { hold[k] = Item { v: h.t.v, d: h.d, much: h.t.much }; }
        Life { month: None, hold, n: p.hold.len(), b: p.body(0.0), weary: p.weary, free: p.free, kids: p.kids.len() as f32, grief: p.grief, place: p.place, first: [First::None; FIRSTS], todo: p.days.todo, made: None, sure: false, gone: None, faces: 0.0, over: [false; ROWS], round: [0; ROWS], next: [0; ROWS], cur: [First::None; ROWS], rested: [false; ROWS], who: i, begun: p.days.begun, old: false, news: [0.0; KINDS], fun: 0.0 }
    }
    /// The next two years in the head, from now on: what I would feel in each. And what I would have at the start and the end of the second.
    fn relive(&self, me: &Life, c: &Change, least: &V) -> ([f32; 2], Life, Life) {
        let begin = if self.way.among > 0 { BEGINS } else { BEGIN };
        let mut l = me.clone(); l.first = c.first; for r in 0..ROWS { if let Some(p) = &c.rows[r] { l.next[r] = p.next; l.cur[r] = p.cur; l.rested[r] = p.rested; } } let mut felt = [0.0; 2]; let mut half = l.clone();
        for m in 0..2 * MONTHS {
            if m == MONTHS { half = l.clone(); }
            let at = self.month + m; let season = self.now + (at / TURNS) as u32; let month = (season % SEASONS) as usize * TURNS + at % TURNS;
            // (the first month has already begun)
            let light = self.n.light(season); if m > 0 { l.free = (l.free + light).min(light); }
            if m > 0 { for r in 0..ROWS { if l.rested[r] && !l.over[r] && c.rows[r].as_ref().map_or(false, |p| p.row.again) { l.next[r] = 0; l.rested[r] = false; l.old = true; l.round[r] = (l.round[r] + 1).min(2); } } }
            if m > 0 || !me.begun { l.todo = c.year[month]; } l.month = (m > 0).then_some(month);
            for go in 0..begin { if l.free <= 0.0 { break; } l.b.cold = self.chill(l.place, season, best_of(l.have(), WARMS)); if go == begin - 1 || !self.do_next(&mut l, c, season, least) { let t = l.free; l.free = 0.0; l.tires(t, false); break; } }
            if at % TURNS != TURNS - 1 { continue; }
            // the season ends: eat, freeze, feel, just as the body really does
            let alone = { let w = &self.places[l.place].who; w.len() - (l.place == me.place) as usize == 0 };
            let need = 1.0 + 0.35 * l.kids; let mut want = need + (1.5 - l.b.fed).max(0.0); let mut ate = 0.0;
            let mut last = f32::INFINITY; loop { let mut top: Option<usize> = None; for k in 0..l.n { let h = &l.hold[k]; if h.d[FEEDS] > 0.05 && h.d[ROTS] < last && top.map_or(true, |t| h.d[ROTS] > l.hold[t].d[ROTS]) { top = Some(k); } }
                let Some(k) = top else { break }; let h = &mut l.hold[k]; last = h.d[ROTS]; let e = (want / h.d[FEEDS]).min(h.much); h.much -= e; ate += e * h.d[FEEDS]; want -= e * h.d[FEEDS]; if want < 0.01 { break; } }
            l.b.fed = (l.b.fed + ate - need).clamp(-1.0, 1.5); let warm = best_of(l.have(), WARMS); let cold = self.chill(l.place, season, warm); let hunger = 2.0 * (0.5 - l.b.fed).max(0.0);
            l.b.health = (l.b.health + 0.1 - 0.3 * (-l.b.fed).max(0.0) - 0.08 * cold - 0.1 * l.b.pain).clamp(if season < FIRST { 0.3 } else { 0.01 }, 1.0);
            felt[m / MONTHS] += -hunger - cold - l.b.pain - l.grief + PLEASED * best_of(l.have(), PLEASES).ln_1p() + NEW_PLEASES * std::mem::take(&mut l.fun) / l.weary[1].max(1e-3) + CHILDREN_PLEASE * l.kids.ln_1p() - ALONE * alone as u8 as f32 + FACES * std::mem::take(&mut l.faces).clamp(-3.0, 3.0) - TIRED * l.weary[0] / l.weary[1].max(1e-3); l.weary = [0.0; 2];
            l.grief = 0.0; l.b.pain *= 0.7 / (1.0 + best_of(l.have(), HEALS));
            let mut k = 0; while k < l.n { let h = &mut l.hold[k]; h.much *= if h.d[FEEDS] > 0.0 { 1.0 - h.d[ROTS] } else { 0.99 }; if h.much > 0.05 { k += 1; } else { l.drop(k); } }
            // children: on average
            if season >= FIRST { let die = l.kids * 0.15 * (-l.b.fed).max(0.0); l.kids -= die; l.grief = GRIEF * die; if !alone && l.b.age >= 16.0 && l.b.age < 42.0 && l.b.fed > 0.5 && l.kids < 6.0 { l.kids += 0.03; } }
        }
        (felt, half, l)
    }
    fn chill(&self, place: usize, season: u32, warm: f32) -> f32 { (self.places[place].winter * match season % SEASONS { 3 => 1.0, 1 => 0.0, _ => 0.3 } - warm).max(0.0) }
    /// One thing in the head. False: nothing left to do.
    fn do_next(&self, l: &mut Life, c: &Change, season: u32, least: &V) -> bool {
        for f in 0..FIRSTS { let mut x = l.first[f]; let did = self.one(l, &mut x, season, least); l.first[f] = x; if did { return true; } }
        for r in 0..ROWS { let Some(p) = &c.rows[r] else { continue }; while !l.rested[r] {
            if let First::None = l.cur[r] {
                if l.next[r] >= p.row.n { l.rested[r] = true; break; } let a = p.row.acts[l.next[r] as usize];
                if a.teller != p.teller { if let First::Give(v) = a.what { let much = if p.they { p.comes[l.round[r] as usize][l.next[r] as usize] } else { 0.0 }; if much <= 0.0 { l.rested[r] = true; l.over[r] = true; break; } if !l.sure { l.made = Some(v); l.sure = true; } l.get(&self.n, &v, much, least); } l.next[r] += 1; continue; }
                if let First::Give(v) = a.what { if l.find(&v).is_none() { l.rested[r] = true; l.over[r] = true; l.faces -= p.glad.clamp(0.0, 3.0); break; } l.faces += p.thanks().clamp(-3.0, 3.0); }
                l.cur[r] = a.what;
            }
            let mut x = l.cur[r]; let did = self.one(l, &mut x, season, least); l.cur[r] = x; if let First::None = x { l.next[r] += 1; if l.next[r] >= p.row.n { l.rested[r] = true; } } if did { return true; }
        } }
        for f in 0..FETCH { if l.todo[f].want > 1e-3 { let mut a = l.todo[f]; if self.fetch_in_head(l, &mut a, season, least) { a.want = 0.0; } l.todo[f] = a; return true; } }
        false
    }
    /// One deed in the head; when it is done, it is gone from the list. False: it can't be done.
    fn one(&self, l: &mut Life, first: &mut First, season: u32, least: &V) -> bool {
        let among = self.way.among > 0;
        match *first {
            First::None | First::Take(..) => { *first = First::None; false }
            First::Fetch(mut a) => { if !l.sure { let p = &self.places[l.place]; l.made = Some(self.n.raw[p.wild[most_like(&self.n, p, a.kind as usize)].kind]); } let done = self.fetch_in_head(l, &mut a, season, least); *first = if done { First::None } else { First::Fetch(a) }; true }
            First::Pick(v) => { *first = First::None; let Some(x) = self.places[l.place].lying.iter().find(|t| far(&t.v, &v) < SAME_THING) else { return false }; let t = SHORT / l.b.strength(); l.free -= t; l.tires(t, true); l.made = Some(v); l.sure = true; if among { l.fun += t * newness(&v, &self.p[l.who as usize].used); } l.get(&self.n, &v, x.much, least); true }
            First::Work(a, b) => { *first = First::None; let Some(kb) = l.find(&b) else { return false }; let ka = match a { None => None, Some(a) => match l.find(&a) { Some(k) if k != kb => Some(k), None if among && self.open[l.place].contains(&a) => None, _ => return false } };
                let much = l.hold[kb].much; let t = work_on(much) / l.b.strength(); l.free -= t; l.tires(t, true);
                let new = self.n.use_on(&a.unwrap_or([0.0; K]), &b, (much / 4.0).max(1.0)); if new.is_some() { l.hold[kb].much = 0.0; } if let Some(k) = ka { l.wear(k, 1.0); } let mut k = 0; while k < l.n { if l.hold[k].much > 0.0 { k += 1; } else { l.drop(k); } }
                if let Some(v) = new { l.made = Some(v); l.sure = true; if among && !l.old { l.fun += t * newness(&v, &self.p[l.who as usize].used); } l.get(&self.n, &v, much, least); } true }
            First::Go(c) => { *first = First::None; let t = way(l.have().iter().map(|h| h.much).sum()) / l.b.strength(); l.free -= t; l.tires(t, true); l.place = c; /* whoever goes away leaves all rows, as in do_it */ l.over = [true; ROWS]; l.rested = [true; ROWS]; true }
            First::Give(v) => { *first = First::None; let Some(k) = l.find(&v) else { return false }; let t = SHORT / l.b.strength(); l.free -= t; l.tires(t, true); let m = l.hold[k].much; l.gone = Some(v); if m > HANDFUL + 0.05 { l.hold[k].much -= HANDFUL; } else { l.drop(k); } true }
        }
    }
    fn fetch_in_head(&self, l: &mut Life, a: &mut Fetch, season: u32, least: &V) -> bool {
        let p = &self.places[l.place]; let b = most_like(&self.n, p, a.kind as usize); let mut w = p.wild[b]; if let Some(m) = l.month { w.stock = self.was[l.place][m][b]; } let w = &w; let s = l.b.strength(); let (k, rate, _) = self.best_tool(l.who, l.place, b, l.have(), w, season, s); if rate < 1e-3 { return true; }
        let part = (a.want / rate).min(1.0); l.free -= part / s; l.tires(part / s, true); l.fun += part / s * std::mem::take(&mut l.news[w.kind]); let y = (part * rate).min(w.stock * 0.2); a.want -= part * rate; if let Some(k) = k { l.wear(k, part); } if y > 0.01 { l.get(&self.n, &self.n.raw[w.kind], y, least); } a.want < 1e-3
    }

    // ---- once a month ----
    /// So many years in which what comes of it still counts: as long as I can expect to live, and what I made to last.
    fn years(&self, i: u32, half: &Life, end: &Life) -> f32 { self.span(i, half.made.map_or(f32::INFINITY, |v| Self::lasts(&v, half, end))) }
    fn lasts(v: &V, half: &Life, end: &Life) -> f32 { match (half.find(v), end.find(v)) { (Some(x), Some(y)) => { let r = end.hold[y].much / half.hold[x].much; if r >= 0.999 { f32::INFINITY } else { ((end.hold[y].much / 0.15).max(1.0).ln() / -r.ln()) + 1.0 } } (Some(_), None) => 1.0, _ => 0.0 } }
    fn span(&self, i: u32, lasts: f32) -> f32 {
        let me = &self.p[i as usize]; let stay = (1.0 - 4.0 * (0.0015 + 0.0004 * ((me.age - 40.0) / 9.0).exp())).clamp(0.0, 1.0);
        let mut s = 0.0; let mut p = 1.0; let mut y = 0.0; while y < lasts && y < 60.0 { s += p * (lasts - y).min(1.0); p *= stay; y += 1.0; } s
    }
    fn imagine(&mut self, i: u32) {
        let mut l = self.l.clone(); let me = &self.p[i as usize]; let life = self.as_i_am(i); let mine = &me.days; let place = &self.places[me.place]; let month = (self.now % SEASONS) as usize * TURNS + self.month;
        let rows = self.parts(i); let as_now = Change { first: mine.first, year: mine.year, rows }; let mut least = mine.least;
        // hands full: what would I miss least?
        if me.hold.len() >= HOLD { let mut m = f32::MIN; for k in 0..me.hold.len() { let mut x = life.clone(); let v = x.hold[k].v; x.drop(k); let (f, mut h, e) = self.relive(&x, &as_now, &v); h.made = None; let f = f[0] + self.years(i, &h, &e) * f[1]; if f > m { m = f; least = v; } } }
        let (now, half, end) = self.relive(&life, &as_now, &least); let mut best = (1e-3, as_now, now);
        // (another usual year stays, however long the thing lasts that I am still busy with)
        let mut hear = |c: Change, only_year: bool| { let (f, mut h, e) = self.relive(&life, &c, &least); if only_year { h.made = None; } let g = f[0] - now[0] + if f[1] == now[1] { 0.0 } else { self.years(i, &h, &e) * (f[1] - now[1]) }; if g > best.0 { best = (g, c, f); } };
        let nothing = [First::None; FIRSTS]; let busy = !matches!(mine.first, [First::None, First::None, First::None]);
        if !busy {
            // make something
            for _ in 0..MAKE {
                let mut first = nothing; let mut n = 0; let mut some = |l: &mut Luck, bare: bool| -> Option<V> { let h = life.n; let open = if bare && self.way.among > 0 { self.open[me.place].len().min(HOLD) } else { 0 }; let k = l.below(h + GROWS + bare as usize + open); if k >= h + GROWS + bare as usize { Some(self.open[me.place][l.below(self.open[me.place].len())]) } else if k < h { Some(life.hold[k].v) } else if k < h + GROWS { let w = place.wild[k - h].kind; let v = self.n.raw[w]; if life.find(&v).is_none() { first[n] = First::Fetch(Fetch { kind: w as u8, want: 1.0 }); n += 1; } Some(v) } else { None } };
                let b = some(&mut l, false).unwrap(); let a = some(&mut l, true); if a.map_or(false, |a| far(&a, &b) < SAME_THING) || self.n.use_on(&a.unwrap_or([0.0; K]), &b, 1.0).is_none() { continue; }
                first[n] = First::Work(a, b); hear(Change { first, year: mine.year, rows }, false);
            }
            for w in &place.wild { hear(Change { first: [First::Fetch(Fetch { kind: w.kind as u8, want: 1.0 }), First::None, First::None], year: mine.year, rows }, false); }
            for _ in 0..place.lying.len().min(3) { hear(Change { first: [First::Pick(place.lying[l.below(place.lying.len())].v), First::None, First::None], year: mine.year, rows }, false); }
            for _ in 0..2 { let c = place.near[l.below(place.near.len())]; let mut year = mine.year; if l.chance(0.5) { let k = self.places[c].wild[l.below(GROWS)].kind as u8; let from = l.below(FETCH); for m in &mut year { m[from].kind = k; } } hear(Change { first: [First::Go(c), First::None, First::None], year, rows }, false); }
        }
        // fetch something else, more, less
        for _ in 0..OTHERWISE {
            let mut year = mine.year; let (from, to) = match l.below(3) { 0 => (month, month + 1), 1 => (month / TURNS * TURNS, month / TURNS * TURNS + TURNS), _ => (0, MONTHS) }; let e = l.below(FETCH);
            match l.below(4) { 0 => { let f = Fetch { kind: place.wild[l.below(GROWS)].kind as u8, want: 0.3 * 40f32.powf(l.unit()) }; for m in &mut year[from..to] { m[e] = f; } } 1 => for m in &mut year[from..to] { m[e].want = 0.0; }, _ => { let by = 4f32.powf(2.0 * l.unit() - 1.0); for m in &mut year[from..to] { m[e].want *= by; } } }
            hear(Change { first: mine.first, year, rows }, true);
        }
        if place.who.len() > 1 { let o = place.who[l.below(place.who.len())]; if o != i { hear(Change { first: mine.first, year: self.p[o as usize].days.year, rows }, true); } }
        let mut said: Option<(u32, Row, [f32; 2])> = None; let mut ends = None;
        if self.way.among == 2 && !busy { self.think_of_others(i, &mut l, &life, &as_now, &least, (now, &half, &end), &mut best, &mut said, &mut ends); }
        let (_, c, hoped) = best; self.l = l; let d = &mut self.p[i as usize].days; let todo = if d.begun { d.todo } else { c.year[month] }; *d = Days { year: c.year, first: c.first, todo, least, hoped, rows: std::mem::take(&mut d.rows), begun: d.begun, thoughts: d.thoughts };
        if let Some((j, row, glad)) = said { self.agree(i, j, row, glad); }
        if let Some((id, felt)) = ends { let t = &self.told[id]; let o = if t.a == i { t.b } else { t.a }; let had = !t.rested && t.row.acts[..t.next as usize].iter().any(|a| a.teller != (t.a == i)); self.face(i, o, felt); /* they have done their part of this round, I have not */ if had { self.fails(id, i, 2); } else { self.close(id); } }
    }
    /// A month of everybody: change what is worth changing, then live it.
    pub(super) fn a_month(&mut self) {
        let month = (self.now % SEASONS) as usize * TURNS + self.month; for c in 0..PLACES { self.was[c][month] = self.places[c].wild.map(|w| w.stock); }
        if self.way.among > 0 { self.look_round(); }
        // (a new month for everybody before the first one thinks: they put themselves in the place of others who have not thought yet)
        for p in &mut self.p { p.days.begun = false; p.days.thoughts = 0; }
        for c in 0..PLACES { for i in self.places[c].who.clone() { self.imagine(i); self.p[i as usize].days.begun = self.way.among > 0; } }
        self.live_month();
    }
    fn live_month(&mut self) {
        let among = self.way.among > 0; let begin = if among { BEGINS } else { BEGIN };
        for go in 0..begin {
            let mut who: Vec<u32> = (0..PLACES).flat_map(|c| self.places[c].who.iter().copied()).filter(|&i| self.p[i as usize].free > 0.0).collect(); if who.is_empty() { break; } self.l.mixup(&mut who);
            for i in who { if self.p[i as usize].free <= 0.0 { continue; } if go < begin - 1 {
                    let mut waits = false; if self.really(i, &mut waits) { continue; } if waits { continue; }
                    let d = &mut self.p[i as usize]; if among && (d.days.thoughts as usize) < AGAIN && d.free > 0.1 { d.days.thoughts += 1; let had = d.days.rows.len(); self.imagine(i); let d = &self.p[i as usize].days; if !matches!(d.first[0], First::None) || d.rows.len() > had { continue; } }
                }
                let b = self.p[i as usize].body(self.cold(&self.p[i as usize])); let me = &mut self.p[i as usize]; let t = me.free; me.tires(b.after(t, false), t); self.w.did[REST] += 1.0; self.w.took[REST] += me.free; me.free = 0.0; }
        }
    }
    fn spend(&mut self, i: u32, kind: usize, size: f32) -> f32 { let b = self.p[i as usize].body(self.cold(&self.p[i as usize])); let t = size / b.strength(); let me = &mut self.p[i as usize]; me.free -= t; me.tires(b.after(t, true), t); self.w.did[kind] += 1.0; self.w.took[kind] += t; t }
    /// The next thing one meant to do, really. waits: somebody else has to do their part first.
    fn really(&mut self, i: u32, waits: &mut bool) -> bool {
        for f in 0..FIRSTS { let mut x = self.p[i as usize].days.first[f]; if let First::None = x { continue; } let did = self.do_it(i, &mut x); self.p[i as usize].days.first[f] = x; if did { return true; } }
        for id in self.p[i as usize].days.rows.clone() { while self.told[id].on && !self.told[id].rested {
            let t = &self.told[id]; let o = if t.a == i { t.b } else { t.a }; if t.next >= t.row.n { self.lived(id); continue; }
            let a = t.row.acts[t.next as usize]; if a.teller != (t.a == i) { if self.p[o as usize].free > 0.0 { *waits = true; } break; }
            let mut x = if let First::None = t.cur { a.what } else { t.cur };
            let did = if let First::Give(v) = x { x = First::None; self.hand_over(i, o, id, &v) } else { self.do_it(i, &mut x) };
            let t = &mut self.told[id]; t.waits = 0; t.cur = x; if let First::None = x { t.next += 1; } if t.on && t.next >= t.row.n { self.lived(id); } if did { return true; }
        } }
        for f in 0..FETCH { let mut a = self.p[i as usize].days.todo[f]; if a.want > 1e-3 { if self.fetch(i, &mut a) { a.want = 0.0; } self.p[i as usize].days.todo[f] = a; return true; } }
        false
    }
    /// What does the thing in my hands (or lying there) come from? Only counted from outside.
    fn used(&mut self, from: &[u8]) { if self.way.among > 0 { self.w.uses += 1.0; let m = if from.contains(&1) { 1 } else if from.contains(&3) { 3 } else if from.contains(&2) { 2 } else { 0 }; self.w.via[m] += 1.0; } }
    fn do_it(&mut self, i: u32, first: &mut First) -> bool {
        let c = self.p[i as usize].place; let among = self.way.among > 0;
        match *first {
            First::None | First::Give(_) => { *first = First::None; false }
            First::Fetch(mut a) => { let done = self.fetch(i, &mut a); *first = if done { First::None } else { First::Fetch(a) }; true }
            First::Pick(v) => { *first = First::None; let Some(k) = self.places[c].lying.iter().position(|t| far(&t.v, &v) < SAME_THING) else { return false }; let t = self.places[c].lying.swap_remove(k); let time = self.spend(i, PICK, SHORT); if among { let n = self.gets_used(i, &t.v); self.p[i as usize].fun += time * n; } let from = if t.by == self.p[i as usize].name { 0 } else { 2 }; self.receive(i, t, from); true }
            First::Work(a, b) => { *first = First::None; let me = &self.p[i as usize]; let at = |v: &V| me.hold.iter().position(|h| far(&h.t.v, v) < SAME_THING); let Some(kb) = at(&b) else { return false }; let mut open = None; let ka = match &a { None => HAND, Some(a) => match at(a) { Some(k) if k != kb => k, None if among && self.is_open(c, a) => { open = Some(*a); HAND } _ => return false } };
                let t = me.hold[kb].t.clone(); let from = [me.hold[kb].from, if let Some(v) = &open { self.whose(i, c, v) } else if ka == HAND { 0 } else { me.hold[ka].from }];
                let steps = if ka == HAND { 0 } else { me.hold[ka].t.steps }; let new = self.n.use_on(&a.unwrap_or([0.0; K]), &t.v, (t.much / 4.0).max(1.0)); let time = self.spend(i, WORK, work_on(t.much)); self.used(&from);
                if new.is_some() { self.p[i as usize].hold[kb].t.much = 0.0; } self.wear(i, ka); if let Some(v) = open { self.wear_open(c, &v, 1.0); } self.p[i as usize].hold.retain(|h| h.t.much > 0.0);
                if let Some(v) = new { if among { let n = self.gets_used(i, &v); self.p[i as usize].fun += time * n; } self.receive(i, Thing { v, much: t.much, by: 0, drawn: None, steps: t.steps.max(steps).saturating_add(1) }, 0); } true }
            First::Go(to) => { *first = First::None; for id in self.p[i as usize].days.rows.clone() { self.fails(id, i, 0); } let load = self.p[i as usize].hold.iter().map(|h| h.t.much).sum(); self.spend(i, GO, way(load)); self.places[c].who.retain(|&x| x != i); self.places[to].who.push(i); self.p[i as usize].place = to; self.out_of_sight(i, c); true }
            First::Take(v, o) => { *first = First::None; if self.p[o as usize].place != c || !self.p[o as usize].alive { return false; } let Some(k) = self.p[o as usize].hold.iter().position(|h| far(&h.t.v, &v) < SAME_THING) else { return false };
                self.spend(i, TAKE, SHORT); let (win, mine, theirs) = self.fight(i, o); let won = self.l.chance(win); let (mine, theirs) = if won { (mine[0], theirs[0]) } else { (mine[1], theirs[1]) }; self.p[i as usize].pain += mine; self.p[o as usize].pain += theirs;
                let mut felt = -theirs; if won { felt -= self.misses(o, &v); let t = self.part_with(o, k); self.gets_used(i, &t.v); self.receive(i, t, 3); self.w.taken += 1.0; } self.face(i, o, felt); self.seen_doing(i, o, false); true }
        }
    }
    fn fetch(&mut self, i: u32, a: &mut Fetch) -> bool {
        let life = self.hands(i); let c = life.place; let b = most_like(&self.n, &self.places[c], a.kind as usize); let w = self.places[c].wild[b]; let s = self.p[i as usize].body(0.0).strength(); let (mut k, mut rate, mut open) = self.best_tool(i, c, b, life.have(), &w, self.now, s);
        if let Some(v) = open { if !self.is_open(c, &v) { self.finest[c][b] = self.finest_for(&self.places[c].wild[b], &self.lies_open(c)); (k, rate, open) = self.best_tool(i, c, b, life.have(), &w, self.now, s); } } if rate < 1e-3 { return true; }
        let part = (a.want / rate).min(1.0); let y = (part * rate).min(w.stock * 0.2); let time = self.spend(i, WILD, part); if self.way.among > 0 { let v = self.n.raw[w.kind]; let n = self.gets_used(i, &v); self.p[i as usize].fun += time * n; } self.places[c].wild[b].stock -= y; a.want -= part * rate; let feeds = self.kinds[w.kind][FEEDS];
        let from = if let Some(v) = &open { self.whose(i, c, v) } else { k.map_or(0, |k| self.p[i as usize].hold[k].from) }; self.used(&[from]);
        if feeds > 0.2 { let bare = self.places[c].wild.iter().filter(|w| self.n.force[w.kind] <= 1.0).map(|w| self.kinds[w.kind][FEEDS].max(0.0) * self.n.takes(None, w, self.now)).fold(0.0, f32::max); self.w.gather(feeds * y, part * bare, false); }
        if let Some(k) = k { let h = &mut self.p[i as usize].hold; h[k].t.much = worn(h[k].t.much, h[k].d[FEEDS], part); if h[k].t.much < 0.15 { h.swap_remove(k); } } if let Some(v) = open { self.wear_open(c, &v, part); }
        if y > 0.01 { self.receive(i, Thing { v: self.n.raw[w.kind], much: y, by: 0, drawn: None, steps: 0 }, 0); } a.want < 1e-3
    }
    fn receive(&mut self, i: u32, t: Thing, from: u8) {
        let c = self.p[i as usize].place; let d = self.n.does(&t.v); let me = &mut self.p[i as usize]; let least = me.days.least;
        if let Some(h) = me.hold.iter_mut().find(|h| far(&h.t.v, &t.v) < SAME_THING) { if t.much > h.t.much { h.from = from; } h.t.much += t.much; } else { me.hold.push(Held { t, d, from }); }
        if me.hold.len() > HOLD { let k = me.hold.iter().position(|h| far(&h.t.v, &least) < SAME_THING).unwrap_or_else(|| (0..HOLD).min_by(|&x, &y| me.hold[x].t.much.total_cmp(&me.hold[y].t.much)).unwrap()); let x = me.hold.swap_remove(k); self.lay(c, x.t, i); }
        let me = &mut self.p[i as usize]; let all: f32 = me.hold.iter().map(|h| h.t.much).sum();
        if all > CARRY { let k = (0..me.hold.len()).max_by(|&x, &y| me.hold[x].t.much.total_cmp(&me.hold[y].t.much)).unwrap(); let over = (all - CARRY).min(me.hold[k].t.much * 0.9); let mut x = me.hold[k].t.clone(); me.hold[k].t.much -= over; x.much = over; self.lay(c, x, i); }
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
            let year = w.p[i as usize].days.year; let least = w.p[i as usize].days.least; let (f, _, _) = w.relive(&w.as_i_am(i), &Change { first: [First::None; FIRSTS], year, rows: Default::default() }, &least);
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
                    if m == 2 * MONTHS { let me = &mut w.p[i as usize]; me.days.first = [First::None; FIRSTS]; me.faces = 0.0; year = me.days.year; least = me.days.least; let ch = Change { first: [First::None; FIRSTS], year, rows: Default::default() };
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
        let me = &self.p[i as usize]; let life = self.as_i_am(i); let place = &self.places[me.place]; let as_now = Change { first: [First::None; FIRSTS], year: me.days.year, rows: Default::default() }; let least = me.days.least; let (now, _, _) = self.relive(&life, &as_now, &least);
        let rate = |v: &V| place.wild.iter().map(|w| self.kinds[w.kind][FEEDS].max(0.0) * self.n.takes(Some(v), w, 0) * self.n.hands(w.kind, 1.0)).fold(0.0, f32::max); let bare = rate(&[0.0; K]); let have = life.have().iter().map(|h| rate(&h.v)).fold(bare, f32::max);
        let raw: Vec<(V, u8)> = place.wild.iter().map(|w| (self.n.raw[w.kind], w.kind as u8)).collect(); let mut all: Vec<(V, Option<u8>)> = life.have().iter().map(|h| (h.v, None)).collect(); for (v, k) in &raw { if life.find(v).is_none() { all.push((*v, Some(*k))); } }
        let mut o = vec![]; for (b, kb) in &all { for (a, ka) in all.iter().map(|x| (Some(x.0), x.1)).chain([(None, None)]) { if a.map_or(false, |a| far(&a, b) < SAME_THING) { continue; } if let Some(v) = self.n.use_on(&a.unwrap_or([0.0; K]), b, 1.0) { let mut first = [First::None; FIRSTS]; let mut n = 0; for k in [ka, *kb].into_iter().flatten() { first[n] = First::Fetch(Fetch { kind: k, want: 1.0 }); n += 1; } first[n] = First::Work(a, *b);
            let c = Change { first, year: as_now.year, rows: Default::default() }; let (f, h, e) = self.relive(&life, &c, &least); o.push((rate(&v) / bare, f[0] - now[0], f[1] - now[1], self.years(i, &h, &e), self.n.does(&v)[FEEDS])); } } }
        o.sort_by(|x, y| y.0.total_cmp(&x.0)); let uses: Vec<String> = me.days.year.iter().step_by(3).map(|m| m.iter().filter(|f| f.want > 0.05).map(|f| format!("{}:{:.1}", f.kind, f.want)).collect::<Vec<_>>().join("+")).collect();
        format!("bare {bare:.2}, has {:.2} times that; tired {:.2}, fed {:.1}, food {:.1}; fetches {uses:?} (feeds {:?})\n   the best makings (times bare, first year, later year, years, feeds): {}", have / bare, me.tired, me.fed, me.food(), place.wild.map(|w| (w.kind, (self.kinds[w.kind][FEEDS] * 10.0) as i32, self.n.force[w.kind] as i32)), o.iter().take(4).map(|x| format!("{:.2} {:+.2} {:+.2} {:.0} {:.1}", x.0, x.1, x.2, x.3, x.4)).collect::<Vec<_>>().join(" | "))
    }
}
