//! small <from> <to> <years without ideas> <years with> <ideas>...: do small children live, and who looks after them? Only looks.
use folk::{deed::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    for &ideas in &a[4..] { let r: Vec<[f64; 10]> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: 0, tells: true, others: true }); for _ in 0..a[2] { w.year(); } w.way.ideas = ideas; w.count = Count::default(); let mut o = [0.0; 10];
            for _ in 0..a[3] * 12 { let was: Vec<u8> = w.p.iter().map(|p| if !p.on { 0 } else if w.month - p.born >= 14 * 12 { 3 } else if w.month - p.born < 60 { 1 } else { 2 }).collect(); w.month_goes();
                for (i, x) in was.iter().enumerate() { let p = &w.p[i]; if *x == 0 { continue; } let k = *x as usize - 1; o[k] += 1.0; if !p.on && p.hungry > folk::given::lasts(p.size) { o[3 + k] += 1.0; }
                    if *x == 1 && p.on && p.guide != NOBODY { let fire = w.fire(p.guide); if let Some(Spot::Heap(h)) = fire { let n = w.p.iter().enumerate().filter(|(j, q)| *j as u32 != p.guide && q.on && w.month - q.born >= 14 * 12 && q.life.iter().any(|d| d.verb == Verb::Move && d.from != Spot::Heap(h) && (d.to == Spot::Heap(h) || d.to == Spot::Body(i as u32)))).count(); o[7] += 1.0; o[8] += (n > 0) as u8 as f64; } } }
                if w.people() == 0 { break; } } o[6] = w.people() as f64; o[9] = w.count.born as f64; o }).collect();
        let t = |j: usize| r.iter().map(|x| x[j]).sum::<f64>(); println!("{ideas:4} ideas: starved in 100 years lived: under five {:.1} (of {:.0}), others small {:.1}, grown {:.2} | born {:.0}, alive at the end {:.0} | somebody else also brings food for the under fives in {:.2} of their months", 1200.0 * t(3) / t(0), t(3), 1200.0 * t(4) / t(1), 1200.0 * t(5) / t(2), t(9), t(6), t(8) / t(7)); }
}
