//! What somebody knows: what follows from what, as they have seen or heard it. Nothing here says what is good for what, nor how things are in nature. Why it is like this: results/finds/README.md.
use crate::{given::*, world::*};
use folk::place::apart;

/// The ways in which something can follow from something: it becomes something else; it comes later; it goes faster with something in one's hand; it stays or gets less; so long an edge lasts; others answer.
pub const BECOMES: u8 = 0; pub const COMES: u8 = 1; pub const FASTER: u8 = 2; pub const STAYS: u8 = 3; pub const LASTS: u8 = 4; pub const ANSWERED: u8 = 5;
/// Anything of the sort; nothing in one's hand; lying in the open.
pub const ANY: u16 = 0xffff; pub const BARE_HAND: u16 = 0xfffe; pub const OPEN: u16 = 0xfffd;
/// Work a thing in one's hand can make faster: putting into the ground, bringing in, going after something large.
pub const DIGS: usize = 0; pub const REAPS: usize = 1; pub const HUNTS: usize = 2; pub const WORKS: usize = 3;
pub fn key(way: u8, what: u8, a: u16, b: u16) -> u64 { (way as u64) << 40 | (what as u64) << 32 | (a as u64) << 16 | b as u64 }
pub fn parts(k: u64) -> (u8, u8, u16, u16) { ((k >> 40) as u8, (k >> 32) as u8, (k >> 16) as u16, k as u16) }
/// (With what comes later, `hours` is how much was put there.) So many looks; how much, on average, and how much it differed from one look to the next (squared); after how many months, or how many litres; hours it took; in which month, or what it is then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fact { pub n: f32, pub much: f32, pub differs: f32, pub wait: f32, pub hours: f32, pub out: u16 }
#[derive(Clone, Default)]
pub struct Head { pub facts: Vec<(u64, Fact)>, /// the keys alone, only to find things faster
    pub keys: Vec<u64>, /// what else is only kept to find things faster: whatever I know becomes something else; and of every sort of edge I know, how long it lasts and how many times as fast each work goes with it
    pub turns: Vec<u64>, pub edges: Vec<(u16, f32, [f32; WORKS])>, pub stale: bool, /// what a bit of food was worth to me in each month of the year: looks, and how much
    pub month: [(f32, f32); 12], /// how many looks what usually comes of such things counts for
    pub doubts: f32, /// How much goes into it.
    pub most: usize, /// Only for counting: how much was forgotten, and how much of that was that something comes up.
    pub lost: (u32, u32) }
