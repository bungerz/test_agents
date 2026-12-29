//! What a deed leads to, and how much that pulls: always counted back from what one would feel, and only along what this one person has seen or heard (facts.rs). The one rule is: what leads to something that pulls, pulls, and less the longer one waits.
use crate::{deeds::*, facts::*, given::*, world::*};
use earth::{body::*, stuff::*};
use folk::{given::{hurts, lasts, FEAR, HUNGER, NEED, STARVES, TIRED_AT}, place::*};

/// Something put into the ground: where, how much one counts on, how much of it came to me and mine, the month it is ripe and the month it falls.
#[derive(Clone)]
pub struct Hope { pub f: u32, pub much: f32, pub got: f32, /// how much of it stands there, as I last saw it since it is ripe; below nothing if I haven't looked yet
    pub seen: f32, pub ripe: i32, pub ends: i32 }
impl Hope { /// How much of it I think stands there now that it is ripe: what I saw, and as long as I haven't looked, what I count on.
    pub fn stands(&self, trust: f32) -> f32 { if self.seen < 0.0 { self.much * trust } else { self.seen } } }
/// One looks two years ahead at most.
pub const AHEAD: usize = 24;
/// The coming months: what a bit of food more is worth in each, seen from now, as I remember these months; what a body needs; how much of that is in sight. And what an hour of work feels like.
#[derive(Clone)]
pub struct Ahead { pub worth: [f32; AHEAD], pub need: f32, pub used: [f32; AHEAD], pub hour: f32 }
impl Ahead {
    /// What so much food is worth that one has from then on, if so much of it is left after each month: every bit goes where it does most good.
    pub fn fetches(&mut self, much: f32, from: usize, keep: f32, now: Option<&dyn Fn(f32) -> f32>) -> f32 {
        if much <= 1e-4 || from >= AHEAD { return 0.0; } const BITS: usize = 8; let bit = much / BITS as f32; let (mut all, mut eaten) = (0.0, 0.0f32); let mut left = [0.0f32; AHEAD]; let mut k = 1.0; for m in from..AHEAD { left[m] = k; k *= keep; }
        let mut v = [0.0f32; AHEAD]; let of = |m: usize, used: f32| (bit * left[m]).min(self.need - used).max(0.0) * self.worth[m]; for m in from..AHEAD { v[m] = of(m, self.used[m]); } let mut most = f32::NAN; let mut at = AHEAD;
        for _ in 0..BITS { if most.is_nan() { most = v.iter().copied().fold(0.0, |a, b| if b > a { b } else { a }); at = if most > 0.0 { v.iter().position(|x| *x == most).unwrap() } else { AHEAD }; } if let Some(r) = now { let x = r(eaten + bit) - r(eaten); if x > most { all += x; eaten += bit; continue; } } if at == AHEAD { break; } all += most; self.used[at] += bit * left[at]; v[at] = (bit * left[at]).min(self.need - self.used[at]).max(0.0) * self.worth[at]; most = f32::NAN; } all
    }
    /// What a little of the food I have now is worth for later.
    pub fn later(&self, keep: f32) -> f32 { let mut k = 1.0; let mut best = 0.0f32; for m in 0..AHEAD { if self.used[m] < self.need { best = best.max(self.worth[m] * k * (1.0 - self.used[m] / self.need).min(0.5) * 2.0); } k *= keep; } best }
}
/// What stands before somebody's eyes in this turn: the months ahead; what of theirs they'd put into the ground, among what they hold and among all that is here; food for now, and how much of it I hold; for each work the thing in reach with which it goes fastest, and how many times as fast; how much food there is to keep and how much of it is in something; what a thing of each sort is worth to me.
#[derive(Clone)]
pub struct Before { pub a: Ahead, pub seed: [Option<(u32, f32)>; 2], pub have: f32, pub held: f32, pub best: [(Option<u32>, f32); WORKS], pub store: (f32, f32, f32), pub prize: Vec<f32>, pub piece: f32, pub cell: u16 }
impl Before { pub fn worth(&self, sort: u16) -> f32 { self.prize.get(sort as usize).copied().unwrap_or(0.0) } }

