//! Everything with a number that these people are given, besides the body as measured (folk::given: what it weighs and needs, milk, births, frailty, how hunger and tiredness feel). (e): an estimate of mine.
//! Why each thing is given and what was left open: results/story/README.md.

/// A month has so many moments, and in each everybody gets so many turns. Longer than so many hours a day nobody can work; so many go into keeping oneself and what one has in order, a small one that is carried takes more (e).
pub const MOMENTS: i32 = 16;
pub const TURNS: usize = 4;
pub const DAYS: f32 = 30.4 / MOMENTS as f32;
pub const KEEP: f32 = 2.0;
pub const CARRYING: f32 = 1.0;
/// So many days' food fit into a belly in a day.
pub const BELLY: f32 = 3.0;

// ---- feelings and learning, inborn: the middle of all people. Everybody differs, children take after both, and living settles them. ----
/// 0 how much of what somebody close feels one feels oneself; 1 the same for anybody whose face one sees; 2 somebody goes along with what I said; 3 curiosity: how much what one doesn't know draws;
/// 4 hunger; 5 tiredness; 6 being alone; 7 pain and fear; 8 losing something one had a hand in, against the hunger its lack would bring;
/// 9 how fast one learns; 10 how much what others live through counts beside one's own; 11 patience: months until what comes later counts half; 12 how many links one follows in one's head (e, all of them)
pub const HEARTS: usize = 13;
pub const MIDDLE: [f32; HEARTS] = [0.5, 0.05, 0.02, 0.01, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 0.5, 12.0, 1.0];
/// Which of these are numbers of learning.
pub const OF_LEARNING: [usize; 5] = [3, 9, 10, 11, 12];

// ---- the head ----
/// For each sort of deed (go, take, put, press, say) one keeps so many moments in mind, alike ones joined.
pub const KEEPS: usize = 40;
/// So unlike two moments have to be to have nothing to do with each other (squares, added up over all one sees); less alike than this they are kept apart.
pub const ALIKE: f32 = 0.8;
pub const APART: f32 = 0.5;
/// The more often one has met something, the less one new time changes it: one over the number of times to this power.
pub const SETTLES: f32 = 0.7;
/// A thing and a person carry so many of the last deeds; after so many moments a deed's story is over in any case.
pub const DEEDS: usize = 8;
pub const OVER: i32 = 36 * MOMENTS;
/// How a deed usually feels: each new one changes it by so much.
pub const USUAL: f32 = 0.002;
/// So many people one can watch at once.
pub const WATCHES: usize = 4;
/// How roughly one sees how much there is, and how somebody else feels (spread of the logarithm).
pub const ROUGHLY: f32 = 0.5;
/// Somebody's words are believed half at first; each time one finds out, so much of the way towards what came.
pub const BELIEVES: (f32, f32) = (0.5, 0.2);

/// Two pull at the same thing: how hard the blows are then, against one who only means to hurt (e). How bad it feels beforehand is worked out from the same two dangers as the blow itself.
pub const PULLS: f32 = 0.2;
/// Losing something that can't be eaten and that one had a hand in feels this bad (e). Picking up a small one feels like so much less alone (e).
pub const BARE: f32 = 0.01;
pub const HOLDS: f32 = 0.5;
/// One gives a mouthful or everything: a mouthful is so many times what a body needs in a moment (e).
pub const MEAL: f32 = 2.0;
/// Praise that goes through time reaches so many of the last deeds, each step back counting so much of the one after it.
pub const LATELY: usize = 64;
pub const STEP_BACK: f32 = 0.97;

// ---- closeness ----
/// Of the way to being close that days shared bring in a year, with up to ten people around; with more, less with each. What of it fades in a year. How many one can keep in mind.
pub const GROWS: f32 = 0.8;
pub const FADES: f32 = 0.1;
pub const KNOWN: usize = 40;
/// How it felt with somebody fades by so much a month.
pub const PALES: f32 = 0.05;
/// Whoever one lived with when one of the two was younger than this puts one off as a mate.
pub const GREW_UP: i32 = 6 * 12;

// ---- what comes to mind in a turn: things and people one notices by luck ----
pub const NOTICES: usize = 3;

/// Nobody.
pub const NONE: u32 = u32::MAX;
