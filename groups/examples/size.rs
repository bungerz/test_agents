//! size <first luck> <how many> <people in each town>: what is a court good for? The placed town in the years 80 to 100: nobody sees
//! the band; the band is seen and means nothing at first; whoever wears it has robbers hit. Same luck in all three.
#[path = "../tests/placed/mod.rs"]
#[allow(dead_code)]
mod placed;
use groups::{signs::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let n = a[2] as usize;
    let v: Vec<[[f32; 4]; 3]> = (a[0]..a[0] + a[1]).into_par_iter().map(|s| [0, 1, 2].map(|kind| {
        let mut w = placed::town_of(s, if kind == 0 { placed::twin(1) } else { Can::default() }, n);
        if kind == 1 { for p in &mut w.p { p.head.put(HIT | TOOK | placed::me(BAND), 0.0, 0); p.head.put(JUDGE | BAND, 0.0, 0); } }
        for _ in 0..320 { w.season(); }
        w.seen = Seen::default();
        for _ in 0..80 { w.season(); }
        let q = w.seen.people / 4.0;
        [w.seen.people / 80.0, w.seen.took as f32 / q, w.seen.hits as f32 / q, w.places.iter().map(|c| c.felt * c.who.len() as f32).sum::<f32>() / w.alive().max(1) as f32]
    })).collect();
    let mean = |f: &dyn Fn(&[[f32; 4]; 3]) -> f32| { let m = v.iter().map(f).sum::<f32>() / v.len() as f32; let s = (v.iter().map(|x| (f(x) - m).powi(2)).sum::<f32>() / (v.len() - 1) as f32 / v.len() as f32).sqrt(); (m, s) };
    for k in 0..3 { println!("{n:4} in a town at first, {}: people {:.0} | taken by force {:.2} | beatings {:.2} | life {:.2}", ["nobody sees the band ", "band means nothing   ", "whoever wears it judges"][k], mean(&|x| x[k][0]).0, mean(&|x| x[k][1]).0, mean(&|x| x[k][2]).0, mean(&|x| x[k][3]).0); }
    for k in 0..2 { let d = mean(&|x| x[2][0] / x[k][0].max(1.0) - 1.0); println!("     with a judge {:+.0}% people +- {:.0} against {}", d.0 * 100.0, d.1 * 100.0, ["no band", "an empty band"][k]); }
}
