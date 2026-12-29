//! People who take after lives, not after deeds. They follow inborn feelings; over these lie ways: what one does, or leaves, against what one's feelings alone would have. One takes them over from those one grows up close to, and later from those who live better. The design and what counts as success: results/whole/README.md.
//! ways.rs is what a way is and knows nothing about nature; feel.rs how feelings travel and who takes what over from whom; deeds.rs a turn; world.rs what there is and how time goes round; given.rs everything with a number that people are given.
pub mod deeds;
pub mod feel;
pub mod given;
pub mod ways;
pub mod world;

#[cfg(test)]
mod tests {
    use crate::{given::*, ways::*, world::*};
    use earth::{luck::Luck, stuff::*};
    use folk::world::Country;
    const ALL: [(&str, &str); 5] = [("deeds", include_str!("deeds.rs")), ("feel", include_str!("feel.rs")), ("given", include_str!("given.rs")), ("ways", include_str!("ways.rs")), ("world", include_str!("world.rs"))];
    /// The people's code must not know what only people can make. (A word list catches only the clumsy breaches; the rest needs a reader.)
    #[test]
    fn no_word_for_what_people_make() {
        for (name, text) in ALL { for word in ["chief", "leader", "ruler", "king", "tribute", "tax", "steal", "thief", "rob", "owner", "owns", "property", "trade", "price", "money", "vote", "law", "fair", "punish", "army", "soldier", "inherit", "member", "council", "wage", "farm", "farmer", "debt", "promise", "norm", "revenge"] {
            let low = text.to_lowercase(); let hit = low.lines().find(|l| l.split(|c: char| !c.is_alphabetic()).any(|w| w == word)); assert!(hit.is_none(), "{name}: {word}: {hit:?}"); } }
    }
    /// What a way is can't look into nature or into the world. Luck is all it may use.
    #[test]
    fn ways_do_not_know_nature() {
        for line in include_str!("ways.rs").lines().filter(|l| !l.trim_start().starts_with("//")) { assert!(!line.replace("earth::luck", "").contains("earth::"), "{line}"); for word in ["world::", "folk", "deeds::", "feel::"] { assert!(!line.contains(word), "{line}"); } }
    }
    fn small() -> World { let mut w = World::on(&Country::new(3), 1, How::default()); for _ in 0..3 { w.moment(); } w }
    fn way(l: &mut Luck, force: f32, id: u32) -> Way { Way::new(l, 5, Key::NOTHING, force, (id, id), 1.0) }
    #[test]
    fn same_luck_same_history() { let go = || { let mut w = small(); for _ in 0..40 { w.moment(); } (w.people(), w.l.0, w.count.ate) }; assert_eq!(go(), go()); }
    /// Everything lies where it says it lies, and nobody leaves the country.
    #[test]
    fn places_add_up() {
        let mut w = small(); for _ in 0..60 { w.moment(); } let away: std::collections::HashSet<u32> = w.free_things.iter().copied().collect();
        for (k, x) in w.things.iter().enumerate() { if away.contains(&(k as u32)) { continue; } let k = k as u32; match x.at { At::Hand(i) => assert!(w.p[i as usize].on && w.p[i as usize].hands.contains(&k)), At::In(h) => assert!(w.things[h as usize].inside.contains(&k)), At::Cell(c) => assert!(w.cells[c as usize].heaps.contains(&k)), At::Gone => panic!("thing {k} is nowhere") } }
        for (i, p) in w.p.iter().enumerate().filter(|p| p.1.on) { assert!(dry(w.best, p.cell) && w.cells[p.cell as usize].people.contains(&(i as u32)) && p.faces == p.knows.iter().map(|k| k.who).collect::<Vec<_>>()); }
    }
    /// A way draws in moments like its own and not in others.
    #[test]
    fn a_way_is_about_a_moment() { let mut l = Luck(4); let mut w = way(&mut l, 1.0, 1); w.looks_at = [0; K]; w.looks_at[0] = -1; w.wide = 0.25; let mut far = [0.0; K]; far[0] = 0.8; let mut other = [0.0; K]; other[1] = 0.8; let d = |x: &[f32; K]| w.draws(&Key::of(x)); assert!(d(&[0.0; K]) > 0.0 && d(&far) == 0.0 && d(&other) == d(&[0.0; K])); }
    /// What makes life better one keeps; what makes no difference or makes it worse goes.
    #[test]
    fn life_decides_what_stays() {
        let mut l = Luck(5); let mut kept = |by: f32| { let mut n = 0; for k in 0..200 { let mut mine = vec![way(&mut l, 1.0, k)]; for _ in 0..60 { let r = by + 0.1 * l.bell(); if let Some(w) = mine.first_mut() { w.used = 1.0; } settles(&mut mine, |_, _| r, 1.0); } n += mine.iter().filter(|w| !w.trial).count(); } n }; let (good, none, bad) = (kept(0.1), kept(0.0), kept(-0.1)); assert!(good > 160 && none < 80 && bad < 20, "{good} {none} {bad}");
    }
    /// Everybody counts once: seeing the same two people a hundred times makes nobody surer.
    #[test]
    fn everybody_counts_once() {
        let mut v = vec![]; let see = |v: &mut Vec<Life>, who: u32, when: i32, bad: f32, does: bool| learns_of(v, Life { who, when, bad, does: if does { vec![(1, 1)] } else { vec![] } }); for t in 0..100 { for who in 0..4 { see(&mut v, who, t, if who < 2 { 1.0 } else { 1.3 + who as f32 * 0.2 }, who < 2); } } assert_eq!(v.len(), 4); let few = goes_with(v.iter(), (1, 1)); for who in 4..40 { see(&mut v, who, 100, if who % 2 == 0 { 1.0 } else { 1.6 } + 0.01 * who as f32, who % 2 == 0); } let many = goes_with(v.iter(), (1, 1)); assert!(few > 0.0 && many > 2.0 * few, "{few} {many}"); assert_eq!(goes_with(v.iter(), (9, 9)), 0.0);
    }
    /// Without ways, nobody ever does anything but what they feel like.
    #[test]
    fn without_ways_only_feelings() { let mut w = World::on(&Country::new(3), 1, How { ways: false, ..How::default() }); for _ in 0..60 { w.moment(); } assert!(w.count.against == 0.0 && w.count.whims == 0.0 && w.count.said == 0.0 && w.p.iter().all(|p| p.ways.is_empty() && p.wishes.is_empty())); }
    /// A body too small to act does nothing.
    #[test]
    fn small_ones_do_nothing() { let mut w = small(); let c = w.p[0].cell; let q = w.is_born(0, 1, c); for _ in 0..4 { w.moment(); } let p = &w.p[q as usize]; assert!(p.size < folk::given::ACTS && p.ways.is_empty() && p.hands.is_empty()); }
    /// Taking a part of something makes nothing out of nothing.
    #[test]
    fn parts_add_up() { let mut w = small(); let food = w.n.kinds[0].food; let c = w.p[0].cell; let x = w.new_thing(food, 10.0, 0, 0.0, At::Cell(c), vec![]); let y = w.part(x, 0.3); assert!((w.things[x as usize].kg + w.things[y as usize].kg - 10.0).abs() < 1e-4 && food.get(FEEDS) > 0.0); }
    /// What nobody brings in comes up again, but a patch nobody works shrinks.
    #[test]
    fn what_falls_comes_up_but_shrinks() {
        let mut w = small(); let k = (0..40).find(|k| folk::world::SOWN.contains(k)).unwrap(); let c = (0..w.cells.len()).filter(|c| w.cells[*c].level > 5.0).max_by(|a, b| folk::place::harvest(&w.n, &w.cells[*a].c, k, 0.0, 100.0).total_cmp(&folk::place::harvest(&w.n, &w.cells[*b].c, k, 0.0, 100.0))).unwrap() as u16; let f = w.new_field(c, k as u8, 0.0); w.grows_on(f, c, 1.0, 0.0); let mut most = vec![]; for _ in 0..3 { w.year(); most.push(w.fields.iter().filter(|f| f.on && f.cell == c && f.kind == k as u8).map(|f| f.sown.max(if f.stands > 0.0 { 1e-6 } else { 0.0 })).sum::<f32>()); } assert!(most[0] <= 0.5 && most[2] <= most[0], "{most:?}");
    }
}