impl World {
    /// How much of what I count on in a field comes to me and mine, as it has gone until now. At first one counts on all of it.
    pub fn trust(&self, i: u32) -> f32 { let c = self.p[i as usize].came; (LUCKY + c.1) / (LUCKY + c.0) }
    /// What a bit of food is worth to me now, for each thousand kcal.
    pub fn a_bit(&self, i: u32) -> f32 { let p = &self.p[i as usize]; p.heart[4] * (2.0 * HUNGER * p.hungry + if p.hungry > lasts(p.size) { FEAR * STARVES.1 } else { 0.0 }) / (NEED * self.whole(i)) }
    /// What is left of such food after a month, as I know it, in the open or in something.
    fn stays_in(&self, i: u32, hull: u16, food: u16) -> f32 { let h = &self.p[i as usize].head; let open = h.expects(1.0, &left_in(OPEN, food)); if hull == OPEN { open } else { h.expects(open, &left_in(hull, food)) } }
    fn stays_as_is(&self, i: u32, x: u32) -> f32 { let y = &self.things[x as usize]; let hull = match y.at { At::In(h) => self.things[h as usize].sort, _ => OPEN }; self.stays_in(i, hull, y.sort) }

    /// Looks around before a turn.
    pub fn before(&mut self, i: u32) -> Before {
        self.p[i as usize].head.freshen();
        let cell = self.p[i as usize].cell; let m = self.month_of_year(); let p = &self.p[i as usize]; let fresh = self.fresh(i); let with: f32 = p.knows.iter().filter(|k| { let q = &self.p[k.who as usize]; q.on && q.cell == cell }).map(|k| self.close(i, k.who).max(0.0) * self.whole(k.who)).sum(); let need = NEED * (self.whole(i) + with);
        let bit = self.a_bit(i); let months: [f32; 12] = std::array::from_fn(|m| p.head.in_month(m, bit)); let mut a = Ahead { worth: [0.0; AHEAD], need, used: [0.0; AHEAD], hour: p.heart[5] * 2.0 / TIRED_AT / 30.4 / fresh.powi(2) }; for k in 0..AHEAD { a.worth[k] = months[(m + k) % 12] * WAITS.powf(p.heart[10] * k as f32 / 12.0); }
        // what is in sight: what I hold, as much of what lies here as there is for each, what I count on to grow, what lies elsewhere as I last saw it
        let (trust, now) = (self.trust(i), self.month()); for h in &p.hopes { if h.ripe > now { a.fetches(h.much * trust, (h.ripe - now) as usize, 0.95 * (1.0 - p.lost), None); } }
        let mouths = self.cells[cell as usize].people.iter().filter(|q| self.acts(**q)).count().max(1) as f32; let (mut have, mut held, mut inside, mut kcal) = (0.0, 0.0, 0.0, 0.0f32); for lying in [false, true] { if lying { held = have; } let (part, lost) = if lying { (1.0 / mouths, p.lost) } else { (1.0, p.grabbed) }; for x in self.in_reach(i, !lying, lying) { let f = self.feeds(x) * part; if f <= 0.0 { continue; } have += f; if let At::In(_) = self.things[x as usize].at { inside += f; } kcal = kcal.max(self.things[x as usize].stuff.get(FEEDS)); a.fetches(f, 0, self.stays_as_is(i, x) * (1.0 - lost), None); } }
        let left: Vec<f32> = p.left.iter().filter(|x| x.0 != cell).map(|x| self.remembers(i, x.0)).collect(); for x in left { a.fetches(x, 0, 0.95 * (1.0 - p.lost), None); } let lies = have - held;
        let reach = self.in_reach(i, true, true); let mut best = [(None, 1.0f32); WORKS]; for x in &reach { let y = &self.things[*x as usize]; if y.edge <= 0.5 { continue; } for (w, b) in best.iter_mut().enumerate() { let t = self.times(i, w, y.sort); if t > b.1 { *b = (Some(*x), t); } } }
        let mut b = Before { a, seed: [self.best_seed(i, false), self.best_seed(i, true)], have, held, best, store: (have, inside, kcal), prize: vec![], piece: 0.0, cell }; self.prizes(i, &mut b);
        for x in &reach { let y = &self.things[*x as usize]; if y.kind == 255 && y.edge <= 0.0 && y.holds <= 0.0 { b.piece = b.piece.max(b.worth(y.sort)); } }
        let see: Vec<(usize, f32)> = p.hopes.iter().enumerate().filter(|h| h.1.ripe <= now && apart(self.fields[h.1.f as usize].cell, cell) < 1.5).map(|h| (h.0, self.fields[h.1.f as usize].stands)).collect();
        let later = b.a.later(0.95 * (1.0 - p.grabbed)); let p = &mut self.p[i as usize]; p.later = later; for (k, x) in see { p.hopes[k].seen = x; } p.left.retain(|x| x.0 != cell); if lies > 0.5 { p.left.push((cell, lies, now)); if p.left.len() > 6 { p.left.remove(0); } } b
    }
    /// What each sort of thing I know of is worth to me: for the hours it saves in what I do, for the food that stays in it, or for what it becomes.
    fn prizes(&self, i: u32, b: &mut Before) {
        let h = &self.p[i as usize].head; let turns: Vec<(u16, Fact)> = h.turns.iter().filter_map(|k| { let f = h.get(*k)?; let a = parts(*k).2; (f.out != a).then_some((a, *f)) }).collect(); let mut v = vec![0.0f32; 64 + self.sorts.len()];
        for x in &h.edges { let w = self.saves_with(i, b, x, 1.0); v[x.0 as usize] = v[x.0 as usize].max(w); } for (_, f) in &turns { if f.wait > 0.0 { v[f.out as usize] = v[f.out as usize].max(self.saves_food(i, b, f.out, f.wait)); } }
        for _ in 0..4 { let mut more = false; for (a, f) in &turns { let w = v[f.out as usize]; if w <= 0.0 { continue; } let w = w * f.much * f.n / (f.n + h.doubts) - b.a.hour * f.hours; if w > v[*a as usize] { v[*a as usize] = w; more = true; } } if !more { break; } } b.prize = v;
    }
    /// The hours a thing of that sort would save me in what I do, beside the best I have, until it is blunt. `part`: how much of it is left.
    fn saves(&self, i: u32, b: &Before, sort: u16, part: f32) -> f32 { self.p[i as usize].head.edge(sort).map_or(0.0, |x| self.saves_with(i, b, x, part)) }
    fn saves_with(&self, i: u32, b: &Before, x: &(u16, f32, [f32; WORKS]), part: f32) -> f32 {
        let p = &self.p[i as usize]; let lasts = part * x.1; if lasts <= 0.0 { return 0.0; }
        (0..WORKS).map(|w| { if p.did[w] < 0.01 { return 0.0; } let t = x.2[w]; let had = b.best[w].0.filter(|y| self.things[*y as usize].sort != x.0).map_or(1.0, |_| b.best[w].1); if t <= had { return 0.0; } let month = p.did[w] * had / t; let months = (lasts / month).min(AHEAD as f32); (p.did[w] - month) * months * b.a.hour * WAITS.powf(p.heart[10] * months / 24.0) }).sum()
    }
    /// The food that would stay in so many litres of it and not in the open.
    fn saves_food(&self, i: u32, b: &Before, sort: u16, litres: f32) -> f32 { let (all, inside, kcal) = b.store; let much = (all - inside).min(0.7 * litres * kcal / 1000.0); if much <= 0.1 { return 0.0; } let (open, shut) = (self.stays_in(i, OPEN, ANY), self.stays_in(i, sort, ANY)); if shut <= open { return 0.0; } let fresh = |k: f32| { let mut a = b.a.clone(); a.used = [0.0; AHEAD]; a.fetches(much, 0, k, None) }; (fresh(shut) - fresh(open)).max(0.0) }
    /// What this thing here is worth to me beside what else I have.
    fn thing_is_worth(&self, i: u32, b: &Before, x: u32) -> f32 { let y = &self.things[x as usize]; if y.kind != 255 { return 0.0; } if y.edge > 0.0 { self.saves(i, b, y.sort, y.edge / (y.edge + y.used).max(0.1)) } else if y.holds > 0.0 { self.saves_food(i, b, y.sort, y.holds) } else { b.worth(y.sort) } }

