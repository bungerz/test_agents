//! Every number that is given to people, in one place. A test counts them: at most 30, with nothing hidden elsewhere.
//! None of them says what to do. They say what a body feels, what a head holds, how fast one learns.

/// Pieces a season is cut into; one work takes one piece.
pub const SLOTS: usize = 4;
/// How strongly a body feels each good: two kinds of food, something useful, something well made, something that is good for nothing.
pub const NEEDS: [f32; 5] = [3.0, 2.0, 1.2, 1.2, 0.0];
/// Food of both kinds together that a body needs in a season to be well.
pub const WELL: f32 = 1.5;
/// How many facts a head holds: so many on whom to go by, and as many on what brings what.
pub const HEAD: usize = 32;
/// How many others one knows as persons.
pub const TIES: usize = 12;
/// How much of a surprise goes into what one expects next time.
pub const LEARN: f32 = 0.15;
/// What one sees happen to somebody else counts for this much of living through it.
pub const SEEN: f32 = 0.3;
/// A surprise must be this large before one looks for what was different.
pub const SURPRISE: f32 = 0.3;
/// Being hit by one.
pub const PAIN: f32 = 1.5;
/// How good it feels to hit back at somebody who robbed, refused or went against one.
pub const ANGER: f32 = 0.3;
/// Closeness to mother and child.
pub const KIN: f32 = 0.5;
/// A good that comes a season later feels this much smaller today (about a tenth in a year).
pub const LATER: f32 = 0.97;
/// So often one does something else than what looks best.
pub const TRY: f32 = 0.04;
/// So often a child takes over a fact wrongly.
pub const WRONG: f32 = 0.04;
/// How different people are born: strong, sharp-eyed, and in what they would like.
pub const DIFFERENT: f32 = 0.5;
/// How much of what is missing to mastery one learns by doing it once, and by being shown once.
pub const DOING: f32 = 0.01;
pub const SHOWN: f32 = 0.12;
/// Children who grow up, in a season, for one grown person who is well fed (foragers: about one in twenty in a year); deaths; how many seasons after growing up age tells; death from hunger.
pub const BIRTH: f32 = 0.013;
pub const DEATH: f32 = 0.004;
pub const OLD: f32 = 140.0;
pub const STARVE: f32 = 0.25;
/// So many seasons one counts as young.
pub const YOUNG: i32 = 32;
/// So often one looks at how people live somewhere else.
pub const LOOK: f32 = 0.03;
/// How many others one meets in one piece of a season; how many hear it when somebody complains.
pub const MEET: usize = 3;
pub const HEAR: usize = 8;
/// What a small deed takes (asking, giving, hitting), in pieces of a season.
pub const HAND: f32 = 0.05;
/// How good it is to rest for one piece of a season.
pub const REST: f32 = 0.15;
/// What others do is put down to what I last did to them, if that was at most so many seasons ago.
pub const SINCE: i32 = 4;
/// Two sizes of a gift for something: this part of what it was worth to me.
pub const GIFT: [f32; 2] = [0.33, 0.67];

#[cfg(test)]
mod tests {
    #[test]
    fn at_most_thirty() { assert!(include_str!("given.rs").lines().filter(|l| l.starts_with("pub const ")).count() <= 30); }
}
