//! How ideas come up, and how one is chosen. Blind to what a deed is good for: ideas come by luck, out of what one sees around, and what somebody lives.
//! This file can't look into nature or into the world. It only gets what the trait `Around` shows.
use crate::{deed::*, given::*};
use earth::luck::Luck;

/// What somebody can see around: who and what is there. Nothing about what it is good for.
pub trait Around {
    fn people(&self, cell: u16) -> &[u32];
    /// Somebody who does something and lives here, or somebody within so many kilometres.
    fn somebody(&self, l: &mut Luck, who: u32, cell: u16, far: i32) -> Option<u32>;
    fn lives_in(&self, who: u32) -> u16;
    fn life(&self, who: u32) -> &[Deed];
    fn wild(&self, cell: u16) -> (u16, Vec<u8>);
    fn seeds(&self, cell: u16) -> &[u8];
    fn heaps(&self, cell: u16) -> &[u32];
    fn fields(&self, cell: u16) -> &[u32];
    fn kind(&self, field: u32) -> u8;
    fn nearby(&self, l: &mut Luck, cell: u16, far: i32) -> u16;
    fn there_from(&self, spot: u16, from: u16, to: u16) -> u16;
    fn eats(&self, who: u32) -> Option<Spot>;
    fn asked(&self, who: u32, cell: u16) -> Vec<(u32, Deed)>;
}
/// A life somebody could live, where, and what they would ask others.
#[derive(Clone)]
pub struct Idea { pub life: Vec<Deed>, pub cell: u16, pub ask: Option<(Deed, Spot)> }

fn between(l: &mut Luck, x: (f32, f32)) -> f32 { x.0 * (x.1 / x.0).powf(l.unit()) }
fn any_of<T: Copy>(l: &mut Luck, v: &[T]) -> Option<T> { if v.is_empty() { None } else { Some(v[l.below(v.len())]) } }

fn heap(w: &impl Around, l: &mut Luck, i: u32, cell: u16) -> Spot {
    match l.below(3) { 0 => w.eats(i).unwrap_or(Spot::Heap(NEW)), 1 => Spot::Heap(NEW), _ => { let c = if l.chance(0.5) { cell } else { w.nearby(l, cell, KNOWS) }; any_of(l, w.heaps(c)).map_or(Spot::Heap(NEW), Spot::Heap) } }
}
/// How things stand, as something a deed can wait for.
fn when(l: &mut Luck) -> If { let above = l.chance(0.5); match l.below(3) { 0 => If { see: See::Hungry, above, x: l.unit() }, 1 => If { see: See::Lies, above, x: between(l, LIES) }, _ => If { see: See::People, above, x: between(l, CROWD) } } }
/// Somebody, by what one can see of them.
fn whom(l: &mut Luck, asked: &[u32]) -> If { let above = l.chance(0.5); match l.below(5) { 0 => ALWAYS, 1 => If { see: See::Close, above, x: l.unit() }, 2 => If { see: See::PutIn, above, x: between(l, PUTS) }, 3 => If { see: See::Here, above, x: 0.5 }, _ => match any_of(l, asked) { Some(t) => If { see: See::Asked(t), above, x: 0.5 }, None => ALWAYS } } }

