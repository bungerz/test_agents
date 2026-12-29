//! People who see short, middle and long term. What draws them is how a deed feels now, and beside it how life goes on from where it leads, as far as such lives have gone on until now. The design and what counts as success: results/terms/README.md.
//! head.rs is how one learns from what one and others have lived, and knows nothing about nature; feel.rs how feelings and stories pass between people; deeds.rs a turn; world.rs what there is and how time goes round; given.rs everything with a number that people are given.
pub mod book;
pub mod deeds;
pub mod feel;
pub mod given;
pub mod head;
pub mod world;

#[cfg(test)]
mod tests {
    use crate::{head::*, world::*};
    use earth::{luck::Luck, stuff::*};
    use folk::world::Country;
    const ALL: [(&str, &str); 5] = [("deeds", include_str!("deeds.rs")), ("feel", include_str!("feel.rs")), ("given", include_str!("given.rs")), ("head", include_str!("head.rs")), ("world", include_str!("world.rs"))];
    /// The people's code must not know what only people can make. (A word list catches only the clumsy breaches; the rest needs a reader.)
    #[test]
    fn no_word_for_what_people_make() {
        for (name, text) in ALL { for word in ["chief", "leader", "ruler", "king", "tribute", "tax", "steal", "thief", "rob", "owner", "owns", "property", "trade", "price", "money", "vote", "law", "fair", "punish", "army", "soldier", "inherit", "member", "council", "wage", "farm", "farmer", "debt", "promise", "norm", "revenge"] {
            let low = text.to_lowercase(); let hit = low.lines().find(|l| l.split(|c: char| !c.is_alphabetic()).any(|w| w == word)); assert!(hit.is_none(), "{name}: {word}: {hit:?}"); } }
    }
    /// A head can't look into nature or into the world. Luck is all it may use.
    #[test]
    fn a_head_does_not_know_nature() {
        for line in include_str!("head.rs").lines().filter(|l| !l.trim_start().starts_with("//")) { assert!(!line.replace("earth::luck", "").contains("earth::"), "{line}"); for word in ["world::", "folk", "deeds::", "feel::"] { assert!(!line.contains(word), "{line}"); } }
    }
    fn small() -> World { let mut w = World::on(&Country::new(3), 1, How::default()); for _ in 0..3 { w.moment(); } w }
    #[test]
    fn same_luck_same_history() { let go = || { let mut w = small(); for _ in 0..40 { w.moment(); } (w.people(), w.l.0, w.count.ate) }; assert_eq!(go(), go()); }
    /// Everything lies where it says it lies, and nobody leaves the country.
    #[test]
    fn places_add_up() {
        let mut w = small(); for _ in 0..60 { w.moment(); } let away: std::collections::HashSet<u32> = w.free_things.iter().copied().collect();
        for (k, x) in w.things.iter().enumerate() { if away.contains(&(k as u32)) { continue; } let k = k as u32; match x.at { At::Hand(i) => assert!(w.p[i as usize].on && w.p[i as usize].hands.contains(&k)), At::In(h) => assert!(w.things[h as usize].inside.contains(&k)), At::Cell(c) => assert!(w.cells[c as usize].heaps.contains(&k)), At::Gone => panic!("thing {k} is nowhere") } }
        for (i, p) in w.p.iter().enumerate().filter(|p| p.1.on) { assert!(dry(w.best, p.cell) && w.cells[p.cell as usize].people.contains(&(i as u32)) && p.faces == p.knows.iter().map(|k| k.who).collect::<Vec<_>>()); }
    }
    /// Somebody for whom a deed glows for a moment or two and wears them out for long. How bad a moment is one sees; what wears one out one senses.
    fn glows(spans: usize, seed: u64) -> f32 {
        let mut l = Luck(seed); let mut h = Head::new(10.0, spans, seed); let (mut glow, mut worn) = (0.0f32, 0.0f32); let stand = |g: f32, w: f32| { let mut s = [0.0; SENSES]; s[0] = g; s[1] = w; s };
        for t in 0..4000 { let mut key = [0.0; K]; for k in &mut key { *k = l.unit(); } if l.chance(0.05) { let before = stand(glow, worn); glow = 1.0; worn = (worn + 0.15).min(1.0); h.learns(Did { who: 0, when: t, deed: 3, key: Key::of(&key), before, after: stand(glow, worn) }); } let felt = 0.5 - glow + worn + 0.05 * l.bell(); if let Some(s) = h.lives(&mut l, 0, t, stand(glow, worn), felt) { h.hears(s); } glow *= 0.5; worn *= 0.96; } h.gain(3, &Key::NOTHING)
    }
    /// What is good at first and bad later: whoever sees only the next moments finds it good, whoever sees far finds it bad.
    #[test]
    fn good_at_first_and_bad_later() { for seed in 1..=8 { let (short, all) = (glows(1, seed), glows(SPANS, seed)); assert!(short >= 0.0 && all < -0.5, "{seed}: {short} {all}"); } }
    /// From chance one learns next to nothing, and nothing at all from what never happened.
    #[test]
    fn chance_teaches_little() {
        let mut l = Luck(6); let mut h = Head::new(10.0, SPANS, 6); assert_eq!(h.gain(3, &Key::NOTHING), 0.0); for t in 0..4000 { let s: Stand = std::array::from_fn(|_| l.unit()); let felt = 1.0 + 0.3 * l.bell(); if let Some(x) = h.lives(&mut l, 0, t, s, felt) { h.hears(x); } h.learns(Did { who: 0, when: t, deed: 3, key: Key::NOTHING, before: std::array::from_fn(|_| l.unit()), after: std::array::from_fn(|_| l.unit()) }); }
        assert!(h.far()[0] < 0.3 && h.gain(3, &Key::NOTHING).abs() < 0.3 && h.gain(4, &Key::NOTHING) == 0.0, "{:?} {}", h.far(), h.gain(3, &Key::NOTHING));
    }
    /// Without learning, nobody ever does anything but what they feel like.
    #[test]
    fn without_learning_only_feelings() { let mut w = World::on(&Country::new(3), 1, How { learns: false, ..How::default() }); for _ in 0..60 { w.moment(); } assert!(w.count.against == 0.0 && w.count.whims == 0.0 && w.p.iter().all(|p| p.head.is_none())); }
    /// Whoever hears no stories remembers only their own life, and learning alone does nothing: only through what one does.
    #[test]
    fn alone_one_knows_only_oneself() { let mut w = World::on(&Country::new(3), 1, How { stories: false, ..How::default() }); for _ in 0..60 { w.moment(); } assert!(w.count.heard == 0.0 && w.p.iter().enumerate().all(|(i, p)| p.head.as_ref().is_none_or(|h| h.stories.iter().all(|s| s.who == i as u32)))); }
    /// A body too small to act does nothing.
    #[test]
    fn small_ones_do_nothing() { let mut w = small(); let c = w.p[0].cell; let q = w.is_born(0, 1, c); for _ in 0..4 { w.moment(); } let p = &w.p[q as usize]; assert!(p.size < folk::given::ACTS && p.head.is_none() && p.hands.is_empty()); }
    /// Taking a part of something makes nothing out of nothing.
    #[test]
    fn parts_add_up() { let mut w = small(); let food = w.n.kinds[0].food; let c = w.p[0].cell; let x = w.new_thing(food, 10.0, 0, 0.0, At::Cell(c), vec![]); let y = w.part(x, 0.3); assert!((w.things[x as usize].kg + w.things[y as usize].kg - 10.0).abs() < 1e-4 && food.get(FEEDS) > 0.0); }
    /// What nobody brings in comes up again, but a patch nobody works shrinks.
    #[test]
    fn what_falls_comes_up_but_shrinks() {
        let mut w = small(); let k = (0..40).find(|k| folk::world::SOWN.contains(k)).unwrap(); let c = (0..w.cells.len()).filter(|c| w.cells[*c].level > 5.0).max_by(|a, b| folk::place::harvest(&w.n, &w.cells[*a].c, k, 0.0, 100.0).total_cmp(&folk::place::harvest(&w.n, &w.cells[*b].c, k, 0.0, 100.0))).unwrap() as u16; let f = w.new_field(c, k as u8, 0.0); w.grows_on(f, c, 1.0, 0.0); let mut most = vec![]; for _ in 0..3 { w.year(); most.push(w.fields.iter().filter(|f| f.on && f.cell == c && f.kind == k as u8).map(|f| f.sown.max(if f.stands > 0.0 { 1e-6 } else { 0.0 })).sum::<f32>()); } assert!(most[0] <= 0.5 && most[2] <= most[0], "{most:?}");
    }
}
