//! A world: people in camps, and one season after another. Nature answers deeds, bodies feel, minds learn.
//! `choose` is the only place where anybody decides anything.
use crate::change;
use crate::given::*;
use crate::law::*;
use crate::luck::Luck;
use crate::mind;
use crate::person::*;
use crate::way::*;
use std::collections::{HashMap, HashSet};

/// What lies in the ground or on it.
#[derive(Clone, Copy, Debug)]
pub struct Lies { pub k: Kind, pub n: f32, pub by: u32, pub ripe: i32 }

/// For comparisons only: what people can do in this world.
#[derive(Clone, Copy)]
pub struct Can { pub widen: bool, pub join: bool, pub change: bool, pub take: bool }

#[derive(Default, Clone)]
pub struct Seen {
    /// who lived by which way in these ten years, and how often
    pub by: HashMap<WayId, (HashSet<u32>, u32)>,
    /// what was used, by worth to the one who used it, and from whose hands it came
    pub used: [f64; FROM],
    pub hours: HashMap<(u32, Kind), f32>,
    pub deaths: u32,
    pub starved: u32,
    pub births: u32,
    pub broken: u32,
    pub refused: u32,
    /// only for looking: hours of this season by deed (and asking, at the end), and the sum of it for the hungry and for the fed
    pub spent: HashMap<u32, [f32; 14]>,
    pub days: [[f32; 14]; 2],
    pub lives: [f32; 2],
    pub robbed: [f32; 2],
    /// which place of which way said no, or could not
    pub no: HashMap<(WayId, u8, bool), u32>,
    /// this season only: who used what, how much, from whose hands; and who took what from whom
    pub ate: Vec<(u32, Kind, f32, [f32; FROM])>,
    pub took: Vec<(u32, u32, Kind, f32)>,
}

pub struct World {
    pub law: Law,
    pub ways: Ways,
    pub p: Vec<Person>,
    pub camps: Vec<Vec<u32>>,
    pub lies: Vec<Vec<Lies>>,
    pub land: Vec<Vec<f32>>,
    /// how good this year is in each place
    pub good_year: Vec<f32>,
    pub now: i32,
    pub l: Luck,
    pub can: Can,
    pub seen: Seen,
    /// follow one life: what this person does is written down
    pub follow: Option<u32>,
    /// for each way, what comes of it
    pub same: Vec<u64>,
    pub book: Vec<String>,
}
type Cast = [u32; PLACES];
type Pick = [Kind; STEPS];

/// What taking part would bring somebody, as far as they can tell.
struct Bring { good: f32, hours: f32, /// the part that is only hoped for, from what one learns
    hope: f32 }

impl World {
    pub fn new(law: Law, seed: u64) -> World {
        let s = law.rate.len();
        World { land: law.rate.iter().map(|r| vec![1.0; r.len()]).collect(), law, ways: Ways::default(), p: vec![], camps: vec![vec![]; s], lies: vec![vec![]; s], good_year: vec![1.0; s], now: 0, l: Luck(crate::luck::mix(seed, 1, 2)),
            can: Can { widen: true, join: true, change: true, take: true }, seen: Seen::default(), follow: None, same: vec![], book: vec![] }
    }
    pub fn add(&mut self, camp: usize, mother: u32) -> u32 {
        let id = self.p.len() as u32;
        let mut p = Person::new(camp, self.now, mother);
        p.minds = (0.5 + 3.0 * DIFFERENT * self.l.bell()).clamp(0.0, 2.0);
        p.curious = (1.0 + 3.0 * DIFFERENT * self.l.bell()).clamp(0.05, 3.0);
        self.p.push(p);
        self.camps[camp].push(id);
        id
    }
    pub fn learn_way(&mut self, i: u32, mut w: Way) -> WayId { w.plain(); assert!(w.fine(), "{w:?}"); let id = self.ways.id(w); self.known_end(id); self.p[i as usize].keep(id, 0.5, self.now); id }
    fn known_end(&mut self, id: WayId) { while self.same.len() <= id as usize { let e = self.end(&self.ways.all[self.same.len()]); self.same.push(e); } }
    pub fn alive(&self) -> usize { self.camps.iter().map(|c| c.len()).sum() }

    pub fn kin(&self, i: u32, j: u32) -> bool { let (a, b) = (self.p[i as usize].mother, self.p[j as usize].mother); a == j || b == i || (a == b && a != NOBODY) }
    /// How much what happens to `j` is felt by `i`.
    pub fn close(&self, i: u32, j: u32) -> f32 {
        let (a, b) = (&self.p[i as usize], &self.p[j as usize]);
        let c = if self.kin(i, j) { KIN } else if a.camp == b.camp { CLOSE * (1.0 - (-(self.now - a.since.max(b.since)) as f32 / CLOSE_AFTER).exp()) * (FACES as f32 / self.camps[a.camp].len().max(1) as f32).min(1.0) } else { 0.0 };
        if c == 0.0 { return 0.0; }
        c
    }
    /// What happens to somebody is felt by those who are close to them; and by those who are angry with them, the other way round.
    pub fn care(&self, i: u32, j: u32) -> f32 {
        let a = self.p[i as usize].tie(j).map_or(0.0, |t| -t.like.min(0.0));
        self.close(i, j) * (1.0 - a) - ANGER * a
    }
    /// What one sees when one looks at somebody.
    fn signs(&self, i: u32, j: u32) -> u64 {
        let (a, b) = (&self.p[i as usize], &self.p[j as usize]);
        let mut s = 1u64 << (8 + b.camp % 8);
        if a.camp == b.camp { s |= 1; }
        if self.kin(i, j) { s |= 2; }
        let same = b.known.iter().filter(|k| a.knows(k.way).is_some()).count();
        // they do things like we do
        if same * 2 >= b.known.len() { s |= 4; }
        if same * 4 >= b.known.len() * 3 { s |= 8; }
        for h in &b.hold { if self.law.thing(h.k).mark { s |= 1 << (16 + h.k % 48); } }
        s
    }
    pub fn trust(&self, i: u32, j: u32) -> f32 {
        if let Some(t) = self.p[i as usize].tie(j) { return t.trust; }
        (0.5 + 0.5 * mind::guess(&self.p[i as usize].ideas, self.signs(i, j))).clamp(0.02, 0.98)
    }
    /// How much of it an hour brings somebody where they are now.
    fn rate(&self, i: u32, k: Kind, with: Kind) -> f32 {
        let c = self.p[i as usize].camp;
        let r = self.law.rate[c].get(k as usize).copied().unwrap_or(0.0);
        if r == 0.0 { return 0.0; }
        r * self.land[c][k as usize] * self.good_year[c] * self.law.tool(with, k) * self.p[i as usize].hand(self.law.seed, i, k)
    }

    fn fits(&self, j: u32, w: &Who, zero: u32, is_zero: bool) -> bool {
        let q = &self.p[j as usize];
        if !q.alive || (w.holds != NONE && !q.bears(w.holds)) || (w.lacks != NONE && q.bears(w.lacks)) { return false; }
        if is_zero { return true; }
        j != zero && match w.near {
            Near::Anyone => true,
            Near::Camp => q.camp == self.p[zero as usize].camp,
            Near::Close => { let c = self.close(zero, j); c > 0.0 && (c >= CLOSE / 2.0 || self.p[zero as usize].tie(j).map_or(false, |t| t.like > 0.2)) }
            Near::Angry => self.p[zero as usize].tie(j).map_or(false, |t| t.like < -GRUDGE / 2.0),
        }
    }
    /// Somebody for this place, not yet among `not`.
    fn find(&self, i: u32, w: &Who, zero: u32, is_zero: bool, cast: &[u32], not: &[u32], known: u32, l: &mut Luck) -> Option<u32> {
        let ok = |j: u32| !cast.contains(&j) && !not.contains(&j) && self.fits(j, w, zero, is_zero);
        if known != NOBODY && l.chance(0.7) && ok(known) { return Some(known); }
        if w.near == Near::Angry && !is_zero { let t = &self.p[zero as usize].ties; let s = l.below(t.len().max(1)); return (0..t.len()).map(|x| t[(x + s) % t.len()].who).find(|&j| ok(j)); }
        let home = self.p[i as usize].camp;
        let c = if w.near == Near::Anyone && l.chance(0.5) { l.below(self.camps.len()) } else { home };
        let v = &self.camps[c];
        let s = l.below(v.len().max(1));
        (0..v.len()).map(|x| v[(x + s) % v.len()]).find(|&j| ok(j))
    }

