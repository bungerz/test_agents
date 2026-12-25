//! Checks with a pass mark that was written down before the first run.

use nature::senses::{without, USES};
use people::world::{Opts, World};
use rayon::prelude::*;

/// How much better than with bare hands people do each kind of work, all kinds together (steps of e).
pub fn grip(w: &World) -> f32 {
    let n = w.homes().count().max(1) as f32;
    w.homes().map(|h| (0..USES - 1).map(|u| (h.speed[u] / without(u)).max(1.0).ln()).sum::<f32>()).sum::<f32>() / n
}
fn mean(v: &[f32]) -> f32 { v.iter().sum::<f32>() / v.len().max(1) as f32 }

pub fn mind(from: u64, count: u64, years: i32) -> bool {
    let kinds: [(&str, fn(&mut Opts, u64)); 4] = [
        ("as on Earth", |_, _| {}),
        ("properties mixed up", |o, s| o.mixed_up = 500 + s),
        ("without words of their own", |o, _| o.words = false),
        ("without looking for reasons", |o, _| o.ideas = false),
    ];
    let jobs: Vec<(usize, u64)> = (0..kinds.len()).flat_map(|k| (from..from + count).map(move |s| (k, s))).collect();
    let got: Vec<(usize, u64, f32, usize, [u32; 3])> = jobs.par_iter().map(|&(k, s)| {
        let mut o = Opts::default();
        kinds[k].1(&mut o, s);
        let mut w = World::new(s, 32, 12, o);
        for _ in 0..years * 4 { w.season(); if w.people() == 0 { break; } }
        (k, s, grip(&w), w.people(), [w.log.tried, w.log.worked, w.log.better])
    }).collect();
    let mut m = vec![];
    for (k, (name, _)) in kinds.iter().enumerate() {
        let g: Vec<f32> = got.iter().filter(|x| x.0 == k).map(|x| x.2).collect();
        let p: Vec<f32> = got.iter().filter(|x| x.0 == k).map(|x| x.3 as f32).collect();
        let t: [f32; 3] = std::array::from_fn(|i| got.iter().filter(|x| x.0 == k).map(|x| x.4[i] as f32).sum());
        println!("{:30} of 1,000 things tried {:4.0} worked and {:5.1} were better than all they knew ({} tried)", "", 1000.0 * t[1] / t[0], 1000.0 * t[2] / t[0], t[0]);
        println!("{name:30} grip {:5.1}  people {:6.0}   each: {}", mean(&g), mean(&p), g.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" "));
        m.push(mean(&g));
    }
    let a = m[1] / m[0] >= 0.7;
    let b = m[0] / m[2] >= 1.1;
    println!("mixed-up Earth: {:.0}% of the climb on Earth, needed 70%: {}", 100.0 * m[1] / m[0], if a { "passed" } else { "NOT passed" });
    println!("with words: {:.0}% of the climb without them, needed 110%: {}", 100.0 * m[0] / m[2], if b { "passed" } else { "NOT passed" });
    a && b
}
