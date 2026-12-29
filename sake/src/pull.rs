//! What a deed leads to, and how much that pulls: always counted back from what one would feel. The one rule is: what leads to something that pulls, pulls, and less the longer one waits.
//! What becomes of things is put in by hand here, taken straight from nature, for measuring only: it is what people would have to find out by living. What others do is not put in; how much of a harvest comes to me and how much of what lies here others take, each finds out.
use crate::{deeds::*, given::*, world::*};
use earth::{body::*, flow::*, stuff::*};
use folk::{given::{hurts, tires, DAY, NEED, TIRED_AT}, place::*, world::SOWN};

/// Something put into the ground: where, how much one counts on, how much of it came to me and mine, the month it is ripe and the month it falls.
#[derive(Clone)]
pub struct Hope { pub f: u32, pub much: f32, pub got: f32, /// how much of it stands there, as I last saw it
    pub seen: f32, pub ripe: i32, pub ends: i32 }
/// One looks two years ahead: that far a field reaches with its store.
pub const AHEAD: usize = 24;
/// The coming months: what the first bit of food more is worth in each, seen from now; what is needed until it is worth nothing; how much of that is in sight. And what an hour of work feels like.
#[derive(Clone)]
pub struct Ahead { pub worth: [f32; AHEAD], pub need: [f32; AHEAD], pub used: [f32; AHEAD], pub hour: f32 }
impl Ahead {
    /// What so much food is worth that one has from then on until then, if so much of it is left after each month: every bit goes where it does most good.
    pub fn fetches(&mut self, much: f32, from: usize, until: usize, keep: f32, now: Option<&dyn Fn(f32) -> f32>) -> f32 {
        if much <= 1e-4 || from >= AHEAD { return 0.0; } const BITS: usize = 8; let bit = much / BITS as f32; let (mut all, mut eaten) = (0.0, 0.0f32); let mut left = [0.0f32; AHEAD]; let mut k = 1.0; for m in from..until.min(AHEAD) { left[m] = k; k *= keep; }
        for _ in 0..BITS { let mut best = (0.0f32, AHEAD); if let Some(f) = now { best = (f(eaten + bit) - f(eaten), AHEAD); }
            for m in from..until.min(AHEAD) { let b = bit * left[m]; let w = self.worth[m] * (1.0 - (self.used[m] + 0.5 * b) / self.need[m]).max(0.0) * b; if w > best.0 { best = (w, m); } }
            if best.0 <= 0.0 { break; } all += best.0; if best.1 == AHEAD { eaten += bit; } else { self.used[best.1] += bit * left[best.1]; } }
        all
    }
    /// What a little of the food I have now is worth for later.
    pub fn later(&self, keep: f32) -> f32 { let mut k = 1.0; let mut best = 0.0f32; for m in 0..AHEAD { best = best.max(self.worth[m] * (1.0 - self.used[m] / self.need[m]).max(0.0) * k); k *= keep; } best }
}
/// What stands before somebody's eyes in this turn: the months ahead; food for now, and how much of it I hold; the best edge there is (hours for a cubic metre, hours it lasts, how much it adds to an arm) and the hardest thing to press with; what a year from the ground here would be worth, how many cubic metres and other hours it takes, and which plant;
/// what an hour brings here now, and what hunting brings with bare hands, by how much an arm adds; how much food there will be to keep, of what stuff, how much of it is in something already or would fit into something empty, what the best piece is worth that lies here not yet made into anything.
#[derive(Clone)]
pub struct Before { pub a: Ahead, pub have: f32, pub held: f32, pub edge: Option<u32>, pub best: (f32, f32, f32), pub tool: Option<u32>, pub year: Option<(f32, f32, f32)>, pub rate: f32, pub large: Option<(f32, u16, u8)>, pub store: (f32, Stuff, f32), pub piece: f32, pub burns: Option<f32>, pub cell: u16 }
/// What would grow: how much ground, how much seed, how much food, in how many months.
pub struct Grows { pub ha: f32, pub seed: f32, pub much: f32, pub wait: usize }

/// The same stuff and the same heat have the same number.
fn alike(s: &Stuff, heat: f32) -> u64 { [s.x[0], s.x[1], s.x[2], s.x[6], s.x[P], heat].iter().fold(0u64, |h, x| (h ^ x.to_bits() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(23)) }
/// The one there is most of.
fn most(of: &[u32], by: &dyn Fn(u32) -> f32) -> Option<u32> { of.iter().copied().map(|x| (x, by(x))).filter(|x| x.1 > 0.0).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0) }

