//! life <luck> <year>: in the placed town, what everybody could have done with a piece of a season, and what they thought of it.
#[path = "../tests/placed/mod.rs"]
#[allow(dead_code)]
mod placed;
use groups::{given::*, person::*, signs::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut w = placed::town(a[0], Can::default());
    for y in 0..=a[1] {
        for _ in 0..4 { w.season(); }
        if y % 10 != 0 { continue; }
        for c in 0..2 {
            let who = &w.places[c].who;
            let Some(&h) = who.iter().find(|&&i| w.p[i as usize].thing & BIG_THING != 0) else { println!("year {y} place {c}: nobody holds it"); continue };
            let p = &w.p[h as usize];
            let mut e: Vec<f32> = who.iter().filter(|&&i| i != h).map(|&i| w.p[i as usize].head.guess(WORK | w.look(i, h)) + w.p[i as usize].deal(h)).collect();
            e.sort_by(|a, b| b.total_cmp(a));
            // after a usual season's start: what their best own piece brings, first and third
            let mean = |f: &dyn Fn(&Person) -> f32| who.iter().map(|&i| f(&w.p[i as usize])).sum::<f32>() / who.len() as f32;
            let best = |p: &Person, done: f32| (0..GOODS).map(|k| { let y = w.land.brings[c][k] * w.places[c].stock[k] * if k == 3 { p.skill * p.skill } else { 1.0 }; NEEDS[k] * (1.0 + (done + 1.0) * y + p.hold[k] * w.land.keeps[k]).ln() - NEEDS[k] * (1.0 + done * y + p.hold[k] * w.land.keeps[k]).ln() }).fold(REST, f32::max);
            let gives: Vec<f32> = [NOTHING, GIVE, GIVE | MUCH].iter().map(|b| who.iter().filter(|&&i| i != h).map(|&i| p.head.guess(b | WORKED | w.look(h, i)) + p.deal(i)).sum::<f32>() / (who.len() - 1) as f32).collect();
            println!("year {y:3} place {c} {:3} people | holder age {} hold {:.1?} worth {:.2?} thinks: nothing {:.2} little {:.2} much {:.2} | work with them: best {:.2}, tenth {:.2}, middle {:.2}; own piece: first {:.2}, second {:.2}; far swap {:.2} | stock {:.2?}", who.len(), (w.now - p.born) / 4 + 15, &p.hold[..4], &p.worth[..4], gives[0], gives[1], gives[2], e[0], e[e.len() / 10], e[e.len() / 2], mean(&|p| best(p, 0.0)), mean(&|p| best(p, 1.0)), mean(&|p| p.head.guess(SWAP | FAR)), &w.places[c].stock[..4]);
        }
    }
}
