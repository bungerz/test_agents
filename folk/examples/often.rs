//! often <country> <years>: how often a year people think their life over, by the number of ideas they were born with. Only looks.
use folk::world::*;
fn main() { let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let mut w = World::new(a[0] as u64, 1, Way::default());
    for y in 1..=a[1] { w.count = Count::default(); w.year(); if y % 5 == 0 { let k = &w.count; println!("country {} year {y} people {} thinks {:.2} changes {:.2} tries {:.2} in a year lived", a[0], w.people(), k.thinks as f64 / k.lived.max(1.0) as f64, k.changes as f64 / k.lived.max(1.0) as f64, k.tries as f64 / k.lived.max(1.0) as f64); } } }
