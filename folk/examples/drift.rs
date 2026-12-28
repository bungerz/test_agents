//! drift <land> <years> <show>: heap by heap, what was foreseen for this month against what came. Every difference is a fault in the head or in the bookkeeping.
use folk::{deed::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let mut w = World::new(a[0], 1, Way { tells: true, takes: true }); let (mut inn, mut came, mut over, mut under, mut shown) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0);
    let by = |w: &World, i: u32| -> f32 { w.heaps.iter().map(|h| h.who.iter().filter(|x| x.0 == i).map(|x| x.1).sum::<f32>()).sum() };
    let mut kinds = std::collections::HashMap::<&str, (f32, f32)>::new();
    for _ in 0..a[1] * 12 { w.get_ready(); w.think_now(); w.get_ready(); let m = (w.month % 12) as usize; let plan: Vec<f32> = w.heaps.iter().map(|h| h.inn[m]).collect(); let before: Vec<f32> = w.heaps.iter().map(|h| h.who.iter().map(|x| x.1).sum()).collect(); let n = w.p.len(); let mine: Vec<(f32, f32, f32)> = (0..n as u32).map(|i| (by(&w, i), w.p[i as usize].flow.iter().map(|f| f.1[m]).sum(), 0.0)).collect(); let lives: Vec<(Vec<Deed>, Vec<[f32; 12]>)> = w.p.iter().map(|p| (p.life.clone(), p.part.clone())).collect();
        w.live_month(m); w.month += 1;
        for (h, p) in plan.iter().enumerate() { if !w.heaps[h].on { continue; } let got = w.heaps[h].who.iter().map(|x| x.1).sum::<f32>() - before[h]; inn += p; came += got; over += (p - got).max(0.0); under += (got - p).max(0.0); }
        for i in 0..n { if !w.p[i].on || !w.p[i].grown { continue; } let got = by(&w, i as u32) - mine[i].0; let miss = mine[i].1 - got; let l = &lives[i].0; let k = if l.iter().any(|d| matches!(d.from, Spot::Field(_)) && d.at(m) && d.verb == Verb::Move) { "with harvest" } else if l.iter().any(|d| matches!((d.from, d.to), (Spot::Heap(_), Spot::Heap(_))) && d.at(m)) { "with carrying" } else { "only wild" }; let e = kinds.entry(k).or_default(); e.0 += miss.max(0.0); e.1 += (-miss).max(0.0);
            if miss > 40.0 && shown < a[2] && w.l.chance(0.2) { shown += 1; println!("{i} month {} (m{m}) foreseen to bring {:.0}, brought {:.0}, hours {:.0}", w.month - 1, mine[i].1, got, w.p[i].hours); for (d, p) in l.iter().zip(&lives[i].1) { if d.verb == Verb::Move && d.at(m) && d.to != Spot::Body(i as u32) { println!("    {} {:?} {:?} {:.1} till {:.0} part {:.2} {}", d.what, d.from, d.to, d.much, d.till, p[m], if let Spot::Field(f) = d.from { let x = &w.fields[f as usize]; format!("grew {:.0} stands {:.0} grows {:.0} plan {:?} kind {} sown {}", x.grew, x.stands, x.grows, x.plan, x.kind, x.sown) } else { String::new() }) } } } }
        if w.month % 12 == 0 { w.year_ends(); } }
    println!("foreseen {inn:.0}, came {came:.0}; too much foreseen {over:.0}, too little {under:.0}; by people {kinds:?}");
}
