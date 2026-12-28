//! Goes through the coming year in one's head, month by month, as it went so far: what each deed brought when somebody did it. Things add up, what is eaten is gone, a part spoils as it did.
//! This file can't look into nature or into the world: every amount in it was seen by somebody. What one hasn't seen is supposed to be like the most alike one has seen; where there is nothing like it, nothing comes of it.
use crate::{deed::*, given::*};

/// What came of doing something somewhere, by the month of the year, and when that was seen. From the wild: thousand kcal an hour out there. From a heap: the part one got of what one wanted.
#[derive(Clone, Copy)]
pub struct Went { pub from: Spot, pub what: u8, pub came: [f32; 12], pub when: [i32; 12] }
/// What came of a field: by the month it was sown, thousand kcal a hectare; hours for a hectare, hours to bring in a thousand kcal, when it was ripe and how long it stood.
#[derive(Clone, Copy)]
pub struct Grew { pub at: u16, pub what: u8, pub came: [f32; 12], pub when: [i32; 12], pub sow: f32, pub reap: f32, pub ripe: u8, pub stays: u8 }
pub const NEVER: i32 = i32::MIN;
#[derive(Clone, Default)]
pub struct Knows { pub went: Vec<Went>, pub grew: Vec<Grew> }
impl Knows {
    pub fn saw(&mut self, from: Spot, what: u8, m: usize, came: f32, when: i32) { let k = match self.went.iter().position(|w| w.from == from && w.what == what) { Some(k) => k, None => { self.went.push(Went { from, what, came: [0.0; 12], when: [NEVER; 12] }); self.went.len() - 1 } }; let w = &mut self.went[k]; w.came[m] = came; w.when[m] = when; }
    pub fn field(&mut self, at: u16, what: u8) -> &mut Grew { let k = match self.grew.iter().position(|w| w.at == at && w.what == what) { Some(k) => k, None => { self.grew.push(Grew { at, what, came: [0.0; 12], when: [NEVER; 12], sow: 0.0, reap: 0.0, ripe: 0, stays: 0 }); self.grew.len() - 1 } }; &mut self.grew[k] }
    /// Hears from somebody what came of their deeds; what was seen last counts.
    pub fn hears(&mut self, o: &Knows) {
        for w in &o.went { match self.went.iter_mut().find(|x| x.from == w.from && x.what == w.what) { Some(x) => for m in 0..12 { if w.when[m] > x.when[m] { x.came[m] = w.came[m]; x.when[m] = w.when[m]; } }, None => self.went.push(*w) } }
        for w in &o.grew { match self.grew.iter_mut().find(|x| x.at == w.at && x.what == w.what) { Some(x) => for m in 0..12 { if w.when[m] > x.when[m] { x.came[m] = w.came[m]; x.when[m] = w.when[m]; (x.sow, x.reap, x.ripe, x.stays) = (w.sow, w.reap, w.ripe, w.stays); } }, None => self.grew.push(*w) } }
    }
}
/// What one hasn't seen one supposes to be like the most alike one has seen: the same thing, nearest in month and in place. A month apart is as unlike as a kilometre apart.
fn months_apart(a: usize, b: usize) -> f32 { let d = a.abs_diff(b); d.min(12 - d) as f32 }
impl Knows {
    /// An hour of gathering this, there, in that month; and a hectare of this sown there in that month.
    fn wild(&self, from: Spot, what: u8, m: usize, away: &impl Fn(u16, u16) -> f32) -> Option<f32> {
        let Spot::Wild(at) = from else { return None }; let mut best = (f32::INFINITY, NEVER, 0.0);
        for w in &self.went { let Spot::Wild(o) = w.from else { continue }; if w.what != what { continue; } let far = if o == at { 0.0 } else { away(o, at) }; if far > best.0 { continue; } for k in 0..12 { if w.when[k] == NEVER { continue; } let d = far + months_apart(k, m); if d < best.0 || d == best.0 && w.when[k] > best.1 { best = (d, w.when[k], w.came[k]); } } } if best.0.is_finite() { Some(best.2) } else { None }
    }
    fn sown(&self, at: u16, what: u8, m: usize, away: &impl Fn(u16, u16) -> f32) -> Option<(f32, Grew)> {
        let mut best: (f32, i32, Option<(f32, Grew)>) = (f32::INFINITY, NEVER, None);
        for w in &self.grew { if w.what != what { continue; } let far = if w.at == at { 0.0 } else { away(w.at, at) }; if far > best.0 { continue; } for k in 0..12 { if w.when[k] == NEVER { continue; } let d = far + months_apart(k, m); if d < best.0 || d == best.0 && w.when[k] > best.1 { best = (d, w.when[k], Some((w.came[k], *w))); } } } best.2
    }
    fn heap(&self, from: Spot, m: usize) -> Option<f32> { let w = self.went.iter().find(|w| w.from == from)?; (0..12).filter(|k| w.when[*k] != NEVER).min_by(|a, b| months_apart(*a, m).total_cmp(&months_apart(*b, m)).then(w.when[*b].cmp(&w.when[*a]))).map(|k| w.came[k]) }
}
/// How somebody is now, and what lies where they would eat: how much, what part spoils in a year, for how many mouths, and what others brought and took there in each month of last year; and how it feels to be among those who live there.
pub struct Me { pub i: u32, pub month: i32, pub mouths: f32, pub kids: f32, pub hungry: f32, pub strong: f32, pub base: f32, pub fire: Option<Spot>, pub lies: f32, pub rots: f32, pub eaters: f32, pub others: [f32; 12], pub alone: f32 }
/// A field one would work on: which, where, what stands there, what was sown.
#[derive(Clone, Copy)]
pub struct Plot { pub f: Spot, pub at: u16, pub stands: f32, pub sown: f32 }
/// How a year would go: how each of the next twelve months would feel, how a year would on average over the next two, and whether everything in it was seen before.
#[derive(Clone, Copy)]
pub struct Goes { pub months: [f32; 12], pub year: f32, pub known: bool }