impl Head {
    pub fn get(&self, k: u64) -> Option<&Fact> { self.keys.binary_search(&k).ok().map(|i| &self.facts[i].1) }
    fn entry(&mut self, k: u64) -> &mut Fact {
        let at = match self.keys.binary_search(&k) { Ok(i) => return &mut self.facts[i].1, Err(i) => i };
        let at = if self.facts.len() >= self.most { let least = (0..self.facts.len()).min_by(|a, b| self.facts[*a].1.n.total_cmp(&self.facts[*b].1.n)).unwrap(); self.keys.remove(least); let (k, f) = self.facts.remove(least); if let Ok(at) = self.turns.binary_search(&k) { self.turns.remove(at); } self.stale = true; self.lost.0 += 1; self.lost.1 += (parts(k).0 == COMES && f.much > 0.0) as u32; at - (least < at) as usize } else { at };
        self.keys.insert(at, k); self.facts.insert(at, (k, Fact { n: 0.0, much: 0.0, differs: 0.0, wait: 0.0, hours: 0.0, out: ANY })); &mut self.facts[at].1
    }
    /// Keeps the short lists right after something was learned.
    fn noted(&mut self, k: u64) { match parts(k).0 { BECOMES => { let yes = self.get(k).is_some_and(|f| f.out != ANY); match (self.turns.binary_search(&k), yes) { (Err(at), true) => self.turns.insert(at, k), (Ok(at), false) => { self.turns.remove(at); } _ => {} } } FASTER | LASTS => self.stale = true, _ => {} } }
    pub fn freshen(&mut self) { if !self.stale { return; } self.stale = false; let a = self.keys.partition_point(|k| *k < key(LASTS, 0, 0, 0)); let z = self.keys.partition_point(|k| *k < key(LASTS + 1, 0, 0, 0)); let v: Vec<_> = (a..z).map(|k| { let k = self.keys[k]; let s = parts(k).3; (s, self.expects(0.0, &[k]), std::array::from_fn(|w| self.expects(1.0, &[key(FASTER, (WORKS + w) as u8, ANY, s)]))) }).collect(); self.edges = v; }
    pub fn learns(&mut self, k: u64, much: f32, wait: f32, hours: f32, out: u16) { self.look(k, much, wait, hours, out); self.noted(k); }
    pub fn hears(&mut self, k: u64, x: Fact) { self.told(k, x); self.noted(k); }
    /// One more look.
    fn look(&mut self, k: u64, much: f32, wait: f32, hours: f32, out: u16) { let f = self.entry(k); if f.n > 0.0 && parts(k).0 == BECOMES && f.out != out { f.n -= 1.0; if f.n > 0.5 { return; } f.n = 0.0; } f.n = (f.n + 1.0).min(MOST); // what comes of something is so much of so much: a handful tells less about it than a whole field (`hours` holds how much was put there on average)
        let r = if parts(k).0 == COMES { let all = f.hours * (f.n - 1.0) + hours; f.hours = all / f.n; hours / all.max(1e-9) } else { 1.0 / f.n }; let was = f.much; f.much += (much - f.much) * r; f.differs += ((much - was) * (much - f.much) - f.differs) * r; f.wait += (wait - f.wait) * r; if parts(k).0 != COMES { f.hours += (hours - f.hours) * r; } f.out = out; }
    /// Somebody tells me. Whoever has seen it more often moves me, and I am never surer than they are.
    fn told(&mut self, k: u64, x: Fact) { let f = self.entry(k); if x.n <= f.n { return; } if f.n <= 0.0 || f.out != x.out { *f = x; return; } let r = x.n / (x.n + f.n); f.much += (x.much - f.much) * r; f.differs += (x.differs - f.differs) * r; f.wait += (x.wait - f.wait) * r; f.hours += (x.hours - f.hours) * r; f.n = x.n; }
    /// What I expect: from what usually comes of such things to what came of just this, the more the oftener I have seen it, and the less the more it differed from one time to the next. Something that comes out differently every time tells little; if chance alone could have made it look like this, I go by what is usual.
    pub fn expects(&self, usual: f32, of: &[u64]) -> f32 { let mut differs = 0.0f32; of.iter().fold(usual, |v, k| self.get(*k).map_or(v, |f| { differs = (f.n * f.differs + self.doubts * differs) / (f.n + self.doubts); let apart = (f.much - v).powi(2); if apart <= 0.0 { return v; } let sure = (1.0 - differs / (f.n * apart)).max(0.0) * f.n / (f.n + self.doubts); v + (f.much - v) * sure })) }
    /// What I know of an edge of that sort.
    pub fn edge(&self, sort: u16) -> Option<&(u16, f32, [f32; WORKS])> { self.edges.binary_search_by_key(&sort, |x| x.0).ok().map(|k| &self.edges[k]) }
    /// How often I have seen anything done with such a stuff.
    pub fn tried(&self, sort: u16) -> f32 { (0..4).map(|what| { let a = self.keys.partition_point(|k| *k < key(BECOMES, what, sort, 0)); self.facts[a..].iter().take_while(|f| f.0 <= key(BECOMES, what, sort, 0xffff)).map(|f| f.1.n).sum::<f32>() }).sum() }
    /// How often I have seen anything of that.
    pub fn looks(&self, of: &[u64]) -> f32 { of.iter().filter_map(|k| self.get(*k)).map(|f| f.n).fold(0.0, f32::max) }
    pub fn a_month(&mut self, m: usize, worth: f32) { let x = &mut self.month[m]; x.0 = (x.0 + 1.0).min(MOST); x.1 += (worth - x.1) / x.0; }
    /// What a bit of food will be worth to me in that month, as far as I know.
    pub fn in_month(&self, m: usize, now: f32) -> f32 { let known = self.month.iter().filter(|x| x.0 > 0.0); let n = known.clone().count() as f32; let usual = if n > 0.0 { known.map(|x| x.1).sum::<f32>() / n } else { now }; let x = self.month[m]; (x.0 * x.1 + self.doubts * usual) / (x.0 + self.doubts) }
}
pub fn grown_from(a: u16, m: usize) -> [u64; 4] { let m = m as u16; [key(COMES, 0, ANY, ANY), key(COMES, 0, ANY, m), key(COMES, 0, a, ANY), key(COMES, 0, a, m)] }
pub fn left_in(hull: u16, food: u16) -> [u64; 2] { [key(STAYS, 0, hull, ANY), key(STAYS, 0, hull, food)] }