    /// Settles "whatever helps most" for every step that leaves it open.
    fn settle(&self, w: &Way, cast: &Cast) -> Option<Pick> {
        let mut pick = [NONE; STEPS];
        for (j, s) in w.steps.iter().enumerate() {
            pick[j] = s.what;
            // words are said, things are handled
            let mark = s.what < ANY && self.law.thing(s.what).mark;
            match s.deed {
                Deed::Show | Deed::Go | Deed::Strike => { pick[j] = ANY; continue; }
                Deed::Mark | Deed::Unmark => if s.what != ANY && !mark { return None; },
                _ => if s.what == NONE || mark || (s.with < ANY && self.law.thing(s.with).mark) || s.with == ANY { return None; },
            }
            if s.what != ANY { continue; }
            let a = s.by.trailing_zeros() as usize;
            let (g, r) = (&self.p[cast[a] as usize], &self.p[cast[s.to as usize] as usize]);
            let n = s.n as f32;
            pick[j] = match s.deed {
                Deed::Give | Deed::Take => {
                    let (from, to) = if s.deed == Deed::Give { (g, r) } else { (r, g) };
                    from.hold.iter().filter(|h| h.n >= n && !self.law.thing(h.k).mark && !pick[..j].contains(&h.k))
                        .map(|h| (h.k, to.trade(&self.law, h.k, n, false, self.now) - from.trade(&self.law, h.k, n, true, self.now) * if s.deed == Deed::Give { 1.0 } else { 0.0 })).filter(|x| x.1 > 0.0).max_by(|x, y| x.1.total_cmp(&y.1))?.0
                }
                Deed::Read => g.hold.iter().find(|h| self.law.thing(h.k).writ.map_or(false, |v| g.knows(v).is_none()))?.k,
                Deed::Unmark => r.hold.iter().find(|h| self.law.thing(h.k).mark)?.k,
                Deed::Lay => g.hold.iter().find(|h| h.n >= n && self.law.thing(h.k).grows.is_some())?.k,
                Deed::Show | Deed::Write | Deed::Go | Deed::Strike => ANY,
                _ => return None,
            };
        }
        Some(pick)
    }
    /// The way of somebody's that would do most for the other.
    fn lore(&self, i: u32, j: Option<u32>) -> Option<(WayId, f32)> {
        let a = &self.p[i as usize];
        a.known.iter().filter(|k| k.n > 0 && j.map_or(true, |j| self.p[j as usize].knows(k.way).is_none())).map(|k| (k.way, self.brings(k) * j.map_or(1.0, |j| self.better(k, j)))).filter(|x| x.1 > 0.0).max_by(|x, y| x.1.total_cmp(&y.1))
    }
    /// How much of it would be new to them: if they already do something that leaves the same, only what it does better.
    fn better(&self, k: &Known, j: u32) -> f32 {
        let a = &self.same[k.way as usize];
        let have = self.p[j as usize].known.iter().filter(|x| self.same[x.way as usize] == *a).map(|x| x.val).fold(0.0, f32::max);
        if k.val <= 0.0 { return 0.0; }
        (1.0 - have / k.val).clamp(0.0, 1.0)
    }
    /// What comes of a way in the end, so that one can tell that two do the same.
    fn end(&self, w: &Way) -> u64 {
        let mut v: Vec<(Kind, i32)> = vec![];
        let mut add = |k: Kind, n: i32| match v.iter_mut().find(|x| x.0 == k) { Some(x) => x.1 += n, None => v.push((k, n)) };
        let mut s = 0u64;
        for t in &w.steps {
            match t.deed {
                Deed::Get | Deed::Pick => add(t.what, 1),
                Deed::Work => { add(t.what, -1); if let Some(Some(m)) = self.law.works.get(&(t.what, t.with)) { add(m.kind, 1); } }
                Deed::Give => {}
                d => s |= 1 << (d as u32),
            }
        }
        let mut k: Vec<Kind> = v.iter().filter(|x| x.1 > 0).map(|x| x.0).collect();
        k.sort_unstable();
        if k.is_empty() { for t in &w.steps { s |= 1 << (t.deed as u32); } }
        k.iter().fold(crate::luck::mix(s, 7, w.who.len().min(2) as u64 * k.is_empty() as u64), |h, k| crate::luck::mix(h, *k as u64, 9))
    }
    /// What a way brings somebody in a season, above the next best thing they know.
    fn brings(&self, k: &Known) -> f32 { k.more * (1.0 - LATER) }
    fn easy(&self, w: WayId) -> f32 { SHOWN.powi(self.ways.all[w as usize].steps.len() as i32) }
    /// Knowing something is worth what it brings season after season.
    fn lore_worth(&self, _j: u32, w: WayId, val: f32) -> f32 { val / (1.0 - LATER) * self.easy(w) }

