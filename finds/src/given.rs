//! Everything with a number that these people are given, besides the body as measured (folk::given: what it weighs and needs, milk, births, frailty, how hunger and tiredness feel). (e): an estimate of mine.
//! Why each thing is given: results/finds/README.md.

/// A month has so many moments, and in each everybody gets so many turns. So many hours a day go into keeping oneself and what one has in order; a small one that is carried takes more (e).
pub const MOMENTS: i32 = 16;
pub const TURNS: usize = 4;
pub const DAYS: f32 = 30.4 / MOMENTS as f32;
pub const KEEP: f32 = 2.0;
pub const CARRYING: f32 = 1.0;
/// So many days' food fit into a belly in a day.
pub const BELLY: f32 = 3.0;

// ---- inborn: the middle of all people. Everybody differs, children take after both, and living settles them. ----
/// 0 how much of what somebody close feels one feels oneself, and against somebody who did one harm; 1 the same for anybody whose face one sees; 2 how much more for a small one, the smaller the more; 3 how much it draws to do something of which one has never seen what comes of it, when nothing hurts;
/// 4 hunger; 5 tiredness; 6 being alone; 7 pain and fear; 8 losing something one had a hand in, against the hunger its lack would bring; 9 how much what came from somebody changes how close they are; 10 how impatient one is
pub const HEARTS: usize = 11;
pub const MIDDLE: [f32; HEARTS] = [0.5, 0.05, 0.3, 0.02, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0];

// ---- the head: what follows from what (facts.rs) ----
/// What usually comes of such things counts as much as so many looks (e). More than so many looks make nobody surer, so one can always learn anew (e).
pub const DOUBTS: f32 = 1.0;
pub const MOST: f32 = 20.0;
/// So many different things one keeps in mind (e). Far more than anybody comes to know here: only so that the computer has an end to it.
pub const HOLDS_IN_HEAD: usize = 30000;
/// So many of those who stand there see what somebody does and what comes of it (e).
pub const SEES: usize = 2;
/// In a month one listens to so many people, and each tells so many things (e).
pub const HEARS: usize = 3;
pub const TELLS: usize = 2;

// ---- for the sake of something ----
/// What a year of waiting leaves of a pull, for somebody in the middle (e).
pub const WAITS: f32 = 0.5;
/// So many times one has to live something before it counts as much as what one took for granted (e).
pub const LUCKY: f32 = 4.0;
/// How roughly one sees how much there is, and how somebody else is (spread of the logarithm).
pub const ROUGHLY: f32 = 0.5;

/// A thing keeps the last so many who had a hand in it.
pub const HANDS: usize = 8;
/// A shove, or two pulling at the same thing: how hard that is, against one who only means to hurt (e).
pub const PULLS: f32 = 0.2;
/// Losing something that can't be eaten and that one had a hand in feels this bad (e). Picking up a small one feels like so much less alone (e).
pub const BARE: f32 = 0.01;
pub const HOLDS: f32 = 0.5;
/// One gives a mouthful or everything: a mouthful is so many times what a body needs in a moment (e).
pub const MEAL: f32 = 2.0;

// ---- closeness ----
/// Of the way to being close that days shared bring in a year, with up to ten people around; with more, less with each. What of it fades in a year. How many one can keep in mind.
pub const GROWS: f32 = 0.8;
pub const FADES: f32 = 0.1;
pub const KNOWN: usize = 40;
/// What came from somebody fades by so much a month.
pub const PALES: f32 = 0.05;
/// Whoever one lived with when one of the two was younger than this puts one off as a mate.
pub const GREW_UP: i32 = 6 * 12;

/// Things and people one notices by luck in a turn.
pub const NOTICES: usize = 3;

// ---- nature, beside earth ----
/// The country is so many kilometres wide; around it is water.
pub const WIDE: i32 = 45;
/// Of what is eaten so much is spilled. Of what falls or lies on open ground and is lost there, so much comes up, against what is put into the ground with care (e: birds, mice and weeds get the rest). The smallest patch, ha.
pub const SPILLS: f32 = 0.01;
pub const COMES_UP: f32 = 0.03;
pub const PATCH: f32 = 0.002;
/// Seed in the ground is alive and doesn't rot like food: of what has to wait there for its time, so much is left after a year (e: ants, mice and mould get the rest).
pub const SLEEPS: f32 = 0.3;
/// Where nobody works the ground, weeds take back so much of a patch in a year.
pub const WEEDS: f32 = 0.5;

/// Nobody.
pub const NONE: u32 = u32::MAX;
