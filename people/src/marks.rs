//! Marks that last. An edge scratches what is softer than it, and the scratch stays for as long as the thing does.
//! A mind can link anything it sees with anything it thinks: here a mark with one part of a thought. What a mark stands for,
//! whether others take it for the same, and whether it is of any use to anybody is not written anywhere.

use crate::home::*;
use crate::mind::*;
use crate::world::{Shared, Square};
use nature::acts::{Try, ACTS};
use nature::luck::Luck;
use nature::senses::USES;
use nature::things::{DesignId, Form, JOINTS, MAKEABLE, NONE};
use serde::{Deserialize, Serialize};

/// One part of a thought: a thing, a deed, a shape, how much, what for, what grows or runs about.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Part { Thing(DesignId), Deed(u8), Shape(u8), Much(u8), Joined(u8), Air, For(u8), Food(u8), Treated(u8), Sown(u8), Ground(u8), Found(u8), Hunted(u8), Kept(u8) }

/// "When I see this mark I think of that." It takes room in a head as everything does.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Link { pub mark: u16, pub part: Part, pub n: u16, pub last: i32 }

pub const LONG: usize = 9;
/// Marks side by side on one of their things. Where a part of the thought was nothing in particular there is a gap (0).
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Row { pub on: DesignId, pub marks: [u16; LONG], pub by: Id, pub when: i32 }

/// The parts of a thought, in the order in which they think them.
pub fn parts(way: &Way, how: u8) -> [Option<Part>; LONG] {
    let thing = |d: DesignId| if d == NONE { None } else { Some(Part::Thing(d)) };
    let mut p = [None; LONG];
    match *way {
        Way::Make(t) => {
            let at = |v: &[Form], f: Form| v.iter().position(|x| *x == f).unwrap_or(0) as u8;
            p = [Some(Part::Deed(ACTS.iter().position(|a| *a == t.act).unwrap() as u8)), thing(t.on), thing(t.also), thing(t.with), thing(t.fuel),
                if t.form == Form::Lump { None } else { Some(Part::Shape(at(&MAKEABLE, t.form))) }, if t.size == 0 { None } else { Some(Part::Much(t.size)) },
                match JOINTS.iter().position(|j| *j == t.joint) { Some(j) if j > 0 => Some(Part::Joined(j as u8)), _ => None }, if t.air == 1 { None } else { Some(Part::Air) }];
        }
        Way::Use(u, d) => { p[0] = Some(Part::For(u)); p[1] = thing(d); }
        Way::Prep(f, b) => { p[0] = Some(Part::Food(f)); p[1] = Some(Part::Treated(b)); }
        Way::Field(x) => { p[0] = Some(Part::Sown(x)); if how != 0 { p[1] = Some(Part::Ground(how)); } }
        Way::Get(Src::Part(x)) => p[0] = Some(Part::Found(x)),
        Way::Get(Src::Beast(x)) => p[0] = Some(Part::Hunted(x)),
        Way::Keep(x) => p[0] = Some(Part::Kept(x)),
    }
    p
}
/// The thought that has these parts, if there is one.
fn thought(p: &[Option<Part>; LONG]) -> Option<(Way, u8)> {
    let thing = |i: usize| match p[i] { None => Some(NONE), Some(Part::Thing(d)) => Some(d), _ => None };
    Some(match p[0]? {
        Part::Deed(a) => {
            let mut t = Try::new(ACTS[a as usize], thing(1)?);
            if t.on == NONE { return None; }
            t.also = thing(2)?;
            t.with = thing(3)?;
            t.fuel = thing(4)?;
            t.form = match p[5] { None => Form::Lump, Some(Part::Shape(f)) => MAKEABLE[f as usize], _ => return None };
            t.size = match p[6] { None => 0, Some(Part::Much(n)) => n, _ => return None };
            t.joint = match p[7] { None => JOINTS[0], Some(Part::Joined(j)) => JOINTS[j as usize], _ => return None };
            t.air = match p[8] { None => 1, Some(Part::Air) => 0, _ => return None };
            (Way::Make(t), 0)
        }
        Part::For(u) => match thing(1)? { NONE => return None, d => (Way::Use(u, d), 0) },
        Part::Food(f) => match p[1] { Some(Part::Treated(b)) => (Way::Prep(f, b), 0), _ => return None },
        Part::Sown(x) => (Way::Field(x), match p[1] { None => 0, Some(Part::Ground(h)) => h, _ => return None }),
        Part::Found(x) => (Way::Get(Src::Part(x)), 0),
        Part::Hunted(x) => (Way::Get(Src::Beast(x)), 0),
        Part::Kept(x) => (Way::Keep(x), 0),
        _ => return None,
    })
}

