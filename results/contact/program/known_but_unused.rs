use people::{world::World, mind::Way}; use nature::{senses::*, things::*};
fn main() { for f in std::env::args().skip(1) {
    let w = World::from_bytes(&std::fs::read(&f).unwrap()); let n = &w.s.nature; let homes: Vec<_> = w.homes().collect();
    let mut made = std::collections::HashSet::new(); for h in &homes { for k in &h.know { if k.gives != NONE { made.insert(k.gives); } } for i in &h.items { made.insert(i.d); } }
    println!("{f}: {} homes, {} different things known to somebody alive", homes.len(), made.len());
    for u in [5usize, 8, 11, 15, 17, COOK, OVEN] {
        let good = |d: DesignId| { let t = n.t.get(d); yields(&n.m, t.shape, &t.can, &t.speed, u) };
        let v: Vec<DesignId> = made.iter().copied().filter(|&d| good(d) > without(u) * 1.05).collect();
        let best = v.iter().copied().max_by(|a, b| good(*a).partial_cmp(&good(*b)).unwrap());
        let know = homes.iter().filter(|h| h.know.iter().any(|k| matches!(k.way, Way::Use(x, _) if x as usize == u))).count();
        let have = homes.iter().filter(|h| h.speed[u] > without(u) * 1.05).count();
        println!("   {:18} good for it: {:4} things; homes that know one {:5}, that have one {:5}; mean wish {:.1}; best {}", USE_NAMES[u], v.len(), know, have, homes.iter().map(|h| h.wish[u]).sum::<f32>() / homes.len() as f32, best.map_or("-".into(), |d| format!("{} ({:.2})", n.name(d), good(d))));
    }
    let clay = made.iter().filter(|&&d| n.name(d).contains("clay")).count(); let baked = made.iter().filter(|&&d| { let x = n.name(d); x.contains("baked") || x.contains("pottery") || x.contains("fired") || x.contains("burnt") }).count();
    let metal: Vec<String> = made.iter().map(|&d| n.name(d)).filter(|x| ["copper", "bronze", "iron", "steel", "tin", "lead", "gold"].iter().any(|m| x.split(|c: char| !c.is_alphanumeric()).any(|q| q == *m))).take(5).collect();
    println!("   with clay in it {clay}, burnt or baked {baked}, metal {metal:?}");
} }
