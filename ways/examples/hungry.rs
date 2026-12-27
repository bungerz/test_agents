//! hungry <world> <years> [camps|nowider]: who goes hungry, what do they hold, and do they still know how to get food?
#[path = "../tests/worlds/mod.rs"]
mod worlds;
use std::collections::HashMap;
use worlds::*;
use ways::{law::NO_NEED, way::*};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut w = begin(a[0].parse().unwrap(), if a.get(2).map_or(false, |x| x == "nowider") { Start::NoWider } else { Start::Camps }, 1);
    let years: i32 = a[1].parse().unwrap();
    // for the hungry and the fed: how many, lasting things held (their good), food held, ways that bring food into the own hands without others, hours an hour of food would have needed
    let mut s = [[0.0f64; 6]; 2];
    for t in 0..years * 4 {
        w.season();
        let mut ate: HashMap<u32, f32> = HashMap::new();
        for (i, k, n, _) in &w.seen.ate { if w.law.thing(*k).need == 0 { *ate.entry(*i).or_default() += n * w.law.thing(*k).good; } }
        for &i in w.camps.iter().flatten() {
            let p = &w.p[i as usize];
            if p.born == t { continue; }
            let h = (ate.get(&i).copied().unwrap_or(0.0) >= 0.6) as usize;
            let x = &mut s[h];
            x[0] += 1.0;
            for z in &p.hold { let g = w.law.thing(z.k); if g.need != NO_NEED && !g.eaten { x[1] += (z.n * g.good) as f64; } }
            x[2] += p.known.iter().filter(|k| { let v = &w.ways.all[k.way as usize]; v.who.len() == 1 && v.steps.iter().any(|s| matches!(s.deed, Deed::Get | Deed::Pick) && w.law.thing(s.what).need == 0) }).count().min(1) as f64;
            x[3] += w.law.rate[p.camp].iter().enumerate().filter(|(k, _)| w.law.things[*k].need == 0 && w.law.things[*k].hands == 1).map(|(k, r)| r * w.land[p.camp][k] * w.good_year[p.camp] * w.law.things[k].good).fold(0.0, f32::max) as f64;
            let sp = w.seen.ate.iter().filter(|x| x.0 == i && w.law.thing(x.1).need == 0).map(|x| (x.2 * x.3[0]) as f64).sum::<f64>();
            x[4] += sp;
        }
        w.seen = Default::default();
        if t % 80 == 79 {
            for h in 0..2 { let n = s[h][0].max(1.0); println!("year {:3} {} {:6.0}: lasting goods in hand {:5.2} | can fetch food alone {:3.0}% | an hour of fetching food brings {:.2} | food of their own eaten {:.2}", (t + 1) / 4, if h == 0 { "hungry" } else { "fed   " }, s[h][0], s[h][1] / n, 100.0 * s[h][2] / n, s[h][3] / n, s[h][4] / n); }
            s = [[0.0; 6]; 2];
        }
    }
}
