//! People whose feelings learn. Every thing has a story: what one feels goes back through the thing it came from, to everything one did to it before. The design and what counts as success: results/story/README.md.
//! head.rs remembers and knows nothing about nature; feel.rs is how feelings travel; deeds.rs is a turn; world.rs is what there is and how time goes round; given.rs is everything with a number that people are given.
pub mod deeds;
pub mod feel;
pub mod given;
pub mod head;
pub mod placed;
pub mod world;

#[cfg(test)]
mod tests {
    use crate::{given::*, head::*, world::*};
    use earth::{luck::Luck, stuff::*};
    use folk::world::Country;
    const ALL: [(&str, &str); 5] = [("deeds", include_str!("deeds.rs")), ("feel", include_str!("feel.rs")), ("given", include_str!("given.rs")), ("head", include_str!("head.rs")), ("world", include_str!("world.rs"))];
    /// The people's code must not know what only people can make. (A word list catches only the clumsy breaches; the rest needs a reader.)
    #[test]
    fn no_word_for_what_people_make() {
        for (name, text) in ALL { for word in ["chief", "leader", "ruler", "king", "tribute", "tax", "steal", "thief", "rob", "owner", "owns", "property", "trade", "price", "money", "vote", "law ", "fair", "punish", "army", "soldier", "inherit", "member", "council", "wage", "farm", "farmer", "debt", "promise"] {
            let low = text.to_lowercase(); let hit = low.lines().find(|l| l.split(|c: char| !c.is_alphabetic()).any(|w| w == word.trim())); assert!(hit.is_none(), "{name}: {word}: {hit:?}"); } }
    }
    /// The head can't look into nature or into the world. Luck is all it may use.
    #[test]
    fn the_head_does_not_know_nature() {
        for line in include_str!("head.rs").lines().filter(|l| !l.trim_start().starts_with("//")) { assert!(!line.replace("earth::luck", "").contains("earth::"), "{line}"); for word in ["crate::world", "world::", "folk", "deeds::"] { assert!(!line.contains(word), "{line}"); } }
    }
    fn small() -> World { let mut w = World::on(&Country::new(3), 1, Way::default()); for _ in 0..3 { w.moment(); } w }
    #[test]
    fn same_luck_same_history() { let go = || { let mut w = small(); for _ in 0..12 { w.moment(); } (w.people(), w.l.0, w.count.ate) }; assert_eq!(go(), go()); }
    /// What a deed is part of and what it thinks it is part of agree, after everything that can happen; and every thing lies where it says it lies.
    #[test]
    fn stories_and_places_add_up() {
        let mut w = small(); for _ in 0..60 { w.moment(); } let mut n = vec![0u16; w.deeds.len()]; let gone: std::collections::HashSet<u32> = w.free_deeds.iter().copied().collect(); let away: std::collections::HashSet<u32> = w.free_things.iter().copied().collect();
        for (k, x) in w.things.iter().enumerate() { if !away.contains(&(k as u32)) { for d in &x.story { n[*d as usize] += 1; } } } for f in w.fields.iter().filter(|f| f.on) { for d in &f.story { n[*d as usize] += 1; } } for p in w.p.iter().filter(|p| p.on) { for d in p.here.iter().chain(&p.lately).chain(p.knows.iter().flat_map(|k| &k.story)) { n[*d as usize] += 1; } }
        for (k, d) in w.deeds.iter().enumerate() { if !gone.contains(&(k as u32)) { assert_eq!(d.held_by, n[k], "deed {k}"); } else { assert_eq!(n[k], 0, "deed {k} is over, but still somewhere"); } }
        for (k, x) in w.things.iter().enumerate() { if away.contains(&(k as u32)) { continue; } let k = k as u32; match x.at { At::Hand(i) => assert!(w.p[i as usize].on && w.p[i as usize].hands.contains(&k)), At::In(h) => assert!(w.things[h as usize].inside.contains(&k)), At::Cell(_) => {} At::Gone => panic!("thing {k} is nowhere") } }
    }
    /// Good that comes late goes back along the thing to the first deed, and not to what one did in between to something else.
    #[test]
    fn late_good_goes_back_along_the_thing() {
        let mut w = small(); let i = 0; let stuff = w.n.ground[0].stuff; let c = w.p[0].cell; let (a, b) = (w.new_thing(stuff, 1.0, 255, 0.0, At::Cell(c), vec![]), w.new_thing(stuff, 1.0, 255, 0.0, At::Cell(c), vec![])); let first = w.begins(i, PRESS, Key::NOTHING, 0.0); w.into_thing(a, first); w.t += 5 * MOMENTS; let other = w.begins(i, PRESS, Key::NOTHING, 0.0); w.into_thing(b, other); w.t += 1;
        let story = w.things[a as usize].story.clone(); w.feels(i, 1.0, &story, NONE); let (x, y) = (w.deeds[first as usize].came, w.deeds[other as usize].came); assert!(x > 0.6 && x < 1.0 && y == 0.0, "{x} {y}");
    }
    /// What somebody says changes how the same moment draws the one who hears it. Whoever turns out wrong is believed less.
    #[test]
    fn words_change_what_draws() {
        let (mut l, mut h) = (Luck(5), Head::default()); let key = Key::NOTHING; let m = |more| Moment { key, looked: 0.0, more, at_once: 0.0, then: 0.0, times: 1.0, next: None, from: NONE, spread: 0.01 }; assert_eq!(h.recall(PUT, &key).more, 0.0); h.hears(&mut l, PUT, &m(1.0), 0.5, 7); assert!(h.recall(PUT, &key).more > 0.1);
        let true_ = |came| { let mut h = h.clone(); let mut l = Luck(5); h.learn(&mut l, &Lesson { verb: PUT, key: &key, looked: 0.0, came, at_once: came, next: None }, 1.0, 12.0, 1.0).unwrap() }; let (a, b) = (true_(1.0), true_(-1.0)); assert!(a.0 == 7 && a.1 > 0.9 && b.1 < 0.4, "{a:?} {b:?}");
    }
    /// The same good twenty times draws; good and bad by turns, just as large, hardly does.
    #[test]
    fn one_feels_how_sure_one_is() {
        let key = Key::NOTHING; let go = |f: &dyn Fn(u32) -> f32| { let (mut l, mut h) = (Luck(5), Head::default()); for k in 0..20 { h.learn(&mut l, &Lesson { verb: PUT, key: &key, looked: 0.0, came: f(k), at_once: 0.0, next: None }, 1.0, 12.0, 0.0); } h.recall(PUT, &key).more }; let (a, b) = (go(&|_| 0.2), go(&|k| if k % 2 == 0 { 5.2 } else { -4.8 })); assert!(a > 0.15 && b.abs() < 0.1, "{a} {b}");
    }
    /// A body too small to act does nothing.
    #[test]
    fn small_ones_do_nothing() { let mut w = small(); let c = w.p[0].cell; let q = w.is_born(0, 1, c); let was = w.count.deeds; for _ in 0..4 { w.moment(); } assert!(!w.acts(q) && w.p[q as usize].head.is_empty() && w.p[q as usize].hands.is_empty()); assert!(w.count.deeds[1] > was[1]); }
    /// Taking a part of something makes nothing out of nothing.
    #[test]
    fn parts_add_up() { let mut w = small(); let food = w.n.kinds[0].food; let c = w.p[0].cell; let x = w.new_thing(food, 10.0, 0, 0.0, At::Cell(c), vec![]); let y = w.part(x, 0.3); assert!((w.things[x as usize].kg + w.things[y as usize].kg - 10.0).abs() < 1e-4 && (w.feeds(y) / (w.feeds(x) + w.feeds(y)) - 0.3).abs() < 1e-4 && food.get(FEEDS) > 0.0); }
}
