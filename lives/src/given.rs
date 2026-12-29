//! Everything with a number that these people are given, besides the body as measured (folk::given: what it weighs and needs, milk, births, frailty, how hunger and tiredness feel). (e): an estimate of mine.
//! Why each thing is given: results/whole/README.md.

/// A month has so many moments, and in each everybody gets so many turns. So many hours a day go into keeping oneself and what one has in order; a small one that is carried takes more (e).
pub const MOMENTS: i32 = 16;
pub const TURNS: usize = 4;
pub const DAYS: f32 = 30.4 / MOMENTS as f32;
pub const KEEP: f32 = 2.0;
pub const CARRYING: f32 = 1.0;
/// So many days' food fit into a belly in a day.
pub const BELLY: f32 = 3.0;

// ---- inborn: the middle of all people. Everybody differs, children take after both, and living settles them. ----
/// 0 how much of what somebody close feels one feels oneself; 1 the same for anybody whose face one sees; 2 somebody goes along with what I said; 3 whims: how often in a turn, when nothing hurts;
/// 4 hunger; 5 tiredness; 6 being alone; 7 pain and fear; 8 losing something one had a hand in, against the hunger its lack would bring;
/// 9 how readily one takes over what one has seen to go with a better life; 10 how fast one makes up one's mind about something new; 11 how much what came from somebody changes how close they are; 12 how sure one has to be that something goes with a better life, in units of what luck alone would make
pub const HEARTS: usize = 13;
pub const MIDDLE: [f32; HEARTS] = [0.5, 0.05, 0.02, 0.002, 1.0, 1.0, 1.0, 1.0, 0.5, 0.5, 1.0, 1.0, 2.0];

// ---- ways ----
/// So many ways one can have, and so many wishes: what came to one from others' deeds.
pub const KEEPS: usize = 24;
pub const WISHES: usize = 3;
/// A way loses so much of its hold in a month by itself, and is gone below this.
pub const LOOSENS: f32 = 0.004;
pub const GONE: f32 = 0.05;
/// Something new begins this firm; that firm one keeps it, as loose as the rest of that one drops it: whatever makes no difference mostly goes.
/// What one never gets to do while trying it goes by so much a month.
pub const NEW: f32 = 0.3;
pub const KEPT: f32 = 0.8;
pub const UNUSED: f32 = 0.02;
/// With so many ways every second whim is to let one of them be.
pub const LETS_BE: f32 = 4.0;
/// Seeing somebody do again what one does oneself makes it firmer by so much of what is missing.
pub const AGAIN: f32 = 0.05;
/// Taking over goes wrong: each thing the way looks at is mixed up with this chance; and how widely and strongly it holds is out by so much (spread of the logarithm).
pub const MIXED_UP: f32 = 0.01;
pub const OUT: f32 = 0.2;
/// Of so many people one keeps in mind how they live; and so many each tells one about in a month (e).
pub const HEARS_OF: usize = 60;
pub const TELLS: usize = 4;
/// So many of those around one looks at.
pub const WATCHES: usize = 4;
/// How roughly one sees how much there is, and how somebody else is (spread of the logarithm).
pub const ROUGHLY: f32 = 0.5;
/// How somebody has lived for a year shows better than how they are today.
pub const LOOKS: f32 = 0.25;
/// Somebody goes along or not: each time changes by so much what one expects of saying something.
pub const EXPECTS: f32 = 0.05;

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