    /// What I count on if I put so much of it into the ground now: how much, and after how many months.
    pub fn would_grow(&self, i: u32, sort: u16, much: f32) -> Option<(f32, usize)> { let m = self.month_of_year(); let h = &self.p[i as usize].head; let k = grown_from(sort, m); let ratio = h.expects(0.0, &k); if ratio <= 0.0 { return None; } let wait = h.get(k[3]).filter(|f| f.much > 0.0).map(|f| f.wait.round() as usize).or_else(|| h.get(k[2]).filter(|f| f.much > 0.0).map(|f| (f.out as usize + 24 - m) % 12)).or_else(|| h.get(k[0]).map(|f| f.wait.round() as usize))?; Some((ratio * much, wait.max(1))) }
    /// How much of it I get into the ground in so many hours, as I know it; if I have never done it, all of it.
    fn gets_in(&self, i: u32, b: &Before, x: &Idea) -> f32 { let y = x.with.unwrap(); let all = self.feeds(y); let sort = self.things[y as usize].sort; self.p[i as usize].head.get(key(FASTER, DIGS as u8, sort, BARE_HAND)).map_or(all, |f| { let t = x.and.map_or(1.0, |e| if Some(e) == b.best[DIGS].0 { b.best[DIGS].1 } else { self.times(i, DIGS, self.things[e as usize].sort) }); (f.much * t * x.hours).min(all) }) }
    fn seed_into(&self, i: u32, b: &Before, x: &Idea) -> f32 { let y = x.with.unwrap(); let sort = self.things[y as usize].sort; let g = self.gets_in(i, b, x); let Some((much, wait)) = self.would_grow(i, sort, g) else { return 0.0 }; let much = much * self.trust(i); let p = &self.p[i as usize]; let keep = self.stays_in(i, OPEN, sort) * (1.0 - p.lost); let brings = p.head.get(key(FASTER, REAPS as u8, sort, BARE_HAND)).map_or(0.0, |f| much / (f.much * b.best[REAPS].1).max(1e-3)); b.a.clone().fetches(much, wait, keep, None) - b.a.hour * brings }
    /// Food in my hand or lying here from now on: against the hunger there is, and for later.
    fn food(&self, i: u32, b: &Before, much: f32, keep: f32) -> f32 { let relief = |f: f32| self.relief(i, b.have + f) - self.relief(i, b.have); b.a.clone().fetches(much, 0, keep, Some(&relief)) }
    fn new_food(&self, i: u32, b: &Before, much: f32, sort: u16) -> f32 { if much <= 1e-4 { return 0.0; } self.food(i, b, much, self.stays_in(i, OPEN, sort) * (1.0 - self.p[i as usize].lost)) }
    /// What it costs me later if this food is gone. (Hunger stays until one has eaten: what stills it now needn't still it later, so eating against hunger costs nothing later.)
    fn gives_up(&self, i: u32, b: &Before, x: u32, much: f32) -> f32 { let who = self.holder(x); if who != i && who != NONE { return 0.0; } let k = self.stays_as_is(i, x) * (1.0 - if who == i { self.p[i as usize].grabbed } else { self.p[i as usize].lost }); much.min(self.feeds(x)) * b.a.later(k) }
    /// What a place pulls for one turn: whether I could eat there of what lies there, and the best I could do there, of going out, bringing in what is ripe, putting something into the ground. The same for where I am and for anywhere else. What lies somewhere and can wait, waits.
    pub fn place_pulls(&self, i: u32, b: &Before, c: u16, hours: f32, seen: Option<(f32, u16, u8)>) -> f32 {
        if hours <= 0.05 { return 0.0; } let tired = self.tiring(i, hours); let mut b = b.clone(); let lie = if c == b.cell { b.have - b.held } else { self.remembers(i, c) }; b.have = b.held + lie; let lies = self.relief(i, b.have) - self.relief(i, b.held);
        let b = &b; let mut best = 0.0f32; if let Some((r, s, w)) = seen { best = best.max(self.new_food(i, b, r * hours, self.wild_sort(s, w)) - tired); }
        for f in cells_near(c, 1).flat_map(|c| self.cells[c as usize].fields.iter().copied()) { let y = &self.fields[f as usize]; let stands = if c == b.cell { y.stands } else { let now = self.month(); self.p[i as usize].hopes.iter().filter(|h| h.f == f && h.ripe <= now).map(|h| h.stands(self.trust(i))).sum() }; if stands > 0.5 { let per = self.brings_in_from(i, f, None, c) / b.best[REAPS].1; let g = (hours / per).min(stands); best = best.max(self.new_food(i, b, g, y.kind as u16) - tired * (g * per / hours).min(1.0)); } }
        if let Some((x, _)) = b.seed[(c == b.cell) as usize] { best = best.max(self.seed_into(i, b, &Idea { verb: PUT, to: To::Ground, with: Some(x), and: b.best[DIGS].0, how: 0, hours, seen: 0.0, out: 1.0 }) - tired); } best + lies
    }
    /// What I would gather there, as far as one can say beforehand: anything large by its kind, small things together.
    fn wild_sort(&self, s: u16, w: u8) -> u16 { let k = &self.cells[s as usize].wild[w as usize]; if k.large { k.kind as u16 } else { ANY } }
    /// How much of what lies there would be for me, as I last saw it.
    fn remembers(&self, i: u32, c: u16) -> f32 { let p = &self.p[i as usize]; p.left.iter().find(|x| x.0 == c).map_or(0.0, |x| x.1 * (0.95 * (1.0 - p.lost)).powi(self.month() - x.2)) }
    /// Of what I have, what I would expect most of if I put it into the ground now.
    pub fn best_seed(&self, i: u32, here: bool) -> Option<(u32, f32)> { self.in_reach(i, true, here).into_iter().filter(|x| self.feeds(*x) > 0.2).filter_map(|x| self.would_grow(i, self.things[x as usize].sort, 1.0).map(|g| (x, g.0))).filter(|x| x.1 > 1.0).max_by(|a, b| a.1.total_cmp(&b.1)) }

