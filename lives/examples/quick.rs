//! quick <country> <moments>: how long the moments take, without the time to make the country.
use folk::world::Country; use lives::world::*;
fn main() { let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); let c = Country::new(a[0]); let mut w = World::on(&c, 1, How { ways: a.get(2) != Some(&0), ..How::default() }); let t = std::time::Instant::now(); for _ in 0..a[1] { w.moment(); } let s = t.elapsed().as_secs_f32(); println!("{} people, {:.1} person-years, {:.2} ms each; ate {:.3}", w.people(), w.count.lived, 1000.0 * s / w.count.lived as f32, w.count.ate); }