    /// What the rest of the scene, from step `from` on, brings the one in place `q`. None: it cannot be done.
    fn bring(&self, w: &Way, pick: &Pick, cast: &Cast, q: usize, from: usize) -> Option<Bring> { self.bring_if(w, pick, cast, q, from, &mut None) }
    /// The same, thinking away what they themselves still lack for it; that is written down in `lack`.
    fn bring_if(&self, w: &Way, pick: &Pick, cast: &Cast, q: usize, from: usize, lack: &mut Option<Vec<(Kind, f32)>>) -> Option<Bring> {
        let i = cast[q];
        let me = &self.p[i as usize];
        let mut bal = [(NONE, 0.0f32, 1.0f32, false); 12];
        let mut m = 0;
        let mut b = Bring { good: 0.0, hours: 0.0, hope: 0.0 };
        let mut care = [0.0f32; PLACES];
        for r in 0..w.who.len() { if r != q { care[r] = self.care(i, cast[r]); } }
        // what the others have more or less of in the end; what somebody fetched for it is no loss to them
        let mut theirs = [(0usize, NONE, 0.0f32); 12];
        let mut t = 0;
        macro_rules! other { ($q:expr, $k:expr, $n:expr) => {{ let (r, k) = ($q, $k); if r != q && care[r] != 0.0 && k < ANY { match theirs[..t].iter_mut().find(|x| x.0 == r && x.1 == k) { Some(x) => x.2 += $n, None => if t < 12 { theirs[t] = (r, k, $n); t += 1; } } } }}; }
        macro_rules! add { ($k:expr, $n:expr, $t:expr) => {{ let k = $k; match bal[..m].iter_mut().find(|x| x.0 == k) { Some(x) => { x.1 += $n; x.2 = x.2.min($t); } None => if m < 12 { bal[m] = (k, $n, $t, false); m += 1; } } }}; }
        macro_rules! got { ($k:expr, $n:expr, $t:expr) => {{ add!($k, $n, $t); if let Some(x) = bal[..m].iter_mut().find(|x| x.0 == $k) { x.3 = true; } }}; }
        macro_rules! need { ($k:expr, $n:expr) => {{ let k = $k; let h = me.has(k) + bal[..m].iter().find(|x| x.0 == k).map_or(0.0, |x| x.1); if h + 1e-3 < $n { match lack { Some(v) => { v.push((k, $n - h)); add!(k, $n - h, 1.0); } None => return None } } }}; }
        for (j, s) in w.steps.iter().enumerate().skip(from) {
            let mine = s.by >> q & 1 == 1;
            let first = s.by.trailing_zeros() as usize == q;
            let to = s.to as usize == q;
            let (k, n) = (pick[j], s.n as f32);
            let doer = cast[s.by.trailing_zeros() as usize];
            let (dq, tq) = (s.by.trailing_zeros() as usize, s.to as usize);
            // what it does to others who are there
            match s.deed {
                Deed::Give | Deed::Take => {
                    let (f, g) = if s.deed == Deed::Give { (dq, tq) } else { (tq, dq) };
                    let n = if s.deed == Deed::Take { n.min(self.p[cast[f] as usize].has(k)) } else { n };
                    other!(f, k, -n);
                    other!(g, k, n);
                }
                Deed::Get | Deed::Pick => other!(dq, k, n),
                Deed::Work => if let Some(Some(m)) = self.law.works.get(&(k, s.with)) { other!(dq, k, -n); if m.uses_with { other!(dq, s.with, -n); } other!(dq, m.kind, m.n * n); },
                Deed::Strike => if tq != q { b.good -= care[tq] * PAIN; },
                Deed::Show => if tq != q && dq != q && care[tq] > 0.0 { let (v, val) = self.lore(doer, Some(cast[tq]))?; let g = care[tq] * self.lore_worth(cast[tq], v, val) * n; b.good += g; b.hope += g; },
                // one takes it to be as good or bad for them as for oneself
                Deed::Mark => if tq != q && k != ANY { b.good += care[tq] * me.value(&self.law, k, 1.0, false); },
                Deed::Unmark => if tq != q && k != ANY && self.p[cast[tq] as usize].bears(k) { b.good -= care[tq] * me.value(&self.law, k, 1.0, false); },
                _ => {}
            }
            if !mine && !to { continue; }
            match s.deed {
                Deed::Get => if mine {
                    let r = self.rate(i, k, s.with);
                    if r <= 0.0 || (s.by.count_ones() as u8) < self.law.thing(k).hands { return None; }
                    if s.with != NONE { need!(s.with, 0.3); }
                    b.hours += n / r / s.by.count_ones() as f32;
                    if first { add!(k, n, 1.0); }
                },
                Deed::Work => if mine {
                    let made = (*self.law.works.get(&(k, s.with))?)?;
                    if first { need!(k, n); add!(k, -n, 1.0); if s.with != NONE { if made.uses_with { need!(s.with, n); add!(s.with, -n, 1.0); } else { need!(s.with, 0.3); } } add!(made.kind, made.n * n, 1.0); }
                    b.hours += made.hours * n / me.hand(self.law.seed, i, made.kind) / s.by.count_ones() as f32;
                },
                Deed::Lay => if mine { need!(k, n); add!(k, -n, 1.0); let (g, x, d) = self.law.thing(k).grows?; let mine: f32 = self.lies[me.camp].iter().filter(|l| l.by == i && l.k == g).map(|l| l.n).sum();
                    b.good += LATER.powi(d as i32) * self.law.thing(g).keep * if g == k { me.body(&self.law, g, mine + x * n, false) - me.body(&self.law, g, mine, false) } else { me.value(&self.law, g, x * n, false) }; b.hours += 0.1 * n; },
                Deed::Pick => if mine { let (mut own, mut all, mut whose) = (0.0f32, 0.0f32, NOBODY);
                    for x in self.lies[me.camp].iter().filter(|x| x.k == k && x.ripe <= self.now) { all += x.n; if x.by == i { own += x.n; if own >= n { all = all.max(n); break; } } else if whose == NOBODY { whose = x.by; } }
                    if all < n { return None; }
                    if own < n && whose != NOBODY { b.good -= self.care(i, whose) * self.p[whose as usize].body(&self.law, k, n - own, false); }
                    add!(k, n, 1.0); b.hours += 0.05 * n; },
                Deed::Give => {
                    if mine { let least = if self.law.thing(k).eaten { n } else { 0.3 }; need!(k, least); add!(k, -n.min(me.has(k).max(least)), 1.0); b.hours += 0.03; }
                    if to { got!(k, n, self.trust(i, doer)); b.hours += 0.03; }
                }
                Deed::Take => {
                    if mine { let v = cast[s.to as usize]; if self.p[v as usize].has(k) < 0.3 { return None; } got!(k, n.min(self.p[v as usize].has(k)), self.arm(i) / (self.arm(i) + self.arm(v))); b.hours += 0.3; b.good -= PAIN * self.risk(i, v) + self.mind(i, v); }
                    if to { b.good -= me.trade(&self.law, k, n, true, self.now); }
                }
                Deed::Strike => {
                    if mine { let v = cast[s.to as usize]; b.hours += 0.1; b.good -= PAIN * self.risk(i, v) + self.mind(i, v); }
                    if to { b.good -= PAIN; }
                }
                Deed::Mark => { if mine { b.hours += 0.03; } if to { b.good += me.value(&self.law, k, 1.0, false); } }
                Deed::Unmark => { if mine { b.hours += 0.03; } if to && me.bears(k) { b.good -= me.value(&self.law, k, 1.0, false); } }
                Deed::Show => {
                    let (v, val) = self.lore(doer, Some(cast[s.to as usize]))?;
                    let good = self.lore_worth(cast[s.to as usize], v, val) * n;
                    if mine { b.hours += 0.3 * n; b.good += care[tq].max(0.0) * good; b.hope += care[tq].max(0.0) * good; }
                    if to { b.hours += 0.3 * n; b.good += good; b.hope += good; }
                }
                Deed::Write => if mine {
                    if s.with == NONE { self.lore(i, None)?; } else { need!(s.with, 0.3); }
                    if k == ANY { return None; }
                    need!(k, 1.0); add!(k, -1.0, 1.0); b.hours += 1.0;
                    let v = if s.with == NONE { self.lore(i, None)?.0 } else { self.law.thing(s.with).writ? };
                    if let Some(x) = self.law.writs.get(&(k, v)) { add!(*x, 1.0, 1.0); }
                },
                Deed::Read => if mine { need!(k, 0.3); let v = self.law.thing(k).writ?; if me.knows(v).is_some() { return None; } b.hours += 0.1 * self.ways.all[v as usize].steps.len() as f32; let g = HOURS * me.pace * SHOWN; b.good += g; b.hope += g; },
                Deed::Go => if mine { let v = cast[s.to as usize]; if self.p[v as usize].camp == me.camp { return None; } b.hours += WALK; b.good += self.p[v as usize].felt - me.felt - CLOSE * NEEDS[0] * (1.0 - (-(self.now - me.since) as f32 / CLOSE_AFTER).exp()); },
            }
        }
        for &(r, k, n) in &theirs[..t] { let o = &self.p[cast[r] as usize]; b.good += care[r] * if n > 0.0 { o.body(&self.law, k, n, false) } else { -o.body(&self.law, k, -n, true) }; }
        for x in &bal[..m] {
            if x.1 > 0.0 { b.good += x.2 * if x.3 { me.trade(&self.law, x.0, x.1, false, self.now) } else { me.value(&self.law, x.0, x.1, false) }; } else if x.1 < 0.0 { b.good -= me.trade(&self.law, x.0, -x.1, true, self.now); }
        }
        Some(b)
    }
    fn arm(&self, i: u32) -> f32 { 1.0 + self.p[i as usize].hold.iter().map(|h| self.law.thing(h.k).hard * h.n.min(1.0)).fold(0.0, f32::max) * 3.0 }
    /// How unpleasant it is to make somebody angry; less so who is angry anyway.
    fn mind(&self, i: u32, v: u32) -> f32 { self.p[i as usize].minds * DISLIKED * GRUDGE.min(1.0 + self.p[v as usize].tie(i).map_or(0.0, |t| t.like)) }
    /// How likely the other hits back.
    fn risk(&self, i: u32, v: u32) -> f32 { let (a, b) = (self.arm(i), self.arm(v)); 0.5 * b / (a + b) }
    fn tired(&self, i: u32) -> f32 { let u = 1.0 - self.p[i as usize].hours / HOURS; TIRED * u * u }

    /// Would they take this place? How much better it looks than leaving it.
    fn likes(&self, id: WayId, w: &Way, pick: &Pick, cast: &Cast, q: usize, lead: bool, lack: &mut Option<Vec<(Kind, f32)>>) -> Option<(f32, f32)> {
        let i = cast[q];
        let b = self.bring_if(w, pick, cast, q, 0, lack)?;
        let me = &self.p[i as usize];
        let far = cast[..w.who.len()].iter().any(|&j| self.p[j as usize].camp != me.camp);
        let ask = if !lead { 0.0 } else if far { WALK } else if w.who.len() > 1 { TALK } else { 0.0 };
        let h = (b.hours + ask).max(0.05);
        if h > me.hours { return None; }
        let (res, not, yes) = me.knows(id).map_or((0.0, 0.0, 1.0), |k| (me.known[k].res[q], me.known[k].not[q], me.known[k].yes));
        // hopes weigh as much as earlier ones came true
        let good = b.good - b.hope.max(0.0) * (1.0 - me.faith) + res - not;
        // whoever asks also knows how often it comes to nothing
        Some(if lead { (good * yes, h * yes + ask * (1.0 - yes)) } else { (good, h) })
    }

