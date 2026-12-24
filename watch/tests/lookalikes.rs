//! The early test *Look-alikes*: staged cases that look like money, law, tribute, a town or a state and are none have to be turned down,
//! and the true ones beside them have to be found. Nothing here says that any of it ever comes up by itself.
use watch::names;
use world::deal::Good;
use world::pact::*;
use world::world::{Knobs, World};

fn small_world() -> World {
    let mut w = World::new(5, 12, 12, Knobs::default());
    w.settle(12);
    for _ in 0..90 * 12 {
        w.step();
    }
    assert!(w.count() > 150, "too few people to stage anything: {}", w.count());
    w.pacts.clear();
    w.log.last_pays.clear();
    w.log.last_deals.clear();
    w
}
fn fits(w: &mut World, name: &str) -> bool {
    names(w).iter().find(|n| n.name == name).unwrap_or_else(|| panic!("no such name: {name}")).fits
}

/// Something is given in return `times` times: so many of those had it from others, so many went to someone without any use for it.
fn paid(w: &mut World, times: u32, from_others: u32, no_use: u32, kinds: u32) -> bool {
    let d = 3;
    w.log.last_pays.clear();
    w.log.last_deals.clear();
    w.log.last_pays.insert(d, [times, from_others, no_use]);
    for k in 0..kinds {
        w.log.last_deals.insert((Good::Thing(10 + k), Good::Thing(d)), (times / kinds, 1.0));
    }
    fits(w, "money")
}

#[test]
fn money() {
    let mut w = small_world();
    assert!(paid(&mut w, 300, 200, 200, 20), "what people take only to pass it on is money");
    assert!(!paid(&mut w, 1500, 1050, 0, 80), "huts that everyone takes to live in are not");
    assert!(!paid(&mut w, 300, 15, 200, 20), "nor is what only its makers give");
    assert!(!paid(&mut w, 300, 200, 200, 2), "nor what buys only two kinds of things");
    assert!(!paid(&mut w, 20, 15, 15, 10), "nor what is hardly ever given");
    // The true one must not hide behind something given more often.
    w.log.last_pays.insert(4, [2000, 1500, 0]);
    paid(&mut w, 300, 200, 200, 20);
    w.log.last_pays.insert(4, [2000, 1500, 0]);
    for k in 0..30 {
        w.log.last_deals.insert((Good::Thing(50 + k), Good::Thing(4)), (60, 1.0));
    }
    assert!(fits(&mut w, "money"), "money is money, even if huts change hands more often");
}

fn rule(when: When, who: Who, act: Do, whom: Who) -> Rule {
    Rule { when, who, act, much: Much::Tens(1), whom, what: What::Any }
}
/// All homes of the world in one group that is 40 years old.
fn group(w: &World, rules: Vec<(Rule, [f32; 2])>) -> Pact {
    let homes: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive).collect();
    let who = homes.iter().map(|&i| Member { group: false, slot: i, id: w.hearths[i as usize].id, since: w.month - 480, tally: 0.0, hurt: 0.0, put: 0.0 }).collect();
    Pact { id: 1, alive: true, born: w.month - 480, who, folk: homes, first: Some(0), rules: rules.iter().map(|r| r.0).collect(), kept: rules.iter().map(|r| r.1).collect(), ..Default::default() }
}
fn law(w: &mut World, rules: Vec<(Rule, [f32; 2])>) -> bool {
    let p = group(w, rules);
    w.pacts = vec![p];
    fits(w, "law")
}

#[test]
fn law_and_look_alikes() {
    let mut w = small_world();
    let leave = (rule(When::Always, Who::Each, Do::Leave, Who::Each), [20.0, 1.0]);
    assert!(law(&mut w, vec![leave, (rule(When::Broken, Who::First, Do::Take, Who::Doer), [3.0, 0.1])]), "someone else makes the doer pay: law");
    assert!(!law(&mut w, vec![leave]), "a word that nothing follows from is no law");
    assert!(!law(&mut w, vec![leave, (rule(When::Broken, Who::First, Do::Take, Who::Doer), [0.0, 5.0])]), "nor a threat that nobody carries out");
    assert!(!law(&mut w, vec![leave, (rule(When::Harmed, Who::Sufferer, Do::Hit, Who::Doer), [3.0, 0.1])]), "nor revenge by the one who was hurt");
    assert!(!law(&mut w, vec![leave, (rule(When::Harmed, Who::First, Do::Hit, Who::Doer), [3.0, 0.1])]), "nor revenge on strangers who rob one of us");
    assert!(!law(&mut w, vec![leave, (rule(When::Broken, Who::Rest, Do::Give, Who::First), [3.0, 0.1])]), "nor robbery of everyone that calls itself a punishment");
    let mut young = group(&w, vec![leave, (rule(When::Broken, Who::First, Do::Take, Who::Doer), [3.0, 0.1])]);
    young.born = w.month - 24;
    w.pacts = vec![young];
    assert!(!fits(&mut w, "law"), "nor something two years old");
}

#[test]
fn tribute_and_look_alikes() {
    let mut w = small_world();
    let mut p = group(&w, vec![(rule(When::Each(12), Who::Rest, Do::Give, Who::First), [5.0, 0.1])]);
    p.forced = true;
    p.who[0].tally = 500.0;
    w.pacts = vec![p.clone()];
    assert!(fits(&mut w, "tribute"), "agreed under threat, and the first one lives from it");
    p.who[0].tally = 0.0;
    w.pacts = vec![p.clone()];
    assert!(!fits(&mut w, "tribute"), "a threat that brings the first one nothing");
    p.who[0].tally = 500.0;
    p.forced = false;
    w.pacts = vec![p];
    assert!(!fits(&mut w, "tribute"), "gifts to someone whom people chose themselves");
}

#[test]
fn crowds_and_the_dead() {
    let mut w = small_world();
    // Everyone in one place, a thousand of them on paper: each home counted several times is still a crowd that feeds itself.
    let homes: Vec<usize> = (0..w.hearths.len()).filter(|&i| w.hearths[i].alive).collect();
    let sq = w.hearths[homes[0]].sq;
    for &i in &homes {
        let many = w.hearths[i].who.clone();
        for _ in 0..8 {
            w.hearths[i].who.extend(&many);
        }
        w.hearths[i].sq = sq;
        w.hearths[i].got_food = 0.0;
    }
    assert!(w.count() > 1000);
    assert!(!fits(&mut w, "town"), "a crowd where everyone feeds themselves is no town");
    for &i in &homes {
        w.hearths[i].got_food = 1e9;
    }
    assert!(fits(&mut w, "town"), "a crowd that others feed is one");
    // Nobody left: nothing is there, whatever the records of the last year say.
    for &i in &homes {
        w.hearths[i].alive = false;
        w.hearths[i].who.clear();
    }
    let left: Vec<&str> = names(&mut w).iter().filter(|n| n.fits).map(|n| n.name).collect();
    assert!(left.is_empty(), "names given to a dead world: {left:?}");
}
