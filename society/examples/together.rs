//! together <from> <to> [years] [sides]: results/together/README.md. The same worlds alone (1), with others (2), and with everything open to everybody (3).
//! Counted over the last ten years; `mid` is the ten years up to the middle.
use rayon::prelude::*;
use society::{watch::Watch, world::*};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (from, to): (u64, u64) = (a[0].parse().unwrap(), a[1].parse().unwrap()); let years: u32 = a.get(2).map_or(100, |x| x.parse().unwrap()); let sides: Vec<u8> = a.get(3).map_or(vec![1, 2, 3], |x| x.bytes().map(|b| b - b'0').collect());
    let jobs: Vec<(u64, u8)> = sides.iter().rev().flat_map(|&k| (from..=to).map(move |s| (s, k))).collect();
    println!("world side | mid gain | people feels tired resting | gathers makes | uses: given left taken | agreed kept broken taken (each per person and year), broken because gone, hasn't got it, doesn't want to, too late | seconds");
    let r: Vec<(u64, u8, f32, f32)> = jobs.par_iter().with_max_len(1).map(|&(s, among)| {
        let t = std::time::Instant::now(); let mut w = World::new(s, 1, Way { knows: true, relive: true, among, ..Default::default() }); let gain = |w: &World| if w.alive() == 0 { 0.0 } else { w.w.got / w.w.bare.max(1e-3) }; let mut mid = 0.0;
        while w.now < years * 4 && w.alive() > 0 { if w.now == (years / 2).saturating_sub(10) * 4 || w.now == (years - 10) * 4 { w.w = Watch::default(); } w.season(); if w.now == years / 2 * 4 { mid = gain(&w); } }
        let k = &w.w; let l = k.lives.max(1.0); let y = l / 4.0; let time: f32 = k.took.iter().sum::<f32>().max(1e-3); let u = k.uses.max(1.0); let g = gain(&w); let from_others = if w.alive() == 0 { 0.0 } else { (k.via[1] + k.via[2]) / u };
        println!("{s:5} {among} | {mid:5.2} {g:5.2} | {:4} {:5.2} {:4.2} {:4.2} | {:5.2} {:5.2} | {:4.2} {:4.2} {:4.2} | {:5.2} {:5.2} {:5.2} {:5.2} {:?}% | {:.0}{}", w.alive(), k.felt / l, -k.parts[9] / l, k.took[8] / time, k.did[0] / l, k.did[1] / l, k.via[1] / u, k.via[2] / u, k.via[3] / u, k.agreed / y, k.kept / y, k.broken / y, k.taken / y, k.why.map(|x| (100.0 * x / k.broken.max(1.0)).round()), t.elapsed().as_secs_f32(), if w.full { " full" } else { "" });
        std::io::stdout().flush().unwrap(); (s, among, g, from_others) }).collect();
    let med = |k: u8| { let mut g: Vec<f32> = r.iter().filter(|x| x.1 == k).map(|x| x.2).collect(); if g.is_empty() { return 0.0; } g.sort_by(f32::total_cmp); let m = g.len(); (g[(m - 1) / 2] + g[m / 2]) / 2.0 };
    let of = |k: u8, s: u64| r.iter().find(|x| x.1 == k && x.0 == s).map_or(0.0, |x| x.2); let better = |k: u8| (from..=to).filter(|&s| of(k, s) > of(1, s)).count();
    let (x, y, z) = (med(1), med(2), med(3)); let n = to - from + 1;
    println!("medians: alone {x:.2}, together {y:.2}, ceiling {z:.2}");
    println!("mark 0: ceiling / alone {:.2}, better in {} of {n}", z / x.max(1e-3), better(3)); println!("mark 1: {:.2} of the way, better in {} of {n}", (y - x) / (z - x), better(2));
    println!("mark 2: at least a quarter given, lent or left in {} of {n} (alone, only left: {})", r.iter().filter(|x| x.1 == 2 && x.3 >= 0.25).count(), r.iter().filter(|x| x.1 == 1 && x.3 >= 0.25).count());
}
