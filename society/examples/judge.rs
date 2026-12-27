//! judge <from> <to> [years]: results/fresh-design/TEST1.md. The same worlds with the old way of judging and by living the year again; both know what a
//! single deed brings. Counted over the last ten years.
use rayon::prelude::*;
use society::{watch::Watch, world::*};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (from, to): (u64, u64) = (a[0].parse().unwrap(), a[1].parse().unwrap()); let years: u32 = a.get(2).map_or(100, |x| x.parse().unwrap());
    let jobs: Vec<(u64, bool)> = (from..=to).flat_map(|s| [(s, false), (s, true)]).collect();
    let r: Vec<[f32; 9]> = jobs.par_iter().with_max_len(1).map(|&(s, relive)| {
        let t = std::time::Instant::now(); let mut w = World::new(s, 1, Way { knows: true, relive, ..Default::default() }); while w.now < years.saturating_sub(10) * 4 && w.alive() > 0 { w.season(); } w.w = Watch::default(); while w.now < years * 4 && w.alive() > 0 { w.season(); }
        let k = &w.w; let l = k.lives.max(1.0); let gain = if w.alive() == 0 { 0.0 } else { k.got / k.bare.max(1e-3) }; let time: f32 = k.took.iter().sum::<f32>().max(1e-3);
        [gain, w.alive() as f32, k.felt / l, -k.parts[9] / l, k.took[8] / time, k.took[0] / time, k.did[1] / l, k.best[3] / l, t.elapsed().as_secs_f32()] }).collect();
    println!("world | old: gain people feels tired resting fetching makes pleases seconds | relive: the same");
    let f = |r: &[f32; 9]| format!("{:5.2} {:4.0} {:5.2} {:4.2} {:4.2} {:4.2} {:4.2} {:4.2} {:3.0}", r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8]);
    for (k, p) in r.chunks(2).enumerate() { println!("{:4} | {} | {}", from + k as u64, f(&p[0]), f(&p[1])); }
    for (n, at) in [("old", 0), ("relive", 1)] { let mut g: Vec<f32> = r.iter().skip(at).step_by(2).map(|x| x[0]).collect(); g.sort_by(f32::total_cmp); let m = g.len(); println!("{n}: median {:.3}, above 1.8 in {} of {m}", (g[(m - 1) / 2] + g[m / 2]) / 2.0, g.iter().filter(|&&x| x > 1.8).count()); }
}