    /// The only place where anybody decides what to do: whichever way, in whichever place, looks best for an hour of it.
    /// What would look good if only one had something makes one want that thing.
    fn choose(&self, i: u32, l: &mut Luck) -> (Vec<(f32, WayId, usize, Cast, Pick)>, Vec<(Kind, f32, f32)>) {
        let me = &self.p[i as usize];
        let mut best: Vec<(f32, WayId, usize, Cast, Pick)> = vec![];
        let mut want: Vec<(Kind, f32, f32)> = vec![];
        for k in &me.known {
            let w = &self.ways.all[k.way as usize];
            if w.unless != NONE && self.camps[me.camp].iter().any(|&j| self.p[j as usize].bears(w.unless)) { continue; }
            for q in 0..w.who.len() {
                // they think of one or another, and put themselves in their place: would they want this?
                for _ in 0..if w.who.len() > 1 { PLACES } else { 1 } {
                let Some(cast) = self.gather(i, q, w, k, &[], l) else { break };
                let mut lack = Some(vec![]);
                let h = w.who[q].holds;
                if h != NONE && !me.bears(h) { lack = Some(vec![(h, 1.0)]); }
                let Some(pick) = self.settle(w, &cast) else { continue };
                let Some((good, h)) = self.likes(k.way, w, &pick, &cast, q, true, &mut lack) else { continue };
                let v = good / h.max(0.02);
                if good <= 0.0 || v <= self.tired(i) { continue; }
                if !(0..w.who.len()).all(|r| r == q || !w.acts(r) || self.likes(k.way, w, &pick, &cast, r, false, &mut None).map_or(false, |(g, h)| g + DIFFERENT * l.bell() * g.abs() > self.p[cast[r] as usize].pace * h)) { continue; }
                let lack = lack.unwrap();
                if lack.is_empty() { best.push((v, k.way, q, cast, pick)); break; }
                let more = ((good - me.pace * h) / lack.iter().map(|x| x.1).sum::<f32>()).min(NEEDS[0]);
                if more > 0.0 { for (k, n) in lack { let n = n + me.has(k); match want.iter_mut().find(|x| x.0 == k) { Some(x) => if more > x.1 { *x = (k, more, n); }, None => want.push((k, more, n)) } } }
                break;
                }
            }
        }
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        (best, want)
    }
    /// Only for looking: why somebody does or does not begin a certain way just now.
    pub fn why(&self, i: u32, id: WayId) -> String {
        let me = &self.p[i as usize];
        let Some(j) = me.knows(id) else { return "does not know it".into() };
        let (k, w, mut l) = (&me.known[j], &self.ways.all[id as usize], Luck(self.l.0 ^ i as u64));
        let Some(cast) = self.gather(i, 0, w, k, &[], &mut l) else { return "finds nobody for it".into() };
        let Some(pick) = self.settle(w, &cast) else { return "nothing suits".into() };
        let mut s = String::new();
        for q in 0..w.who.len() {
            let mut lack = Some(vec![]);
            let x = self.likes(id, w, &pick, &cast, q, q == 0, &mut lack);
            s += &format!("| place {q} (cares {:.2}, trusts {:.2}) {:?} lacks {:?} ", if q > 0 { self.care(i, cast[q]) } else { 1.0 }, if q > 0 { self.trust(i, cast[q]) } else { 1.0 }, x, lack.unwrap());
        }
        s
    }
    fn gather(&self, i: u32, q: usize, w: &Way, k: &Known, not: &[u32], l: &mut Luck) -> Option<Cast> {
        let mut cast = [NOBODY; PLACES];
        let mine = Who { holds: NONE, ..w.who[q] };
        if !self.fits(i, &mine, i, true) { return None; }
        cast[q] = i;
        if q > 0 { cast[0] = self.find(i, &Who { near: w.who[q].near, ..w.who[0] }, i, true, &cast, not, k.with[0], l)?; if !self.fits(i, &mine, cast[0], false) { return None; } }
        for r in 1..w.who.len() { if r != q { cast[r] = self.find(i, &w.who[r], cast[0], false, &cast, not, k.with[r], l)?; } }
        Some(cast)
    }

    /// One thing done by somebody. False: nothing they know is worth another hour.
    fn act(&mut self, i: u32) -> bool {
        let mut l = Luck(self.l.next());
        let (best, want) = self.choose(i, &mut l);
        let new = want.iter().any(|x| !self.p[i as usize].want.iter().any(|y| y.0 == x.0));
        // a wish stays for a while, until one has what one wished for
        let p = &mut self.p[i as usize];
        let mut old = std::mem::take(&mut p.want);
        old.retain_mut(|x| { x.1 *= LATER; x.1 > 0.02 && p.has(x.0) + 1e-3 < x.2 && !want.iter().any(|y| y.0 == x.0) });
        old.extend(want);
        p.want = old;
        // a new wish is a reason to look once more
        if best.is_empty() && new && self.p[i as usize].looks < 6 { self.p[i as usize].looks += 1; return true; }
        self.p[i as usize].looks = 0;
        if best.is_empty() { return false; }
        for (j, &(_, id, q, cast, pick)) in best.iter().enumerate() {
            let other = best[j + 1..].iter().find(|x| x.1 != id).map_or(self.tired(i), |x| x.0);
            let w = self.ways.all[id as usize].clone();
            if self.play(id, &w, q, cast, pick, other) { return true; }
            if self.p[i as usize].hours < 0.1 { break; }
        }
        true
    }

    /// Asks the others, and if they agree it happens. `lead`: whose idea it is.
    fn play(&mut self, id: WayId, w: &Way, lead: usize, cast: Cast, pick: Pick, other: f32) -> bool {
        let now = self.now;
        let n = w.who.len();
        for q in 0..n {
            if q == lead || !w.acts(q) { continue; }
            let yes = self.likes(id, w, &pick, &cast, q, false, &mut None).map_or(None, |(g, h)| Some(g > self.p[cast[q] as usize].pace * h));
            if yes != Some(true) {
                let far = (0..n).any(|q| self.p[cast[q] as usize].camp != self.p[cast[lead] as usize].camp);
                self.p[cast[lead] as usize].hours -= if far { WALK } else { TALK };
                self.seen.spent.entry(cast[lead]).or_default()[13] += if far { WALK } else { TALK };
                self.comes(cast[lead], id, 0.0);
            }
            if yes != Some(true) { *self.seen.no.entry((id, q as u8, yes.is_some())).or_default() += 1; }
            match yes {
                Some(true) => {}
                None => return false,
                Some(false) => {
                    // they say no; both remember
                    self.seen.refused += 1;
                    let (a, b) = (cast[lead], cast[q]);
                    let (ta, tb) = (self.trust(a, b), self.trust(b, a));
                    let t = self.p[a as usize].tie_mut(b, now, ta);
                    t.like = (t.like - GRUDGE / 3.0).max(-1.0);
                    let t = self.p[b as usize].tie_mut(a, now, tb);
                    t.way = id; t.place = q as u8; t.did = false; t.at = now;
                    let pay = self.p[b as usize].minds * DISLIKED * GRUDGE / 3.0;
                    if let Some(k) = self.p[b as usize].knows(id) { let x = &mut self.p[b as usize].known[k].not[q]; *x += LEARN * SEEN * (-pay - *x); } else { let k = self.p[b as usize].keep(id, 0.0, now); self.p[b as usize].known[k].not[q] = -LEARN * pay; }
                    return false;
                }
            }
        }
        self.run(id, w, lead, cast, pick, other);
        true
    }

    fn comes(&mut self, i: u32, id: WayId, y: f32) { if let Some(k) = self.p[i as usize].knows(id) { let x = &mut self.p[i as usize].known[k]; x.yes = (x.yes + LEARN * (y - x.yes)).max(0.002); } }