/// `far`: what part of a day is left out there after the way. `plots`: the fields in this life. `now`: whether things stand so that a deed is done, where that isn't about hunger or what lies there.
pub fn relive(life: &[Deed], me: &Me, knows: &Knows, plots: &[Plot], far: impl Fn(u16) -> f32, away: impl Fn(u16, u16) -> f32, now: impl Fn(&Deed) -> bool) -> Goes {
    struct Grows { p: Plot, what: u8, grew: f32, took: f32, left: u8 } let mut fields: Vec<Grows> = vec![]; let mut known = true;
    for p in plots { let what = life.iter().find(|d| d.from == p.f || d.to == p.f).map_or(0, |d| d.what); let k = (0..12).filter_map(|m| knows.sown(p.at, what, m, &away)).max_by(|a, b| a.0.total_cmp(&b.0)); fields.push(Grows { p: Plot { sown: p.sown * k.map_or(0.0, |k| k.0), ..*p }, what, grew: p.stands, took: 0.0, left: if p.stands > 0.0 { 1 } else { 0 } }); }
    let (mut level, mut hungry) = (me.lies, me.hungry); let mut out = Goes { months: [0.0; 12], year: 0.0, known: true }; let cap = DAY * 30.4;
    for t in 0..24 { let m = (me.month + t).rem_euclid(12) as usize; let mut hours = me.base.min(cap); let mut had = 0.0f32; let need = NEED * me.mouths;
        let on: Vec<&Deed> = life.iter().filter(|d| d.at(m) && match d.when.see { See::Hungry => d.when.holds(hungry), See::Lies => d.when.holds(level / (NEED * me.eaters.max(1.0))), See::Any => true, _ => now(d) }).collect();
        let lacks = |d: &Deed, level: f32, had: f32| if Some(d.to) == me.fire { if d.till.is_finite() { (d.till * NEED * me.eaters.max(1.0) - level).max(0.0) } else { f32::INFINITY } } else if d.to == Spot::Body(me.i) { (NEED - had).max(0.0) } else { f32::INFINITY };
        let arrives = |d: &Deed, much: f32, level: &mut f32, had: &mut f32| if Some(d.to) == me.fire { *level += much; } else if d.to == Spot::Body(me.i) { *had += much; };
        for d in &on { if d.verb == Verb::Stay { hours = (hours + d.much * 30.4).min(cap); } }
        for d in &on { let Spot::Wild(at) = d.from else { continue }; let want = lacks(d, level, had); if want <= 0.0 { continue; } let go = d.much.min(cap - hours); let came = match knows.wild(d.from, d.what, m, &away) { Some(c) => c * far(at), None => { known = false; hours += go; continue; } }; if came <= 0.0 { continue; } let much = (go * came).min(want); hours += much / came; arrives(d, much, &mut level, &mut had); }
        for d in &on { let Spot::Field(_) = d.to else { continue }; let Some(f) = fields.iter_mut().find(|f| f.p.f == d.to) else { continue }; let Some((came, k)) = knows.sown(f.p.at, d.what, m, &away) else { known = false; continue }; let ha = d.much / d.lasts.max(1) as f32; let done = ((cap - hours) / (ha * k.sow).max(1e-3)).min(1.0); hours += ha * k.sow * done; f.p.sown += ha * done * came; }
        for f in &mut fields { let Some((_, k)) = knows.sown(f.p.at, f.what, m, &away).filter(|k| k.1.stays > 0) else { continue }; if k.ripe as usize == m { f.grew = f.p.sown; f.p.stands = f.p.sown; f.p.sown = 0.0; f.took = 0.0; f.left = k.stays; } else if f.left > 0 { f.left -= 1; if f.left == 0 { f.p.stands = 0.0; } } }
        for d in &on { let Spot::Field(_) = d.from else { continue }; let Some(f) = fields.iter_mut().find(|f| f.p.f == d.from) else { continue }; let want = (d.much * f.grew - f.took).min(f.p.stands).min(lacks(d, level, had)); if want <= 0.0 { continue; } let each = knows.sown(f.p.at, f.what, m, &away).map_or(0.0, |k| k.1.reap); let much = want * ((cap - hours) / (want * each).max(1e-3)).min(1.0); hours += much * each; f.took += much; f.p.stands -= much; arrives(d, much, &mut level, &mut had); }
        for d in &on { let Spot::Heap(_) = d.from else { continue }; if d.to == Spot::Body(me.i) && Some(d.from) == me.fire { continue; } let much = if let Spot::Body(_) = d.to { d.much * NEED } else { d.much };
            let much = if Some(d.from) == me.fire { let x = much.min(level); level -= x; x } else { match knows.heap(d.from, m) { Some(c) => (much * c).min(lacks(d, level, had)), None => { known = false; continue; } } }; hours = (hours + much / CARRIED * 0.2).min(cap); if Some(d.from) != me.fire { arrives(d, much, &mut level, &mut had); } }
        level = (level + me.others[m]).max(0.0); let eats = (need - had).max(0.0).min(level); level = (level - eats) * (1.0 - me.rots.clamp(0.0, 0.9999)).powf(1.0 / 12.0); hungry = hungry * MENDS + (1.0 - (had + eats) / need).max(0.0);
        let f = -(hurts(hungry, true) + me.kids * hurts(hungry, false) + tires(hours, me.strong) + me.alone); if t < 12 { out.months[t as usize] = f; if t == 11 { out.known = known; } } out.year += 0.5 * f; }
    out
}
