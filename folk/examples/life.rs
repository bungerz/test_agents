//! life <land> <luck> <year> <n> : what a few people do, in full, in that year.
use folk::{deed::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let mut w = World::new(a[0], a[1], Way { tells: true, takes: true });
    let food = |w: &World| (0..w.cells.len()).filter(|c| !w.cells[*c].wild.is_empty()).map(|c| w.cells[c].wild.iter().map(|x| x.had * x.open.iter().filter(|o| **o).count() as f32).sum::<f32>() as i32).collect::<Vec<_>>(); println!("wild food of each stretch, thousand kcal a year (one grown body needs 803): {:?}", food(&w));
    for _ in 0..a[2] { w.year(); println!("{}", w.line()); }
    let who: Vec<usize> = (0..w.p.len()).filter(|i| w.p[*i].on && w.p[*i].grown).collect(); let step = (who.len() / a[3].max(1) as usize).max(1);
    for i in who.into_iter().step_by(step) { let p = &w.p[i]; println!("{i} in {} age {} with {:.1} mouths; heart {:.2?}; felt {:.1}, worth {:.4}, hours {:.1}, hungry {:.2}, fights {}, ate {:.0}", p.cell, w.age(i as u32) / 12, w.mouths(i as u32), p.heart, p.felt, p.worth, p.hours / 365.0, p.hungry, p.fights, p.ate); println!("  in the head a year like this feels {:.1}", w.relive(i as u32, &p.life, p.cell, &[]));
        for d in &p.life { let spot = |s: Spot| match s { Spot::Heap(h) => { let x = &w.heaps[h as usize]; format!("heap {h} (first {}, {:.0} there, {} eat, in {:.0} out {:.0}, ready {:?})", x.first, x.much, x.fires, x.inn.iter().sum::<f32>(), x.out.iter().sum::<f32>(), x.ready.len()) } Spot::Field(f) => { let x = &w.fields[f as usize]; format!("field {f} ({:.1} ha of {}, grew {:.0}, rich {:.0}, first {})", x.ha, x.kind, x.grew, x.rich, x.first) } s => format!("{s:?}") }; println!("     {:?} {} from {} to {} month {} for {} much {:.2} {:?} {}", d.verb, d.what, spot(d.from), spot(d.to), d.month, d.lasts, d.much, d.when, if d.told > 0 { format!("told by {}", w.told[d.told as usize].by) } else { String::new() }); } }
}
