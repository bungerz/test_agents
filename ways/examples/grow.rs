//! grow <world> <years> [camps|nowider|nojoin|alone] [times]: one invented world, ten years a line.
#[path = "../tests/worlds/mod.rs"]
mod worlds;
use worlds::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let start = match a.get(2).map(|x| x.as_str()) { Some("nowider") => Start::NoWider, Some("nojoin") => Start::NoJoin, Some("alone") => Start::Alone, Some("notake") => Start::NoTake, _ => Start::Camps };
    let mut w = begin(a[0].parse().unwrap(), start, a.get(3).and_then(|x| x.parse().ok()).unwrap_or(1));
    let t = std::time::Instant::now();
    let mut last = std::collections::HashMap::new();
    let years: usize = a[1].parse().unwrap();
    let mut y = 0;
    live(&mut w, years, |w, x| {
        y += 10;
        println!("year {y:3} people {:4} felt {:.2} starved {:3} | from the camp {:4.1}% kin {:4.1}% strangers {:4.1}% robbed {:4.1}% | apart {:4.1}% | rooted {:3} new {:3} on others {:3} loop {:3} | kinds {:4} steps {:.1} [{:.0?}]", x.alive, x.felt, x.starved, 100.0 * x.from[0], 100.0 * x.from[1], 100.0 * x.from[2], 100.0 * x.from[3], 100.0 * x.apart, x.rooted, x.new, x.on_others, x.in_loop, x.kinds, x.steps, t.elapsed());
        last = w.seen.by.clone();
        for h in 0..2 { let t = w.seen.lives[h].max(1.0); let d = w.seen.days[h]; println!("year {y:3}   {} {:5.0}: hours fetching {:.1} working {:.1} sowing/picking {:.1} giving {:.1} taking {:.1} striking {:.1} showing {:.1} asking in vain {:.1} other {:.1}", if h == 0 { "hungry" } else { "fed   " }, w.seen.lives[h], d[0]/t, d[1]/t, (d[2]+d[3])/t, d[4]/t, d[5]/t, d[6]/t, d[9]/t, d[13]/t, (d[7]+d[8]+d[10]+d[11]+d[12])/t); }
    });
    let mut v: Vec<_> = last.iter().filter(|x| x.1.0.len() >= 5).collect();
    v.sort_by_key(|x| std::cmp::Reverse((x.1.1, x.0)));
    for (id, (who, n)) in v.iter().take(25) {
        let k: Vec<_> = w.camps.iter().flatten().filter_map(|&i| w.p[i as usize].knows(**id).map(|k| w.p[i as usize].known[k].val)).collect();
        println!("{n:6} times by {:3} val {:.2} {}", who.len(), k.iter().sum::<f32>() / k.len().max(1) as f32, w.tell(&w.ways.all[**id as usize], &[], &[]));
    }
}