    /// What else comes to mind to somebody who knows something: whatever they know that begins with what is here.
    pub fn for_the_sake(&mut self, i: u32, b: &Before, slot: f32, v: &mut Vec<Idea>) {
        let blank = |verb: usize, to: To, with: Option<u32>, hours: f32| Idea { verb, to, with, and: None, how: 0, hours, seen: 0.0, out: 1.0 }; let cell = b.cell; let raw = self.raw_sorts(cell); let reach = self.in_reach(i, true, true); let near: Vec<u32> = cells_near(cell, 1).flat_map(|c| self.cells[c as usize].fields.iter().copied()).collect();
        if let Some((x, _)) = b.seed[1] { v.push(Idea { and: b.best[DIGS].0, ..blank(PUT, To::Ground, Some(x), slot) }); let kind = self.things[x as usize].kind; if let Some(f) = near.iter().copied().filter(|f| { let z = &self.fields[*f as usize]; z.stands <= 0.0 && z.sown < 0.95 * z.ha && (z.sown <= 0.0 || z.kind == kind) }).max_by(|a, b| self.fields[*a as usize].rich.total_cmp(&self.fields[*b as usize].rich)) { v.push(Idea { and: b.best[DIGS].0, ..blank(PUT, To::Field(f), Some(x), slot) }); } }
        if let Some(f) = near.iter().copied().filter(|f| self.fields[*f as usize].stands > 0.5 && (self.how.try_ & 8 == 0 || self.fields[*f as usize].hands.contains(&i))).max_by(|a, b| self.fields[*a as usize].stands.total_cmp(&self.fields[*b as usize].stands)) { let y = &self.fields[f as usize]; let with = b.best[REAPS].0; let all = y.stands * self.brings_in_from(i, f, None, cell) / b.best[REAPS].1; v.push(blank(TAKE, To::Field(f), with, slot.min(all + 0.05))); }
        if let Some(x) = reach.iter().copied().filter(|x| self.feeds(*x) > 0.0).max_by(|a, b| { let f = |x: u32| self.feeds(x) * if self.holder(x) == i { 1.0 } else { 0.5 }; f(*a).total_cmp(&f(*b)) }) { v.push(blank(PUT, To::Mouth, Some(x), 0.1)); }
        for (r, s) in raw.iter().enumerate() { if b.worth(*s) > b.piece { v.push(blank(TAKE, To::Raw(r as u8), None, LOOKS_FOR)); } }
        // what I know becomes something else, and have here
        let h = &self.p[i as usize].head; let turns: Vec<(u8, u16, u16)> = h.turns.iter().filter(|k| h.get(**k).is_some_and(|f| b.worth(f.out) > 0.0)).map(|k| { let k = parts(*k); (k.1, k.2, k.3) }).collect();
        for (what, a, with) in turns { let Some(x) = reach.iter().copied().find(|x| self.things[*x as usize].sort == a) else { continue }; let w = if with == BARE_HAND { None } else { match reach.iter().copied().find(|y| *y != x && self.things[*y as usize].sort == with) { Some(y) => Some(y), None => continue } }; v.push(match what { 0 | 1 => Idea { how: what, ..blank(PRESS, To::Thing(x), w, 0.1) }, 2 => Idea { and: w, ..blank(PUT, To::Fire, Some(x), FIRE) }, _ => match w { Some(w) => blank(PUT, To::Oven(w), Some(x), FIRE), None => continue } }); }
        let hollow = reach.iter().copied().find(|x| self.things[*x as usize].holds > 0.0 && 0.7 * self.things[*x as usize].holds > self.things[*x as usize].inside.iter().map(|k| self.things[*k as usize].kg).sum::<f32>() + 0.2); if let (Some(h), Some(x)) = (hollow, reach.iter().copied().filter(|x| !matches!(self.things[*x as usize].at, At::In(_)) && self.feeds(*x) > 1.0).max_by(|a, b| self.feeds(*a).total_cmp(&self.feeds(*b)))) { v.push(blank(PUT, To::Thing(h), Some(x), 0.1)); }
        let p = &self.p[i as usize]; let mut to: Vec<u16> = p.hopes.iter().filter(|h| h.ripe <= self.month() && h.stands(self.trust(i)) > 0.5).map(|h| self.fields[h.f as usize].cell).chain(p.left.iter().map(|x| x.0)).filter(|c| *c != cell).collect(); to.sort(); to.dedup(); for c in to { let walk = (apart(cell, c) / WALKS).max(0.2); if walk <= slot { let see = |c| self.best_seen(i, c); v.push(Idea { seen: self.place_pulls(i, b, c, slot - walk, see(c)) - self.place_pulls(i, b, cell, slot, see(cell)), ..blank(GO, To::Place(c, NONE), None, walk) }); } }
    }
    /// The best to be had in the wild around there, as I see it from here.
    pub fn best_seen(&self, i: u32, c: u16) -> Option<(f32, u16, u8)> { let able = self.able(i, 0); let mut best: Option<(f32, u16, u8)> = None; for s in near_stretches(c) { let far = (1.0 - 2.0 * roams(s, c) / WALKS / 8.0).max(0.0); if self.sight[s as usize].0 != self.t { continue; } for (w, r) in self.sight[s as usize].1.iter().enumerate() { if *r >= 0.0 { let r = r * far * able * self.wrong(i, s, w); if best.is_none_or(|b| r > b.0) { best = Some((r, s, w as u8)); } } } } best }

