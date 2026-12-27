//! look_in <world> <years> <every>: how the people of a practice world are, one line for each place with people, and one person's deeds.
use society::{head::*, nature::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); let mut w = World::new(a[0], 1, Way::default());
    while (w.now as u64) < a[1] * 4 { w.season();
        if w.now as u64 % (a[2] * 4) < 4 && w.alive() > 0 {
            println!("--- year {} season {}: {} people", w.now / 4, w.now % 4, w.alive());
            for (c, p) in w.places.iter().enumerate() { if p.who.is_empty() { continue; } let n = p.who.len() as f32; let m = |f: &dyn Fn(&Person) -> f32| p.who.iter().map(|&i| f(&w.p[i as usize])).sum::<f32>() / n;
                println!("  place {c}: {n} people, fed {:.2}, food {:.1}, feel {:.2}, health {:.2}, kids {:.1}; wild {}; lying {}", m(&|p| p.fed), m(&|p| p.food()), m(&|p| p.feels), m(&|p| p.health), m(&|p| p.kids.len() as f32),
                    p.wild.iter().map(|x| format!("{}{}:{:.2}(feeds {:.1} rots {:.2})", x.kind, if w.n.force[x.kind] > 1.0 { format!("x{:.0}*{:.1}", w.n.force[x.kind], w.n.big[x.kind]) } else { String::new() }, x.stock / x.room, w.n.does(&w.n.raw[x.kind])[FEEDS], w.n.does(&w.n.raw[x.kind])[ROTS])).collect::<Vec<_>>().join(" "), p.lying.len()); }
            if let Some(q) = w.p.iter().find(|p| p.alive) { println!("  one: fed {:.2} food {:.1} outlook {:.1} feels {:.2}, holds {}", q.fed, q.food(), q.outlook, q.feels, q.hold.iter().map(|h| format!("{:.1}x(f{:.1} r{:.2} s{})", h.t.much, h.d[FEEDS], h.d[ROTS], h.t.steps)).collect::<Vec<_>>().join(" ")); let _ = S; }
        } }
}
