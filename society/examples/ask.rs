//! ask <world> <years> <how many> [hungry|alone]: what do people foresee? Only looks.
use society::world::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let mut w = World::new(a[0].parse().unwrap(), 1, Way::default()); let years: u32 = a[1].parse().unwrap(); let who = a.get(3).map_or("", |x| x);
    while w.now < years * 4 { w.season(); }
    let who: Vec<u32> = (0..w.p.len() as u32).filter(|&i| { let p = &w.p[i as usize]; p.alive && match who { "hungry" => p.fed < 0.7 && p.food() < 0.7, "alone" => w.places[p.place].who.len() < 2, _ => true } }).collect();
    println!("{} people, {} such", w.alive(), who.len());
    for i in who.iter().step_by((who.len() / a[2].parse::<usize>().unwrap()).max(1)) { let p = &w.p[*i as usize]; println!("near: {:?}", w.places[p.place].near.iter().map(|&q| w.places[q].who.len()).collect::<Vec<_>>()); print!("{}", w.ask(*i)); }
}
