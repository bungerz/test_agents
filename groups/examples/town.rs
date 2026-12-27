//! town <first luck> <how many> [years]: the placed town and its five twins. With years: one town followed instead.
#[path = "../tests/placed/mod.rs"]
mod placed;
use placed::*;
use groups::{signs::tell, watch::common, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    if a.len() > 2 {
        for part in 5..=a.get(3).map_or(5, |x| *x as usize) + 0 {
            let mut w = town(a[0], if a.len() > 3 { twin(a[3] as usize) } else { Can::default() });
            let _ = part;
            for y in 0..a[2] / 10 {
                w.seen = Seen::default();
                for _ in 0..40 { w.season(); }
                let s = &w.seen; let q = s.people / 4.0;
                let f = |x: u32| x as f32 / q;
                println!("year {:3} people {:3} took {:.2} (pressed {:.2}) back {:.2} hits {:.2} calls {:.2} | worked {:.2} rewarded {:.2} made {:.2} | shown {:.2} craft {:.2} | gave {:.2} refused {:.2} | joint {:.2} | things {:.2} | starved {}", y * 10 + 10, w.alive(), f(s.took), f(s.pressed), f(s.back), f(s.hits), f(s.calls), s.worked / q, f(s.rewarded), s.made / q, f(s.shown), s.ate[3] / s.people, f(s.gave), f(s.refused), s.joint / q, s.ate[2] / s.people, s.starved);
            }
            for (s, v, n) in common(&w, 0).iter().take(45) { println!("{:3.0}% {v:6.2}  {}", n * 100.0, tell(*s)); }
            return;
        }
    }
    let runs: Vec<_> = (a[0]..a[0] + a[1]).into_par_iter().map(|s| (s, live(s, Can::default()), (0..5).map(|p| live(s, twin(p))).collect::<Vec<_>>())).collect();
    let mut ok = [0; 5];
    for (s, t, tw) in &runs {
        print!("luck {s:2} people {:4} |", t.2);
        for p in 0..5 { let h = holds(p, t.0[p], t.1[p], tw[p].1[p]); ok[p] += h as usize; print!(" {} {:.2} > {:.2}, twin {:.2} ({}) {} |", PARTS[p], t.0[p], t.1[p], tw[p].1[p], tw[p].2, if h { "YES" } else { "no" }); }
        println!();
    }
    for p in 0..5 { println!("{:16} {} of {}", PARTS[p], ok[p], runs.len()); }
}
