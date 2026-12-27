//! decay <world> [change]: what people hold, what it is worth to them and what gets robbed, every 50 years.
use groups::{land::*, person::*, start::*, world::*, signs::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut w = begin(a[0], CHANGES[a.get(1).map_or(0, |x| *x as usize)], Can::default());
    for y in 1..=500 {
        if y % 50 == 1 { w.seen = Default::default(); }
        for _ in 0..4 { w.season(); }
        if y % 50 != 0 { continue; }
        let who: Vec<u32> = w.places.iter().flat_map(|c| c.who.clone()).collect();
        let n = who.len() as f32;
        let m = |f: &dyn Fn(&Person) -> f32| who.iter().map(|&i| f(&w.p[i as usize])).sum::<f32>() / n;
        let q = w.seen.people / 4.0;
        println!("year {y} people {n} | strong {:.2} sight {:.2} skill {:.2} | hold {:.2?} | worth {:.2?} | took {:.2} back {:.2} hits {:.2} swaps {:.2} {:.2} gave {:.2} joint {:.2} starved {:.4}", m(&|p| p.strong), m(&|p| p.sight), m(&|p| p.skill), [0, 1, 2, 3, 4].map(|k| m(&|p| p.hold[k])), [0, 1, 2, 3, 4].map(|k| m(&|p| p.worth[k])), w.seen.took as f32 / q, w.seen.back as f32 / q, w.seen.hits as f32 / q, w.seen.swaps[0] as f32 / q, w.seen.swaps[1] as f32 / q, w.seen.gave as f32 / q, w.seen.joint / q, w.seen.starved as f32 / q);
        println!("      think: take {:.2} | hit a robber {:.2} | hit who went against {:.2} | give to who asks {:.2}, nothing {:.2} | their word on robbers {:.2}", m(&|p| p.head.guess(TAKE)), m(&|p| p.head.guess(HIT | TOOK)), m(&|p| p.head.guess(HIT | AGAINST)), m(&|p| p.head.guess(GIVE | ASKED)), m(&|p| p.head.guess(NOTHING | ASKED)), m(&|p| p.head.guess(JUDGE | TOOK)));
    }
}
