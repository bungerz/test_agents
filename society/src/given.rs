//! Every number given to people. Each with its reason. None may be changed because a result doesn't please.

// ---- feelings: how strongly, against hunger (a day without food hurts most, and that is 1) ----
/// Hunger, cold, a wound: as strongly as they are there. Being alone: as strongly as being half hungry.
pub const ALONE: f32 = 1.0;
/// Being tired out: as strongly as being half hungry, too.
pub const TIRED: f32 = 1.0;
/// Losing a child or somebody one keeps an eye on.
pub const GRIEF: f32 = 2.0;
/// Something that pleases the senses, and one's children: a little, and each more a little less.
pub const PLEASED: f32 = 0.5;
pub const CHILDREN_PLEASE: f32 = 0.3;
/// Something new, unlike all one has seen: as strongly as being half hungry, for as long as one is busy with it.
pub const NEW_PLEASES: f32 = 1.0;
/// So much of what those feel whom one looks at, one feels too.
pub const WITH: f32 = 0.2;
/// So strongly one minds the faces others make at one, against what the thing itself does to them.
pub const FACES: f32 = 0.5;

// ---- the head ----
/// So many ideas a head holds, over what the senses tell it.
pub const IDEAS: usize = 33;
/// So many moments of each kind of deed one remembers.
pub const HELD: usize = 192;
/// So many seasons ahead one looks.
pub const AHEAD: f32 = 20.0;
/// How open a head is that knows nothing yet.
pub const OPEN: f32 = 10.0;
/// The same about what a deed brings besides what one foresaw: about as much as one season can feel.
pub const ADDS: f32 = 1.0;
/// So many moments until what one lived about how life goes counts half (a nature that changes; the laws of things are not forgotten).
pub const BACK: f32 = 3000.0;
/// How much one is drawn to what one is unsure of (1: as much as one may be wrong about it).
pub const CURIOUS: f32 = 1.0;
/// So many new deeds come to mind by chance each time, and so many one remembers.
pub const NEW: usize = 8;
pub const OLD: usize = 3;
/// So often in a season one sits and thinks.
pub const THINK: f32 = 0.5;

// ---- others ----
/// So many others one can keep an eye on.
pub const EYES: usize = 4;
/// So many people one remembers well.
pub const KNOWN: usize = 12;
/// How blurred is what one sees others do; and what shows of what is on their mind, or was drawn on a thing.
pub const SEEN: f32 = 0.1;
pub const SHOWN: f32 = 0.3;

// ---- lives ----
/// So many seasons at the very beginning nobody dies, or they would all starve before they know what food is.
pub const FIRST: u32 = 40;
pub const GROWN: f32 = 14.0;

#[cfg(test)]
mod tests {
    #[test]
    fn no_names_for_what_people_make() {
        for s in [include_str!("head.rs"), include_str!("world.rs"), include_str!("days.rs"), include_str!("nature.rs"), include_str!("given.rs").split("#[cfg(test)]").next().unwrap()] {
            for w in s.to_lowercase().split(|c: char| !c.is_alphabetic()) { assert!(!["vote", "chief", "leader", "price", "trust", "council", "tax", "trade", "king", "owner", "rank", "tribe"].contains(&w), "{w}"); }
        }
    }
    /// A number that decides about people may stand only in given.rs. In world.rs numbers are nature's and the body's, and each is marked so.
    #[test]
    fn kept_small() { assert!(include_str!("given.rs").lines().filter(|l| l.starts_with("pub const ")).count() <= 24); }
}
