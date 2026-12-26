//! The four changes a way can go through, and nothing else.
use crate::law::Law;
use crate::luck::Luck;
use crate::way::*;

/// One thing done slightly otherwise. `seen`: kinds and marks they have in mind.
pub fn slip(w: &Way, seen: &[Kind], l: &mut Luck) -> Way {
    let mut w = w.clone();
    let any = |l: &mut Luck| if seen.is_empty() { NONE } else { seen[l.below(seen.len())] };
    let j = l.below(w.steps.len());
    let n = w.who.len();
    match l.below(11) {
        // a step is forgotten
        9 => { if w.steps.len() > 1 { w.steps.remove(j); while w.who.len() > 1 { let q = w.who.len() - 1; if w.steps.iter().any(|s| s.by >> q & 1 == 1 || s.to as usize == q) { break; } w.who.pop(); } } return w; }
        // or something more is done with what was in hand
        10 => { let s = w.steps[j]; w.steps.insert(j + 1, Step { deed: DEEDS[l.below(DEEDS.len())], with: if l.chance(0.5) { NONE } else { any(l) }, once: false, ..s }); return w; }
        _ => {}
    }
    let s = &mut w.steps[j];
    match l.below(9) {
        0 | 1 => s.what = any(l),
        2 | 3 => s.with = if l.chance(0.3) { NONE } else { any(l) },
        4 | 5 => s.deed = DEEDS[l.below(DEEDS.len())],
        6 => s.n = [1, 2, 4][l.below(3)],
        7 => s.once = !s.once,
        _ => { if l.chance(0.5) { s.to = l.below(n) as u8 } else { s.by = 1 << l.below(n) } }
    }
    w
}

/// Two ways become one. The second is begun by the first or by another of those who are there anyway.
pub fn join(a: &Way, b: &Way, l: &mut Luck) -> Way {
    let mut w = a.clone();
    let mut map = [0u8; PLACES];
    let mut used = 0u8;
    for q in 0..b.who.len() {
        let free: Vec<u8> = (0..w.who.len() as u8).filter(|x| used >> x & 1 == 0).collect();
        let x = if !free.is_empty() && (q > 0 || l.chance(0.8)) && (q == 0 || l.chance(0.8)) { free[l.below(free.len())] } else { w.who.push(Who { near: b.who[q].near.max(Near::Anyone), ..b.who[q] }); w.who.len() as u8 - 1 };
        used |= 1 << x;
        map[q.min(PLACES - 1)] = x;
        if let Some(m) = w.who.get_mut(x as usize) { if m.holds == NONE { m.holds = b.who[q].holds; } if m.lacks == NONE { m.lacks = b.who[q].lacks; } }
    }
    if w.unless == NONE { w.unless = b.unless; }
    let at_once = l.chance(0.5);
    for (j, s) in b.steps.iter().enumerate() {
        let by = (0..b.who.len()).filter(|q| s.by >> q & 1 == 1).fold(0, |m, q| m | 1u8 << map[q.min(PLACES - 1)]);
        w.steps.push(Step { by, to: map[(s.to as usize).min(PLACES - 1)], once: s.once || (j == 0 && at_once), ..*s });
    }
    w
}

fn makes(s: &Step, law: &Law) -> Option<(Kind, f32)> {
    match s.deed { Deed::Get | Deed::Pick => Some((s.what, s.n as f32)), Deed::Work => law.works.get(&(s.what, s.with)).and_then(|m| *m).map(|m| (m.kind, m.n * s.n as f32)), _ => None }
}
/// Somebody else does part of what one person did; what is needed for it goes from hand to hand.
pub fn split(w: &Way, law: &Law, l: &mut Luck) -> Way {
    let mut w = w.clone();
    let p = l.below(w.who.len());
    let mine: Vec<usize> = (0..w.steps.len()).filter(|&j| w.steps[j].by == 1 << p).collect();
    if mine.is_empty() || w.who.len() >= PLACES { return w; }
    let c = mine[l.below(mine.len())];
    let q = w.who.len() as u8;
    w.who.push(Who { near: Near::Camp, holds: NONE, lacks: NONE });
    let before = w.steps[..c].iter().filter(|s| s.by == 1 << p).filter_map(|s| makes(s, law)).last();
    let after = w.steps[c..].iter().filter(|s| s.by == 1 << p).filter_map(|s| makes(s, law)).last();
    for s in &mut w.steps[c..] { if s.by == 1 << p { s.by = 1 << q; if s.to as usize == p { s.to = q; } } }
    let hand = |k: Kind, n: f32, a: u8, b: u8| Step { by: 1 << a, deed: Deed::Give, what: k, with: NONE, to: b, n: n.clamp(1.0, 8.0) as u8, once: false };
    if let Some((k, n)) = after { w.steps.push(hand(k, n, q, p as u8)); }
    if let Some((k, n)) = before { w.steps.insert(c, hand(k, n, p as u8, q)); }
    w
}

/// Another circle of people: wider, narrower, or only those who bear something, or lack it.
pub fn whom(w: &Way, seen: &[Kind], l: &mut Luck) -> Way {
    let mut w = w.clone();
    let p = l.below(w.who.len());
    let any = |l: &mut Luck| if seen.is_empty() || l.chance(0.4) { NONE } else { seen[l.below(seen.len())] };
    match l.below(6) {
        0 => w.who[p].holds = any(l),
        1 => w.who[p].lacks = any(l),
        2 => w.unless = any(l),
        _ => if p > 0 { let c = w.who[p].near; w.who[p].near = match (c, l.below(3)) { (Near::Close, _) => Near::Camp, (Near::Camp, 0) => Near::Close, (Near::Camp, _) => Near::Anyone, (Near::Anyone, 0) => Near::Angry, (Near::Anyone, _) => Near::Camp, (Near::Angry, _) => Near::Anyone } } else { w.who[p].holds = any(l) },
    }
    w
}