/// A deed by luck. Every form comes as often as every other. `from`: it goes on with what lies there.
pub fn any_deed(w: &impl Around, l: &mut Luck, i: u32, cell: u16, from: Option<Spot>) -> Option<Deed> {
    let (m, n) = (l.below(12), 1 + l.below(12)); let whose = |l: &mut Luck| if l.chance(0.5) { Spot::Body(i) } else { any_of(l, w.people(cell)).map_or(Spot::Body(i), Spot::Body) };
    let to = |l: &mut Luck| if l.chance(0.5) { heap(w, l, i, cell) } else { whose(l) };
    let form = match from { Some(Spot::Field(_)) => 2, Some(Spot::Heap(_)) => 3, _ => l.below(8) };
    let mut d = match form {
        0 => { let how = l.below(3); let c = if how < 2 { cell } else { w.nearby(l, cell, KNOWS) }; let (at, kinds) = w.wild(c); Deed::new(Verb::Move, any_of(l, &kinds)?, Spot::Wild(if how == 0 { AROUND } else { at }), to(l), m, n, between(l, OUT)) }
        1 => { let kind = any_of(l, w.seeds(cell))?; let old = any_of(l, w.fields(cell)).filter(|f| w.kind(*f) == kind); Deed::new(Verb::Move, kind, Spot::None, Spot::Field(if l.chance(0.5) { old.unwrap_or(NEW) } else { NEW }), m, n, between(l, SOWS)) }
        2 => { let (f, kind) = match from { Some(Spot::Field(NEW)) => (NEW, 0), Some(Spot::Field(f)) => (f, w.kind(f)), _ => { let f = any_of(l, w.fields(cell))?; (f, w.kind(f)) } }; Deed::new(Verb::Move, kind, Spot::Field(f), to(l), m, n, between(l, PART)) }
        3 | 4 => { let h = from.unwrap_or_else(|| heap(w, l, i, cell)); let t = if form == 4 { whose(l) } else { to(l) }; let much = if let Spot::Body(_) = t { between(l, PART) } else { between(l, CARRY) }; Deed::new(Verb::Move, 0, h, t, m, n, much) }
        5 => Deed::new(Verb::Stay, 0, Spot::None, spot(w, l, i, cell), m, n, between(l, STAYS)),
        6 => { let asked: Vec<u32> = w.life(i).iter().filter(|d| d.verb == Verb::Say).map(|d| d.told).collect(); let mut d = if l.chance(0.5) { Deed::new(Verb::Press, 0, spot(w, l, i, cell), Spot::None, m, n, 1.0) } else { Deed::new(Verb::Press, 0, Spot::None, if l.chance(0.5) { Spot::Place(cell) } else { any_of(l, w.people(cell)).filter(|o| *o != i).map(Spot::Body)? }, m, n, 1.0) }; d.whom = whom(l, &asked); d }
        _ => match l.below(3) { 0 => Deed::new(Verb::Go, 0, Spot::None, Spot::None, m, n, 1.0), 1 => Deed::new(Verb::Go, 0, Spot::None, Spot::Place(w.nearby(l, cell, KNOWS)), m, n, 1.0), _ => Deed::new(Verb::Go, 0, Spot::None, any_of(l, w.people(cell)).filter(|o| *o != i).map(Spot::Body)?, 0, 12, 1.0) },
    };
    if d.from == d.to { return None; }
    if d.verb == Verb::Move && matches!(d.to, Spot::Heap(_)) && l.chance(0.5) { d.till = between(l, TILL); } if d.verb == Verb::Go && !d.after() || l.chance(0.2) { d.when = when(l); } d.dares = l.chance(0.5); Some(d)
}
fn spot(w: &impl Around, l: &mut Luck, i: u32, cell: u16) -> Spot { match l.below(4) { 0 => Spot::Place(cell), 1 => any_of(l, w.fields(cell)).map_or(Spot::Place(cell), Spot::Field), 2 => any_of(l, w.heaps(cell)).map_or(Spot::Place(cell), Spot::Heap), _ => w.eats(i).unwrap_or(Spot::Place(cell)) } }
/// Up to three deeds by luck, each going on with what the one before left.
fn chain(w: &impl Around, l: &mut Luck, i: u32, cell: u16) -> Vec<Deed> { let mut v: Vec<Deed> = vec![]; for _ in 0..1 + l.below(3) { let from = v.last().map(|d| d.to).filter(|s| matches!(s, Spot::Field(_) | Spot::Heap(_))); let Some(mut d) = any_deed(w, l, i, cell, from) else { continue }; if d.from == Spot::Field(NEW) { if let Some(o) = v.iter().find(|o| o.to == Spot::Field(NEW)) { d.what = o.what; } } v.push(d); } v }