impl World {
    /// Thousand kcal all hours together bring there in a month.
    fn all_told(&self, s: u16, w: usize, m: usize, h: f32, many: f32, arm: f32) -> f32 { let c = &self.cells[s as usize]; let k = &c.wild[w]; if h <= 0.0 { 0.0 } else { h * if k.large { let had = k.had * c.year; thins(had, hunts(&self.n.kinds[k.kind as usize], had, many, arm), h) } else { k.an_hour(h / c.year, m) } } }
    /// What one more hour brings around here in each month of the year, if as many hours are spent as last month.
    fn brings_here(&mut self, cell: u16) -> [f32; 12] {
        let s0 = stretch_of(cell); let now = self.month(); if let Some(x) = self.brought.get(&s0) { if x.0 == now { return x.1; } } let hours: f32 = near_stretches(s0).filter_map(|s| self.spent.get(&s)).sum();
        let r = std::array::from_fn(|m| { let mut at: Vec<(u16, usize, f32, f32, f32)> = vec![]; for s in near_stretches(s0) { let far = (1.0 - 2.0 * roams(s, s0) / WALKS / 8.0).max(0.0); for w in 0..self.cells[s as usize].wild.len() { if self.cells[s as usize].wild[w].open[m] { at.push((s, w, far, 0.0, 0.0)); } } }
            const BITS: usize = 12; let bit = (hours / BITS as f32).max(7.0); let next = |x: &(u16, usize, f32, f32, f32)| x.2 * (self.all_told(x.0, x.1, m, x.3 + bit, 1.0, 1.0) - self.all_told(x.0, x.1, m, x.3, 1.0, 1.0)) / bit; for x in &mut at { x.4 = next(x); }
            for _ in 0..BITS { let Some(k) = (0..at.len()).max_by(|a, b| at[*a].4.total_cmp(&at[*b].4)) else { return 0.0 }; at[k].3 += bit; at[k].4 = next(&at[k]); } at.iter().map(|x| x.4).fold(0.0, f32::max) });
        self.brought.insert(s0, (now, r)); r
    }
    /// Part of food that is left after a month, in the open or in something, in such a heap.
    fn keeps(&self, cell: u16, hull: &Stuff, food: &Stuff, much: f32) -> f32 { (1.0 - lost(&self.cells[cell as usize].c, hull, food, much)).max(1e-6).powf(1.0 / 12.0) }
    fn keeps_as_is(&self, x: u32) -> f32 { (1.0 - self.things[x as usize].rots).max(1e-6).powf(1.0 / 12.0) }
    /// How much of what I count on in a field comes to me and mine, as it has gone until now. At first one counts on all of it.
    pub fn trust(&self, i: u32) -> f32 { let c = self.p[i as usize].came; (LUCKY + c.1) / (LUCKY + c.0) }
    /// Which stuffs of a place are best for an edge or a hull, as they are or after a fire.
    fn fits(&mut self, cell: u16) -> Vec<u8> {
        if let Some(v) = self.fit.get(&cell) { return v.clone(); } let heat = self.heat_here(cell); let raw = self.raw(cell).clone(); let c = self.cells[cell as usize].c; let food = self.n.kinds[SOWN.start].food; let hull = |s: &Stuff| lost(&c, s, &food, 25.0); let fired: Vec<Stuff> = raw.iter().map(|s| heat.map_or(*s, |h| self.after_fire(s, h))).collect(); let mut v: Vec<u8> = vec![];
        for (of, by) in [(&raw, &digs as &dyn Fn(&Stuff) -> f32), (&fired, &digs), (&raw, &hull), (&fired, &hull)] { if let Some((k, _)) = of.iter().enumerate().map(|(k, s)| (k as u8, by(s))).min_by(|a, b| a.1.total_cmp(&b.1)) { if !v.contains(&k) { v.push(k); } } } self.fit.insert(cell, v.clone()); v
    }
    /// How hot an open fire gets with the best that burns here.
    fn heat_here(&mut self, cell: u16) -> Option<f32> { self.raw(cell).iter().filter(|s| s.get(BURNS) > 3.0).max_by(|a, b| a.get(BURNS).total_cmp(&b.get(BURNS))).map(|f| fire(f, 0.1, None, 20.0)) }
    fn after_fire(&self, s: &Stuff, heat: f32) -> Stuff { let k = alike(s, heat); if let Some(x) = self.fired.borrow().get(&k) { return *x; } let x = self.n.change.become_(s, None, Done { heat, air: true, wet: 0.0, press: 0.0 }); self.fired.borrow_mut().insert(k, x); x }

