//! People who notice what comes of something, remember it, tell each other, and think back from what they would like to feel. The design and what counts as success: results/finds/README.md.
//! facts.rs is what somebody knows and how they came to know it; pull.rs how what they know draws them; deeds.rs a turn; feel.rs how feelings pass between people; world.rs what there is and how time goes round; given.rs everything with a number that people are given.
pub mod deeds;
pub mod facts;
pub mod feel;
pub mod given;
pub mod pull;
pub mod world;
#[cfg(test)]
mod tests {
    use crate::{deeds::*, facts::*, pull::*, world::*};
    use earth::stuff::*;
    use folk::world::Country;
    const ALL: [(&str, &str); 6] = [("deeds", include_str!("deeds.rs")), ("facts", include_str!("facts.rs")), ("feel", include_str!("feel.rs")), ("given", include_str!("given.rs")), ("pull", include_str!("pull.rs")), ("world", include_str!("world.rs"))];
    /// The people's code must not know what only people can make. (A word list catches only the clumsy breaches; the rest needs a reader.)
    #[test]
    fn no_word_for_what_people_make() {
        for (name, text) in ALL { for word in ["chief", "leader", "ruler", "king", "tribute", "tax", "steal", "thief", "rob", "owner", "owns", "property", "trade", "price", "money", "vote", "law", "fair", "punish", "army", "soldier", "inherit", "member", "council", "wage", "farm", "farmer", "debt", "promise", "norm", "revenge"] {
            let low = text.to_lowercase(); let hit = low.lines().find(|l| l.split(|c: char| !c.is_alphabetic()).any(|w| w == word)); assert!(hit.is_none(), "{name}: {word}: {hit:?}"); } }
    }
    fn country() -> &'static Country { static C: std::sync::OnceLock<Country> = std::sync::OnceLock::new(); C.get_or_init(|| Country::new(3)) }
    fn small() -> World { let mut w = World::on(country(), 1, How::default()); for _ in 0..3 { w.moment(); } w }
    #[test]
    fn same_luck_same_history() { let go = || { let mut w = small(); for _ in 0..40 { w.moment(); } (w.people(), w.l.0, w.count.ate) }; assert_eq!(go(), go()); }
    /// Everything lies where it says it lies, and nobody leaves the country.
    #[test]
    fn places_add_up() {
        let mut w = small(); for _ in 0..60 { w.moment(); } let away: std::collections::HashSet<u32> = w.free_things.iter().copied().collect();
        for (k, x) in w.things.iter().enumerate() { if away.contains(&(k as u32)) { continue; } let k = k as u32; match x.at { At::Hand(i) => assert!(w.p[i as usize].on && w.p[i as usize].hands.contains(&k)), At::In(h) => assert!(w.things[h as usize].inside.contains(&k)), At::Cell(c) => assert!(w.cells[c as usize].heaps.contains(&k)), At::Gone => panic!("thing {k} is nowhere") } }
        for (i, p) in w.p.iter().enumerate().filter(|p| p.1.on) { assert!(dry(w.best, p.cell) && w.cells[p.cell as usize].people.contains(&(i as u32)) && p.faces == p.knows.iter().map(|k| k.who).collect::<Vec<_>>()); }
    }
    /// A body too small to act does nothing.
    #[test]
    fn small_ones_do_nothing() { let mut w = small(); let c = w.p[0].cell; let q = w.is_born(0, 1, c); for _ in 0..4 { w.moment(); } let p = &w.p[q as usize]; assert!(p.size < folk::given::ACTS && p.hands.is_empty()); }
    /// Taking a part of something makes nothing out of nothing.
    #[test]
    fn parts_add_up() { let mut w = small(); let food = w.n.kinds[0].food; let c = w.p[0].cell; let x = w.new_thing(food, 10.0, 0, 0.0, At::Cell(c), vec![]); let y = w.part(x, 0.3); assert!((w.things[x as usize].kg + w.things[y as usize].kg - 10.0).abs() < 1e-4 && food.get(FEEDS) > 0.0); }
    /// What nobody brings in comes up again, but a patch nobody works shrinks.
    #[test]
    fn what_falls_comes_up_but_shrinks() {
        let mut w = small(); let k = (0..40).find(|k| folk::world::SOWN.contains(k)).unwrap(); let c = (0..w.cells.len()).filter(|c| w.cells[*c].level > 5.0).max_by(|a, b| folk::place::harvest(&w.n, &w.cells[*a].c, k, 0.0, 100.0).total_cmp(&folk::place::harvest(&w.n, &w.cells[*b].c, k, 0.0, 100.0))).unwrap() as u16; let f = w.new_field(c, k as u8, 0.0); w.grows_on(f, c, 1.0, 0.0); let mut most = vec![]; for _ in 0..3 { w.year(); most.push(w.fields.iter().filter(|f| f.on && f.cell == c && f.kind == k as u8).map(|f| f.sown.max(if f.stands > 0.0 { 1e-6 } else { 0.0 })).sum::<f32>()); } assert!(most[0] <= 0.5 && most[2] <= most[0], "{most:?}");
    }
    /// Nobody can look up in nature what would come of something: only what was seen or heard.
    #[test]
    fn the_head_does_not_look_into_nature() { for (name, text) in ALL.iter().filter(|x| x.0 == "facts" || x.0 == "pull") { for word in ["harvest(", "digs(", "lost(", "in_time", "become_", ".ripe(", ".stays(", "shapes", "edge_lasts", "SOWN", "reaps(", "armed("] { assert!(!text.contains(word), "{name}: {word}"); } } }
    fn seed(w: &mut World, i: u32) -> (u32, usize) { let c = w.p[i as usize].cell; let k = folk::world::SOWN.max_by(|a, b| folk::place::harvest(&w.n, &w.cells[c as usize].c, *a, 0.0, 100.0).total_cmp(&folk::place::harvest(&w.n, &w.cells[c as usize].c, *b, 0.0, 100.0))).unwrap(); let food = w.n.kinds[k].food; (w.new_thing(food, 5.0, k as u8, 0.0, At::Hand(i), vec![i]), k) }
    /// Whoever has seen nothing expects nothing; whoever saw it come up counts on it, and more the oftener they saw it; what comes out differently every time tells little.
    #[test]
    fn one_expects_what_one_has_seen() {
        let mut w = small(); w.p[0].head = Head { doubts: 1.0, most: 3000, ..Default::default() }; let (y, k) = seed(&mut w, 0); assert!(w.would_grow(0, k as u16, 1.0).is_none() && w.best_seed(0, true).is_none()); let m = w.month_of_year(); let mut last = 0.0; for _ in 0..5 { for x in grown_from(k as u16, m) { w.p[0].head.learns(x, 20.0, 7.0, 1.0, 0); } let (much, wait) = w.would_grow(0, k as u16, 1.0).unwrap(); assert!(much > last && much < 20.0 && wait == 7); last = much; } let best = w.best_seed(0, true).unwrap().0; assert_eq!(w.things[best as usize].kind, w.things[y as usize].kind);
        let mut h = Head { doubts: 1.0, most: 100, ..Default::default() }; for x in [9.0, -9.0, 9.0, -8.0, 7.0, -7.0] { h.learns(1, x, 0.0, 0.0, 0); } assert!(h.expects(0.0, &[1]).abs() < 0.05); for _ in 0..6 { h.learns(2, 3.0, 0.0, 0.0, 0); } assert!(h.expects(0.0, &[2]) > 2.5);
    }
    /// A handful that seems to bring a thousandfold doesn't outweigh whole fields.
    #[test]
    fn a_handful_counts_as_a_handful() { let mut h = Head { doubts: 1.0, most: 100, ..Default::default() }; let k = key(COMES, 0, 14, ANY); h.learns(k, 1000.0, 5.0, 0.01, 0); for _ in 0..4 { h.learns(k, 10.0, 5.0, 2.0, 0); } let f = h.get(k).unwrap(); assert!((f.much - (10.0 + 80.0) / 8.01).abs() < 0.01 && f.n == 5.0, "{f:?}"); }
    /// A rumour doesn't become surer by going round.
    #[test]
    fn rumours_do_not_add_up() { let new = || Head { doubts: 1.0, most: 100, ..Default::default() }; let (mut a, mut b) = (new(), new()); a.learns(5, 2.0, 0.0, 0.0, 0); for _ in 0..20 { let x = *a.get(5).unwrap(); b.hears(5, x); let y = *b.get(5).unwrap(); a.hears(5, y); } assert!(a.get(5).unwrap().n == 1.0 && b.get(5).unwrap().n == 1.0 && b.get(5).unwrap().much == 2.0); }
    /// Whoever puts seed into the ground, in whatever month, and stays, sees in the end that it comes up, and how much.
    #[test]
    fn seed_in_the_ground_teaches() {
        for wait in 0..12 { let mut w = small(); let c = w.p[0].cell; for _ in 0..wait * 16 { w.t += 1; } let (y, k) = seed(&mut w, 0); if folk::place::harvest(&w.n, &w.cells[c as usize].c, k, 0.0, 100.0) <= 0.0 { continue; } w.traces.clear(); w.p[0].head = Head { doubts: 1.0, most: 3000, ..Default::default() }; let m = w.month_of_year(); w.does(0, &Idea { verb: PUT, to: To::Ground, with: Some(y), and: None, how: 0, hours: 5.0, seen: 0.0, out: 1.0 }); assert_eq!(w.traces.len(), 1);
            for _ in 0..14 { w.t += 16; let m = w.month_of_year(); w.seasons(m); w.what_came(); } let f = w.p[0].head.get(grown_from(k as u16, m)[3]).copied(); assert!(f.is_some_and(|f| f.much > 1.0 && f.n == 1.0), "{wait} {f:?}"); }
    }
    /// The more there is in sight, the less one more bit is worth; what comes later is worth less; and never less than nothing.
    #[test]
    fn enough_is_enough() { let a = Ahead { worth: std::array::from_fn(|k| 0.02 * 0.5f32.powf(k as f32 / 12.0)), need: 67.0, used: [0.0; AHEAD], hour: 0.01 }; let mut b = a.clone(); let v: Vec<f32> = (0..60).map(|_| b.fetches(67.0, 0, 0.95, None)).collect(); assert!(v.windows(2).all(|x| x[1] <= x[0] + 1e-4) && v[0] > 0.3 && v[59] < 0.02, "{v:?}"); assert!(a.clone().fetches(10.0, 0, 1.0, None) > a.clone().fetches(10.0, 12, 1.0, None)); }
    /// Who can't remember does only what they feel like, and nobody hears anything where nobody tells.
    #[test]
    fn without_a_memory_only_feelings() { let mut w = World::on(country(), 1, How { learns: false, tells: false, ..How::default() }); for _ in 0..60 { w.moment(); } assert!(w.p.iter().all(|p| p.head.facts.is_empty() && p.hopes.is_empty()) && w.traces.is_empty() && w.waits.iter().all(Vec::is_empty)); }
    /// Whoever counts on a harvest and has gone away still thinks of it when it is ripe, and stops when they see that nothing stands there.
    #[test]
    fn what_one_counts_on_stays_in_mind() { let mut h = crate::pull::Hope { f: 0, much: 100.0, got: 0.0, seen: -1.0, ripe: 0, ends: 4 }; assert_eq!(h.stands(0.5), 50.0); h.seen = 0.0; assert_eq!(h.stands(0.5), 0.0); }
}
