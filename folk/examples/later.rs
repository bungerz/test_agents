//! later <from> <to> <years without ideas> <years with>: the same history up to there, then each way goes on from it. Is thinking good for people who know their land? Only looks.
use folk::world::*;
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let ways = [0usize, 10, 40, 160]; let jobs: Vec<(u64, usize)> = (a[0]..=a[1]).flat_map(|s| ways.iter().map(move |w| (s as u64, *w))).collect();
    let r: Vec<(u64, usize, [f64; 9])> = jobs.into_par_iter().map(|(s, ideas)| { let mut w = World::new(s, 1, Way { ideas: 0, tells: true, others: true }); for _ in 0..a[2] { w.year(); } let first = w.people(); w.way.ideas = ideas; w.count = Count::default(); let mut o = [0.0; 9]; let mut late = (0.0, 0.0);
        for y in 0..a[3] { w.year(); let c = w.count; o[0] += c.lived as f64; o[1] += c.died[1] as f64; o[2] += c.born as f64; if y >= a[3] / 2 { late.0 += c.felt; late.1 += c.felt_n; } if y < 3 { o[6] += c.lived as f64; o[7] += c.died[1] as f64; } w.count = Count::default(); if w.people() == 0 { break; } } o[3] = w.people() as f64; o[4] = first as f64; o[5] = late.0 / f64::max(late.1, 1.0); o[8] = late.1; (s, ideas, o) }).collect();
    for ideas in ways { let x: Vec<&[f64; 9]> = r.iter().filter(|x| x.1 == ideas).map(|x| &x.2).collect(); let t = |k: usize| x.iter().map(|o| o[k]).sum::<f64>(); println!("{ideas:4} ideas: {:.0} people then, {:.0} at the end | starved {:.2} in 100 years lived (first three years {:.2}), born {:.2} | a month felt {:.2} | more people than without ideas in {} lands, fewer in {}", t(4), t(3), 100.0 * t(1) / t(0), 100.0 * t(7) / t(6), 100.0 * t(2) / t(0), x.iter().map(|o| o[5] * o[8]).sum::<f64>() / t(8),
        r.iter().filter(|x| x.1 == ideas && x.2[3] > r.iter().find(|y| y.0 == x.0 && y.1 == 0).unwrap().2[3]).count(), r.iter().filter(|x| x.1 == ideas && x.2[3] < r.iter().find(|y| y.0 == x.0 && y.1 == 0).unwrap().2[3]).count()); }
}
