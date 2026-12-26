//! life <world> <born after year> <born before year> [years]: one whole life in an invented world, season by season.
//! The world is lived twice: once to see who lives longest of those born then, once to follow that person.
#[path = "../tests/worlds/mod.rs"]
mod worlds;
use worlds::*;
fn main() {
    let a: Vec<i32> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let years = a.get(3).copied().unwrap_or(a[2] + 45);
    let mut w = begin(a[0] as u64, Start::Camps, 1);
    let mut end = std::collections::HashMap::new();
    for t in 0..years * 4 { w.season(); w.seen = Default::default(); for (i, p) in w.p.iter().enumerate() { if !p.alive { end.entry(i as u32).or_insert(t); } } }
    let who = (0..w.p.len() as u32).filter(|&i| w.p[i as usize].born >= a[1] * 4 && w.p[i as usize].born < a[2] * 4).max_by_key(|i| (end.get(i).copied().unwrap_or(years * 4) - w.p[*i as usize].born, std::cmp::Reverse(*i))).unwrap();
    let mut w = begin(a[0] as u64, Start::Camps, 1);
    w.follow = Some(who);
    let mut camp = usize::MAX;
    for t in 0..years * 4 {
        w.season();
        let took: Vec<_> = w.seen.took.iter().filter(|x| x.0 == who || x.1 == who).cloned().collect();
        w.seen = Default::default();
        if w.p.len() as u32 <= who { continue; }
        let p = &w.p[who as usize];
        if p.born == t { println!("#{who} grows up in the year {} in camp {}, child of #{}, among {} people; knows:", t / 4, p.camp, p.mother, w.camps[p.camp].len()); for k in &p.known { println!("      {}", w.tell(&w.ways.all[k.way as usize], &[], &[])); } }
        let mut n: Vec<(String, u32)> = vec![];
        for b in w.book.drain(..) { let s = b.split_once('\t').unwrap().1.to_string(); match n.iter_mut().find(|x| x.0 == s) { Some(x) => x.1 += 1, None => n.push((s, 1)) } }
        if !p.alive { println!("year {:.2}: #{who} dies, {} years after growing up; felt {:.1}", t as f32 / 4.0, (t - p.born) / 4, p.felt); break; }
        if p.camp != camp { camp = p.camp; println!("year {}: lives in camp {camp} with {} others", t / 4, w.camps[camp].len() - 1); }
        println!("year {:.2} felt {:.1}, camp of {}, {} others liked, {} disliked", t as f32 / 4.0, p.felt, w.camps[camp].len(), p.ties.iter().filter(|x| x.like > 0.3).count(), p.ties.iter().filter(|x| x.like < -0.3).count());
        for (s, c) in n { println!("      {c}x {s}"); }
        for (i, j, k, m) in took { println!("      ! #{i} takes {m:.1} {} from #{j}", w.name(k)); }
    }
}
