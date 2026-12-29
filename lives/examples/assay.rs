//! For measuring only: which ways spread, and are they good for those who have them, and for all? Lives a country, takes the ways most people have at the end, and gives each of them by hand to every fourth of new people in the same country.
//! assay <country> <years> <how many ways> <years to test>
use folk::world::Country; use lives::{deeds::named, ways::*, world::*}; use rayon::prelude::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); let land = Country::new(a[0]); let mut w = World::on(&land, 1, How::default()); for _ in 0..a[1] { w.year(); }
    let mut by: std::collections::HashMap<(u32, u32), (usize, f32, Way)> = Default::default(); for p in w.p.iter().filter(|p| p.on) { for x in p.ways.iter().filter(|x| !x.trial) { let e = by.entry(x.first).or_insert((0, 0.0, x.clone())); e.0 += 1; e.1 += x.before.max(x.used); } } let mut v: Vec<_> = by.into_values().collect(); v.sort_by_key(|x| std::cmp::Reverse(x.0)); v.truncate(a[2] as usize);
    let mut jobs: Vec<Option<Way>> = vec![None]; jobs.extend(v.iter().map(|x| Some(x.2.clone())));
    let out: Vec<String> = jobs.par_iter().map(|x| { let mut u = World::on(&land, 2, How::default()); for p in &mut u.p { p.heart[3] = 0.0; p.heart[9] = 0.0; } if let Some(x) = x { for (k, p) in u.p.iter_mut().enumerate() { if k % 8 < 2 { p.ways.push(Way { trial: false, off: false, firm: 0.8, ..x.clone() }); } } }
        for _ in 0..a[3] { u.year(); } let c = &u.count; let of = |yes: bool| { let v: Vec<f32> = (0..150u32).filter(|i| u.p[*i as usize].on && (*i % 8 < 2) == yes).map(|i| u.bad(i, i)).collect(); (v.len(), v.iter().sum::<f32>() / v.len().max(1) as f32) }; let (h, o) = (of(true), of(false));
        format!("people {} starved {:.1} taken {:.1} moved {:.1} | with it {} feel {:.2}, without {} feel {:.2}", u.people(), c.died[1] / c.lived * 100.0, c.taken / c.lived, c.moved / c.lived, h.0, h.1, o.0, o.1) }).collect();
    println!("nobody has any: {}", out[0]); for (k, (n, used, x)) in v.iter().enumerate() { println!("{n} have it, {:.1} a month: {} {} {:.2}, wide {:.2}, {:?}\n      {}", used / *n as f32, if x.force < 0.0 { "leave" } else { "do" }, named(x.deed), x.force * 2.0 * 0.8, x.wide, (0..K).filter(|k| x.looks_at[*k] != 0).map(|k| (k, (x.key.at(k) * 10.0).round() / 10.0)).take(8).collect::<Vec<_>>(), out[k + 1]); }
}
