//! A small piece of our world, placed by hand. A TEST ONLY: it never counts as something people built.
//! Placed is only what stands in heads, who holds which thing, how well the old know the craft, and what lies where.
use groups::{given::*, land::*, luck::*, mind::Head, person::*, signs::*, world::*};

pub fn me(s: u64) -> u64 { s << ME }
/// What everybody there takes for true.
pub fn heads() -> Vec<(u64, f32)> {
    vec![
        // company: who works with the big thing gets something for it; who gives for work sees them again
        (WORK, 1.2), (GIVE | WORKED, 1.5), (NOTHING | WORKED, -0.5),
        // school: showing the young the craft is paid; who gives for it gets shown more
        (SHOW | NEW, 1.2), (GIVE | SHOWED, 1.5), (NOTHING | SHOWED, -0.5),
        // court: whoever wears the band says that robbers get hit, and people go by that
        (HIT | TOOK, -0.2), (HIT | TOOK | me(BAND), 2.0), (JUDGE | BAND, 1.2), (TAKE, -0.8),
        // council: people go by the one who is named by most
        (ALONG | SELF, 0.3), (ALONG | TOP, 1.2),
        // the neighbours
        (SWAP, 0.4), (SWAP | FAR, 0.6),
    ]
}
pub fn town(seed: u64, can: Can) -> World { town_of(seed, can, 50) }
/// The same with more people, and as much more land and workshop.
pub fn town_of(seed: u64, can: Can, people: usize) -> World {
    let big = people as f32 / 50.0;
    let land = Land { brings: vec![[1.3, 0.12, 0.1, 2.4, 0.0], [0.12, 1.3, 0.1, 2.4, 0.0]], room: vec![150.0 * big; 2], big: 2.5, big_kind: 2, big_hands: 10.0 * big, together: [2.0; TOGETHER], need: [15.0; TOGETHER], spill: 0.3, keeps: [0.4, 0.6, 0.8, 0.8, 0.98], way: 0.2, move_: 3.0, carry: 2.0, hide: 0.1 };
    let mut w = World::new(land, stir(seed));
    w.can = can;
    for c in 0..2 {
        for x in 0..people {
            let i = w.add(c, NOBODY) as usize;
            let age = w.l.below(OLD as usize) as i32;
            let mut h = Head::default();
            for (s, v) in heads() { h.put(s, v, 0); }
            for s in h.shelves_mut() { s.open = [groups::mind::SURE; HEAD]; }
            let p = &mut w.p[i];
            p.born = -age; p.head = h.into(); p.usual = [1.0; TOGETHER]; p.felt = 5.0; p.hold = [1.0, 1.0, 0.0, 0.0, 0.0];
            if age > 40 { p.skill = 0.7; }
            if x == 0 { p.thing = 1; }
            if x == 1 { p.thing = BIG_THING; }
        }
    }
    w
}
/// The five measures over some years: useful things in use, robberies, mastery, the word of the one named by most, the scarcer food.
pub fn measure(w: &mut World, years: usize) -> [f32; 5] {
    w.seen = Seen::default();
    let (mut skill, mut old, mut scarce) = (0.0f32, 0.0f32, 0.0f32);
    for _ in 0..years * 4 {
        w.season();
        for c in 0..2 { for &i in &w.places[c].who { let p = &w.p[i as usize]; if w.now - p.born > 40 { skill += p.skill; old += 1.0; } scarce += p.hold[1 - c] / w.land.keeps[1 - c]; } }
    }
    let s = &w.seen;
    let q = s.people.max(1.0);
    [s.ate[2] / q, s.took as f32 / q * 4.0, skill / old.max(1.0), s.office[1] / s.office[0].max(1.0), scarce / q]
}
pub const PARTS: [&str; 5] = ["company", "court", "school", "elected council", "neighbours"];
pub fn twin(part: usize) -> Can {
    let mut c = Can::default();
    match part { 0 => c.reward = false, 1 => c.see_bands = false, 2 => c.show = false, 3 => c.see_named = false, _ => c.road = false }
    c
}
/// As written in results/groups/README.md before the engine was finished.
pub fn holds(part: usize, early: f32, late: f32, twin: f32) -> bool {
    if part == 3 && (early < 0.0 || late < 0.0) { return false; } // too few occasions to say anything
    let twin = twin.max(0.0);
    if part == 1 { late <= early.max(1e-3) / 0.6 && twin >= 1.5 * late.max(1e-3) } else { late >= 0.6 * early && late >= 1.5 * twin }
}
/// The council is counted over the years 0 to 20, because in ten years there may be no occasion at all. -1: fewer than 5 occasions.
fn share(o: [f32; 2]) -> f32 { if o[0] < 5.0 { -1.0 } else { o[1] / o[0] } }
pub fn live(seed: u64, can: Can) -> ([f32; 5], [f32; 5], usize) {
    let mut w = town(seed, can);
    for _ in 0..40 { w.season(); }
    let first = w.seen.office;
    let mut a = measure(&mut w, 10);
    a[3] = share([first[0] + w.seen.office[0], first[1] + w.seen.office[1]]);
    for _ in 0..240 { w.season(); }
    let mut b = measure(&mut w, 20);
    b[3] = share(w.seen.office);
    (a, b, w.alive())
}
