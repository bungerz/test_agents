//! hungry <world>: who starves, and what do they do with their time? Years 40 to 60.
use groups::{given::*, land::*, signs::*, start::*, world::*};
fn main() {
    let s: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut w = begin(s, Change::None, Can::default());
    for _ in 0..160 { w.season(); }
    for c in 0..PLACES { let n = w.places[c].who.len(); if n > 4 { println!("place {c}: {n} people, room {:.0}, food {:.2} {:.2}, stock {:.2} {:.2}", w.land.room[c], w.land.brings[c][0], w.land.brings[c][1], w.places[c].stock[0], w.places[c].stock[1]); } }
    let c = (0..PLACES).max_by_key(|&c| w.places[c].who.len()).unwrap();
    let who: Vec<u32> = w.places[c].who.iter().copied().take(3).collect();
    for i in who {
        println!("--- person {i}: strong {:.1}", w.p[i as usize].strong);
        for _ in 0..8 {
            if !w.p[i as usize].alive { println!("dead"); break; }
            w.trace = i;
            w.season();
            let p = &w.p[i as usize];
            println!("   end: left over {:.2?} felt {:.2} swap {:.2} far {:.2} did {}", p.hold, p.felt, p.head.guess(SWAP | w.role(i)), p.head.guess(SWAP | FAR | w.role(i)), if p.act == 255 { "own".into() } else { format!("joint {} pay {:.2} usual {:.2?}", p.act, p.pay, p.usual) });
        }
    }
    let _ = WELL;
}