    /// Looks around before a turn.
    pub fn before(&mut self, i: u32) -> Before {
        let cell = self.p[i as usize].cell; let r = self.brings_here(cell); let burns = self.heat_here(cell); self.fits(cell); let m = self.month_of_year();
        let sorts: Vec<u8> = self.small(stretch_of(cell)).iter().map(|k| k.0).filter(|k| SOWN.contains(&(*k as usize))).collect();
        let p = &self.p[i as usize]; let (fresh, able) = (self.fresh(i), self.able(i, 0).max(0.05)); let with: f32 = p.knows.iter().filter(|k| { let q = &self.p[k.who as usize]; q.on && q.cell == cell }).map(|k| self.close(i, k.who) * self.whole(k.who)).sum(); let need = NEED * (self.whole(i) + with);
        // a month without food in sight: as many hours as hurt least, at what an hour brings then, and the hunger that is left
        let month = |m: usize| { let per = r[m] * able; let day = |f: f32| KEEP + (1.0 - f) * need / per.max(1e-4) / 30.4; let mut best = p.heart[4] * hurts(1.0, p.size); for k in 0..10 { let f = 0.1 * k as f32; if day(f) <= DAY { best = best.min(p.heart[5] * (tires(30.4 * day(f), fresh) - tires(30.4 * KEEP, fresh)) + p.heart[4] * hurts(f, p.size)); } } best };
        let mut a = Ahead { worth: [0.0; AHEAD], need: [need; AHEAD], used: [0.0; AHEAD], hour: p.heart[5] * 2.0 / TIRED_AT / 30.4 / fresh.powi(2) }; let one: [f32; 12] = std::array::from_fn(month); for k in 0..AHEAD { a.worth[k] = if self.how.lacks & 8 != 0 { 0.0 } else { 1.0 } * 2.0 * one[(m + k) % 12] / need * self.how.waits.powf(k as f32 / 12.0); } a.need[0] *= 1.0 - 0.9 * (self.t.rem_euclid(MOMENTS)) as f32 / MOMENTS as f32; let empty = a.clone();
        // what is in sight: what I hold, as much of what lies here as there is for each, what I count on to grow
        let mut large = (0.0f32, None);
        let (trust, now) = (self.trust(i), self.month()); for h in &p.hopes { if h.ripe > now { let f = h.much * trust; a.fetches(f, (h.ripe - now) as usize, AHEAD, 0.95 * (1.0 - p.lost), None); if f > large.0 { large = (f, Some(self.n.kinds[self.fields[h.f as usize].kind as usize].food)); } } }
        let mouths = self.cells[cell as usize].people.iter().filter(|q| self.acts(**q)).count().max(1) as f32; let mut have = 0.0; let mut inside = 0.0; let mut held = 0.0; for lying in [false, true] { if lying { held = have; } let (part, lost) = if lying { (1.0 / mouths, p.lost) } else { (1.0, p.grabbed) }; for x in self.in_reach(i, !lying, lying) { let f = self.feeds(x) * part; if f <= 0.0 { continue; } have += f; if f > large.0 { large = (f, Some(self.things[x as usize].stuff)); }  a.fetches(f, 0, AHEAD, self.keeps_as_is(x) * (1.0 - lost), None); } }
        for x in self.in_reach(i, true, true) { inside += 0.7 * self.things[x as usize].holds * large.1.map_or(0.0, |s| s.get(FEEDS)) / 1000.0; }
        // what lies elsewhere, as I last saw it; and how it lies here now, I remember
        let left: Vec<(u16, f32)> = p.left.iter().filter(|x| x.0 != cell).map(|x| (x.0, self.remembers(i, x.0))).collect(); for x in &left { a.fetches(x.1, 0, AHEAD, 0.95 * (1.0 - p.lost), None); } let (lies, now) = (have - held, self.month());
        // the best edge, and the hardest thing
        let reach = self.in_reach(i, true, true); let of = |x: &u32| &self.things[*x as usize]; let edge = reach.iter().copied().filter(|x| of(x).edge > 0.5).min_by(|a, b| digs(&of(a).stuff).total_cmp(&digs(&of(b).stuff))); let best = edge.map_or((digs(&self.stick), f32::MAX, 1.0), |x| (digs(&of(&x).stuff), of(&x).edge, armed(&of(&x).stuff))); let tool = reach.iter().copied().filter(|x| of(x).kind == 255 && of(x).stuff.get(HARD) > self.stick.get(HARD)).max_by(|a, b| of(a).stuff.get(HARD).total_cmp(&of(b).stuff.get(HARD)));
        // what a year from the ground would be worth here, with the plant that gives most
        let c = &self.cells[cell as usize]; let year = sorts.iter().map(|k| (harvest(&self.n, &c.c, *k as usize, 0.0, c.rest), *k as usize)).max_by(|a, b| a.0.total_cmp(&b.0)).filter(|x| x.0 > 1.0).map(|(per, k)| { let first = (0..12).find(|d| in_time((m + d) % 12, self.ripe(k), self.stays(k))).unwrap_or(0); let wait = first + (self.ripe(k) + 24 - (m + first) % 12) % 12; let ha = 12.0 * need / per / trust.max(0.1); let mut a = empty.clone(); (a.fetches(12.0 * need, wait, AHEAD, 0.95 * (1.0 - p.lost), None), 400.0 * ha / self.able(i, 1).max(0.05), 20.0 * ha / self.able(i, 1).max(0.05)) });
        let beast = { let mut b: Option<(f32, u16, u8)> = None; for s in near_stretches(cell) { let far = (1.0 - 2.0 * roams(s, cell) / WALKS / 8.0).max(0.0); for w in 0..self.cells[s as usize].wild.len() { let k = &self.cells[s as usize].wild[w]; if k.large && k.open[m] { let g = far * able * self.brings(s, w, m, 7.0, 1.0, self.arm(i, None)) / 7.0; if b.is_none_or(|b| g > b.0) { b = Some((g, s, w as u8)); } } } } b };
        let mut b = Before { a, have, held, edge, best, tool, year, rate: r[m] * able, large: beast, store: (large.0, large.1.unwrap_or(self.n.kinds[SOWN.start].food), inside), piece: 0.0, burns, cell };
        let see: Vec<(usize, f32)> = p.hopes.iter().enumerate().filter(|h| h.1.ripe <= now && apart(self.fields[h.1.f as usize].cell, cell) < 1.5).map(|h| (h.0, self.fields[h.1.f as usize].stands)).collect();
        let mut done: Vec<u64> = vec![]; for x in &reach { let y = of(x); if y.kind != 255 || y.edge > 0.0 || y.holds > 0.0 { continue; } let k = alike(&y.stuff, y.kg); if done.contains(&k) { continue; } done.push(k); let v = self.piece(i, &b, &y.stuff, y.kg); b.piece = b.piece.max(v); }
        
        let later = b.a.later(0.95 * (1.0 - self.p[i as usize].grabbed)); let p = &mut self.p[i as usize]; p.later = later; for (k, x) in see { p.hopes[k].seen = x; } p.left.retain(|x| x.0 != cell); if lies > 0.5 { p.left.push((cell, lies, now)); if p.left.len() > 6 { p.left.remove(0); } } b
    }
    /// What an edge saves: hours of digging in a year from the ground, and hours of going out where hunting with it brings more. As long as it lasts, against the best there is.
    pub fn edge_saves(&self, i: u32, b: &Before, digs: f32, lasts: f32, adds: f32) -> f32 {
        if self.how.lacks & 2 != 0 { return 0.0; } let dug = b.year.map_or(0.0, |(worth, dig, else_)| { let with = |d: f32| (worth - b.a.hour * (dig * d + else_)).max(0.0); (with(digs) - with(b.best.0)).max(0.0) * (lasts / (dig * digs).max(1e-3)).min(1.0) });
        let hunted = b.large.map_or(0.0, |(bare, s, w)| { if adds <= b.best.2 || bare <= 0.0 { return 0.0; } let y = &self.cells[s as usize]; let k = &y.wild[w as usize]; let had = k.had * y.year; let arm = self.arm(i, None); let one = |x: f32| hunts(&self.n.kinds[k.kind as usize], had, 1.0, arm * x); let more = |x: f32| bare * one(x) / one(1.0).max(1e-6); let (new, old) = (more(adds), more(b.best.2).max(b.rate)); if new <= old { return 0.0; } let hours = (lasts / 0.2).min(12.0 * b.a.need[1] / new); b.a.hour * hours * (new / old.max(0.01) - 1.0).min(10.0) }); dug + hunted
    }
    /// What something hollow saves: food that would rot. So many litres of such a stuff.
    fn hull_saves(&self, b: &Before, of: &Stuff, litres: f32) -> f32 { if self.how.lacks & 4 != 0 { return 0.0; } let (all, food, inside) = b.store; let much = (all - inside).min(0.7 * litres * food.get(FEEDS) / 1000.0); if much <= 0.1 { return 0.0; } let (open, shut) = (self.keeps(b.cell, &self.stick, &food, all), self.keeps(b.cell, of, &food, much)); if shut <= open { return 0.0; } let fresh = |k: f32| { let mut a = b.a.clone(); a.used = [0.0; AHEAD]; a.fetches(much, 0, AHEAD, k, None) }; (fresh(shut) - fresh(open)).max(0.0) }
    /// What a piece of a stuff is worth because of what can be made of it, less the hours that takes.
    fn piece(&self, i: u32, b: &Before, of: &Stuff, kg: f32) -> f32 { let as_is = self.shaped(i, b, of, kg); as_is.max(b.burns.map_or(0.0, |h| self.shaped(i, b, &self.after_fire(of, h), kg) - b.a.hour * FIRE)) }
    fn shaped(&self, i: u32, b: &Before, of: &Stuff, kg: f32) -> f32 { [0u8, 1].into_iter().map(|how| { let (hours, makes) = self.shapes_of(b.tool.map_or(self.stick, |x| self.things[x as usize].stuff), of, kg, how); if hours > DAY * DAYS / TURNS as f32 { return 0.0; } let v = if how == 0 { self.edge_saves(i, b, digs(of), makes, armed(of)) } else { self.hull_saves(b, of, makes) }; v - b.a.hour * hours }).fold(0.0, f32::max) }