    /// How seldom I have seen what comes of this: 1 never, 0 if I know it well.
    pub fn is_new(&self, i: u32, x: &Idea) -> f32 {
        let h = &self.p[i as usize].head; let sort = |x: u32| self.things[x as usize].sort; let with = |x: Option<u32>| x.map_or(BARE_HAND, sort);
        let n = match (x.verb, x.to) { (PRESS, To::Thing(y)) => h.looks(&[key(BECOMES, x.how, sort(y), with(x.with))]), (PUT, To::Fire) => h.looks(&[key(BECOMES, 2, sort(x.with.unwrap()), with(x.and))]), (PUT, To::Oven(o)) => h.looks(&[key(BECOMES, 3, sort(x.with.unwrap()), sort(o))]), (PUT, To::Ground | To::Field(_)) => h.looks(&grown_from(sort(x.with.unwrap()), self.month_of_year())[3..]) + self.traces.iter().filter(|t| t.cell == self.p[i as usize].cell && t.sort == sort(x.with.unwrap()) && t.who.contains(&i)).count() as f32, (PUT, To::Thing(o)) if self.feeds(x.with.unwrap()) > 0.0 => h.looks(&left_in(sort(o), sort(x.with.unwrap()))[1..]),
            (TAKE, To::Raw(r)) => { let Some(s) = self.raw_names.get(&self.p[i as usize].cell).and_then(|v| v.get(r as usize)) else { return 0.0 }; h.tried(*s) } (_, To::Wild(..) | To::Field(_)) => match x.with { Some(w) => { let c = if let To::Field(_) = x.to { REAPS } else { HUNTS }; h.looks(&[key(FASTER, (WORKS + c) as u8, ANY, sort(w))]) } None => return 0.0 }, _ => return 0.0 }; 1.0 / (1.0 + n)
    }
    /// How a deed draws somebody who remembers: what it feels like now, what it leads to as far as they know, and a little for not knowing.
    pub fn draws(&self, i: u32, b: &Before, x: &Idea) -> f32 {
        let p = &self.p[i as usize]; let tired = -self.tiring(i, x.hours); let sort = |x: u32| self.things[x as usize].sort; let with = |x: Option<u32>| x.map_or(BARE_HAND, sort); let free = (1.0 - p.heart[4] * hurts(p.hungry, p.size) - p.heart[7] * p.hurt).max(0.0); let new = if free > 0.0 { self.how.curious * p.heart[3] * free * self.is_new(i, x) } else { 0.0 };
        let becomes = |k: u64, y: u32| -> f32 { let was = self.thing_is_worth(i, b, y); p.head.get(k).map_or(-was, |f| b.worth(f.out) * f.much * f.n / (f.n + p.head.doubts) - was) };
        new + tired + match (x.verb, x.to) {
            (PUT, To::Mouth) => { let y = x.with.unwrap(); let g = self.feeds(y).min(self.belly(i)); let more = (g - p.hungry * NEED * self.whole(i)).max(0.0); self.relief(i, g) - self.gives_up(i, b, y, more) }
            (_, To::Wild(s, w)) => { let t = x.with.map_or(1.0, |e| self.times(i, HUNTS, sort(e))); self.new_food(i, b, x.seen * t * x.hours, self.wild_sort(s, w)) }
            (TAKE, To::Field(f)) => { let y = &self.fields[f as usize]; self.new_food(i, b, (x.hours / self.brings_in(i, f, None) * x.with.map_or(1.0, |e| self.times(i, REAPS, sort(e)))).min(y.stands), y.kind as u16) }
            (_, To::Ground | To::Field(_)) => { let y = x.with.unwrap(); if self.things[y as usize].kind == 255 { -self.thing_is_worth(i, b, y) } else { self.seed_into(i, b, x) - self.gives_up(i, b, y, self.gets_in(i, b, x)) } }
            (_, To::Raw(r)) => (self.raw_names.get(&b.cell).and_then(|v| v.get(r as usize)).map_or(0.0, |s| b.worth(*s)) - b.piece).max(0.0),
            (PUT, To::Fire) => { let y = x.with.unwrap(); if self.feeds(y) > 0.0 { return tired - self.gives_up(i, b, y, f32::MAX); } becomes(key(BECOMES, 2, sort(y), with(x.and)), y) }
            (PUT, To::Oven(o)) => { let y = x.with.unwrap(); if self.feeds(y) > 0.0 { return tired - self.gives_up(i, b, y, f32::MAX); } becomes(key(BECOMES, 3, sort(y), sort(o)), y) }
            (PRESS, To::Thing(y)) => if self.feeds(y) > 0.0 { 0.0 } else { let k = key(BECOMES, x.how, sort(y), with(x.with)); p.head.get(k).map_or(0.0, |f| -self.tiring(i, f.hours)) + becomes(k, y) },
            (PUT, To::Here) => 0.0,
            (PUT, To::Thing(h)) => { let y = x.with.unwrap(); let t = &self.things[h as usize]; let f = self.feeds(y); if f <= 0.0 { return tired; } let room = (0.7 * t.holds - t.inside.iter().map(|k| self.things[*k as usize].kg).sum::<f32>()).max(0.0); let g = f * (room / self.things[y as usize].kg).min(1.0); g * (b.a.later(self.stays_in(i, t.sort, sort(y))) - b.a.later(self.stays_as_is(i, y))) }
            (TAKE, To::Thing(t)) => { let q = self.holder(t); let y = &self.things[t as usize]; let g = self.feeds(t).min(self.room(i) * y.stuff.get(FEEDS) / 1000.0); let mine = if y.kind == 255 { 0.0 } else { self.food(i, b, g, self.stays_as_is(i, t) * (1.0 - p.grabbed)) }; if q == i { 0.0 } else if q == NONE { if y.kind == 255 { 0.0 } else { mine - g * b.a.later(self.stays_as_is(i, t) * (1.0 - p.lost)) / self.cells[b.cell as usize].people.len().max(1) as f32 } } else { let win = if self.how.try_ & 4 != 0 && self.acts(q) { 0.0 } else { self.wins(i, None, q) }; let worth = if y.kind == 255 { self.thing_is_worth(i, b, t) } else { mine }; win * (worth + self.minds(i, q, self.misses(q, g) * x.out)) - 0.5 * p.heart[7] * (1.0 - win) * danger(PULLS) + self.answer(i, q, 0) } }
            (PRESS, To::Person(q)) => self.looks(i, x) - tired + self.answer(i, q, 1),
            (PUT, To::Person(q)) => { let y = x.with.unwrap(); let g = self.given(q, y, x.how); let t = &self.things[y as usize]; let mine = self.holder(y) == i; self.answer(i, q, 2) + self.close(i, q) * self.relief(q, g) * x.out - if t.kind == 255 { if mine { self.thing_is_worth(i, b, y) } else { 0.0 } } else { self.gives_up(i, b, y, g).max(if mine { self.relief(i, b.have) - self.relief(i, b.have - g) } else { 0.0 }) } }
            (_, To::Place(c, _)) => x.seen + p.heart[6] * (self.now.1 - self.alone_from_afar(i, c)),
            _ => self.looks(i, x) - tired }
    }

