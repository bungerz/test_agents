//! People who do one thing for the sake of another: what leads to something that pulls, pulls. The design and what counts as success: results/finds/README.md.
//! pull.rs is that one rule, and for now what becomes of things, put in by hand for measuring; deeds.rs a turn; feel.rs how feelings pass between people; world.rs what there is and how time goes round; given.rs everything with a number that people are given.
pub mod deeds;
pub mod facts;
pub mod feel;
pub mod given;
pub mod pull;
pub mod world;
#[cfg(test)]
mod tests {
    use crate::{deeds::*, pull::*, world::*};
    use earth::stuff::*;
    use folk::world::Country;
    const ALL: [(&str, &str); 5] = [("deeds", include_str!("deeds.rs")), ("feel", include_str!("feel.rs")), ("given", include_str!("given.rs")), ("pull", include_str!("pull.rs")), ("world", include_str!("world.rs"))];
    /// The people's code must not know what only people can make. (A word list catches only the clumsy breaches; the rest needs a reader.)
    #[test]
    fn no_word_for_what_people_make() {
        for (name, text) in ALL { for word in ["chief", "leader", "ruler", "king", "tribute", "tax", "steal", "thief", "rob", "owner", "owns", "property", "trade", "price", "money", "vote", "law", "fair", "punish", "army", "soldier", "inherit", "member", "council", "wage", "farm", "farmer", "debt", "promise", "norm", "revenge"] {
            let low = text.to_lowercase(); let hit = low.lines().find(|l| l.split(|c: char| !c.is_alphabetic()).any(|w| w == word)); assert!(hit.is_none(), "{name}: {word}: {hit:?}"); } }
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
    /// What people count on to grow is what really grows in a usual year, and what they put into the ground isn't more than they thought.
    #[test]
    fn what_is_known_is_true() {
        let mut w = small(); let mut n = 0; for i in 0..150u32 { let c = w.p[i as usize].cell; let m = w.month_of_year(); for k in folk::world::SOWN { if !folk::place::in_time(m, w.ripe(k), w.stays(k)) || w.cells[c as usize].fields.iter().any(|f| w.fields[*f as usize].kind as usize == k) { continue; } let food = w.n.kinds[k].food; let y = w.new_thing(food, 5.0, k as u8, 0.0, At::Hand(i), vec![i]);
            let x = Idea { verb: PUT, to: To::Ground, with: Some(y), and: None, how: 0, hours: 4.0, seen: 0.0, out: 1.0 }; let g = w.would_grow(i, &x, c); w.does(i, &x); if let Some(g) = g { let h = w.p[i as usize].hopes.last().unwrap(); assert!((h.much - g.much).abs() < 1e-2 * g.much && h.ripe - w.month() == g.wait as i32, "{} {}", h.much, g.much); assert!((w.fields[h.f as usize].sown - g.ha).abs() < 1e-3 * g.ha); n += 1; } break; } } assert!(n > 5, "{n}");
    }
    /// The more there is in sight, the less one more bit is worth; what comes later is worth less; and never less than nothing.
    #[test]
    fn enough_is_enough() { let a = Ahead { worth: std::array::from_fn(|k| 0.02 * 0.5f32.powf(k as f32 / 12.0)), need: [67.0; AHEAD], used: [0.0; AHEAD], hour: 0.01 }; let mut b = a.clone(); let v: Vec<f32> = (0..60).map(|_| b.fetches(67.0, 0, AHEAD, 0.95, None)).collect(); assert!(v.windows(2).all(|x| x[1] <= x[0] + 1e-4) && v[0] > 0.3 && v[59] < 0.02, "{v:?}"); assert!(a.clone().fetches(10.0, 0, AHEAD, 1.0, None) > a.clone().fetches(10.0, 12, AHEAD, 1.0, None)); }
    /// Who knows nothing does only what they feel like, and hopes for nothing they didn't put into the ground.
    #[test]
    fn without_facts_only_feelings() { let mut w = World::on(&Country::new(3), 1, How { facts: false, ..How::default() }); for _ in 0..60 { w.moment(); } assert!(w.brought.is_empty() && w.fit.is_empty()); }
}
