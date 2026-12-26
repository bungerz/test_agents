//! Looks at a world and never touches it: which ways took root, and which keep each other going.
use crate::way::*;
use crate::world::World;
use std::collections::{BTreeSet, HashMap};

/// What a way needs from outside itself, and what it leaves, over all who take part.
pub fn flow(w: &World, id: WayId) -> (BTreeSet<Kind>, BTreeSet<Kind>) {
    let way = &w.ways.all[id as usize];
    let mut bal: HashMap<Kind, f32> = HashMap::new();
    let (mut need, mut leave) = (BTreeSet::new(), BTreeSet::new());
    for q in &way.who { if q.holds != NONE { need.insert(q.holds); } }
    for s in &way.steps {
        let n = s.n as f32;
        let mut use_ = |bal: &mut HashMap<Kind, f32>, k: Kind, n: f32| { if k >= ANY { return; } let b = bal.entry(k).or_default(); *b -= n; if *b < -1e-3 { need.insert(k); } };
        match s.deed {
            Deed::Get => { if s.with != NONE { use_(&mut bal, s.with, 0.0); if bal[&s.with] <= 0.0 { need.insert(s.with); } } *bal.entry(s.what).or_default() += n; }
            Deed::Work => if let Some(Some(m)) = w.law.works.get(&(s.what, s.with)) {
                use_(&mut bal, s.what, n);
                if s.with != NONE { if m.uses_with { use_(&mut bal, s.with, n); } else if bal.get(&s.with).copied().unwrap_or(0.0) <= 0.0 { need.insert(s.with); } }
                *bal.entry(m.kind).or_default() += m.n * n;
            },
            Deed::Give | Deed::Take => { use_(&mut bal, s.what, n); if s.what < ANY { *bal.entry(s.what).or_default() += n; } }
            Deed::Lay => { use_(&mut bal, s.what, n); if s.what < ANY { if let Some((g, _, _)) = w.law.thing(s.what).grows { leave.insert(g); } } }
            Deed::Pick => { need.insert(s.what); *bal.entry(s.what).or_default() += n; }
            Deed::Mark => { leave.insert(s.what); }
            _ => {}
        }
    }
    for (k, b) in bal { if b > 1e-3 { leave.insert(k); } }
    (need, leave)
}

/// Two ways that need and leave the same, among as many people of the same circle, count as one.
pub type Look = (Vec<Kind>, Vec<Kind>, usize, Near);
pub fn look(w: &World, id: WayId) -> Look {
    let (a, b) = flow(w, id);
    let way = &w.ways.all[id as usize];
    (a.into_iter().collect(), b.into_iter().collect(), (0..way.who.len()).filter(|&q| way.acts(q)).count(), way.who.iter().skip(1).map(|q| q.near).min().unwrap_or(Near::Close))
}

/// The ways at least five people live by just now, by their look.
pub fn rooted(w: &World) -> HashMap<Look, usize> {
    let mut m: HashMap<Look, std::collections::HashSet<u32>> = HashMap::new();
    for (id, (who, _)) in &w.seen.by { m.entry(look(w, *id)).or_default().extend(who); }
    m.into_iter().filter(|x| x.1.len() >= 5).map(|(k, v)| (k, v.len())).collect()
}

/// Sets of ways each of which needs what another of the set leaves: how many ways stand in the largest.
pub fn largest_loop(r: &[Look]) -> usize {
    let n = r.len();
    let next: Vec<Vec<usize>> = (0..n).map(|a| (0..n).filter(|&b| a != b && r[a].1.iter().any(|k| r[b].0.contains(k))).collect()).collect();
    let reach = |a: usize| { let mut s = vec![false; n]; let mut v = vec![a]; while let Some(x) = v.pop() { for &y in &next[x] { if !s[y] { s[y] = true; v.push(y); } } } s };
    let all: Vec<Vec<bool>> = (0..n).map(reach).collect();
    (0..n).map(|a| (0..n).filter(|&b| all[a][b] && all[b][a]).count()).max().unwrap_or(0)
}