    /// What would come of putting this into the ground, as it would really go in a usual year.
    pub fn would_grow(&self, i: u32, x: &Idea, cell: u16) -> Option<Grows> {
        let y = &self.things[x.with? as usize]; let kind = y.kind as usize; let m = self.month_of_year(); if y.kind == 255 || !SOWN.contains(&kind) || !in_time(m, self.ripe(kind), self.stays(kind)) { return None; }
        let (at, open, rich) = match x.to { To::Field(f) => { let z = &self.fields[f as usize]; if !z.on || z.stands > 0.0 || (z.sown > 0.0 && z.kind != y.kind) { return None; } (z.cell, (z.ha - z.sown).max(0.0), z.rich) } _ => (cell, 0.0, self.cells[cell as usize].rest) };
        let c = &self.cells[at as usize]; let free = (c.level - c.used).max(0.0); let per = harvest(&self.n, &c.c, kind, y.bred, rich); if per <= 0.0 { return None; } let seeds = self.n.kinds[kind].seed * per; let a_ha = (400.0 * digs(&self.edge(x.and)) + 20.0) / self.able(i, 1).max(0.05); let ha = (x.hours / a_ha).min(self.feeds(x.with?) / seeds.max(1e-3)).min(open + free); if ha <= 1e-4 { return None; }
        Some(Grows { ha, seed: ha * seeds, much: ha * per, wait: (self.ripe(kind) + 12 - m) % 12 })
    }
    /// Food in my hand or lying here from now on: against the hunger there is, and for later.
    fn food(&self, i: u32, b: &Before, much: f32, keep: f32) -> f32 { let relief = |f: f32| self.relief(i, b.have + f) - self.relief(i, b.have); b.a.clone().fetches(much, 0, AHEAD, keep, Some(&relief)) }
    fn new_food(&self, i: u32, b: &Before, much: f32, of: &Stuff) -> f32 { if much <= 1e-4 { return 0.0; } self.food(i, b, much, self.keeps(b.cell, &self.stick, of, much + b.have) * (1.0 - self.p[i as usize].lost)) }
    fn seed_into(&self, i: u32, b: &Before, x: &Idea, cell: u16) -> f32 { self.would_grow(i, x, cell).map_or(0.0, |g| { let kind = self.things[x.with.unwrap() as usize].kind as usize; let much = g.much * self.trust(i); let keep = self.keeps(cell, &self.stick, &self.n.kinds[kind].food, g.much.max(50.0)) * (1.0 - self.p[i as usize].lost); let edge = self.edge(x.and); if self.how.lacks & 1 != 0 { return 0.0; } b.a.clone().fetches(much, g.wait, AHEAD, keep, None) - b.a.hour * much * (reaps(&self.n, kind, &edge) + grinds(&self.n, kind)) }) }
    fn gives_up(&self, i: u32, b: &Before, x: u32, much: f32) -> f32 { let who = self.holder(x); if who != i && who != NONE { return 0.0; } let k = self.keeps_as_is(x) * (1.0 - if who == i { self.p[i as usize].grabbed } else { self.p[i as usize].lost }); much.min(self.feeds(x)) * b.a.later(k) }
    /// What a place pulls for one turn: whether I could eat there of what lies there, and the best I could do there, of going out, bringing in what is ripe, putting something into the ground. The same for where I am and for anywhere else. What lies somewhere and can wait, waits.
    pub fn place_pulls(&self, i: u32, b: &Before, c: u16, hours: f32, seen: Option<(f32, u16, u8)>) -> f32 {
        if hours <= 0.05 { return 0.0; } let tired = self.tiring(i, hours); let mut b = b.clone(); let lie = if c == b.cell { b.have - b.held } else { self.remembers(i, c) }; b.have = b.held + lie; let lies = self.relief(i, b.have) - self.relief(i, b.held);
        let b = &b; let mut best = 0.0f32; if let Some((r, s, w)) = seen { best = best.max(self.new_food(i, b, r * hours, &self.cells[s as usize].wild[w as usize].food) - tired); }
        for f in cells_near(c, 1).flat_map(|c| self.cells[c as usize].fields.iter().copied()) { let y = &self.fields[f as usize]; let stands = if c == b.cell { y.stands } else { let now = self.month(); self.p[i as usize].hopes.iter().filter(|h| h.f == f && h.ripe <= now).map(|h| h.seen).sum() }; if stands > 0.5 { let per = self.brings_in_from(i, f, b.edge, c); let g = (hours / per).min(stands); best = best.max(self.new_food(i, b, g, &self.n.kinds[y.kind as usize].food) - tired * (g * per / hours).min(1.0)); } }
        if let Some(x) = self.best_seed(i, c) { best = best.max(self.seed_into(i, b, &Idea { verb: PUT, to: To::Ground, with: Some(x), and: b.edge, how: 0, hours, seen: 0.0, out: 1.0 }, c) - tired); } best + lies
    }
    /// How much of what lies there would be for me, as I last saw it.
    fn remembers(&self, i: u32, c: u16) -> f32 { let p = &self.p[i as usize]; p.left.iter().find(|x| x.0 == c).map_or(0.0, |x| x.1 * (0.95 * (1.0 - p.lost)).powi(self.month() - x.2)) }
    /// Of what I have, what would give most in that ground now.
    pub fn best_seed(&self, i: u32, c: u16) -> Option<u32> { let m = self.month_of_year(); let at = &self.cells[c as usize]; self.in_reach(i, true, c == self.p[i as usize].cell).into_iter().filter_map(|x| { let y = &self.things[x as usize]; let k = y.kind as usize; if y.kind == 255 || !SOWN.contains(&k) || self.feeds(x) < 0.2 || !in_time(m, self.ripe(k), self.stays(k)) { return None; } Some((x, harvest(&self.n, &at.c, k, y.bred, at.rest))) }).filter(|x| x.1 > 1.0).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0) }

    /// What else comes to mind to somebody who knows what becomes of things: whatever leads to something that pulls.
    pub fn for_the_sake(&self, i: u32, b: &Before, slot: f32, v: &mut Vec<Idea>) {
        let blank = |verb: usize, to: To, with: Option<u32>, hours: f32| Idea { verb, to, with, and: None, how: 0, hours, seen: 0.0, out: 1.0 }; let cell = b.cell; let reach = self.in_reach(i, true, true); let near: Vec<u32> = cells_near(cell, 1).flat_map(|c| self.cells[c as usize].fields.iter().copied()).collect();
        if let Some(x) = self.best_seed(i, cell) { v.push(Idea { and: b.edge, ..blank(PUT, To::Ground, Some(x), slot) }); let kind = self.things[x as usize].kind; if let Some(f) = near.iter().copied().filter(|f| { let z = &self.fields[*f as usize]; z.stands <= 0.0 && z.sown < 0.95 * z.ha && (z.sown <= 0.0 || z.kind == kind) }).max_by(|a, b| self.fields[*a as usize].rich.total_cmp(&self.fields[*b as usize].rich)) { v.push(Idea { and: b.edge, ..blank(PUT, To::Field(f), Some(x), slot) }); } }
        if let Some(f) = near.iter().copied().filter(|f| self.fields[*f as usize].stands > 0.5).max_by(|a, b| self.fields[*a as usize].stands.total_cmp(&self.fields[*b as usize].stands)) { let y = &self.fields[f as usize]; let all = y.stands * self.brings_in_from(i, f, b.edge, cell); v.push(blank(TAKE, To::Field(f), b.edge, slot.min(all + 0.05))); }
        if let Some(x) = most(&reach, &|x| self.feeds(x) * if self.holder(x) == i { 1.0 } else { 0.5 }) { v.push(blank(PUT, To::Mouth, Some(x), 0.1)); }
        for r in self.fit.get(&cell).into_iter().flatten() { v.push(blank(TAKE, To::Raw(*r), None, LOOKS_FOR)); }
        for x in reach.iter().copied().filter(|x| { let y = &self.things[*x as usize]; y.kind == 255 && y.edge <= 0.0 && y.holds <= 0.0 }).take(4) { let with = b.tool.filter(|t| *t != x); for how in 0..2 { v.push(Idea { how, ..blank(PRESS, To::Thing(x), with, self.shapes(with, x, how).0) }); } v.push(blank(PUT, To::Fire, Some(x), FIRE)); }
        let hollow = reach.iter().copied().filter(|x| self.things[*x as usize].holds > 0.0 && 0.7 * self.things[*x as usize].holds > self.things[*x as usize].inside.iter().map(|k| self.things[*k as usize].kg).sum::<f32>() + 0.2).next(); if let (Some(h), Some(x)) = (hollow, reach.iter().copied().filter(|x| !matches!(self.things[*x as usize].at, At::In(_)) && self.feeds(*x) > 1.0).max_by(|a, b| self.feeds(*a).total_cmp(&self.feeds(*b)))) { v.push(blank(PUT, To::Thing(h), Some(x), 0.1)); }
        let p = &self.p[i as usize]; let mut to: Vec<u16> = p.hopes.iter().filter(|h| h.ripe <= self.month() && h.seen > 0.5).map(|h| self.fields[h.f as usize].cell).chain(p.left.iter().map(|x| x.0)).filter(|c| *c != cell).collect(); to.sort(); to.dedup(); for c in to { let walk = (apart(cell, c) / WALKS).max(0.2); if walk <= slot { let see = |c| self.best_seen(i, c); v.push(Idea { seen: self.place_pulls(i, b, c, slot - walk, see(c)) - self.place_pulls(i, b, cell, slot, see(cell)), ..blank(GO, To::Place(c, NONE), None, walk) }); } }
    }
    /// The best to be had in the wild around there, as I see it from here.
    pub fn best_seen(&self, i: u32, c: u16) -> Option<(f32, u16, u8)> { let able = self.able(i, 0); let mut best: Option<(f32, u16, u8)> = None; for s in near_stretches(c) { let far = (1.0 - 2.0 * roams(s, c) / WALKS / 8.0).max(0.0); if self.sight[s as usize].0 != self.t { continue; } for (w, r) in self.sight[s as usize].1.iter().enumerate() { if *r >= 0.0 { let r = r * far * able * self.wrong(i, s, w); if best.is_none_or(|b| r > b.0) { best = Some((r, s, w as u8)); } } } } best }

    /// How a deed draws somebody who knows: what it feels like now, and what it leads to.
    pub fn draws(&self, i: u32, b: &Before, x: &Idea) -> f32 {
        let p = &self.p[i as usize]; let tired = -self.tiring(i, x.hours);
        tired + match (x.verb, x.to) {
            (PUT, To::Mouth) => { let y = x.with.unwrap(); let g = self.feeds(y).min(self.belly(i)); self.relief(i, g) - self.gives_up(i, b, y, g) }
            (_, To::Wild(s, w)) => self.new_food(i, b, x.seen * x.hours, &self.cells[s as usize].wild[w as usize].food),
            (TAKE, To::Field(f)) => { let y = &self.fields[f as usize]; self.new_food(i, b, (x.hours / self.brings_in(i, f, x.with)).min(y.stands), &self.n.kinds[y.kind as usize].food) }
            (_, To::Ground | To::Field(_)) => { let y = x.with.unwrap(); let edge = x.and.map_or(0.0, |e| { let e = &self.things[e as usize]; self.edge_saves(i, &Before { best: (digs(&self.stick), f32::MAX, 1.0), ..b.clone() }, digs(&e.stuff), e.edge, 1.0) * (x.hours / e.edge.max(0.1)).min(1.0) }); let _ = edge; self.seed_into(i, b, x, b.cell) - self.gives_up(i, b, y, self.would_grow(i, x, b.cell).map_or(self.feeds(y), |g| g.seed)) }
            (_, To::Raw(r)) => self.raw_seen(b.cell, r).map_or(0.0, |s| (self.piece(i, b, &s, PIECE) - b.piece).max(0.0)),
            (PUT, To::Fire) => { let (Some(h), None) = (b.burns, x.and) else { return tired }; let y = &self.things[x.with.unwrap() as usize]; let was = self.thing_is_worth(i, b, y); self.shaped(i, b, &self.after_fire(&y.stuff, h), y.kg) - was }
            (_, To::Oven(_)) => 0.0,
            (PRESS, To::Thing(y)) => { let y = &self.things[y as usize]; let was = self.thing_is_worth(i, b, y); let (_, makes) = self.shapes(x.with, match x.to { To::Thing(y) => y, _ => 0 }, x.how); (if x.how == 0 { self.edge_saves(i, b, digs(&y.stuff), makes, armed(&y.stuff)) } else { self.hull_saves(b, &y.stuff, makes) }) - if y.edge > 0.0 || y.holds > 0.0 { was } else { 0.0 } }
            (PUT, To::Here) => 0.0,
            (PUT, To::Thing(h)) => { let y = x.with.unwrap(); let t = &self.things[h as usize]; let f = self.feeds(y); if f <= 0.0 { return tired; } let room = (0.7 * t.holds - t.inside.iter().map(|k| self.things[*k as usize].kg).sum::<f32>()).max(0.0); let g = f * (room / self.things[y as usize].kg).min(1.0); let as_now = b.a.later(self.keeps_as_is(y)); let shut = b.a.later(self.keeps(b.cell, &t.stuff, &self.things[y as usize].stuff, g)); g * (shut - as_now) }
            (TAKE, To::Thing(t)) => { let q = self.holder(t); let y = &self.things[t as usize]; let g = self.feeds(t).min(self.room(i) * y.stuff.get(FEEDS) / 1000.0); let mine = if y.kind == 255 { 0.0 } else { self.food(i, b, g, self.keeps_as_is(t) * (1.0 - p.grabbed)) }; if q == i { 0.0 } else if q == NONE { if y.kind == 255 { 0.0 } else { mine - g * b.a.later(self.keeps_as_is(t) * (1.0 - p.lost)) / self.cells[b.cell as usize].people.len().max(1) as f32 } } else { let lose = 1.0 - self.wins(i, None, q); let worth = if y.kind == 255 { self.thing_is_worth(i, b, y) } else { mine }; worth - self.close(i, q) * self.misses(q, g) * x.out - 0.5 * p.heart[7] * lose * danger(PULLS) } }
            (_, To::Thing(_)) => 0.0,
            (PUT, To::Person(q)) => { let y = x.with.unwrap(); let g = self.given(q, y, x.how); let t = &self.things[y as usize]; let mine = self.holder(y) == i; self.close(i, q) * self.relief(q, g) * x.out - if t.kind == 255 { if mine { self.thing_is_worth(i, &Before { best: (digs(&self.stick), f32::MAX, 1.0), ..b.clone() }, t) } else { 0.0 } } else { self.gives_up(i, b, y, g).max(if mine { self.relief(i, b.have) - self.relief(i, b.have - g) } else { 0.0 }) } }
            (_, To::Place(c, _)) => x.seen + p.heart[6] * (self.now.1 - self.alone_from_afar(i, c)),
            _ => self.looks(i, x) - tired }
    }
    /// What a made or unmade thing is worth to me beside what else I have.
    fn thing_is_worth(&self, i: u32, b: &Before, y: &Thing) -> f32 { if y.kind == 255 && y.edge > 0.0 { self.edge_saves(i, b, digs(&y.stuff), y.edge, armed(&y.stuff)) } else if y.holds > 0.0 { self.hull_saves(b, &y.stuff, y.holds) } else if y.kind == 255 { self.piece(i, b, &y.stuff, y.kg) } else { 0.0 } }

    // ---- how it went ----
    /// Somebody put something into the ground and counts on it.
    pub fn hopes(&mut self, i: u32, f: u32, much: f32, wait: usize, stays: usize) { let ripe = self.month() + wait as i32; self.count.hoped += much as f64; let p = &mut self.p[i as usize]; match p.hopes.iter_mut().find(|h| h.f == f && h.ripe == ripe) { Some(h) => { h.much += much; h.seen += much; } None => p.hopes.push(Hope { f, much, got: 0.0, seen: much, ripe, ends: ripe + stays as i32 }) } }
    /// Somebody brings in a harvest: whoever counted on it sees how much comes to them, or to somebody close.
    pub fn comes_in(&mut self, i: u32, f: u32, hands: &[u32], much: f32) { let now = self.month(); if !hands.contains(&i) && !self.p[i as usize].hopes.iter().any(|h| h.f == f) { self.count.others += much as f64; } for q in 0..self.p.len() as u32 { if !self.p[q as usize].on || !self.p[q as usize].hopes.iter().any(|h| h.f == f && h.ripe <= now) { continue; } let part = if q == i { 1.0 } else { self.close(q, i) }; if let Some(h) = self.p[q as usize].hopes.iter_mut().find(|h| h.f == f && h.ripe <= now) { h.got += part * much; } } }
    /// Food lies there from now on, or somebody takes of it.
    pub fn takes_lying(&mut self, i: u32, cell: u16, much: f32) { let v = self.went.entry(cell).or_default(); match v.iter_mut().find(|x| x.0 == i) { Some(x) => x.1 += much, None => v.push((i, much)) } }
    /// The month is over: what of what lay here did others take, and what came of what I counted on?
    pub fn looks_back(&mut self) {
        for (c, all) in std::mem::take(&mut self.lay) { if all < 1.0 { continue; } let went = self.went.remove(&c).unwrap_or_default(); for i in self.cells[c as usize].people.clone() { if !self.acts(i) { continue; } let gone: f32 = went.iter().filter(|x| x.0 != i).map(|x| (1.0 - self.close(i, x.0)) * x.1).sum::<f32>() / all; let p = &mut self.p[i as usize]; p.lost += (gone.min(0.95) - p.lost) / LUCKY; } } self.went.clear();
        for c in 0..self.cells.len() { if self.cells[c].heaps.is_empty() { continue; } let f: f32 = self.cells[c].heaps.iter().map(|x| self.feeds(*x) + self.things[*x as usize].inside.iter().map(|k| self.feeds(*k)).sum::<f32>()).sum(); if f > 0.0 { self.lay.insert(c as u16, f); } }
        for i in 0..self.p.len() { if !self.p[i].on || !self.acts(i as u32) { continue; } let held = self.holds_food(i as u32); let p = &mut self.p[i]; if p.torn > 0.0 || held > 0.1 { p.grabbed += (p.torn / (p.torn + held + NEED * p.size) - p.grabbed) / LUCKY; } p.torn = 0.0; }
        let now = self.month(); let mut got = 0.0; for p in self.p.iter_mut().filter(|p| p.on && !p.hopes.is_empty()) { let (mut n, mut g) = p.came; p.hopes.retain(|h| { if h.ends > now { return true; } n = 0.9 * n + 1.0; g = 0.9 * g + (h.got / h.much.max(1e-3)).min(1.0); got += h.got.min(h.much) as f64; false }); p.came = (n, g); } self.count.got += got;
    }
}
