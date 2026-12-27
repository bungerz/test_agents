//! The placed town (a TEST ONLY) still works after 100 years, and falls apart without the one necessary part.
//! The marks stand in results/groups/README.md. This is a small guard; the full table comes from `examples/town`.
#[allow(dead_code)]
mod placed;
use placed::*;
use groups::world::Can;
#[test]
fn most_of_the_town_outlives_its_people() {
    let runs: Vec<_> = (1..=5).map(|s| (live(s, Can::default()), (0..5).map(|p| live(s, twin(p))).collect::<Vec<_>>())).collect();
    let ok: Vec<usize> = (0..5).map(|p| runs.iter().filter(|(t, tw)| holds(p, t.0[p], t.1[p], tw[p].1[p])).count()).collect();
    println!("{ok:?}");
    assert!(ok.iter().filter(|&&x| x >= 4).count() >= 4, "{ok:?}");
}
