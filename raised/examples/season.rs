//! season <from> <to> : does it matter in which month a country begins? Of 100 people who know everything and live together, alive after a year, by country.
use raised::{land::*, plain::*, world::*}; use rayon::prelude::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    for month in [0, 3, 6, 9] { let v: Vec<(usize, usize, Vec<usize>, f32)> = (a[0]..=a[1]).into_par_iter().map(|s| { let mut w = World::on(Country::new(s, 5, Sort::Any), 0, How::default()); w.t = month * 16; w.group(12 + (s % 13) as usize); let n = w.people(); let cold = raised::land::nights(&w.places[w.land.start as usize].c, month as usize); let mut m = vec![]; for _ in 0..12 { for _ in 0..16 { w.plain_moment(Life::Together { knows: true }); } m.push(w.people()); } (n, w.people(), m, cold) }).collect();
        println!("begins in month {month}: alive {:.0} of 100; left at the end of each month {:?}; by country {:?}; cold at the beginning {:?}", 100.0 * v.iter().map(|x| x.1).sum::<usize>() as f64 / v.iter().map(|x| x.0).sum::<usize>() as f64, (0..12).map(|k| v.iter().map(|x| x.2[k]).sum::<usize>()).collect::<Vec<_>>(), v.iter().map(|x| 100 * x.1 / x.0).collect::<Vec<_>>(), v.iter().map(|x| (x.3 * 10.0).round() / 10.0).collect::<Vec<_>>()); }
}
