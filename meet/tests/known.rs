//! Small lives with a known answer.
use meet::{given::*, nature::*, oracle, people::*};
const START: Inborn = Inborn { feels: FEELS, back: BACK, ahead: AHEAD, curious: CURIOUS };
fn live(n: &Nature, places: usize, size: usize, seasons: usize, can: Can, seed: u64) -> (f32, [f32; DEEDS], Society) {
    let mut w = Society::new(n.clone(), places, size, START, can, seed);
    let (mut sum, mut count, mut did) = (0.0, 0.0, [0.0; DEEDS]);
    for t in 0..seasons { w.season(); if t >= seasons * 3 / 4 { for c in &w.places { for &i in &c.who { sum += feels(w.p[i as usize].got); count += 1.0; did[w.p[i as usize].deed as usize] += 1.0; } } } }
    for d in &mut did { *d /= count; }
    (sum / count, did, w)
}
/// One deed costs whoever does it a little and helps all a lot.
fn dam() -> Nature { Nature { own: [2.0, 1.2, 0.3, 0.3, 0.3], grow: [0.0, 1.2, 0.0, 0.0, 0.0], ..Default::default() } }

#[test]
fn somebody_alone_finds_the_best_deed() {
    let n = Nature { own: [1.0, 0.5, 3.0, 2.0, 0.7], ..Default::default() };
    let (_, did, w) = live(&n, 60, 1, 400, ALL, 1);
    // a child needs a free place: births 4/80 x 3/4, deaths 1/80, so about two places in three are lived in
    assert!(w.alive() > 28, "{}", w.alive());
    assert!(did[2] > 0.9, "{did:?}");
}
#[test]
fn a_face_shown_to_the_wrong_person_brings_nothing() {
    let n = dam();
    let right = live(&n, 8, 25, 400, ALL, 2).1[1];
    let none = live(&n, 8, 25, 400, Can { faces: false, ..ALL }, 2).1[1];
    let wrong = live(&n, 8, 25, 400, Can { right: false, ..ALL }, 2).1[1];
    assert!(right > 0.8 && none < 0.1 && wrong < 0.4, "right {right} none {none} wrong {wrong}");
}
#[test]
fn where_nobody_helps_to_foresee_nobody_is_looked_at_by_many() {
    let n = Nature { own: [1.0, 0.5, 3.0, 2.0, 0.7], ..Default::default() };
    let w = live(&n, 4, 100, 400, ALL, 3).2;
    for c in &w.places { let most = c.who.iter().map(|&i| w.p[i as usize].seen_by).fold(0.0, f32::max); assert!(most < 0.25, "{most}"); }
}
#[test]
fn same_luck_same_history() {
    let n = Nature::draw(7);
    let (a, b, c) = (live(&n, 4, 25, 200, ALL, 4), live(&n, 4, 25, 200, ALL, 4), live(&n, 4, 25, 200, ALL, 5));
    assert_eq!((a.0, a.1), (b.0, b.1));
    assert_ne!(a.0, c.0);
}
#[test]
fn the_best_possible_is_at_least_as_good_as_all_doing_the_same() {
    for seed in 1..40 {
        let n = Nature::draw(seed);
        let best = oracle::possible(&n, 100, 6, 200, 400, 1);
        for k in 0..DEEDS {
            let (mut sum, mut got, mut l) = (0.0, vec![], meet::luck::Luck(9));
            for c in 0..6 { let mut s = n.spot(c, 120); for t in 120..400 {
                let luck: Vec<f32> = (0..100).map(|_| if l.chance(n.bad) { n.left } else { 1.0 }).collect();
                n.season(&mut s, &[k as u8; 100], &luck, &mut got, &mut l);
                if t >= 200 { sum += got.iter().map(|g| feels(*g)).sum::<f32>() / 100.0 / 1200.0; }
            } }
            assert!(best > sum - 0.03, "situation {seed}: best {best}, all do {k}: {sum}");
        }
    }
}
