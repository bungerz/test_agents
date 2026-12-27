//! Every number given to people, 15 of them. The first four are inborn and only a start: births move them, and living sets how strongly
//! one feels others and how much one tries (`need` and `burnt` in people.rs).

/// How strongly one feels what others show, against what one feels oneself.
pub const FEELS: f32 = 1.0;
/// So many seasons back one remembers.
pub const BACK: f32 = 200.0;
/// So many seasons ahead one looks.
pub const AHEAD: f32 = 20.0;
/// How much one is drawn to what one is unsure of (1: exactly as much as one may be wrong about it).
pub const CURIOUS: f32 = 1.0;
/// So many times one looks up and thinks again before doing something.
pub const MOMENTS: usize = 4;
/// How different a child is from its parents, in each of the four (about 15 in a hundred).
pub const DIFFER: f32 = 0.15;
/// So many others one can keep an eye on.
pub const EYES: usize = 3;
/// So many others one has around oneself at a time. In a small place that is everybody.
pub const MET: usize = 24;
/// How fast what one sees the others do becomes what they usually do.
pub const USUAL: f32 = 0.3;
/// So often one looks at somebody new just to see.
pub const NEW: f32 = 0.05;
/// So often what one hears of somebody's life is from another place.
pub const FAR: f32 = 0.2;
/// So many seasons a grown life lasts on average.
pub const LIFE: f32 = 80.0;
/// So many children somebody with plenty would raise in that time, if there were room for all.
pub const CHILDREN: f32 = 4.0;
/// How open a head is that knows nothing yet; and how much less sure a child is of what it was told than who told it.
pub const OPEN: f32 = 10.0;
pub const TOLD: f32 = 4.0;

#[cfg(test)]
mod tests {
    #[test]
    fn at_most_fifteen() { assert!(include_str!("given.rs").lines().filter(|l| l.starts_with("pub const ")).count() <= 15); }
    #[test]
    fn no_names_for_what_people_make() {
        for s in [include_str!("mind.rs"), include_str!("people.rs"), include_str!("given.rs").split("#[cfg(test)]").next().unwrap()] {
            for w in s.to_lowercase().split(|c: char| !c.is_alphabetic()) { assert!(!["vote", "chief", "leader", "law", "price", "rule", "trust", "council", "tax"].contains(&w), "{w}"); }
        }
    }
}