    // ---- how it went ----
    /// Somebody put something into the ground and counts on it.
    pub fn hopes(&mut self, i: u32, f: u32, much: f32, wait: usize) { let ripe = self.month() + wait as i32; self.count.hoped += much as f64; let p = &mut self.p[i as usize]; match p.hopes.iter_mut().find(|h| h.f == f && h.ripe == ripe) { Some(h) => { h.much += much; } None => p.hopes.push(Hope { f, much, got: 0.0, seen: -1.0, ripe, ends: ripe + 4 }) } }
    /// Somebody brings in a harvest: whoever counted on it sees how much comes to them, or to somebody close.
    pub fn comes_in(&mut self, i: u32, f: u32, hands: &[u32], much: f32) { let now = self.month(); if !hands.contains(&i) && !self.p[i as usize].hopes.iter().any(|h| h.f == f) { self.count.others += much as f64; } for q in 0..self.p.len() as u32 { if !self.p[q as usize].on || !self.p[q as usize].hopes.iter().any(|h| h.f == f && h.ripe <= now + 1) { continue; } let part = if q == i { 1.0 } else { self.close(q, i).max(0.0) }; if let Some(h) = self.p[q as usize].hopes.iter_mut().find(|h| h.f == f && h.ripe <= now + 1) { h.got += part * much; } } }
    /// Food lies there from now on, or somebody takes of it.
    pub fn takes_lying(&mut self, i: u32, cell: u16, much: f32) { let v = self.went.entry(cell).or_default(); match v.iter_mut().find(|x| x.0 == i) { Some(x) => x.1 += much, None => v.push((i, much)) } }
    /// The month is over: what of what lay here did others take, and what came of what I counted on?
    pub fn looks_back(&mut self) {
        let mut lay: Vec<(u16, f32)> = std::mem::take(&mut self.lay).into_iter().collect(); lay.sort_by_key(|x| x.0); for (c, all) in lay { if all < 1.0 { continue; } let went = self.went.remove(&c).unwrap_or_default(); for i in self.cells[c as usize].people.clone() { if !self.acts(i) { continue; } let gone: f32 = went.iter().filter(|x| x.0 != i).map(|x| (1.0 - self.close(i, x.0).max(0.0)) * x.1).sum::<f32>() / all; let p = &mut self.p[i as usize]; p.lost += (gone.min(0.95) - p.lost) / LUCKY; } } self.went.clear();
        for c in 0..self.cells.len() { if self.cells[c].heaps.is_empty() { continue; } let f: f32 = self.cells[c].heaps.iter().map(|x| self.feeds(*x) + self.things[*x as usize].inside.iter().map(|k| self.feeds(*k)).sum::<f32>()).sum(); if f > 0.0 { self.lay.insert(c as u16, f); } }
        for i in 0..self.p.len() { if !self.p[i].on || !self.acts(i as u32) { continue; } let held = self.holds_food(i as u32); let p = &mut self.p[i]; if p.torn > 0.0 || held > 0.1 { p.grabbed += (p.torn / (p.torn + held + NEED * p.size) - p.grabbed) / LUCKY; } p.torn = 0.0; }
        let now = self.month(); let mut got = 0.0; for p in self.p.iter_mut().filter(|p| p.on && !p.hopes.is_empty()) { let (mut n, mut g) = p.came; p.hopes.retain(|h| { if h.ends > now { return true; } n = 0.9 * n + 1.0; g = 0.9 * g + (h.got / h.much.max(1e-3)).min(1.0); got += h.got.min(h.much) as f64; false }); p.came = (n, g); } self.count.got += got;
    }
}