    fn run(&mut self, id: WayId, w: &Way, lead: usize, cast: Cast, pick: Pick, other: f32) {
        let now = self.now;
        let n = w.who.len();
        let far = (1..n).any(|q| self.p[cast[q] as usize].camp != self.p[cast[0] as usize].camp);
        // what they expect of it, to compare with
        let plan: Vec<Option<Bring>> = (0..n).map(|q| self.bring(w, &pick, &cast, q, 0)).collect();
        let before: Vec<f32> = (0..n).map(|q| self.p[cast[q] as usize].hours).collect();
        self.p[cast[lead] as usize].hours -= if far { WALK } else if n > 1 { TALK } else { 0.05 };
        let mut got = [false; PLACES];
        let mut good = [0.0f32; PLACES];
        let mut left = NOBODY;
        for (j, s) in w.steps.iter().enumerate() {
            let a = s.by.trailing_zeros() as usize;
            for q in 0..n {
                if s.by >> q & 1 == 0 || j == 0 || s.once { continue; }
                // go on, or walk off with what one has?
                let me = &self.p[cast[q] as usize];
                let rest = self.bring(w, &pick, &cast, q, j).map_or(-9.0, |b| b.good);
                let (res, not) = me.knows(id).map_or((0.0, 0.0), |k| (me.known[k].res[q], me.known[k].not[q]));
                if rest + res - not + me.minds * DISLIKED < 0.0 { left = cast[q]; }
            }
            if left != NOBODY { break; }
            let was: Vec<f32> = (0..n).map(|q| self.p[cast[q] as usize].hours).collect();
            let ok = self.deed(s, pick[j], a, &cast, w, &mut good);
            for q in 0..n { let d = was[q] - self.p[cast[q] as usize].hours; if d > 0.0 { self.seen.spent.entry(cast[q]).or_default()[s.deed as usize] += d; } }
            if !ok { break; }
            if matches!(s.deed, Deed::Give | Deed::Show) { got[s.to as usize] = true; }
        }
        let whole = left == NOBODY;
        if !whole { self.seen.broken += 1; }
        self.comes(cast[lead], id, whole as u8 as f32);
        {
            let e = self.seen.by.entry(id).or_default();
            for q in 0..n { if w.acts(q) { e.0.insert(cast[q]); } }
            e.1 += 1;
        }
        if let Some(f) = self.follow { if cast[..n].contains(&f) { let t = self.tell(w, &pick, &cast); self.book.push(format!("{now}\t{t}{}", if whole { "" } else { "  -- somebody walked off" })); } }
        for q in 0..n {
            let i = cast[q];
            let me = i as usize;
            let h = (before[q] - self.p[me].hours).max(0.05);
            if w.acts(q) || q == lead {
                let g = if whole { plan[q].as_ref().map_or(0.0, |b| b.good) } else if i == left { 0.0 } else { -0.5 };
                // what is only hoped for is no good yet
                let real = g - if g > 0.0 { plan[q].as_ref().map_or(0.0, |b| b.hope) } else { 0.0 };
                let pace = self.p[me].pace;
                self.p[me].hour = real / h;
                // they were told what it is about: the more it did for them, the likelier they keep it in mind
                let k = match self.p[me].knows(id) { Some(k) => Some(k), None => if g > 0.0 && Luck(self.l.next()).chance((2.0 * PICK_UP * n as f32).min(1.0)) { Some(self.p[me].keep(id, g / h, now)) } else { None } };
                if let Some(k) = k {
                    let x = &mut self.p[me].known[k];
                    x.val += LEARN * (g / h - x.val);
                    // what one would have done instead would have brought something, too
                    x.more += (real - if q == lead { other } else { pace } * h).max(0.0);
                    x.n += 1;
                    x.last = now;
                    x.res[q] *= 1.0 - LEARN * 0.2;
                    if whole { for r in 0..n { x.with[r] = cast[r]; } }
                }
                if whole { self.credit_things(i, q, w, &pick, g - pace * h); }
            }
            // whom they were with
            for r in 0..n {
                if r == q || (!w.acts(r) && !w.acts(q)) { continue; }
                let o = cast[r];
                let tr = self.trust(i, o);
                let bits = self.signs(i, o);
                let t = self.p[me].tie_mut(o, now, tr);
                if w.acts(q) { t.way = id; t.place = q as u8; t.did = i != left; t.at = now; }
                if w.acts(r) && got[q] || o == left {
                    let y = if o == left { 0.0 } else { 1.0 };
                    t.trust += LEARN * (y - t.trust);
                    if o == left { t.like = (t.like - GRUDGE).max(-1.0); } else { t.like = (t.like + 0.1).min(1.0); }
                    let like = self.p[me].bits;
                    let mut l = Luck(self.l.next());
                    mind::learn(&mut self.p[me].ideas, bits, like, 2.0 * y - 1.0, &mut l);
                    self.p[me].bits = bits & !(1 << 63);
                }
            }
        }
        if left != NOBODY { let m = self.p[left as usize].minds; let q = (0..n).find(|&q| cast[q] == left).unwrap(); self.follow_up(left, &cast[..n], -m * DISLIKED * GRUDGE, Some((id, q as u8, false))); }
        // what was done to those who did nothing themselves comes back to what they did last
        for q in 0..n {
            if w.acts(q) || good[q] == 0.0 { continue; }
            self.follow_up(cast[q], &cast[..n], good[q], None);
            // it happened to them because they bear something
            let k = w.who[q].holds;
            if k != NONE && self.law.thing(k).mark { let x = self.p[cast[q] as usize].worth_mut(k); x.w += LEARN * (good[q] - x.w); }
        }
        for q in 0..n { self.eat(cast[q]); }
        // others see it
        let c = &self.camps[self.p[cast[0] as usize].camp];
        if whole && n > 0 && !c.is_empty() {
            for _ in 0..2 {
                let mut l = Luck(self.l.next());
                let c = &self.camps[self.p[cast[0] as usize].camp];
                if c.is_empty() { break; }
                let o = c[l.below(c.len())];
                if cast[..n].contains(&o) || self.p[o as usize].knows(id).is_some() { continue; }
                let q = l.below(n);
                if !w.acts(q) { continue; }
                let g = plan[q].as_ref().map_or(0.0, |b| b.good / b.hours.max(0.05));
                if g > self.p[o as usize].pace && l.chance(PICK_UP * SHOWN.powi(w.steps.len() as i32 - 1)) { self.p[o as usize].keep(id, g * SEEN, now); }
            }
        }
    }