/// Something was put into the ground there: what, how much, when, and who saw it. `came`: how much stood there afterwards, and since when.
#[derive(Clone)]
pub struct Trace { pub cell: u16, pub sort: u16, pub much: f32, pub month: i32, pub who: Vec<u32>, pub came: Option<(f32, i32)> }
/// Somebody did something to somebody, or let them be, and will see what comes from them in a month. What comes is shared among everything they did to them in that time: `part` is how much of the month was this one deed's.
#[derive(Clone)]
pub struct Waits { pub i: u32, pub q: u32, pub until: i32, pub part: f32, pub sum: f32, pub what: u8, pub like: u16, pub who: Vec<u32> }

/// What one can do to somebody: take from them, strike them, give them something; or let them be.
pub const LETS_BE: u8 = 3;

impl World {
    /// Who sees it too: some of those who stand there.
    pub fn who_sees(&mut self, i: u32, most: usize) -> Vec<u32> {
        let mut v = vec![i]; if !self.how.learns { return vec![]; } if !self.how.tells { return v; } let there: Vec<u32> = self.cells[self.p[i as usize].cell as usize].people.iter().copied().filter(|q| *q != i && self.acts(*q)).collect(); if there.is_empty() { return v; } let a = self.l.below(there.len()); for k in 0..there.len().min(most) { v.push(there[(a + k) % there.len()]); } v
    }
    pub fn all_learn(&mut self, who: &[u32], k: u64, much: f32, wait: f32, hours: f32, out: u16) { for q in who { if self.p[*q as usize].on { self.p[*q as usize].head.learns(k, much, wait, hours, out); } } }
    /// It went so fast with this in hand, against how it usually goes with nothing.
    pub fn how_fast(&mut self, i: u32, work: usize, on: u16, with: Option<u32>, rate: f32) {
        if !self.how.learns || rate <= 0.0 { return; } let who = self.who_sees(i, SEES); let bare = key(FASTER, work as u8, on, BARE_HAND); match with { None => self.all_learn(&who, bare, rate, 0.0, 0.0, 0), Some(x) => { let s = self.things[x as usize].sort; for q in who { let h = &self.p[q as usize].head; let Some(b) = h.get(bare).map(|f| f.much) else { continue }; self.p[q as usize].head.learns(key(FASTER, WORKS as u8 + work as u8, ANY, s), rate / b.max(1e-6), 0.0, 0.0, 0); } } }
    }
    /// How many times as fast such work goes with that, as I know it.
    pub fn times(&self, i: u32, work: usize, sort: u16) -> f32 { self.p[i as usize].head.expects(1.0, &[key(FASTER, WORKS as u8 + work as u8, ANY, sort)]) }
    /// An edge has been used so long until now, and is blunt or not.
    pub fn has_lasted(&mut self, i: u32, sort: u16, used: f32, blunt: bool) { if !self.how.learns { return; } let k = key(LASTS, 0, ANY, sort); let h = &mut self.p[i as usize].head; if blunt { h.learns(k, used, 0.0, 0.0, 0); } else if h.get(k).is_none_or(|f| f.much < used) { h.learns(k, used, 0.0, 0.0, 0); } }
    /// How things are between somebody and me: whether harm or good has come from them, how strong they look beside me, and how many of those who are fond of them are there.
    pub fn like(&self, i: u32, q: u32) -> u16 { let r = self.arm(q, None) / self.arm(i, None).max(1e-3); let p = &self.p[q as usize]; let n = p.knows.iter().filter(|k| k.who != i && k.warm(p.heart[9]) > 0.3 && self.p[k.who as usize].cell == p.cell && self.acts(k.who)).count(); let how = self.knows(i, q).map_or(0, |k| if k.came < -0.1 { 1 } else if k.came > 0.1 { 2 } else { 0 }); how * 9 + (if r < 0.7 { 0 } else if r < 1.4 { 1 } else { 2 }) * 3 + if n == 0 { 0 } else if n < 3 { 1 } else { 2 } }
    pub fn answers_to(what: u8, like: u16) -> [u64; 2] { [key(ANSWERED, what, ANY, 0), key(ANSWERED, what, like, 0)] }
    /// I did something to somebody: from now on I see what comes from them.
    pub fn will_see(&mut self, i: u32, q: u32, what: u8) { if !self.how.learns || !self.acts(q) { return; } while self.waits.len() < self.p.len() { self.waits.push(vec![]); } self.waits[i as usize].retain(|w| !(w.q == q && w.what == LETS_BE)); let like = self.like(i, q); let who = self.who_sees(i, SEES); let until = self.t + MOMENTS; self.waits[i as usize].push(Waits { i, q, until, part: 0.0, sum: 0.0, what, like, who }); }
    /// What comes from somebody if one does nothing to them: now and then one watches that too.
    fn lets_be(&mut self) { for i in 0..self.p.len() as u32 { if !self.p[i as usize].on || !self.acts(i) || !self.l.chance(1.0 / MOMENTS as f32) { continue; } let there = &self.cells[self.p[i as usize].cell as usize].people; let q = there[self.l.below(there.len())]; if q != i && !self.waits.get(i as usize).is_some_and(|v| v.iter().any(|w| w.q == q)) { self.will_see(i, q, LETS_BE); } } }
    /// What I expect to come from somebody if I do that, against letting them be.
    pub fn answer(&self, i: u32, q: u32, what: u8) -> f32 { let like = self.like(i, q); let h = &self.p[i as usize].head; h.expects(0.0, &World::answers_to(what, like)) }
    /// Something came to somebody from somebody.
    pub fn it_came(&mut self, i: u32, q: u32, much: f32) { let Some(v) = self.waits.get_mut(i as usize) else { return }; let n = v.iter().filter(|w| w.q == q).count() as f32; if n > 0.0 { for w in v { if w.q == q { w.sum += much / n; } } } }
    pub fn answers_seen(&mut self) { if !self.how.learns { return; } for v in &mut self.waits { for k in 0..v.len() { let n = v.iter().filter(|w| w.q == v[k].q).count() as f32; v[k].part += 1.0 / n / MOMENTS as f32; } } self.lets_be(); let t = self.t; let done: Vec<Waits> = self.waits.iter().flatten().filter(|w| w.until <= t).cloned().collect(); if done.is_empty() { return; } for v in &mut self.waits { v.retain(|w| w.until > t); } for w in done { if !self.p[w.i as usize].on { continue; } let keys = World::answers_to(w.what, w.like); for q in &w.who { if !self.p[*q as usize].on { continue; } let h = &mut self.p[*q as usize].head; let else_ = if w.what == LETS_BE { 0.0 } else { h.expects(0.0, &World::answers_to(LETS_BE, w.like)) }; for k in keys { h.learns(k, w.sum - w.part * else_, 0.0, 0.0, 0); } } } }
    pub fn put_there(&mut self, i: u32, cell: u16, sort: u16, much: f32) { let who = self.who_sees(i, SEES); if who.is_empty() || much <= 0.0 { return; } let month = self.month(); self.traces.push(Trace { cell, sort, much, month, who, came: None }); }
    /// The month begins: what stands where something was put, and who sees it? After a year and a month nothing comes any more.
    pub fn what_came(&mut self) {
        let now = self.month(); let mut v = std::mem::take(&mut self.traces); let stands = |w: &World, c: u16, new: bool| -> f32 { w.cells[c as usize].fields.iter().map(|f| &w.fields[*f as usize]).filter(|f| !new || f.new).map(|f| f.stands).sum() };
        for t in &mut v { if t.came.is_none() && now > t.month { let s = stands(self, t.cell, true); if s > 0.0 { t.came = Some((s, now)); if t.sort < 40 { self.count.chain[2] += 1.0; } } } }
        for at in 0..v.len() { let (cell, sort, month) = (v[at].cell, v[at].sort, v[at].month); let over = v[at].came.is_none() && now - month > 13; if v[at].came.is_none() && !over { continue; } let there = stands(self, cell, false) > 0.0; let who = std::mem::take(&mut v[at].who); let mut left = vec![];
            for q in who { if !self.p[q as usize].on { continue; } if apart(self.p[q as usize].cell, cell) >= 1.5 || !(there || over) { left.push(q); continue; } let much = match v[at].came { None => 0.0, Some((s, since)) => { let all: f32 = v.iter().enumerate().filter(|(k, t)| t.cell == cell && t.came.is_some_and(|c| c.1 == since) && (*k == at || t.who.contains(&q) || *k < at)).map(|(_, t)| t.much).sum(); s / all.max(v[at].much) } }; let since = v[at].came.map_or(now, |c| c.1); if much > 0.0 { self.count.chain[3] += 1.0; } for k in grown_from(sort, month.rem_euclid(12) as usize) { self.p[q as usize].head.learns(k, much, (since - month) as f32, v[at].much, since.rem_euclid(12) as u16); } }
            v[at].who = if over { vec![] } else { left }; if v[at].came.is_some_and(|c| now - c.1 > 9) { v[at].who.clear(); } }
        v.retain(|t| !t.who.is_empty()); self.traces = v; for f in &mut self.fields { f.new = false; }
    }
    /// How much of the food was left after a month, in what it lay in: somebody looks at some of what they hold and what lies there.
    pub fn what_stayed(&mut self, i: u32) { let v: Vec<u32> = self.in_reach(i, true, true).into_iter().filter(|x| self.things[*x as usize].kind != 255).collect(); if v.is_empty() { return; } for _ in 0..2 { let x = v[self.l.below(v.len())]; let y = &self.things[x as usize]; let left = (1.0 - y.rots).max(1e-6).powf(1.0 / 12.0); let hull = match y.at { At::In(h) => self.things[h as usize].sort, _ => OPEN }; let kind = y.sort; for k in left_in(hull, kind) { self.p[i as usize].head.learns(k, left, 0.0, 0.0, 0); } } }
    /// People talk: everybody hears a few things from a few who are there and whom they don't dislike.
    pub fn talk(&mut self) {
        if !self.how.tells { return; } let m = self.month_of_year(); let who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on && self.acts(*i)).collect();
        for i in who { let there = &self.cells[self.p[i as usize].cell as usize].people; if there.len() < 2 { continue; } for _ in 0..HEARS { if self.how.talk < 1.0 && !self.l.chance(self.how.talk) { continue; } let there = &self.cells[self.p[i as usize].cell as usize].people; let q = there[self.l.below(there.len())]; if q == i || !self.acts(q) || self.close(i, q) < 0.0 || self.close(q, i) < 0.0 { continue; }
            for _ in 0..TELLS * self.how.talk.ceil() as usize { let n = self.p[q as usize].head.facts.len(); if n == 0 { break; } let at = self.l.below(n); let (k, f) = self.p[q as usize].head.facts[at]; if f.n >= 1.0 { self.p[i as usize].head.hears(k, f); } } let k = self.l.below(12); let x = self.p[q as usize].head.month[k]; let y = &mut self.p[i as usize].head.month[k]; if k != m && x.0 > y.0 { let r = x.0 / (x.0 + y.0); y.1 += (x.1 - y.1) * r; y.0 = x.0; } } }
    }
}
