//! Everything that is given to people, in one place. A test counts these numbers: at most 30.
//! None of them says what to do. They say what a body feels, how long a head remembers, how fast hands get better.

/// Hours of a season somebody can be busy, in units of about 40 hours.
pub const HOURS: f32 = 12.0;
/// How many ways one head holds.
pub const HEAD: usize = 18;
/// How many others one remembers dealings with.
pub const FACES: usize = 24;
/// A body takes in this much of what it needs, then it is full (1 is enough to stay well).
pub const FULL: f32 = 2.0;
/// How strongly the needs of a body are felt; the first one kills if it is not met.
pub const NEEDS: [f32; 5] = [4.0, 2.0, 1.0, 1.0, 1.0];
/// Tiredness of the last hour of a long season.
pub const TIRED: f32 = 0.35;
/// Being struck.
pub const PAIN: f32 = 2.0;
/// How good it feels when something bad happens to somebody one is really angry with (and the other way round).
pub const ANGER: f32 = 0.6;
/// How unpleasant it is that somebody is angry with one (times how much a person minds others).
pub const DISLIKED: f32 = 1.0;
/// Closeness to those one was born to, or who one gave birth to.
pub const KIN: f32 = 0.8;
/// Closeness that comes of living in one camp, and after how many seasons most of it is there.
pub const CLOSE: f32 = 0.5;
pub const CLOSE_AFTER: f32 = 8.0;
/// How much of a surprise goes into what one expects next time.
pub const LEARN: f32 = 0.25;
/// What one sees happen to somebody else counts for this much of living through it.
pub const SEEN: f32 = 0.4;
/// Chance to pick up a way by seeing it once, or by being shown a way of one step.
pub const PICK_UP: f32 = 0.15;
pub const SHOWN: f32 = 0.5;
/// How often somebody of usual curiosity tries something else, in a season.
pub const CURIOUS: f32 = 0.2;
/// A good that comes a season later feels this much smaller today.
pub const LATER: f32 = 0.9;
/// Practised hands are at most this much faster, and after how many hours most of it is there.
pub const SKILL: f32 = 1.5;
pub const SKILL_AFTER: f32 = 40.0;
/// How different people are born for the same work.
pub const TALENT: f32 = 0.3;
/// How different a child is from its mother in how much it minds others and how curious it is.
pub const DIFFERENT: f32 = 0.1;
/// Births in a season for one grown person who is well fed (fewer the hungrier); deaths; and how many seasons after growing up age tells.
pub const BIRTH: f32 = 0.022;
pub const DEATH: f32 = 0.004;
pub const OLD: f32 = 160.0;
/// Hours it takes to go and see somebody in another camp: a day there and back.
pub const WALK: f32 = 0.2;
/// Hours it takes to ask somebody of one's own camp for something.
pub const TALK: f32 = 0.05;
/// Chance to die in a season without any of the first need.
pub const STARVE: f32 = 0.25;
/// How angry it makes to be robbed, struck or left standing.
pub const GRUDGE: f32 = 0.6;
/// So many times a growing child looks closely at what its mother does, and as often at somebody else of the camp.
pub const GROW: usize = 10;

#[cfg(test)]
mod tests {
    /// Whoever wants to give people one more thing has to take another away, or ask the user.
    #[test]
    fn at_most_thirty() { assert!(include_str!("given.rs").lines().filter(|l| l.starts_with("pub const ")).count() <= 30); }
}