/// They look at a row of marks. What comes to their mind?
pub fn look_at(s: &Shared, sq: &Square, h: &mut Home, r: &Row) -> bool {
    let mut p = [None; LONG];
    let mut dark = None;
    for (i, m) in r.marks.iter().enumerate() {
        if *m == 0 { continue; }
        match h.links.iter().find(|x| x.mark == *m) {
            Some(x) => p[i] = Some(x.part),
            // More than one mark that says nothing to them, and the whole says nothing to them.
            None if dark.is_none() => dark = Some(i),
            None => return false,
        }
    }
    if let Some(i) = dark {
        // All but one remind them of the same one thing they know: then this one may stand for what is missing.
        if r.marks.iter().filter(|m| **m != 0).count() < 2 { return false; }
        let mut found = None;
        for k in &h.know {
            let q = parts(&k.way, k.how);
            if q[i].is_some() && (0..LONG).all(|j| j == i || q[j] == p[j]) { if found.is_some() { return false; } found = q[i]; }
        }
        if let Some(part) = found { link(h, r.marks[i], part, s.now); }
        return false;
    }
    let Some((way, how)) = thought(&p) else { return false };
    for x in &mut h.links { if r.marks.contains(&x.mark) { x.n = x.n.saturating_add(1); x.last = s.now; } }
    if h.knows(&way).is_some() { return false; }
    // Nobody tells them how good it is or how long it takes. They will see.
    let mut k = Known { from: if r.by == h.id { 0 } else { r.by }, how, good: 0.3, ..Known::new(way, 300.0, s.now) };
    match way {
        // What comes of it nobody tells them either: they set out to do it, and see.
        Way::Make(t) => {
            // Once is enough, for as long as they remember it.
            if h.next.is_none() && !h.tried.contains(&t) {
                if h.tried.len() >= 16 { h.tried.remove(0); }
                h.tried.push(t);
                h.next = Some((t, (0..USES).max_by(|a, b| h.wish[*a].partial_cmp(&h.wish[*b]).unwrap()).unwrap() as u8));
            }
            return false;
        }
        Way::Use(u, _) => k.v = [(h.speed[u as usize] * 1.1).max(nature::senses::without(u as usize) * 1.1); 4],
        Way::Prep(f, b) => match crate::craft::prepared(s, &sq.place, h, f as usize, b) { Some(x) => k.v = [x.0; 4], None => return false },
        Way::Field(_) => k.v = [h.margin; 4],
        Way::Get(_) | Way::Keep(_) => {}
    }
    h.know.push(k);
    h.stale = true;
    true
}
/// From now on this mark brings that to mind.
pub fn link(h: &mut Home, mark: u16, part: Part, now: i32) {
    if h.links.iter().any(|x| x.mark == mark || x.part == part) { return; }
    h.links.push(Link { mark, part, n: 1, last: now });
}

/// How many marks fit on a thing, and how long one takes, with the best edge they have for it.
fn room(s: &Shared, h: &Home, d: DesignId) -> Option<(usize, f32)> {
    let t = &s.nature.t;
    let hard = s.nature.m.get(t.stuff_of(d)?).p.hard;
    let c = &t.get(d).can;
    let edge = h.items.iter().filter(|x| x.d != d).map(|x| &t.get(x.d).can).filter(|c| c.edge > 0.2 || c.point > 0.2).map(|c| c.edge_hard).fold(0.0, f32::max);
    if c.bendy > 0.5 || c.bind > 0.0 || edge <= hard { return None; }
    // A mark takes about three centimetres each way.
    Some(((c.long * c.wide.max(0.03) / 0.001) as usize, 0.05 + 0.25 * hard / edge))
}

