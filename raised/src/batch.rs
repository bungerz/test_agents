//! Many countries side by side, for whoever holds the brain (raised/brain.py), through plain C functions. Each turn: `look` says what everybody who can act has before them, `act` takes what they do and say and gives back how good the moment feels, `minds` says what changed in their memories.
//! A person sits on a line of the brain as long as they live; a line is `country * lines + number`. When a country's time is over, or nobody there can act any more, the next one, never seen before, takes its place.
use crate::{deeds::*, given::*, land::*, memory::*, plain::Life, sense::SELF, world::*};
use rayon::prelude::*;

/// Which countries, and how one lives there. `many`: 0 small mixed groups of 12 to 24, otherwise so many grown strangers. `sort`: 0 usual ones, 1 those left out of raising, 2 any.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Plan { pub countries: u32, pub lines: u32, pub first: u64, pub wide: u32, pub moments: u32, pub sort: u32, pub many: u32, pub sees: u32, pub forgets: u32, pub luck: u64, /// whether another country follows when one is over
    pub goes_on: u32, /// lives by inborn feelings alone, without a brain
    pub plain: u32, /// 0: a country as it is. Otherwise a small situation: this many hundredths of what the people there need grow in a year; whether all in one place; hundredths of beasts a year (from 1 on; 0: as it is, 1: none); in how many groups they come; whether everything that happens is written down
    pub grows: u32, pub one_place: u32, pub beasts: u32, pub groups: u32, pub told: u32, /// only to test the raising itself: 0 a new country each time, otherwise only so many countries, over and over, each time with other luck
    pub stays: u32, /// whether strangers come by where there is room again
    pub comes: u32 }
struct Seat { w: World, line: Vec<u32>, now: Vec<(u32, Vec<Idea>, bool)>, round: u64, until: i32, over: bool, looks: Vec<f32>, felt: Vec<f32>, left_out: u64, /// what the last turn did to the country: 0 it goes on, 1 its time was over, 2 nobody was left who can act
    ended: u8 }
pub struct Batch { plan: Plan, seats: Vec<Seat>, notes: Vec<(u32, i32, Option<Entry>)> }

