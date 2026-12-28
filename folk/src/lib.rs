//! People in the nature of `earth/`, who learn only by living. What is given to them, why, and what counts as success: results/folk/README.md, and since the large country results/large/README.md.
//! A life is a list of deeds of one form (deed.rs). Ideas come by luck (mind.rs), are judged by remembering whole years that somebody lived (years.rs), from what one can see (see.rs, lived.rs).
//! What one feels moves one's feet, also without a thought (pull.rs). world.rs is how a month goes round, live.rs what really happens in it. watch.rs only looks and changes nothing.
pub mod deed;
pub mod given;
pub mod live;
pub mod lived;
pub mod mind;
pub mod place;
pub mod pull;
pub mod relive;
pub mod see;
pub mod watch;
pub mod world;
pub mod years;

#[cfg(test)]
mod tests {
    /// The people's code must not know what only people can make. (A word list catches only the clumsy breaches; the rest needs a reader.)
    #[test]
    fn no_word_for_what_people_make() {
        for (name, text) in [("deed", include_str!("deed.rs")), ("given", include_str!("given.rs")), ("live", include_str!("live.rs")), ("mind", include_str!("mind.rs")), ("place", include_str!("place.rs")), ("pull", include_str!("pull.rs")), ("see", include_str!("see.rs")), ("lived", include_str!("lived.rs")), ("years", include_str!("years.rs")), ("relive", include_str!("relive.rs")), ("world", include_str!("world.rs"))] {
            for word in ["chief", "leader", "ruler", "king", "tribute", "tax", "steal", "thief", "rob", "owner", "owns", "property", "trade", "price", "money", "vote", "law ", "fair", "punish", "army", "soldier", "inherit", "member", "council", "wage"] {
                let low = text.to_lowercase(); let hit = low.lines().find(|l| l.split(|c: char| !c.is_alphabetic()).any(|w| w == word.trim())); assert!(hit.is_none(), "{name}: {word}: {hit:?}");
            }
        }
    }
    /// The head and the ideas can't look into nature or into the world. Luck is all they may use of the crate `earth`.
    #[test]
    fn heads_do_not_know_nature() {
        for (name, text) in [("mind", include_str!("mind.rs")), ("lived", include_str!("lived.rs")), ("years", include_str!("years.rs")), ("relive", include_str!("relive.rs"))] { for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            assert!(!line.replace("earth::luck", "").contains("earth::"), "{name}: {line}"); for word in ["crate::world", "world::", "place::", "live::"] { assert!(!line.contains(word), "{name}: {line}"); } } }
    }
    /// The same luck gives the same history.
    #[test]
    fn same_luck_same_history() { let go = || { let mut w = crate::world::World::new(3, 1, crate::world::Way::default()); for _ in 0..8 { w.year(); } w.line() }; assert_eq!(go(), go()); }
    /// The pull does what its page says, and no more: hunger moves one's own mouth, being alone moves one's feet, what one learned goes before it, and without it nothing moves.
    #[test]
    fn what_one_feels_moves_ones_feet() {
        use crate::{deed::*, place::AROUND, world::*}; let land = Country::new(3); let go = |pull: f32, life: &dyn Fn(u32) -> Vec<Deed>| { let mut w = World::on(&land, 1, Way { thinks: false, pull, ..Way::default() });
            // one person without anything to do, three kilometres from where many live; nobody else moves
            let cell = land.best; for i in 0..w.p.len() as u32 { w.lives(i, vec![Deed::new(Verb::Stay, 0, Spot::None, Spot::Place(cell), 0, 12, 0.0), Deed::new(Verb::Move, crate::place::SOON, Spot::Wild(AROUND), Spot::Body(i), 0, 12, 100.0)], cell, None); } let there = cell + 3; let l = life(0); w.lives(0, l, there, None); let mut ate = 0.0; let mut went = false; for _ in 0..12 { w.month_goes(); ate += w.p[0].ate; w.p[0].ate = 0.0; went |= w.p[0].cell != there; if !w.p[0].on { break; } } (ate, went, w.count.looked) };
        let (ate, went, looked) = go(1.0, &|_| vec![]); assert!(ate > 0.0 && looked > 0.0 && went, "{ate} {went} {looked}"); let (ate, went, looked) = go(0.0, &|_| vec![]); assert!(ate == 0.0 && looked == 0.0 && !went, "{ate} {went} {looked}");
        let stays = land.best + 3; let (ate, went, _) = go(1.0, &|_| vec![Deed::new(Verb::Stay, 0, Spot::None, Spot::Place(stays), 0, 12, 1.0)]); assert!(ate > 0.0 && !went);
    }
    /// A bad year has less in it, the same way for every number of hours; nobody gets more out of a stretch than there is.
    #[test]
    fn a_bad_year_has_less() {
        let land = crate::world::Country::new(3); let mut w = crate::world::World::on(&land, 1, crate::world::Way::default()); let c = crate::place::stretch_of(land.best); for k in 0..w.cells[c as usize].wild.len() { let m = (0..12).find(|m| w.cells[c as usize].wild[k].open[*m]).unwrap(); let mut was = 0.0; for year in [0.5f32, 1.0, 1.5] { w.cells[c as usize].year = year; let all = w.an_hour(c, k, m, 5000.0, 1.0, 1.0) * 5000.0; assert!(all > was && all <= 1.01 * w.cells[c as usize].wild[k].had * year * 12.0, "{k} {year} {all}"); was = all; } }
    }
    /// The body against Earth, without any land: how children follow each other, and what a small body can do.
    #[test]
    fn a_body_goes_as_on_earth() {
        use crate::given::*; let mut l = earth::luck::Luck(7); let mut between = vec![]; let mut all = 0.0;
        for _ in 0..4000 { let (mut bore, mut due, mut n) = (-1000i32, -1i32, 0); for age in GROWN..46 * 12 { if due == age { if bore > 0 { between.push((age - bore) as f32 / 12.0); } bore = age; n += 1; } else if due < age && age - bore > 2 && l.chance(CONCEIVES * bears(age) * (1.0 - milk(age - bore))) { due = age + BEFORE.0; } } all += n as f32; }
        let mean = between.iter().sum::<f32>() / between.len() as f32; println!("years between two births {mean:.2}, children of a woman who lives until 46 {:.1}", all / 4000.0); assert!((3.0..4.0).contains(&mean), "{mean}");
        for y in [0, 1, 5, 10, 14, 18, 30] { let s = grows_to(y * 12); println!("{y:2} years: size {s:.2} needs {:.2} can go without {:.2} months", needs(s), lasts(s)); }
        // eight hours of a grown one feed two mouths like theirs, say: what part of their own need does a body bring that does the same as far as its size goes?
        let brings = |y: i32, skill: f32| { let s = grows_to(y * 12); s * s * earth::body::practised(skill, PRACTICE.0, PRACTICE.1) * 2.0 / needs(s) }; println!("brings of its own need: at 5 {:.2}, at 10 {:.2}, at 14 {:.2}", brings(5, 500.0), brings(10, 3000.0), brings(14, 5000.0)); assert!(brings(5, 500.0) < 0.5 && (0.3..0.9).contains(&brings(10, 3000.0)));
    }
}