/// Somebody's life as one's own: with the same heaps and fields, or with new ones of one's own, as luck will have it. In another place always with new ones.
pub fn as_mine(w: &impl Around, l: &mut Luck, i: u32, o: u32, life: &[Deed], from: u16, to: u16) -> Vec<Deed> {
    let same = from == to && (o == i || l.chance(0.5)); let mut v = vec![];
    for d in life { let mut d = *d; if d.verb == Verb::Say || matches!(d.when.see, See::Asked(_)) || matches!(d.whom.see, See::Asked(_)) { if o != i { continue; } } if o != i { d.told = 0; } let mut ok = true;
        for s in [&mut d.from, &mut d.to] { *s = match *s { Spot::Body(b) if b == o => Spot::Body(i), Spot::Body(b) if b == i => { ok = false; *s }
            Spot::Heap(_) if !same => Spot::Heap(NEW), Spot::Field(f) if !same => { if f != NEW { d.what = w.kind(f); } Spot::Field(NEW) } Spot::Place(c) if c == from && d.verb != Verb::Go => Spot::Place(to),
            Spot::Wild(c) if from != to && c != AROUND => { let (at, kinds) = w.wild(w.there_from(c, from, to)); if !kinds.contains(&d.what) { match any_of(l, &kinds) { Some(k) => d.what = k, None => ok = false } } Spot::Wild(at) } s => s }; }
        if ok && d.from != d.to || ok && d.from == Spot::None { v.push(d); } }
    v
}
/// Not more than there can be: of a mouth or a harvest all of it, of a day its hours.
fn can_be(d: &mut Deed) { if matches!(d.to, Spot::Body(_)) && !matches!(d.from, Spot::Wild(_)) || matches!(d.from, Spot::Field(_)) { d.much = d.much.min(1.0); } if d.verb == Verb::Stay { d.much = d.much.min(DAY); } if matches!(d.from, Spot::Wild(_)) { d.much = d.much.min(DAY * 30.0); } }
/// Copied, and not quite right: the same small slips for every deed. Whom one follows one doesn't forget.
pub fn slips(l: &mut Luck, life: &mut Vec<Deed>) {
    life.retain(|d| d.after() || !l.chance(COPIES.1)); for d in life.iter_mut() { if d.after() { continue; } let mut off = |x: &mut f32| *x *= (COPIES.0 * l.bell()).exp(); off(&mut d.much); if d.till.is_finite() { off(&mut d.till); } if d.when.see != See::Any { off(&mut d.when.x); } can_be(d);
        if d.lasts < 12 { if l.chance(COPIES.1) { d.month = (d.month + if l.chance(0.5) { 1 } else { 11 }) % 12; } if l.chance(COPIES.1) { d.lasts = (d.lasts as i32 + if l.chance(0.5) { 1 } else { -1 }).clamp(1, 12) as u8; } } }
}
/// Something that comes to mind: a life one step from one that somebody lives. Each kind of idea comes equally often.
pub fn idea(w: &impl Around, l: &mut Luck, i: u32, cell: u16, was: &[Deed], tells: bool) -> Option<Idea> {
    let mut life = w.life(i).to_vec(); let n = life.len(); let same = |life: Vec<Deed>| Some(Idea { life, cell, ask: None });
    match l.below(9) {
        0 if n > 0 => { life.remove(l.below(n)); same(life) }
        1 if n > 0 => { let d = &mut life[l.below(n)]; match l.below(6) { 0 | 1 => { d.much *= 2f32.powf(l.bell()); can_be(d); }
            2 => d.till = if d.till.is_finite() { d.till * 2f32.powf(l.bell()) } else { between(l, TILL) }, 3 => { d.month = l.below(12) as u8; d.lasts = 1 + l.below(12) as u8; } 4 => d.dares = !d.dares, _ => { if d.when.see != See::Any && l.chance(0.5) { d.when.x *= 2f32.powf(l.bell()); } else { d.when = if d.when.see == See::Any { when(l) } else { ALWAYS }; } } } same(life) }
        2 => { let o = w.somebody(l, i, cell, 0)?; let mut theirs = as_mine(w, l, i, o, w.life(o), cell, cell); slips(l, &mut theirs); let d = any_of(l, &theirs)?; life.push(d);
            // and what they do with what it leaves, or not
            if l.chance(0.5) && d.to != Spot::None { if let Some(x) = theirs.iter().find(|x| x.from == d.to && **x != d) { life.push(*x); } } same(life) }
        3 => { let far = if l.chance(0.5) { 0 } else { KNOWS }; let o = w.somebody(l, i, cell, far)?; let at = w.lives_in(o); let mut theirs = as_mine(w, l, i, o, w.life(o), at, at); slips(l, &mut theirs); Some(Idea { life: theirs, cell: at, ask: None }) }
        4 => { let at = w.nearby(l, cell, KNOWS); if at == cell { return None; } life.retain(|d| !d.after()); Some(Idea { life: as_mine(w, l, i, i, &life, cell, at), cell: at, ask: None }) }
        5 => { life.extend(chain(w, l, i, cell)); same(life) }
        6 if !was.is_empty() => same(was.to_vec()),
        7 => { let (t, d) = any_of(l, &w.asked(i, cell))?; if life.iter().any(|x| x.told == t) { return None; } life.push(Deed { told: t, ..d }); same(life) }
        8 if tells => { let one = w.somebody(l, i, cell, 0)?; let to = if l.chance(0.5) { Spot::Body(one) } else { Spot::Place(cell) };
            // what one could ask for: something by luck, or something one does oneself; and perhaps a deed of one's own that waits for it
            let ask = if l.chance(0.5) { any_deed(w, l, i, cell, None)? } else { any_of(l, &life)? }; if ask.verb == Verb::Say || [ask.from, ask.to].iter().any(|s| matches!(s, Spot::Heap(NEW) | Spot::Field(NEW))) { return None; }
            life.push(Deed { told: NEW, ..Deed::new(Verb::Say, 0, Spot::None, to, 0, 12, 1.0) });
            if l.chance(0.5) { let mut d = any_deed(w, l, i, cell, None)?; let c = If { see: See::Asked(NEW), above: l.chance(0.5), x: 0.5 }; if d.verb == Verb::Press { d.whom = c; } else { d.when = c; } life.push(d); } Some(Idea { life, cell, ask: Some((ask, to)) }) }
        _ => None,
    }
}

