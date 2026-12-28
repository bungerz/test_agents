//! People in the nature of `earth/`. What is given to them, why, and what counts as success: results/folk/README.md.
//! A life is a list of deeds. There is one form of deed (deed.rs), one way to judge (mind.rs: live the last year again with one change in it),
//! and one way to foretell what others do (mind.rs: what came of it when it was like this). watch.rs only looks and changes nothing.
pub mod deed;
pub mod given;
pub mod live;
pub mod lived;
pub mod mind;
pub mod place;
pub mod watch;
pub mod world;
pub mod years;

#[cfg(test)]
mod tests {
    /// The people's code must not know what only people can make. (A word list catches only the clumsy breaches; the rest needs a reader.)
    #[test]
    fn no_word_for_what_people_make() {
        for (name, text) in [("deed", include_str!("deed.rs")), ("given", include_str!("given.rs")), ("live", include_str!("live.rs")), ("mind", include_str!("mind.rs")), ("place", include_str!("place.rs")), ("world", include_str!("world.rs"))] {
            for word in ["chief", "leader", "ruler", "king", "tribute", "tax", "steal", "thief", "rob", "owner", "owns", "property", "trade", "price", "money", "vote", "law ", "fair", "punish", "army", "soldier", "inherit", "member", "council", "wage"] {
                let low = text.to_lowercase(); let hit = low.lines().find(|l| l.split(|c: char| !c.is_alphabetic()).any(|w| w == word.trim())); assert!(hit.is_none(), "{name}: {word}: {hit:?}");
            }
        }
    }
}