/// With time left: scratch what is on one's mind into something that lies there, and look at what others and they themselves once scratched.
pub fn season(s: &Shared, sq: &mut Square, h: &mut Home, left: &mut f32, l: &mut Luck) {
    if !s.opts.marks { return; }
    // The marks go where the thing goes, and when it breaks or rots they are gone.
    if s.opts.cut.marks { h.rows.clear(); }
    if !h.rows.is_empty() { let v: Vec<DesignId> = h.items.iter().map(|x| x.d).collect(); h.rows.retain(|r| v.contains(&r.on)); }
    h.links.retain(|x| s.now - x.last < 16 + 8 * x.n.min(20) as i32);
    let mut new = 0;
    for _ in 0..3.min(h.rows.len()) {
        let r = h.rows[l.below(h.rows.len())];
        let before = h.next;
        new += look_at(s, sq, h, &r) as u32;
        if h.next != before { if let Some((t, u)) = h.next {
            // Nobody ever did this: it takes some preparing.
            if s.nature.known(&t).is_none() { sq.asked.push(t); continue; }
            h.next = None;
            crate::craft::see(s, sq, h, &t, u as usize, left, l, false);
            new += h.knows(&Way::Make(t)).is_some() as u32;
        } }
    }
    if new > 0 { useful(h); h.forget(s.now, s.opts.hands); }
    sq.log.read += new;
    h.marking *= 0.985;
    if *left < 15.0 || h.know.is_empty() || !l.chance(0.02 * h.curious(s.now) + 0.5 * h.marking) { return; }
    // What does them most good is most on their mind.
    let k = (0..3).map(|_| h.know[l.below(h.know.len())]).max_by(|a, b| a.good.partial_cmp(&b.good).unwrap()).unwrap();
    let p = parts(&k.way, k.how);
    let n = p.iter().flatten().count();
    let mut on: Option<(DesignId, f32)> = None;
    for _ in 0..4 {
        let Some(x) = l.pick(&h.items) else { break };
        let there: usize = h.rows.iter().filter(|r| r.on == x.d).map(|r| r.marks.iter().filter(|m| **m != 0).count()).sum();
        if let Some((fit, hours)) = room(s, h, x.d) { if fit >= there + n { on = Some((x.d, hours)); break; } }
    }
    let Some((on, hours)) = on else { return };
    let mut marks = [0u16; LONG];
    for (i, x) in p.iter().enumerate() {
        let Some(x) = x else { continue };
        marks[i] = match h.links.iter().find(|y| y.part == *x) {
            Some(y) => y.mark,
            // They have none for it yet: whatever the hand does. It may look like one that means something else to others.
            None => {
                let mut m = 1 + l.below(4000) as u16;
                while h.links.iter().any(|y| y.mark == m) { m = 1 + l.below(4000) as u16; }
                link(h, m, *x, s.now);
                m
            }
        };
    }
    *left -= hours * n as f32;
    h.used += hours * n as f32;
    if h.rows.iter().any(|r| r.marks == marks) { return; }
    if h.rows.len() >= 24 { h.rows.remove(0); }
    h.rows.push(Row { on, marks, by: h.id, when: s.now });
    sq.log.marked += 1;
    h.forget(s.now, s.opts.hands);
}
/// It brought something to mind that they did not know, or had forgotten.
fn useful(h: &mut Home) { h.marking += 0.3 * (1.0 - h.marking); }

