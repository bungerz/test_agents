//! village <world> <years> [0 nothing, 1 leaving easier, 2 hiding, 3 a source]: one invented world, every 20 years.
use groups::{land::*, signs::*, start::*, watch::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut w = begin(a[0], CHANGES[a.get(2).map_or(0, |x| *x as usize)], Can::default());
    println!("room {:.0?} need {:.0?} together {:.1?} spill {:.2} move {:.1} hide {:.1} big {:.1} hands {:.0} carry {:.1}", w.land.room, w.land.need, w.land.together, w.land.spill, w.land.move_, w.land.hide, w.land.big, w.land.big_hands, w.land.carry);
    let t = std::time::Instant::now();
    let mut ps = 0.0;
    for y in 1..=a[1] {
        for _ in 0..4 { w.season(); }
        if w.alive() > 30000 { println!("too many"); return; }
        if y % 20 == 0 {
            let s = std::mem::take(&mut w.seen);
            ps += s.people;
            let q = s.people / 80.0;
            let felt: f32 = w.places.iter().map(|p| p.felt * p.who.len() as f32).sum::<f32>() / w.alive().max(1) as f32;
            println!("year {y:4} people {:4} life {felt:5.2} | a head and year: took {:.2} back {:.2} hits {:.2} (ordered {:.2}) | gave {:.2} refused {:.2} | worked {:.2} rewarded {:.2} | shown {:.2} | swaps {:.2} far {:.2} | joint {:.2} | moved {:.3} starved {}", w.alive(), s.took as f32 / q / 20.0, s.back as f32 / q / 20.0, s.hits as f32 / q / 20.0, s.ordered as f32 / q / 20.0, s.gave as f32 / q / 20.0, s.refused as f32 / q / 20.0, s.worked / q / 20.0, s.rewarded as f32 / q / 20.0, s.shown as f32 / q / 20.0, s.swaps[0] as f32 / q / 20.0, s.swaps[1] as f32 / q / 20.0, s.joint / q / 20.0, s.moved as f32 / q / 20.0, s.starved);
            let v: Vec<String> = (0..w.places.len()).map(|c| shape(&w, c)).filter(|s| s.people > 4).map(|s| format!("{:.0}/{} own {:.2} first {:.2}", s.deciders, s.people, s.own, s.first.1)).collect();
            println!("      {}", v.join(" | "));
        }
    }
    println!("{:.0} person-seasons a second", ps / t.elapsed().as_secs_f32());
    let c = (0..w.places.len()).max_by_key(|&c| w.places[c].who.len()).unwrap();
    for (s, v, n) in common(&w, c).iter().take(25) { println!("{:3.0}% {v:6.2}  {}", n * 100.0, tell(*s)); }
}
