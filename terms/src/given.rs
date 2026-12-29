//! Everything with a number that these people are given, besides the body as measured (folk::given: what it weighs and needs, milk, births, frailty, how hunger and tiredness feel). (e): an estimate of mine.
//! Why each thing is given: results/terms/README.md.

/// A month has so many moments, and in each everybody gets so many turns. So many hours a day go into keeping oneself and what one has in order; a small one that is carried takes more (e).
pub const MOMENTS: i32 = 16;
pub const TURNS: usize = 4;
pub const DAYS: f32 = 30.4 / MOMENTS as f32;
pub const KEEP: f32 = 2.0;
pub const CARRYING: f32 = 1.0;
/// So many days' food fit into a belly in a day.
pub const BELLY: f32 = 3.0;

// ---- inborn: the middle of all people. Everybody differs, children take after both, and living settles them. ----
/// 0 how much of what somebody close feels one feels oneself; 1 the same for anybody whose face one sees; 2 how many looks something new needs before it counts; 3 whims: how often in a turn one does something else than what draws, when nothing hurts;
/// 4 hunger; 5 tiredness; 6 being alone; 7 pain and fear; 8 losing something one had a hand in, against the hunger its lack would bring; 9 how much what came from somebody changes how close they are
pub const HEARTS: usize = 10;
pub const MIDDLE: [f32; HEARTS] = [0.5, 0.05, 10.0, 0.01, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0];

// ---- learning ----
/// How often one was right: each time counts so much less with each new time.
pub const PASSES: f32 = 1.0 / 4000.0;
/// So many stories one remembers, and as many deeds.
pub const STORIES: usize = 1024;
/// In so many ways one sees what one remembers, each new way when so much of it is new; and so many questions one tries out before one asks one of them.
pub const SIGHTS: usize = 10;
pub const TRIES: usize = 32;
/// Something isn't luck if it is so many times what luck alone makes on average: a question that tells cases apart, and something foreseen that came.
pub const LUCKY: f32 = 4.0;
/// So many stories one hears in a moment from those one is with (e).
pub const HEARS: usize = 2;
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
/// Where nobody works the ground, weeds take back so much of a patch in a year.
pub const WEEDS: f32 = 0.5;

/// Nobody.
pub const NONE: u32 = u32::MAX;
