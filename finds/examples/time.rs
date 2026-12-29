//! time <country> <years> <moments> <try>: only for measuring: how long a year takes; then waits for a line and lives so many moments, for a profiler.
use finds::world::*; use folk::world::Country;
fn main() { let a: Vec<String> = std::env::args().collect(); let mut w = World::on(&Country::new(a[1].parse().unwrap()), 1, How { try_: a[4].parse().unwrap(), ..How::default() }); for _ in 0..a[2].parse::<usize>().unwrap() { let t = std::time::Instant::now(); w.year(); println!("{:?}, {} people", t.elapsed(), w.people()); }
    if a[3] != "0" { let mut s = String::new(); std::io::stdin().read_line(&mut s).unwrap(); for _ in 0..a[3].parse::<usize>().unwrap() { w.moment(); } println!("done"); } }
