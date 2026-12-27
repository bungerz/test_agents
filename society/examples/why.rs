//! why <years> <world>...: some people, and what they think of the best tool they could make now. Only looks.
use society::world::*;
fn main() { let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); for &s in &a[1..] { let mut w = World::new(s, 1, Way { knows: true, relive: true, ..Default::default() }); while w.now < a[0] as u32 * 4 { w.season(); } let who: Vec<u32> = (0..w.p.len() as u32).filter(|&i| w.p[i as usize].alive).collect(); for i in who.iter().step_by(who.len() / 4) { println!("world {s}, place {}: {}", w.p[*i as usize].place, w.why_not(*i)); } } }