    /// Nature's answer to one deed. False: it could not be done.
    fn deed(&mut self, s: &Step, k: Kind, a: usize, cast: &Cast, w: &Way, good: &mut [f32; PLACES]) -> bool {
        let i = cast[a];
        let n = s.n as f32;
        let c = self.p[i as usize].camp;
        let own = [1.0, 0.0, 0.0, 0.0, 0.0];
        let hands: Vec<u32> = (0..w.who.len()).filter(|q| s.by >> q & 1 == 1).map(|q| cast[q]).collect();
        let to = cast[s.to as usize];
        match s.deed {
            Deed::Get => {
                let r = self.rate(i, k, s.with);
                if r <= 0.0 || (hands.len() as u8) < self.law.thing(k).hands { return false; }
                let h = n / r / hands.len() as f32;
                for &j in &hands { self.p[j as usize].hours -= h; self.p[j as usize].practise(self.law.seed, j, k, h); *self.seen.hours.entry((j, k)).or_default() += h; }
                self.land[c][k as usize] *= (-n / self.law.room).exp();
                self.p[i as usize].put(&self.law, k, n, own);
                self.p[i as usize].got(k, h * hands.len() as f32 / n, self.now);
                if s.with != NONE { self.wear(i, s.with, h); }
            }
            Deed::Work => {
                if self.p[i as usize].has(k) + 1e-3 < n || (s.with != NONE && self.p[i as usize].has(s.with) < 0.3) { return false; }
                let Some(m) = self.law.work(k, s.with) else { self.p[i as usize].hours -= 0.3; return false };
                if m.uses_with && self.p[i as usize].has(s.with) + 1e-3 < n { return false; }
                let h = m.hours * n / self.p[i as usize].hand(self.law.seed, i, m.kind) / hands.len() as f32;
                for &j in &hands { self.p[j as usize].hours -= h; self.p[j as usize].practise(self.law.seed, j, m.kind, h); *self.seen.hours.entry((j, m.kind)).or_default() += h; }
                self.p[i as usize].drop(&self.law, k, n);
                if m.uses_with { self.p[i as usize].drop(&self.law, s.with, n); } else if s.with != NONE { self.wear(i, s.with, h); }
                self.p[i as usize].put(&self.law, m.kind, m.n * n, own);
                // what it is made of had to be got, too
                let part = |p: &Person, k: Kind| p.worth.iter().find(|w| w.k == k && self.now - w.at <= 4).map(|w| w.cost);
                let p = &self.p[i as usize];
                let c = part(p, k).and_then(|a| if m.uses_with { part(p, s.with).map(|b| a + b) } else { Some(a) });
                if let Some(c) = c { self.p[i as usize].got(m.kind, (h * hands.len() as f32 / n + c) / m.n, self.now); }
            }
            Deed::Lay => {
                let Some((g, x, d)) = self.law.thing(k).grows else { return false };
                let (m, _) = self.p[i as usize].drop(&self.law, k, n);
                self.p[i as usize].hours -= 0.1 * n;
                // ground is not endless
                let full: f32 = self.lies[c].iter().filter(|x| x.ripe > self.now).map(|x| x.n).sum();
                let y = self.law.year(c, self.now) / (1.0 + full / (self.law.room * 4.0));
                self.lies[c].push(Lies { k: g, n: m * x * y, by: i, ripe: self.now + d as i32 });
            }
            Deed::Pick => {
                let mut want = n;
                let mut whose = vec![];
                // one's own first, then whatever lies there; those who laid it notice
                for own in [true, false] { for x in self.lies[c].iter_mut().filter(|x| x.k == k && (x.by == i) == own && x.ripe <= self.now) { let m = want.min(x.n); x.n -= m; want -= m; if m > 0.0 && !own { whose.push((x.by, m)); } if want <= 0.0 { break; } } }
                for (o, m) in whose {
                    if !self.p[o as usize].alive || self.p[o as usize].camp != c { continue; }
                    let g = self.p[o as usize].trade(&self.law, k, m, true, self.now);
                    if g > self.close(o, i) * self.p[i as usize].body(&self.law, k, m, false) { self.angry(o, i); }
                    self.follow_up(o, &[i], -g, None);
                }
                self.p[i as usize].hours -= 0.05 * n;
                self.p[i as usize].put(&self.law, k, n - want, own);
            }
            Deed::Give => {
                if self.p[i as usize].has(k) + 1e-3 < if self.law.thing(k).eaten { n } else { 0.3 } { return false; }
                let g = self.p[to as usize].trade(&self.law, k, n, false, self.now);
                self.p[i as usize].hours -= 0.03;
                self.hand(i, to, k, n, false);
                good[s.to as usize] += g;
            }
            Deed::Take => {
                self.p[i as usize].hours -= 0.3;
                let mut l = Luck(self.l.next());
                let win = self.arm(i) / (self.arm(i) + self.arm(to));
                if self.p[to as usize].has(k) >= 0.02 && l.chance(self.risk(i, to)) { self.p[i as usize].hurt += PAIN; }
                if self.p[to as usize].has(k) < 0.02 || !l.chance(win) { return false; }
                let m = n.min(self.p[to as usize].has(k));
                self.seen.took.push((i, to, k, m));
                let g = self.p[to as usize].trade(&self.law, k, n, true, self.now);
                self.hand(to, i, k, n, true);
                good[s.to as usize] -= g;
                self.angry(to, i);
            }
            Deed::Strike => {
                for &j in &hands { self.p[j as usize].hours -= 0.1; }
                self.p[to as usize].hurt += PAIN;
                good[s.to as usize] -= PAIN;
                self.angry(to, i);
                let r = self.risk(i, to) / hands.len() as f32;
                let mut l = Luck(self.l.next());
                if l.chance(r) { self.p[i as usize].hurt += PAIN; }
                // that was that
                let t = self.trust(i, to);
                let x = self.p[i as usize].tie_mut(to, self.now, t);
                x.like = (x.like + GRUDGE).min(0.0);
            }
            Deed::Mark => { self.p[i as usize].hours -= 0.03; good[s.to as usize] += self.p[to as usize].value(&self.law, k, 1.0, false); if !self.p[to as usize].bears(k) || self.p[to as usize].has(k) < 0.9 { self.p[to as usize].put(&self.law, k, 1.0, own); } }
            Deed::Unmark => { self.p[i as usize].hours -= 0.03; good[s.to as usize] -= self.p[to as usize].value(&self.law, k, 1.0, false); self.p[to as usize].drop(&self.law, k, 1.0); }
            Deed::Show => {
                let Some((v, val)) = self.lore(i, Some(to)) else { return false };
                self.p[i as usize].hours -= 0.3 * n;
                self.p[to as usize].hours -= 0.3 * n;
                let mut l = Luck(self.l.next());
                for _ in 0..s.n { if l.chance(self.easy(v)) { let x = self.p[to as usize].keep(v, val, self.now); self.p[to as usize].known[x].told = val.max(1e-3); } }
                good[s.to as usize] += self.lore_worth(to, v, val);
            }
            Deed::Write => {
                let v = if s.with == NONE { match self.lore(i, None) { Some(x) => x.0, None => return false } } else { match self.law.thing(s.with).writ { Some(v) if self.p[i as usize].bears(s.with) => v, _ => return false } };
                if self.p[i as usize].has(k) + 1e-3 < 1.0 || self.law.thing(k).writ.is_some() || self.law.thing(k).mark { return false; }
                self.p[i as usize].hours -= 1.0;
                self.p[i as usize].drop(&self.law, k, 1.0);
                let x = self.law.writ(k, v);
                self.p[i as usize].put(&self.law, x, 1.0, own);
            }
            Deed::Read => {
                let Some(v) = self.law.thing(k).writ else { return false };
                if !self.p[i as usize].bears(k) { return false; }
                self.p[i as usize].hours -= 0.1 * self.ways.all[v as usize].steps.len() as f32;
                let mut l = Luck(self.l.next());
                if l.chance(SHOWN) { let p = self.p[i as usize].pace; let x = self.p[i as usize].keep(v, p, self.now); self.p[i as usize].known[x].told = (HOURS * p * (1.0 - LATER)).max(1e-3); }
            }
            Deed::Go => {
                let there = if to == i { let mut l = Luck(self.l.next()); let e: Vec<usize> = (0..self.camps.len()).filter(|&c| self.camps[c].is_empty()).collect(); if e.is_empty() { return false; } e[l.below(e.len())] } else { self.p[to as usize].camp };
                if there == c { return false; }
                self.p[i as usize].hours -= WALK;
                self.camps[c].retain(|&j| j != i);
                self.camps[there].push(i);
                self.p[i as usize].camp = there;
                self.p[i as usize].since = self.now;
            }
        }
        true
    }
    fn wear(&mut self, i: u32, k: Kind, hours: f32) { let q = 1.0 - self.law.thing(k).keep; self.p[i as usize].drop(&self.law, k, (0.1 * q * hours).min(0.2)); }
    fn hand(&mut self, i: u32, to: u32, k: Kind, n: f32, taken: bool) {
        let (m, _) = self.p[i as usize].drop(&self.law, k, n);
        let o = if taken { 4 } else if self.p[i as usize].camp == self.p[to as usize].camp { 1 } else if self.kin(i, to) { 2 } else { 3 };
        let mut from = [0.0; FROM];
        from[o] = 1.0;
        if m > 0.0 { self.p[to as usize].put(&self.law, k, m, from); }
    }
    fn angry(&mut self, i: u32, at: u32) { let t = self.trust(i, at); let x = self.p[i as usize].tie_mut(at, self.now, t); x.like = (x.like - GRUDGE).max(-1.0); }

    /// What others do to somebody is put down to what that person last did, or did not do, with one of them.
    fn follow_up(&mut self, i: u32, who: &[u32], good: f32, at: Option<(WayId, u8, bool)>) {
        let now = self.now;
        let last = at.or_else(|| self.p[i as usize].ties.iter().filter(|t| who.contains(&t.who) && t.who != i && now - t.at <= 4).max_by_key(|t| t.at).map(|t| (t.way, t.place, t.did)));
        let Some((w, q, did)) = last else { return };
        let mut l = Luck(self.l.next());
        let c = &self.camps[self.p[i as usize].camp];
        let mut v = vec![(i, 1.0)];
        for _ in 0..3 { let o = c[l.below(c.len())]; if o != i { v.push((o, SEEN)); } }
        for (o, f) in v {
            let g = good * if o == i { 1.0 } else { self.p[o as usize].minds.max(0.3) };
            let p = &mut self.p[o as usize];
            if let Some(k) = p.knows(w) { let x = &mut p.known[k]; let r = if did { &mut x.res[q as usize] } else { &mut x.not[q as usize] }; *r += LEARN * f * (g - *r); }
        }
    }
    /// Whatever it took gets its share of the worth.
    fn credit_things(&mut self, i: u32, q: usize, w: &Way, pick: &Pick, more: f32) {
        let mut use_ = |k: Kind, n: f32, gone: bool| {
            if k >= ANY { return; }
            let was = self.p[i as usize].value(&self.law, k, n, true);
            let x = self.p[i as usize].worth_mut(k);
            if gone { x.w += LEARN * (((more + was) / n).max(0.0) - x.w); x.now_used += n; } else { x.earn += more.max(0.0); x.now_used = 1.0; }
        };
        for (j, s) in w.steps.iter().enumerate() {
            if s.by.trailing_zeros() as usize != q { continue; }
            // only what they had before, not what the scene itself brought them
            let mine = |k: Kind| !w.steps[..j].iter().enumerate().any(|(x, t)| (t.to as usize == q && t.deed == Deed::Give && pick[x] == k) || (t.by >> q & 1 == 1 && (matches!(t.deed, Deed::Get | Deed::Pick) && pick[x] == k || t.deed == Deed::Work)));
            match s.deed {
                Deed::Work | Deed::Give | Deed::Lay | Deed::Write => { if mine(pick[j]) { use_(pick[j], s.n as f32, true); } if s.with != NONE { use_(s.with, 1.0, false); } }
                Deed::Get => if s.with != NONE { use_(s.with, 1.0, false); },
                _ => {}
            }
        }
        if w.who[q].holds != NONE { use_(w.who[q].holds, 1.0, false); }
    }