impl Seat {
    fn new(plan: &Plan, k: u32, round: u64) -> Seat {
        let which = k as u64 + round * plan.countries as u64; let (seed, luck) = if plan.stays > 0 { (plan.first + which % plan.stays as u64, plan.luck + 1 + which) } else { (plan.first + which, plan.luck) }; let sort = [Sort::Usual, Sort::Left, Sort::Any][plan.sort as usize]; let mut land = Country::new(seed, plan.wide as usize, sort); if plan.grows > 0 { land.set(plan.many as f32, plan.grows as f32 / 100.0, plan.one_place != 0, match plan.beasts { 0 => None, b => Some((b - 1) as f32 / 100.0) }); } let mut w = World::on(land, luck, How { sees: plan.sees != 0, forgets: plan.forgets != 0 });
        if plan.told != 0 { w.told = Some(vec![]); }
        if plan.groups == 1 { w.group(plan.many as usize); } else if plan.groups == 2 { let e = plan.wide as u16 * plan.wide as u16 - 1; let k = plan.wide as u16 + 1; for c in [k, e - k] { w.group_at(plan.many as usize / 2, c); } } else if plan.many == 0 { let many = 12 + w.l.below(13); w.group(many); } else { w.strangers(plan.many as usize); }
        // the first round ends at different times, so that not all countries begin together ever after
        let until = if round == 0 && plan.goes_on != 0 { (plan.moments * (k % 16 + 1) / 16).max(1) } else { plan.moments }; if plan.comes != 0 { w.room = w.p.iter().filter(|p| w.acts_as(p)).count(); } w.begins(); w.feels_now(); Seat { w, line: vec![NONE; plan.lines as usize], now: vec![], round, until: until as i32, over: false, looks: vec![], felt: vec![], left_out: 0, ended: 0 }
    }
    fn looks(&mut self) {
        self.now.clear(); self.looks.clear(); self.felt.clear(); if self.over { return; } let mut l = self.w.l.clone();
        for i in 0..self.w.p.len() as u32 { if !self.w.p[i as usize].on || !self.w.acts(i) { continue; } let mut new = false; if self.w.p[i as usize].line == NONE { let Some(k) = self.line.iter().position(|q| *q == NONE) else { self.left_out += 1; continue }; self.line[k] = i; self.w.p[i as usize].line = k as u32; new = true; }
            let v = self.w.comes_to_mind(&mut l, i); self.felt.extend(self.w.self_looks(i)); for x in &v { let d = self.w.deed_looks(i, i, x); self.looks.extend(d); } self.now.push((i, v, new)); }
        self.w.l = l;
    }
}
fn moves(s: &mut Seat, choice: &[i32], sound: &[u8], good: &mut [f32], done: &mut [u8], came: &mut [f32], k: usize, plan: &Plan) -> Vec<(u32, i32, Option<Entry>)> {
    let mut all = vec![]; for (j, (i, v, _)) in s.now.iter().enumerate() { let c = choice[j]; if c > 0 && c as usize <= v.len() { all.push((*i, v[c as usize - 1].clone(), sound[j])); } else { s.w.says(*i, sound[j]); } }
    s.w.acts_out(all); s.w.turn_ends(); if s.w.which == TURNS && s.w.t < s.until { s.w.begins(); } let empty = !s.w.p.iter().any(|p| p.on && s.w.acts_as(p)); let over = s.w.t >= s.until || plan.goes_on != 0 && empty; let ended = if !over { 0 } else if empty { 2 } else { 1 };
    for (j, (i, _, _)) in s.now.iter().enumerate() { let p = &s.w.p[*i as usize]; good[j] = s.w.good(*i); came[2 * j..2 * j + 2].copy_from_slice(&p.came_of); done[j] = if !p.on { 1 } else if over { 2 } else { 0 }; if !p.on { s.line[p.line as usize] = NONE; } }
    let base = k as u32 * plan.lines; let mut out: Vec<(u32, i32, Option<Entry>)> = vec![]; let mut notes = std::mem::take(&mut s.w.notes); for (i, _, new) in &s.now { if *new { notes.extend((0..s.w.p[*i as usize].mind.kept.len()).map(|k| Note::Kept(*i, k))); } } // whoever had to wait for a line brings along what they remember
    notes.sort_by_key(|n| match n { Note::Empty(i) => (*i, 0), Note::Kept(i, k) => (*i, k + 1) }); notes.dedup_by_key(|n| match n { Note::Empty(i) => (*i, 0), Note::Kept(i, k) => (*i, *k + 1) });
    for n in notes { let i = match n { Note::Empty(i) | Note::Kept(i, _) => i }; let p = &s.w.p[i as usize]; if !p.on || p.line == NONE { continue; } match n { Note::Empty(_) => out.push((base + p.line, -1, None)), Note::Kept(_, k) => if let Some(e) = p.mind.kept.get(k) { out.push((base + p.line, k as i32, Some(e.clone()))) } } }
    if over { out.clear(); if plan.goes_on != 0 { let count = std::mem::take(&mut s.w.count); let came = s.w.came; *s = Seat { left_out: s.left_out, ..Seat::new(plan, k as u32, s.round + 1) }; s.w.came = came; s.w.count = count; } else { s.over = true; } } s.ended = ended; out
}

