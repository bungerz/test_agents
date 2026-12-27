//! atlas <first world> <how many> <years> [which changes, such as 0123] [what is taken away: hear, sign, hit, mixed]
//! Lives through many invented worlds and writes one line for every place with ten or more people, every 20 years:
//! world change year place people deciders own | the weight and the share of people for each sign | who counts most, their weight, since when grown up |
//! life, life of the worst-off tenth, wealth of the richest tenth | robberies, answered, blows, blows for not obeying, work with the big thing, joint work, starved, came: per head and year |
//! times the one most listen to wanted something else than most, and got it | what stands written about robbers |
//! how much heads speak for each sign, and which part of the weight goes to people one knows |
//! for each thing done together: times per head and year, and with how many hands |
//! part of the seasons in which most did what most wanted, and how many wanted it
use groups::{land::*, person::*, given::*, signs::*, start::*, watch::*, world::*};
use rayon::prelude::*;
use std::fmt::Write;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (first, n, years): (u64, u64, usize) = (a[0].parse().unwrap(), a[1].parse().unwrap(), a[2].parse().unwrap());
    let which = a.get(3).cloned().unwrap_or("0".into());
    let mut can = Can::default();
    match a.get(4).map(|s| s.as_str()) { None => {} Some("hear") => can.hear = false, Some("sign") => can.by_sign = false, Some("hit") => can.hit = false, Some("mixed") => can.mixed = true, _ => panic!("what?") }
    let mut jobs: Vec<(u64, usize)> = vec![];
    for s in first..first + n { for c in which.chars() { jobs.push((s, c.to_digit(10).unwrap() as usize)); } }
    // each world is written as soon as it is done, in any order
    jobs.into_par_iter().with_max_len(1).for_each(|(s, c)| {
        let mut o = String::new();
        let mut w = begin(s, CHANGES[c], can.clone());
        writeln!(o, "W {s} {c} need {:.0} {:.0} {:.0} together {:.2} {:.2} {:.2} spill {:.2} move {:.2} carry {:.2} way {:.2} room {:.0} hands {:.0} kind {} food {:.2}", w.land.need[0], w.land.need[1], w.land.need[2], w.land.together[0], w.land.together[1], w.land.together[2], w.land.spill, w.land.move_, w.land.carry, w.land.way, w.land.room.iter().sum::<f32>(), w.land.big_hands, w.land.big_kind, w.land.brings.iter().map(|b| b[0].max(b[1])).sum::<f32>() / PLACES as f32).unwrap();
        for y in 1..=years {
            for _ in 0..4 { w.season(); }
            if y % 20 != 0 { continue; }
            writeln!(o, "Y {s} {c} {y} {} {}", w.alive(), w.places.iter().map(|p| p.who.len()).max().unwrap()).unwrap();
            for d in 0..PLACES {
                let t = std::mem::take(&mut w.places[d].tally);
                if w.places[d].who.len() < 10 { continue; }
                let h = shape(&w, d);
                let who = &w.places[d].who;
                let m = who.len();
                let mut f: Vec<f32> = who.iter().map(|&i| w.p[i as usize].felt).collect();
                f.sort_by(|a, b| a.total_cmp(b));
                let mut g: Vec<f32> = who.iter().map(|&i| { let p = &w.p[i as usize]; (0..GOODS).map(|k| p.hold[k] * NEEDS[k].max(p.worth[k])).sum() }).collect();
                g.sort_by(|a, b| b.total_cmp(a));
                let tenth = m.div_ceil(10);
                write!(o, "G {s} {c} {y} {d} {m} {:.2} {:.3} |", h.deciders, h.own).unwrap();
                for b in h.by { write!(o, " {:.3} {:.3}", b.0, b.1).unwrap(); }
                let q = t.people.max(1.0) / 4.0;
                writeln!(o, " | {} {:.3} {} | {:.2} {:.2} {:.3} | {:.2} {:.2} {:.3} {:.3} {:.2} {:.2} {:.3} {:.3} | {} {} | {:.1} | {}", h.first.0, h.first.1, (w.now - w.p[h.first.0 as usize].born) / 4, f.iter().sum::<f32>() / m as f32, f[..tenth].iter().sum::<f32>() / tenth as f32, g[..tenth].iter().sum::<f32>() / g.iter().sum::<f32>().max(1e-3),
                    t.took / q, t.back / q, t.hits / q, t.made_to / q, t.worked / q, t.joint / q, t.starved / q, t.moved / q, t.office[0], t.office[1], w.places[d].said[0], h.because.iter().map(|x| format!("{x:.2}")).chain([format!("{:.3} |", h.known)]).chain((0..TOGETHER).map(|o| format!("{:.2} {:.0}", t.did[o] / q, t.hands[o] / t.did[o].max(1.0)))).chain([format!("| {:.2} {:.2}", t.most[1] / t.most[0].max(1.0), t.most[2] / t.most[0].max(1.0))]).collect::<Vec<_>>().join(" ")).unwrap();
            }
            if w.alive() > 40000 { writeln!(o, "X {s} {c} {y} too many").unwrap(); break; }
        }
        print!("{o}");
    });
    let _ = TOP;
}