    /// Takes one thing in their hands, or two, and sees what comes of it. What they did becomes a way.
    fn fiddle(&mut self, i: u32, seen: &[Kind], l: &mut Luck) -> Option<Way> {
        let things: Vec<Kind> = seen.iter().copied().filter(|&k| !self.law.thing(k).mark).collect();
        if things.is_empty() { return None; }
        let a = things[l.below(things.len())];
        let b = if l.chance(0.3) { NONE } else { things[l.below(things.len())] };
        self.p[i as usize].hours -= 0.3;
        self.law.work(a, b)?;
        let me = &self.p[i as usize];
        let one = |deed, what, with| Step { by: 1, deed, what, with, to: 0, n: 1, once: false };
        let mut steps = vec![];
        for k in [a, b] {
            if k == NONE { continue; }
            if (k as usize) < self.law.raw { steps.push(one(Deed::Get, k, NONE)); continue; }
            // something made: the way they make it themselves, if they know one
            let how = me.known.iter().map(|x| &self.ways.all[x.way as usize]).find(|w| w.who.len() == 1 && w.steps.last().map_or(false, |s| s.deed == Deed::Work && matches!(self.law.works.get(&(s.what, s.with)), Some(Some(m)) if m.kind == k)));
            if let Some(w) = how { steps.extend(w.steps.iter().copied()); }
        }
        steps.push(one(Deed::Work, a, b));
        Some(Way { unless: NONE, who: vec![Who { near: Near::Anyone, holds: NONE, lacks: NONE }], steps })
    }
    /// Out of curiosity: they try things, or one of the four changes to something they know, tried once.
    fn wonder(&mut self, i: u32) {
        let mut l = Luck(self.l.next());
        let me = &self.p[i as usize];
        if me.known.is_empty() { return; }
        let a = self.ways.all[me.known[l.below(me.known.len())].way as usize].clone();
        // what they hold, and what lies around
        let mut seen: Vec<Kind> = me.hold.iter().map(|h| h.k).chain((0..self.law.raw).filter(|&k| self.law.rate[me.camp][k] > 0.0).map(|k| k as Kind)).collect();
        if !self.law.marks.is_empty() && l.chance(0.3) { seen = vec![self.law.marks.start + l.below(self.law.marks.len()) as Kind]; }
        let mut w = match l.below(5) {
            4 => match self.fiddle(i, &seen, &mut l) { Some(w) => w, None => return },
            0 => change::slip(&a, &seen, &mut l),
            1 => if self.can.join { let b = self.ways.all[me.known[l.below(me.known.len())].way as usize].clone(); change::join(&a, &b, &mut l) } else { return },
            2 => change::split(&a, &self.law, &mut l),
            _ => change::whom(&a, &seen, &mut l),
        };
        if !self.can.widen && !w.steps.iter().any(|s| s.deed == Deed::Go) { for q in w.who.iter_mut().skip(1) { if q.near == Near::Anyone { q.near = Near::Camp; } } }
        w.plain();
        if !self.can.take && w.steps.iter().any(|s| s.deed == Deed::Take) { return; }
        if !w.fine() || w == a { return; }
        let id = self.ways.id(w.clone());
        self.known_end(id);
        if self.p[i as usize].knows(id).is_some() { return; }
        // nature is asked what comes of a work nobody ever did only when somebody does it
        for s in &w.steps { if s.deed == Deed::Work && s.what < ANY && self.p[i as usize].has(s.what) > 0.0 { self.law.work(s.what, s.with); } }
        self.same[id as usize] = self.end(&w);
        let k = Known { way: id, res: [0.0; PLACES], not: [0.0; PLACES], val: 0.0, more: 0.0, told: 0.0, yes: 1.0, n: 0, last: self.now, with: [NOBODY; PLACES] };
        for _ in 0..2 {
            let Some(cast) = self.gather(i, 0, &w, &k, &[], &mut l) else { continue };
            let Some(pick) = self.settle(&w, &cast) else { continue };
            let Some(b) = self.bring(&w, &pick, &cast, 0, 0) else { continue };
            if b.hours > self.p[i as usize].hours || !self.fits(i, &w.who[0], i, true) { continue; }
            let pace = self.p[i as usize].pace;
            if self.play(id, &w, 0, cast, pick, pace) {
                if b.good > 0.0 { let v = b.good / b.hours.max(0.05); let now = self.now; self.p[i as usize].keep(id, v, now); }
                return;
            }
        }
    }

    pub fn season(&mut self) {
        for c in 0..self.good_year.len() { self.good_year[c] = self.law.year(c, self.now); }
        self.seen.ate.clear();
        self.seen.took.clear();
        let mut order: Vec<u32> = self.camps.iter().flatten().copied().collect();
        order.sort_unstable();
        let mut l = Luck(self.l.next());
        l.mixup(&mut order);
        for &i in &order { self.p[i as usize].hours = HOURS; self.eat(i); }
        if self.can.change { for &i in &order { if l.chance(CURIOUS * self.p[i as usize].curious) { self.wonder(i); } } }
        let mut on = order.clone();
        while !on.is_empty() { on.retain(|&i| self.p[i as usize].hours > 0.1 && self.act(i)); }
        // what an hour is worth to somebody is what the last one brought, or the rest they preferred to it
        for &i in &order {
            let (rest, p) = (self.tired(i), &mut self.p[i as usize]);
            let x = if p.hours > 0.5 { rest } else { p.hour.max(rest) };
            p.pace = (p.pace + LEARN * (x - p.pace)).clamp(0.01, NEEDS[0]);
        }
        for &i in &order { self.body(i, &mut l); }
        for c in 0..self.camps.len() {
            for x in self.land[c].iter_mut() { *x += (1.0 - *x) * 0.4; }
            let (law, now) = (&self.law, self.now);
            for x in self.lies[c].iter_mut() { if x.ripe < now { let t = law.thing(x.k); x.n *= t.keep * if t.eaten { 0.8 } else { 1.0 }; } }
            self.lies[c].retain(|x| x.n > 0.05);
        }
        self.now += 1;
    }