/// # Safety
/// All pointers come from raised/brain.py, which makes them as large as `raised_sizes` says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_new(plan: *const Plan) -> *mut Batch { let plan = unsafe { *plan }; let seats = (0..plan.countries).into_par_iter().map(|k| Seat::new(&plan, k, 0)).collect(); Box::into_raw(Box::new(Batch { plan, seats, notes: vec![] })) }
/// # Safety
/// `b` comes from raised_new and isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_free(b: *mut Batch) { drop(unsafe { Box::from_raw(b) }) }
/// How many numbers say what: about oneself, about a deed, what came of it, things one keeps in mind, ideas at once (with doing nothing), sounds.
/// # Safety
/// Room for six.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_sizes(out: *mut u32) { let o = unsafe { std::slice::from_raw_parts_mut(out, 6) }; o.copy_from_slice(&[SELF as u32, DEED as u32, CAME as u32, KEPT as u32, COMES_TO_MIND as u32, SOUNDS as u32]); }
/// How many people act this turn, and how many ideas they have together.
/// # Safety
/// Room for two.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_look(b: *mut Batch, out: *mut u64) { let b = unsafe { &mut *b }; b.seats.par_iter_mut().for_each(Seat::looks); let o = unsafe { std::slice::from_raw_parts_mut(out, 2) }; o[0] = b.seats.iter().map(|s| s.now.len() as u64).sum(); o[1] = b.seats.iter().flat_map(|s| &s.now).map(|n| n.1.len() as u64).sum(); }
/// What `look` found: for each person the line, whether they are new there, how many ideas they have, which turn it is, what they feel and see; for each idea how it looks and what the one it is about just said.
/// # Safety
/// As much room as `raised_look` said.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_seen(b: *const Batch, line: *mut i64, new: *mut u8, ideas: *mut i64, turn: *mut f32, felt: *mut f32, looks: *mut f32, sound: *mut i64) {
    let b = unsafe { &*b }; let (mut n, mut m) = (0, 0); let at: Vec<(usize, usize, usize)> = b.seats.iter().enumerate().map(|(k, s)| { let r = (k, n, m); n += s.now.len(); m += s.looks.len() / DEED; r }).collect(); let p = (line as usize, new as usize, ideas as usize, turn as usize, felt as usize, looks as usize, sound as usize);
    at.into_par_iter().for_each(|(k, n, m)| unsafe { let s = &b.seats[k]; let c = s.now.len(); let line = std::slice::from_raw_parts_mut((p.0 as *mut i64).add(n), c); let new = std::slice::from_raw_parts_mut((p.1 as *mut u8).add(n), c); let ideas = std::slice::from_raw_parts_mut((p.2 as *mut i64).add(n), c); let turn = std::slice::from_raw_parts_mut((p.3 as *mut f32).add(n), c); std::slice::from_raw_parts_mut((p.4 as *mut f32).add(n * SELF), c * SELF).copy_from_slice(&s.felt); std::slice::from_raw_parts_mut((p.5 as *mut f32).add(m * DEED), s.looks.len()).copy_from_slice(&s.looks); let sound = std::slice::from_raw_parts_mut((p.6 as *mut i64).add(m), s.looks.len() / DEED); let now = (s.w.t * TURNS as i32 + s.w.which as i32) as f32; let mut z = 0; for (j, (i, v, fresh)) in s.now.iter().enumerate() { line[j] = (k as u32 * b.plan.lines + s.w.p[*i as usize].line) as i64; new[j] = *fresh as u8; ideas[j] = v.len() as i64; turn[j] = now; for x in v { sound[z] = s.w.sound_of(*i, x) as i64; z += 1; } } });
}
/// They do and say it (0: nothing; in the order of `look`). How good it is now for each, what came of what they did (how it felt, kilograms), and whether it is over: 1 dead, 2 the country's time is over. Gives back how many memories changed.
/// # Safety
/// As much room as `raised_look` said.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_act(b: *mut Batch, choice: *const i32, sound: *const u8, good: *mut f32, done: *mut u8, came: *mut f32) -> u64 {
    let b = unsafe { &mut *b }; let mut n = 0; let at: Vec<usize> = b.seats.iter().map(|s| { let r = n; n += s.now.len(); r }).collect(); let p = (choice as usize, sound as usize, good as usize, done as usize, came as usize); let plan = b.plan;
    let notes: Vec<Vec<_>> = b.seats.par_iter_mut().zip(at).enumerate().map(|(k, (s, n))| { if s.over { return vec![]; } let c = s.now.len(); let (a, b, g, d, e) = unsafe { (std::slice::from_raw_parts((p.0 as *const i32).add(n), c), std::slice::from_raw_parts((p.1 as *const u8).add(n), c), std::slice::from_raw_parts_mut((p.2 as *mut f32).add(n), c), std::slice::from_raw_parts_mut((p.3 as *mut u8).add(n), c), std::slice::from_raw_parts_mut((p.4 as *mut f32).add(2 * n), 2 * c)) }; moves(s, a, b, g, d, e, k, &plan) }).collect(); b.notes = notes.into_iter().flatten().collect(); b.notes.len() as u64
}
/// What changed in memories: line, where it is kept (-1: everything is forgotten), how the deed looks and what came of it, the sound, when.
/// # Safety
/// As much room as `raised_act` said.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_minds(b: *const Batch, line: *mut i64, slot: *mut i64, what: *mut f32, sound: *mut i64, turn: *mut f32) {
    let b = unsafe { &*b }; const W: usize = DEED + CAME; for (j, (l, k, e)) in b.notes.iter().enumerate() { unsafe { *line.add(j) = *l as i64; *slot.add(j) = *k as i64; let o = std::slice::from_raw_parts_mut(what.add(j * W), W); if let Some(e) = e { o[..DEED].copy_from_slice(&e.deed); o[DEED..].copy_from_slice(&e.came); *sound.add(j) = e.sound as i64; *turn.add(j) = e.turn as f32; } else { o.fill(0.0); *sound.add(j) = 0; *turn.add(j) = 0.0; } } }
}
/// How a body and what is around it stand, for whoever wants to foresee how long somebody will live: only used while raising, nobody ever gets to know it.
pub const STANDS: usize = 40;
fn stands(w: &World, i: u32, around: &[f32; 7]) -> [f32; STANDS] {
    let p = &w.p[i as usize]; let c = &w.places[p.place as usize]; let y = std::f32::consts::TAU * w.month_of_year() as f32 / 12.0; let soft = |x: f32| x / (1.0 + x.abs()); let month = folk::given::NEED * w.whole(i).max(0.02); let own = p.hands.iter().map(|x| w.feeds(*x)).sum::<f32>() / month; let age = w.age(i) as f32 / 12.0; let lap = p.carried; let near = |q: u32| q != NONE && w.p[q as usize].on && w.p[q as usize].place == p.place; let hungry = |q: u32| if near(q) { w.p[q as usize].hungry.min(3.0) } else { 0.0 };
    let v = [p.hungry.min(3.0), p.hungry.powi(2).min(6.0), (p.hungry - folk::given::lasts(p.size)).clamp(-1.0, 2.0), p.size, (age / 50.0).min(2.0), (-age).exp(), (-age / 4.0).exp(), p.woman as u8 as f32, soft(p.hurt), soft(p.ill / 5.0), soft(p.cold), soft(own), soft(4.0 * own), around[0], around[1], around[2], around[3], around[4], around[5], around[6], (lap != NONE) as u8 as f32, hungry(lap), near(p.from) as u8 as f32, hungry(p.from), near(p.father) as u8 as f32, hungry(p.father), w.practice(i, 0), w.practice(i, 1), w.practice(i, 2), w.sharp(i).is_some() as u8 as f32, c.fire.min(2.0), nights(&c.c, w.month_of_year()), y.sin(), y.cos(), (p.due > w.month()) as u8 as f32, p.gives, p.gets, w.acts(i) as u8 as f32, folk::given::milk(w.month() - p.born.div_euclid(MOMENTS)) * (lap != NONE) as u8 as f32, c.people.iter().filter(|q| w.p[**q as usize].from == i || w.p[**q as usize].father == i).count() as f32 / 3.0]; v
}
/// How many live in all countries together, small ones too.
/// # Safety
/// `b` comes from raised_new.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_people(b: *const Batch) -> u64 { let b = unsafe { &*b }; b.seats.iter().map(|s| s.w.people() as u64).sum() }
/// Everybody who lives: a number nobody else ever has, the line they sit on (-1: none), of whom they come (mother, father, and theirs; -1: from elsewhere), and how they stand. And how the last turn ended for each country.
/// # Safety
/// As much room as `raised_people` said; six for each in `from`, STANDS in `how`, one for each country in `ended` and `round`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_lives(b: *const Batch, id: *mut i64, line: *mut i64, from: *mut i64, how: *mut f32, ended: *mut u8, round: *mut i64) {
    let b = unsafe { &*b }; let mut n = 0; let at: Vec<usize> = b.seats.iter().map(|s| { let r = n; n += s.w.people(); r }).collect(); let o = (id as usize, line as usize, from as usize, how as usize, ended as usize, round as usize);
    b.seats.par_iter().zip(at).enumerate().for_each(|(k, (s, mut n))| unsafe { let w = &s.w; let now = (s.round * b.plan.countries as u64 + k as u64) as i64; *(o.4 as *mut u8).add(k) = s.ended; *(o.5 as *mut i64).add(k) = now; let name = |q: u32| if q == NONE { -1 } else { (now << 20) + q as i64 }; let mother = |q: u32| if q == NONE { NONE } else { w.p[q as usize].from }; let father = |q: u32| if q == NONE { NONE } else { w.p[q as usize].father };
        let around: Vec<[f32; 7]> = w.places.iter().enumerate().map(|(c, x)| { let n = x.people.len() as f32; if n == 0.0 { return [0.0; 7]; } let soft = |x: f32| x / (1.0 + x); let grown = x.people.iter().filter(|q| w.p[**q as usize].size > 0.7).count() as f32; let need = x.people.iter().map(|q| w.whole(*q)).sum::<f32>().max(0.02) * folk::given::NEED; let lies = x.heaps.iter().map(|y| w.feeds(*y)).sum::<f32>() / need; let held = x.people.iter().flat_map(|q| &w.p[*q as usize].hands).map(|y| w.feeds(*y)).sum::<f32>() / need; let month = w.supply(c as u16, grown.max(0.3), true) * MOMENTS as f32 / need; let game = w.near(c as u16).flat_map(|s| &w.places[s as usize].wild).filter(|y| y.large).map(|y| y.stock.0 / y.stock.1.max(1e-3)).sum::<f32>(); [n.ln_1p() / 3.0, grown.ln_1p() / 3.0, soft(lies), soft(4.0 * lies), soft(held), soft(month), (game / 50.0).min(1.0)] }).collect();
        for (i, p) in w.p.iter().enumerate().filter(|(_, p)| p.on) { *(o.0 as *mut i64).add(n) = name(i as u32); *(o.1 as *mut i64).add(n) = if p.line == NONE { -1 } else { (k as u32 * b.plan.lines + p.line) as i64 }; for (j, q) in [p.from, p.father, mother(p.from), father(p.from), mother(p.father), father(p.father)].into_iter().enumerate() { *(o.2 as *mut i64).add(n * 6 + j) = name(q); } std::slice::from_raw_parts_mut((o.3 as *mut f32).add(n * STANDS), STANDS).copy_from_slice(&stands(w, i as u32, &around[p.place as usize])); n += 1; } });
}
/// For every country: how many live, and what was counted since the last time (TELLS numbers each).
pub const TELLS: usize = 44;
/// # Safety
/// Room for TELLS numbers a country.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_tells(b: *mut Batch, out: *mut f64) {
    let b = unsafe { &mut *b }; for (k, s) in b.seats.iter_mut().enumerate() { let c = std::mem::take(&mut s.w.count); let mut v = vec![s.w.people() as f64, s.w.p.iter().filter(|p| p.on && s.w.acts_as(p)).count() as f64, s.w.t as f64, s.left_out as f64, c.lived, c.grown, c.good]; v.extend(c.died); v.extend(c.grown_died); v.extend([c.born, c.gave, c.taken, c.blows, c.kills, c.ate, c.bad_food, c.got, c.reaped, c.sown, c.fire, c.ill, c.hours, c.hungry, c.alone, c.cold, c.moved, c.made, c.said, c.spoiled]); v.extend(&c.deeds[..4]); v.push(s.round as f64); v.push(std::mem::take(&mut s.w.came)); v.resize(TELLS, 0.0); unsafe { std::slice::from_raw_parts_mut(out.add(k * TELLS), TELLS).copy_from_slice(&v); } }
}
/// Only to compare: everybody lives by inborn feelings alone for so many moments.
/// # Safety
/// `b` comes from raised_new.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_plain(b: *mut Batch, moments: u32) { let b = unsafe { &mut *b }; b.seats.par_iter_mut().for_each(|s| for _ in 0..moments { if s.w.t >= s.until { break; } s.w.plain_moment(Life::Feels); s.w.notes.clear(); }); }
/// Everything that was written down in one country since the last time (five numbers each), and who there is (id, whether alive, month of birth, mother, father, woman, place). Called once without room to hear how much there is.
/// # Safety
/// As much room as it said.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn raised_told(b: *mut Batch, country: u32, told: *mut i32, people: *mut i32, sizes: *mut u64) {
    let w = &mut unsafe { &mut *b }.seats[country as usize].w; let v = w.told.get_or_insert_default(); let s = unsafe { std::slice::from_raw_parts_mut(sizes, 2) }; if told.is_null() { s[0] = v.len() as u64; s[1] = w.p.len() as u64; return; }
    unsafe { std::slice::from_raw_parts_mut(told, v.len() * 5) }.copy_from_slice(v.as_flattened()); v.clear(); for (k, p) in w.p.iter().enumerate() { let o = unsafe { std::slice::from_raw_parts_mut(people.add(k * 7), 7) }; o.copy_from_slice(&[k as i32, p.on as i32, p.born.div_euclid(MOMENTS), p.from as i32, p.father as i32, p.woman as i32, p.place as i32]); }
}
