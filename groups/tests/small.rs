//! Small worlds whose answer is known. If one of these fails, nothing larger is worth looking at.
use groups::{given::*, land::*, luck::*, person::*, signs::*, watch::*, world::*};

fn land(places: usize) -> Land {
    Land { brings: vec![[1.0, 0.7, 0.2, 0.0, 0.0]; places], room: vec![60.0; places], big: 0.0, big_kind: 2, big_hands: 5.0, together: [3.0; TOGETHER], need: [15.0; TOGETHER], spill: 0.2, keeps: [0.4, 0.6, 0.9, 0.9, 0.98], way: 0.5, move_: 3.0, carry: 1.0, hide: 0.2 }
}
/// Everybody begins by going by their own word.
fn camp(seed: u64, land: Land, people: usize) -> World {
    let n = land.brings.len();
    let mut w = World::new(land, stir(seed));
    for c in 0..n { for _ in 0..people { let i = w.add(c, NOBODY) as usize; w.p[i].born = -(w.l.below(60) as i32); w.p[i].head.put(ALONG | SELF, 0.7, 0); w.p[i].usual = [1.0; TOGETHER]; w.p[i].hold = [1.0; GOODS]; } }
    w
}

/// Three of thirty see what is best, the others see nothing. Nobody hits. The word of the three must come to count much more
/// than that of the others; and where all see equally well nobody's may.
#[test]
fn those_who_know_are_heard() {
    // how much an average one of the three weighs with the others, as a multiple of an average one of the rest who were there from the start
    let run = |clever: bool| {
        let (mut three, mut rest) = ((0.0, 0.0), (0.0, 0.0));
        for seed in 1..=60 {
            let mut w = camp(seed, land(1), 30);
            w.can.hit = false;
            for t in 0..80 {
                for i in 0..w.p.len() { w.p[i].sight = if clever { if i < 3 { 9.0 } else { 0.02 } } else { 1.0 }; }
                w.season();
                if t < 40 { continue; }
                let who = w.places[0].who.clone();
                for &i in &who {
                    let v = weights(&w, i, &who);
                    for (y, &j) in who.iter().enumerate() { if j == i || j >= 30 { continue; } let s = if j < 3 { &mut three } else { &mut rest }; s.0 += v[y]; s.1 += 1.0; }
                }
            }
        }
        (three.0 / three.1) / (rest.0 / rest.1)
    };
    let (a, b) = (run(true), run(false));
    println!("weight of those who know, as a multiple of the others': {a:.2}; where all see alike: {b:.2}");
    assert!(a > 2.0 && b < 1.5 && a > b + 1.0);
}

/// People go by whoever wears the band. The one who wears it dies, somebody else picks it up: now the word of the new one counts.
#[test]
fn the_band_outlives_the_one_who_wears_it() {
    let mut w = camp(5, land(1), 30);
    for i in 0..30 { w.p[i].head.put(ALONG | BAND, 1.5, 0); for s in w.p[i].head.shelves_mut() { s.open = [groups::mind::SURE; HEAD]; } }
    w.p[3].thing = 1;
    w.season();
    let a = shape(&w, 0);
    assert_eq!(a.first.0, 3);
    w.places[0].who.retain(|&i| i != 3);
    w.p[3].alive = false;
    w.p[3].thing = 0;
    w.p[17].thing = 1;
    w.season();
    let b = shape(&w, 0);
    assert_eq!(b.first.0, 17);
    assert!(b.first.1 > 0.5, "{b:?}");
}

/// Hungry people find what grows there.
#[test]
fn the_hungry_find_food() {
    let mut l = land(1);
    for r in &mut l.room { *r = 500.0; }
    let mut w = camp(7, l, 30);
    for _ in 0..40 { w.season(); }
    w.seen = Seen::default();
    for _ in 0..80 { w.season(); }
    assert!(w.alive() > 30 && (w.seen.starved as f32) < 0.002 * w.seen.people, "{} {:?}", w.alive(), w.seen);
}

/// Who isn't paid stays away from that one, and not from everybody.
#[test]
fn who_is_not_paid_stays_away() {
    let mut p = Person::new(0, 0, NOBODY);
    let mut l = Luck(3);
    p.head.put(WORK, 0.8, 0);
    for s in p.head.shelves_mut() { s.open = [groups::mind::SURE; HEAD]; }
    p.tie_mut(9, 0);
    for _ in 0..2 { let t = p.ties.iter_mut().find(|t| t.who == 9).unwrap(); p.head.learn(WORK, 0.0, Some((&mut t.deal, &mut t.open)), 1.0, 1, &mut l); }
    assert!(p.head.guess(WORK) + p.deal(9) < 0.4 && p.head.guess(WORK) > 0.6, "{} {}", p.head.guess(WORK), p.deal(9));
}

/// The same luck gives the same history.
#[test]
fn same_luck_same_history() {
    let run = |s: u64| { let mut w = camp(s, land(3), 20); for _ in 0..200 { w.season(); } (w.alive(), w.places.iter().map(|c| c.felt.to_bits()).collect::<Vec<_>>()) };
    assert_eq!(run(1), run(1));
    assert_ne!(run(1), run(2));
}

/// Goods don't come from nowhere: swapping, giving and taking move them.
#[test]
fn food_must_be_fetched() {
    let mut l = land(2);
    l.brings = vec![[0.0; GOODS]; 2];
    let mut w = camp(9, l, 30);
    for _ in 0..60 { w.season(); }
    assert_eq!(w.alive(), 0);
}
