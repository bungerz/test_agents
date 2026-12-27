//! live <from> <to> <years> <way> [life]: worlds, side by side. Ways: all, mixed, undrawn, single, unhanded.
use rayon::prelude::*;
use society::{watch::*, world::*};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (from, to, years): (u64, u64, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap(), a[2].parse().unwrap());
    let ways: Vec<&str> = a[3].split(',').collect(); let life: u64 = a.get(4).map_or(1, |x| x.parse().unwrap());
    println!("world way {HEADS} seconds");
    let jobs: Vec<(u64, &str)> = (from..=to).flat_map(|w| ways.iter().map(move |&y| (w, y))).collect();
    jobs.par_iter().with_max_len(1).for_each(|&(seed, way)| {
        let mut w = Way::default(); match way { "all" => {} "mixed" => w.mixed = true, "undrawn" => w.undrawn = true, "single" => w.single = true, "unhanded" => w.unhanded = true, "gather" => w.gather = true, _ => panic!("no such way: {way}") }
        let t = std::time::Instant::now(); let mut w = World::new(seed, life, w);
        while w.now < years * 4 { w.season(); if w.now % SPAN == 0 || w.now == years * 4 { let s = line(&mut w); println!("{seed} {way} {s} {:.0}", t.elapsed().as_secs_f32()); std::io::stdout().flush().unwrap(); } if w.alive() == 0 { println!("{seed} {way} {} nobody is left", w.now / 4); break; } }
        if w.full { println!("{seed} {way} was full"); }
    });
}
