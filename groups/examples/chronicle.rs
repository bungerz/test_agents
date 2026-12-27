//! chronicle <world> <change> <years> [place]: one group from its first day to its end, and three of its people in their last years.
//! Every 20 years: how many decide, who counts most and why, what people hold true about whose word counts.
use groups::{land::*, person::*, signs::*, start::*, watch::*, world::*};
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    // which place is largest at the end? The same luck gives the same history, so it can be lived twice.
    let place = a.get(3).copied().unwrap_or_else(|| { let mut w = begin(a[0] as u64, CHANGES[a[1]], Can::default()); for _ in 0..a[2] * 4 { w.season(); } (0..PLACES).max_by_key(|&c| w.places[c].who.len()).unwrap() });
    let mut w = begin(a[0] as u64, CHANGES[a[1]], Can::default());
    println!("place {place}, room {:.0}, food {:.2?}, works need {:.0?} hands and bring at best {:.1?}", w.land.room[place], &w.land.brings[place][..2], w.land.need, w.land.together);
    let mut before = NOBODY;
    for y in 1..=a[2] {
        for _ in 0..4 { w.season(); }
        if y % 20 != 0 || w.places[place].who.len() < 3 { continue; }
        let t = std::mem::take(&mut w.places[place].tally);
        let q = t.people.max(1.0) / 4.0;
        let s = shape(&w, place);
        let f = s.first.0;
        let p = &w.p[f as usize];
        println!("year {y}: {} people, {:.0} decide, own word {:.2} | first: person {f}{} ({} years grown up, {}) weighs {:.2} | life {:.1} robbed {:.2} answered {:.2} made to obey {:.2} joint {:.1} | robbers written {:.1}", s.people, s.deciders, s.own, if f == before { " still" } else { "" }, (w.now - p.born) / 4, tell(p.signs), s.first.1, w.places[place].felt, t.took / q, t.back / q, t.made_to / q, t.joint / q, w.places[place].said[0]);
        before = f;
        let v: Vec<String> = common(&w, place).iter().filter(|x| x.0 & ALONG != 0 && x.2 > 0.15).take(6).map(|x| format!("{:.0}% {} {:+.2}", x.2 * 100.0, tell(x.0 & !ALONG), x.1)).collect();
        println!("      go by: {}", v.join(" | "));
    }
    // three lives: the one who counts most, somebody in the middle, somebody young
    let s = shape(&w, place);
    let who = w.places[place].who.clone();
    let mut old: Vec<u32> = who.clone();
    old.sort_by_key(|&i| w.p[i as usize].born);
    for i in [s.first.0, old[old.len() / 2], old[old.len() * 9 / 10]] {
        println!("--- person {i}, {} years grown up, {}", (w.now - w.p[i as usize].born) / 4, tell(w.p[i as usize].signs));
        let p = &w.p[i as usize];
        let v: Vec<String> = p.ties.iter().filter(|t| t.who != NOBODY).map(|t| format!("{}{} word {:.2} deal {:.2}", t.who, if t.known { "*" } else { "" }, t.word, t.deal)).collect();
        println!("knows: {}", v.join(", "));
        for x in 0..p.head.words.n { println!("   {:+.2}  {}", p.head.words.w[x], tell(p.head.words.sign[x])); }
    }
    let watch = [s.first.0, old[old.len() / 2], old[old.len() * 9 / 10]];
    for t in 0..6 {
        w.season();
        for i in watch { let p = &w.p[i as usize]; if !p.alive { println!("season {t}: {i} is dead"); continue; } println!("season {t}: {i} wanted {} and did {}, it brought {:.2} | holds {:.1?} life {:.2} hurt {:.2} | listens most to {}", p.wish, if p.act == APART { "their own things".into() } else { format!("{}", p.act) }, p.pay, p.hold, p.felt, p.hurt, p.names); }
    }
}
