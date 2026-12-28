//! fills <world>... -- <years> <step>: what becomes of people who judge by living the year again when the land fills up? Only looks.
use rayon::prelude::*;
use society::{nature::PLACES, watch::Watch, world::*};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (years, step): (u32, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap()); let worlds: Vec<u64> = a[2..].iter().map(|x| x.parse().unwrap()).collect();
    println!("world year | people places-lived-in wild-left | gain resting tired | hunger cold pain grief pleased children alone | makes steps seconds");
    worlds.par_iter().with_max_len(1).for_each(|&s| {
        let t = std::time::Instant::now(); let mut w = World::new(s, 1, Way { knows: true, relive: true, ..Default::default() });
        while w.now < years * 4 && w.alive() > 0 { if w.now % (step * 4) == (step - 10) * 4 { w.w = Watch::default(); } w.season();
            if w.now % (step * 4) == 0 { let k = &w.w; let l = k.lives.max(1.0); let time: f32 = k.took.iter().sum::<f32>().max(1e-3); let left: f32 = w.places.iter().filter(|p| !p.who.is_empty()).flat_map(|p| p.wild.iter().map(|x| x.stock / x.room)).sum::<f32>() / 3.0 / w.places.iter().filter(|p| !p.who.is_empty()).count().max(1) as f32;
                let steps = w.p.iter().filter(|p| p.alive).flat_map(|p| p.hold.iter().map(|h| h.t.steps)).max().unwrap_or(0);
                println!("{s:3} {:4} | {:5} {:2}/{PLACES} {left:.2} | {:.2} {:.2} {:.2} | {} | {:.2} {steps} {:.0}", w.now / 4, w.alive(), w.places.iter().filter(|p| !p.who.is_empty()).count(), k.got / k.bare.max(1e-3), k.took[8] / time, -k.parts[9] / l, (0..7).map(|i| format!("{:.2}", k.parts[i] / l)).collect::<Vec<_>>().join(" "), k.did[1] / l, t.elapsed().as_secs_f32()); std::io::stdout().flush().unwrap(); } }
        if w.full { println!("{s} was full"); }
    });
}