    /// A body does not wait for the end of a season: people eat when there is something, unless keeping it is worth more to them.
    fn eat(&mut self, i: u32) {
        let p = &mut self.p[i as usize];
        let mut j = 0;
        while j < p.hold.len() {
            let h = p.hold[j];
            let t = self.law.thing(h.k);
            j += 1;
            if t.need == NO_NEED || !t.eaten { continue; }
            let d = t.need as usize;
            let was = p.inside[d].iter().sum::<f32>();
            let (wish, count) = p.want.iter().find(|x| x.0 == h.k).map_or((0.0, 0.0), |x| (x.1, x.2));
            let (led, used) = p.worth.iter().find(|x| x.k == h.k).map_or((0.0, 0.0), |x| (x.w.min(NEEDS[0]), x.used / (1.0 - t.keep * LATER)));
            // bite by bite: the fuller one is, the less one more does; and the fewer are left, the more each is worth keeping
            let mut m = 0.0;
            while m < h.n && was + m * t.good < FULL {
                let left = h.n - m;
                let keep = (led * ((used + 1.0) / (left + 1.0)).min(1.0) + if left <= count { wish } else { 0.0 }) * t.keep * LATER;
                if keep > NEEDS[d] * t.good / (1.0 + was + m * t.good) { break; }
                m += 0.25f32.min(left).min(((FULL - was) / t.good - m).max(1e-3));
            }
            if m <= 0.0 { continue; }
            for f in 0..FROM { p.inside[d][f] += m * t.good * h.from[f]; }
            self.seen.ate.push((i, h.k, m, h.from));
            let m = m.min(h.n);
            if h.n - m < 0.02 { j -= 1; p.hold.swap_remove(j); } else { p.hold[j - 1].n -= m; }
        }
    }
    /// The end of a season: the body feels what it had, things wear, some are born and some die.
    fn body(&mut self, i: u32, l: &mut Luck) {
        let me = i as usize;
        self.eat(i);
        let mut felt = -self.p[me].hurt;
        self.p[me].hurt = 0.0;
        let mut got = [0.0f32; NEEDS.len()];
        let mut from = std::mem::take(&mut self.p[me].inside);
        for d in 0..NEEDS.len() { got[d] = from[d].iter().sum(); }
        let mut j = 0;
        while j < self.p[me].hold.len() {
            let h = self.p[me].hold[j];
            let t = *self.law.thing(h.k);
            let mut n = h.n;
            if t.need != NO_NEED && !t.eaten {
                let d = t.need as usize;
                got[d] += n * t.good;
                self.seen.ate.push((i, h.k, n, h.from));
                for f in 0..FROM { from[d][f] += n * t.good * h.from[f]; }
            }
            n *= t.keep;
            if n < if t.mark { 0.3 } else { 0.02 } { self.p[me].hold.swap_remove(j); } else { self.p[me].hold[j].n = n; j += 1; }
        }
        self.p[me].level = [0.0; NEEDS.len()];
        for h in &self.p[me].hold.clone() { let t = self.law.thing(h.k); if t.need != NO_NEED { self.p[me].level[t.need as usize] += t.good * h.n; } }
        for d in 0..NEEDS.len() {
            let f = NEEDS[d] * (1.0 + got[d]).ln();
            felt += f;
            let w = &mut self.p[me].wish[d];
            *w += LEARN * 0.5 * (NEEDS[d] / (1.0 + got[d]) - *w);
            if got[d] > 0.0 { for x in 0..FROM { self.seen.used[x] += (f * from[d][x] / got[d]) as f64; } }
        }
        let p = &mut self.p[me];
        p.felt = if self.now == p.born { felt } else { p.felt + LEARN * (felt - p.felt) };
        for t in &mut p.ties { t.like *= 0.97; }
        for k in &mut p.known { k.more *= LATER; k.yes += 0.02 * (1.0 - k.yes); }
        let (came, told) = p.known.iter().filter(|k| k.told > 0.0).fold((0.0, 0.0), |x, k| (x.0 + k.more * (1.0 - LATER), x.1 + k.told));
        if told > 0.0 { p.faith += LEARN * LEARN * ((came / told).min(1.0) - p.faith); }
        for w in &mut p.worth {
            w.used += LEARN * (w.now_used - w.used);
            if w.earn > 0.0 || w.now_used > 0.0 && w.earn != 0.0 { let long = 1.0 / (1.0 - self.law.things[w.k as usize].keep * LATER); w.w += LEARN * (w.earn * long - w.w); } else if self.law.things[w.k as usize].mark { w.w *= 1.0 - LEARN * 0.1; }
            w.now_used = 0.0; w.earn = 0.0;
        }
        let h = (got[0] >= 0.6) as usize;
        self.seen.lives[h] += 1.0;
        if let Some(x) = self.seen.spent.remove(&i) { for d in 0..14 { self.seen.days[h][d] += x[d]; } }
        // births and deaths
        let hungry = (1.0 - got[0]).max(0.0);
        let age = (self.now - p.born) as f32;
        let old = ((age - OLD) / 40.0).max(0.0);
        let (starve, other) = (STARVE * hungry * hungry, DEATH * (1.0 + old * old * 10.0));
        let c = p.camp;
        if l.chance(starve + other) {
            self.seen.deaths += 1;
            if starve > other { self.seen.starved += 1; }
            self.die(i);
            return;
        }
        if age < OLD && l.chance(BIRTH * (got[0] - 1.0).clamp(0.0, 1.0)) { self.seen.births += 1; self.child(i, c, l); }
    }
    fn die(&mut self, i: u32) {
        let c = self.p[i as usize].camp;
        self.camps[c].retain(|&j| j != i);
        // what they held lies there; nobody is given it
        let h = std::mem::take(&mut self.p[i as usize].hold);
        for x in h { if !self.law.thing(x.k).mark { self.lies[c].push(Lies { k: x.k, n: x.n, by: i, ripe: self.now }); } }
        let p = &mut self.p[i as usize];
        p.alive = false;
        p.known = vec![]; p.worth = vec![]; p.ties = vec![]; p.ideas = vec![]; p.skill = vec![];
    }
    /// A child grows up among those of the camp and learns most from its mother.
    fn child(&mut self, m: u32, c: usize, l: &mut Luck) {
        let id = self.add(c, m);
        let (minds, curious, ideas, pace, felt, wish, faith) = { let p = &self.p[m as usize]; (p.minds, p.curious, p.ideas.clone(), p.pace, p.felt, p.wish, p.faith) };
        // it sees every day what is done around it, most of all by its mother; the longer a way, the harder
        for x in 0..2 * GROW {
            let o = if x % 2 == 0 { m } else { self.camps[c][l.below(self.camps[c].len())] };
            let n = self.p[o as usize].known.len();
            if o == id || n == 0 { continue; }
            for j in 0..n {
                let k = self.p[o as usize].known[j].clone();
                // what is not done any more is only talked about
                let seen = if k.n > 0 && self.now - k.last <= GROW as i32 { 1.0 } else { PICK_UP };
                if self.p[id as usize].knows(k.way).is_some() || !l.chance(self.easy(k.way) * seen) { continue; }
                let y = self.p[id as usize].keep(k.way, k.val, self.now);
                self.p[id as usize].known[y].res = k.res;
                self.p[id as usize].known[y].not = k.not;
            }
        }
        let worth = self.p[m as usize].worth.clone();
        let p = &mut self.p[id as usize];
        p.minds = (minds + DIFFERENT * l.bell()).clamp(0.0, 2.0);
        p.curious = (curious + DIFFERENT * l.bell()).clamp(0.05, 3.0);
        p.wish = wish; p.faith = faith; p.ideas = ideas; p.pace = pace; p.felt = felt; p.worth = worth;
    }

    pub fn name(&self, k: Kind) -> String {
        match k { NONE => "-".into(), ANY => "whatever".into(), _ => { let t = self.law.thing(k); if t.mark { format!("«{k}»") } else if let Some(w) = t.writ { format!("writing{w}") } else { format!("t{k}{}", if t.need != NO_NEED { format!("(n{} {:.1})", t.need, t.good) } else { String::new() }) } } }
    }
    pub fn tell(&self, w: &Way, pick: &[Kind], cast: &[u32]) -> String {
        let who = |q: usize| if cast.len() > q && cast[q] != NOBODY { format!("#{}/{}", cast[q], self.p[cast[q] as usize].camp) } else { ["A", "B", "C", "D"][q].to_string() };
        let mut s = String::new();
        if w.unless != NONE { s += &format!("[if nobody here is {}] ", self.name(w.unless)); }
        for (q, x) in w.who.iter().enumerate() { if q > 0 || x.holds != NONE || x.lacks != NONE { s += &format!("{}:{}{}{} ", who(q), if q == 0 { "".into() } else { format!("{:?}", x.near) }, if x.holds != NONE { format!("+{}", self.name(x.holds)) } else { "".into() }, if x.lacks != NONE { format!("!{}", self.name(x.lacks)) } else { "".into() }); } }
        for (j, t) in w.steps.iter().enumerate() {
            let k = pick.get(j).copied().filter(|x| *x != NONE).unwrap_or(t.what);
            let by: Vec<String> = (0..w.who.len()).filter(|q| t.by >> q & 1 == 1).map(who).collect();
            s += &format!("| {} {}{:?} {}x{}{}{} ", by.join("+"), if t.once { "=" } else { "" }, t.deed, t.n, self.name(k), if t.with != NONE { format!(" with {}", self.name(t.with)) } else { "".into() }, if matches!(t.deed, Deed::Give | Deed::Take | Deed::Strike | Deed::Mark | Deed::Unmark | Deed::Show | Deed::Go) { format!(" > {}", who(t.to as usize)) } else { "".into() });
        }
        s
    }
}