/// What one thinks of when one thinks one's life over: so many ideas, each one step from a life somebody lives. The one that looks best, if it looks better than going on; how that looks comes with it.
pub fn think(w: &impl Around, l: &mut Luck, i: u32, cell: u16, was: &[Deed], ideas: usize, tells: bool, stay: f32, mut say: impl FnMut(&Idea) -> f32) -> (Option<Idea>, f32) {
    let (mut best, mut at) = (stay, None); for _ in 0..ideas { let Some(x) = idea(w, l, i, cell, was, tells) else { continue }; if x.life.len() > DEEDS { continue; } let g = say(&x); if g > best { best = g; at = Some(x); } } (at, best)
}
/// Something new, small: the deeds of some idea that one doesn't do yet, with a tenth of what they would take, beside the life one has. Out there also where one doesn't live; what it brings goes where one eats.
pub fn small(w: &impl Around, l: &mut Luck, i: u32, cell: u16, was: &[Deed], tells: bool) -> Option<(Vec<Deed>, Option<(Deed, Spot)>)> {
    let x = idea(w, l, i, cell, was, tells)?; let life = w.life(i); let fire = w.eats(i); let mut v = vec![];
    for d in x.life { let mut d = d; if x.cell != cell && !matches!(d.from, Spot::Wild(_)) { continue; } if let Some(f) = fire { for s in [&mut d.from, &mut d.to] { if *s == Spot::Heap(NEW) { *s = f; } } } if life.contains(&d) || d.from == d.to && d.from != Spot::None { continue; }
        match (d.verb, d.from, d.to) { (Verb::Move, Spot::Field(_), _) => {} (Verb::Move | Verb::Stay, ..) => d.much *= TRY, _ => {} } if d.verb == Verb::Move && matches!(d.from, Spot::Wild(_) | Spot::Field(_)) { d.till = f32::INFINITY; } v.push(d); }
    if v.is_empty() || v.len() > 3 { None } else { Some((v, x.ask)) }
}
