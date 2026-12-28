//! room <from> <to> <years> <ideas>: how many people there are, every so often. Only looks.
use folk::world::*;
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let r: Vec<Vec<usize>> = (a[0] as u64..=a[1] as u64).into_par_iter().map(|s| { let mut w = World::new(s, 1, Way { ideas: a[3], tells: true, others: true }); (0..a[2]).map(|_| { if w.people() > 0 { w.year(); } w.people() }).collect() }).collect();
    let n = r.len(); print!("{} by {} km, {} ideas, people a land after years", folk::place::SIDE, folk::place::SIDE, a[3]); for y in [1, 5, 10, 20, 40, 60, 80, 100, 150, 200, 300] { if y <= a[2] { print!("  {y}: {:.1}", r.iter().map(|x| x[y - 1]).sum::<usize>() as f32 / n as f32); } } let mut e: Vec<usize> = r.iter().map(|x| *x.last().unwrap()).collect(); e.sort(); println!(" | at the end {e:?}");
}
