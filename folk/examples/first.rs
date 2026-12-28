//! first <from> <to> <lucks> <years> <way>...: lives lands, one line for each. A way is a number of ideas, or `alone` (40 ideas, learning only from one's own life). With `look` as the last word: one line a year.
//! What the numbers mean and what counts as success: results/folk/README.md.
use folk::world::*;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let n = |k: usize| a[k].parse::<u64>().unwrap(); let look = a.last().unwrap() == "look"; let ways: Vec<&String> = a[4..].iter().filter(|w| *w != "look").collect(); let (lucks, years) = (n(2), n(3) as usize);
    let jobs: Vec<(u64, u64, &String)> = (n(0)..=n(1)).flat_map(|s| (1..=lucks).flat_map(move |l| (0..5).map(move |w| (s, l, w)))).filter(|j| j.2 < ways.len()).map(|j| (j.0, j.1, ways[j.2])).collect();
    jobs.into_par_iter().for_each(|(s, l, way)| {
        let way_ = if way == "alone" { Way { ideas: 40, tells: true, others: false } } else { Way { ideas: way.parse().unwrap(), tells: true, others: true } }; let t = std::time::Instant::now(); let mut w = World::new(s, l, way_); let mut all = Count::default(); let mut late = (0.0f64, 0.0f64); let mut hope = (0.0, 0.0, 0.0);
        for y in 0..years { w.year(); let c = w.count; if look { println!("{}", w.line()); } all.lived += c.lived; for k in 0..4 { all.died[k] += c.died[k]; } all.born += c.born; hope.0 += c.hoped; hope.1 += c.came; hope.2 += c.hoped_n; if y >= years / 2 { late.0 += c.felt; late.1 += c.felt_n; } w.count = Count::default(); if w.people() == 0 { break; } }
        println!("land {s} luck {l} way {way} people {} lived {:.1} starved {} fought {} born {} felt {:.4} months {} hoped {:.2} came {:.2} seconds {:.1}", w.people(), all.lived, all.died[1], all.died[0], all.born, late.0 / late.1.max(1.0), late.1, hope.0 / f64::max(hope.2, 1.0), hope.1 / f64::max(hope.2, 1.0), t.elapsed().as_secs_f32());
    });
}