/// They see the marks on the things of others.
pub fn see(s: &Shared, sq: &Square, h: &mut Home, o: &Home, l: &mut Luck) -> u32 {
    if !s.opts.marks || o.rows.is_empty() { return 0; }
    let mut new = 0;
    for _ in 0..6.min(o.rows.len()) {
        let r = o.rows[l.below(o.rows.len())];
        new += look_at(s, sq, h, &r) as u32;
    }
    if new > 0 { useful(h); }
    new
}
/// Strange marks on somebody's things. The curious ask what they are, and are shown what whoever lives there thinks of when they see them.
pub fn ask(s: &Shared, h: &Home, o: &Home, l: &mut Luck) -> Option<Known> {
    if !s.opts.marks || o.rows.is_empty() || !l.chance(0.5 * h.curious(s.now)) { return None; }
    let r = o.rows[l.below(o.rows.len())];
    if r.marks.iter().all(|m| *m == 0 || h.links.iter().any(|x| x.mark == *m)) { return None; }
    let mut p = [None; LONG];
    for (i, m) in r.marks.iter().enumerate() { if *m != 0 { p[i] = Some(o.links.iter().find(|x| x.mark == *m)?.part); } }
    let (way, _) = thought(&p)?;
    o.know.iter().find(|k| k.way == way).copied()
}
/// Children take the marks of their parents for what these take them for.
pub fn grew_up_with(h: &mut Home, o: &Home, l: &mut Luck) {
    for x in &o.links { if l.chance(0.93) && !h.links.iter().any(|y| y.mark == x.mark || y.part == x.part) { h.links.push(*x); } }
    h.marking = h.marking.max(o.marking);
}
/// Somebody shows how a thing is done while the marks for it are before their eyes. Some of it sticks, now and then wrongly.
pub fn shown_with(s: &Shared, h: &mut Home, o: &Home, k: &Known, l: &mut Luck) {
    if !s.opts.marks || o.rows.is_empty() { return; }
    let p = parts(&k.way, k.how);
    let mark = |x: &Part| o.links.iter().find(|y| y.part == *x).map(|y| y.mark);
    let row: [u16; LONG] = std::array::from_fn(|i| p[i].as_ref().and_then(mark).unwrap_or(0));
    if !o.rows.iter().any(|r| r.marks == row) { return; }
    for i in 0..LONG {
        if row[i] == 0 || !l.chance(0.6) { continue; }
        let part = if l.chance(0.03) { p[l.below(LONG)] } else { p[i] };
        if let Some(part) = part { link(h, row[i], part, s.now); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;
    use nature::acts::Act;

    /// A world, and three homes: one that has a row of marks for how a thing is made, one that knows all of these marks, one that knows none.
    fn three() -> (World, Vec<Home>, Way) {
        let mut w = World::new(7, 8, 2, Default::default());
        let n = &mut w.s.nature;
        let (stone, bone) = (n.m.id("flint"), n.m.id("bone"));
        let (on, blade) = (n.piece(bone, Form::Sheet, 6, 0, 0, 0), n.piece(stone, Form::Flake, 3, 8, 0, 0));
        let rock = n.piece(stone, Form::Lump, 6, 0, 0, 0);
        let ground = n.t.bulk(&n.m, stone);
        let t = Try { form: Form::Flake, size: 2, with: rock, ..Try::new(Act::Strike, ground) };
        n.attempt(&t).unwrap();
        let gives = { let i = n.known(&t).unwrap().unwrap(); n.outcome(i).made[0].0 };
        let now = w.s.now;
        let mut h: Vec<Home> = w.homes().take(1).cloned().collect();
        h[0].know.clear();
        h[0].items.clear();
        h.push(h[0].clone());
        h.push(h[0].clone());
        let way = Way::Make(t);
        h[0].know.push(Known { gives, good: 1.0, ..Known::new(way, 3.0, now) });
        h[0].add_item(on, 1.0);
        h[0].add_item(blade, 1.0);
        h[0].marking = 1.0;
        for p in &mut h[0].who { p.curious = 1.0; }
        (w, h, way)
    }
    #[test]
    fn a_thought_and_its_parts_are_the_same() {
        let (_, h, way) = three();
        for (w, how) in [(way, 0), (Way::Use(3, 5), 0), (Way::Field(6), 9), (Way::Prep(4, 5), 0), (Way::Get(Src::Beast(2)), 0), (Way::Keep(1), 0)] {
            assert_eq!(thought(&parts(&w, how)), Some((w, how)));
        }
        assert!(h[0].knows(&way).is_some());
    }
    /// What one of them scratched brings it to the mind of whoever links the same marks with the same things, and to nobody else.
    #[test]
    fn marks_say_something_only_to_those_who_know_them() {
        let (mut w, mut h, way) = three();
        let i = h[0].sq as usize;
        let mut sq = std::mem::take(&mut w.sq[i]);
        let mut l = Luck::new(3, 3, 3, 3);
        for _ in 0..40 { let mut left = 200.0; season(&w.s, &mut sq, &mut h[0], &mut left, &mut l); }
        assert_eq!(h[0].rows.len(), 1, "the same thing is not scratched twice");
        let (a, b) = h.split_at_mut(1);
        assert_eq!(see(&w.s, &sq, &mut b[0], &a[0], &mut l), 0);
        assert!(b[0].knows(&way).is_none());
        // Of all marks but one they know what they stand for: that is not enough.
        b[1].links = a[0].links[1..].to_vec();
        assert_eq!(see(&w.s, &sq, &mut b[1], &a[0], &mut l), 0);
        b[1].links = a[0].links.clone();
        see(&w.s, &sq, &mut b[1], &a[0], &mut l);
        let Way::Make(t) = way else { panic!() };
        assert_eq!(b[1].next.map(|x| x.0), Some(t), "they set out to do it");
        assert!(b[1].knows(&way).is_none(), "nobody told them what comes of it");
        assert!(b[0].next.is_none());
        b[1].next = None;
        see(&w.s, &sq, &mut b[1], &a[0], &mut l);
        assert!(b[1].next.is_none(), "they do not try the same again and again");
        b[1].know = a[0].know.clone();
        // To whoever thinks something else at one of these marks they say something else, or nothing.
        b[0].links = a[0].links.clone();
        let x = b[0].links.iter().position(|x| matches!(x.part, Part::Shape(_))).unwrap();
        b[0].links[x].part = Part::Deed(1);
        assert_eq!(see(&w.s, &sq, &mut b[0], &a[0], &mut l), 0);
        // Whoever knows the thing itself can work out the one mark that is missing.
        b[1].links.remove(0);
        see(&w.s, &sq, &mut b[1], &a[0], &mut l);
        assert_eq!(b[1].links.len(), a[0].links.len());
    }
    /// The marks are gone when the thing is.
    #[test]
    fn marks_go_with_the_thing() {
        let (mut w, mut h, _) = three();
        let i = h[0].sq as usize;
        let mut sq = std::mem::take(&mut w.sq[i]);
        let mut l = Luck::new(3, 3, 3, 3);
        for _ in 0..40 { let mut left = 200.0; season(&w.s, &mut sq, &mut h[0], &mut left, &mut l); }
        assert_eq!(h[0].rows.len(), 1);
        h[0].items.clear();
        season(&w.s, &mut sq, &mut h[0], &mut 0.0, &mut l);
        assert!(h[0].rows.is_empty());
    }
    /// Flint scratches bone. Bone does not scratch flint, and nobody scratches a cord.
    #[test]
    fn only_what_is_harder_leaves_a_scratch() {
        let (mut w, mut h, _) = three();
        let (on, blade) = (h[0].items[0].d, h[0].items[1].d);
        assert!(room(&w.s, &h[0], on).unwrap().0 >= 9);
        assert!(room(&w.s, &h[0], blade).is_none());
        let n = &mut w.s.nature;
        let id = n.m.id("bast fibre");
        let cord = n.piece(id, Form::Cord, 5, 0, 0, 0);
        h[0].add_item(cord, 1.0);
        assert!(room(&w.s, &h[0], cord).is_none());
    }
}
