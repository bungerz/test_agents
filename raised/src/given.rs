//! Everything with a number that these people are given, besides the body as measured (folk::given). (e): an estimate of mine. Why each thing is given: results/raised/README.md.

/// A month has so many moments, a moment so many turns. So many hours a day go into keeping oneself; a small one that is carried takes more (e).
pub const MOMENTS: i32 = 16;
pub const TURNS: usize = 4;
pub const DAYS: f32 = 30.4 / MOMENTS as f32;
pub const KEEP: f32 = 1.0;
pub const CARRYING: f32 = 1.0;
/// So many days' food fit into a belly in a day.
pub const BELLY: f32 = 3.0;

// ---- inborn feelings: the middle of all people. Everybody differs, children take after both. ----
/// 0 how much of what somebody close feels one feels oneself; 1 the same for anybody one knows; 2 how much more for a small one, the smaller the more; 3 how good it feels to do something one has never done;
/// 4 hunger; 5 tiredness; 6 being alone; 7 pain and illness; 8 losing something one had a hand in, against the hunger its lack would bring; 9 how much what came from somebody changes how close they are; 10 being wronged; 11 cold
pub const HEARTS: usize = 12;
pub const MIDDLE: [f32; HEARTS] = [0.5, 0.05, 0.3, 0.1, 1.0, 1.0, 1.0, 1.0, 0.5, 1.0, 1.0, 1.0];
/// All feelings add up in one and the same way (world.rs: deep, feel.rs): what one feels oneself, and what one feels for others and for whoever is lost; each can always get worse and always get better, and never gets as bad as this.
/// Dying of hunger feels as bad as this. The worst one can feel is to die of hunger and to watch the dearest one die of it: only there does life feel no better than none.
pub const DYING: f32 = 20.0;
pub const WORST: f32 = 2.0 * DYING;
/// Being ill, and a night without a fire when it is freezing, feel as bad as so much (1: working eight hours every day) (e). Losing something that can't be eaten; holding a small one, or being held (e).
pub const ILL: f32 = 0.5;
pub const COLD: f32 = 1.0;
pub const BARE: f32 = 0.02;
pub const HOLDS: f32 = 0.3;
/// What is left of pain, and of having been wronged, from one moment to the next (e): half of a wound is gone after a month, half of a wrong after a month and a half.
pub const HEALS: f32 = 0.95;
pub const FORGIVES: f32 = 0.97;

// ---- memory ----
/// So many things one keeps in mind; what moved one least goes first. So many of those who stand there see what somebody does (e). What came from somebody, and how somebody looked whom one doesn't see any more, fades by so much a month.
pub const KEPT: usize = 48;
/// What came of the same thing done again and again is remembered over so many times (e: people know quite well how often things happened to them).
pub const OFTEN: f32 = 200.0;
pub const SEES: usize = 2;
pub const PALES: f32 = 0.05;
/// How roughly one sees how much there is and how somebody else is (spread of the logarithm).
pub const ROUGHLY: f32 = 0.5;
/// Sounds one can make. None means anything.
pub const SOUNDS: usize = 16;

/// A thing keeps the last so many who had a hand in it. A shove, against a blow that means to hurt (e). One gives a mouthful or everything: a mouthful is so many times what a body needs in a moment (e).
pub const HANDS: usize = 8;
pub const PULLS: f32 = 0.2;
pub const MEAL: f32 = 2.0;

// ---- closeness ----
/// Of the way to being close that days shared bring in a year, with up to ten people around. What of it fades in a year. How many one can keep in mind. Whoever one lived with when one of the two was younger than this puts one off as a mate.
pub const GROWS: f32 = 0.8;
pub const FADES: f32 = 0.1;
pub const KNOWN: usize = 40;
pub const GREW_UP: i32 = 6 * 12;
/// Things and people one notices by luck in a turn, and the most that comes to mind at once.
pub const NOTICES: usize = 3;
pub const COMES_TO_MIND: usize = 32;

// ---- nature, beside earth ----
/// A body fails so many times a year; half of the time for less than so many days, but sometimes for much longer (spread of the logarithm). (Ten in a hundred days, one time in fourteen longer than a month.) Meanwhile so many hours a day, and so much of its strength.
pub const FAILS: (f32, f32, f32) = (3.0, 6.0, 1.1);
pub const LYING: (f32, f32) = (3.0, 0.3);
/// What makes ill: days of illness, and pain, for each day's food of it with a usual strength (e). Such food feeds only half.
pub const POISON: (f32, f32) = (1.5, 0.3);
/// So many places of three kilometres to each side one gets to and back from in a day; the way costs its hours.
pub const REACH: i32 = 2;
/// Animals run away. One hunter an hour comes across so many of the large animals that live on a square kilometre; one alone gets near enough to so many of them, from the shy to the calm, and each more who goes along cuts off another way out (e: so that some ten to forty of a hundred hunting days bring something, as among the Hadza and the Ache).
pub const MEETS: f32 = 0.04;
pub const NEARS: (f32, f32) = (0.02, 0.25);
/// A beast is as strong as so many grown people with bare hands; how often it finds a camp in a year, from none to so many times; how bad its bite is, against a hard blow (e). Who sits at a fire is so many times as strong against it (e).
pub const BEAST: (f32, f32, f32) = (3.0, 0.5, 3.0);
pub const BY_FIRE: f32 = 1.5;
/// Hours a day that a fire takes, for however many (as in folk::given). How long it can be fed ahead, in moments. How much of the cold is left beside it (e).
pub const FIRE: f32 = 2.0;
pub const FED: f32 = 2.0;
pub const BESIDE: f32 = 0.2;
/// A night is so much colder than the month; from here on one is cold; so many degrees less is as bad as freezing without anything. How much more food a body then needs (e).
pub const NIGHT: (f32, f32, f32) = (6.0, 18.0, 25.0);
pub const WARMS: f32 = 0.4;
/// Of what is eaten so much is spilled. Of what is lost on open ground so much comes up, against what is put into the ground with care (e). The smallest patch, ha. What is left after a year of seed that waits in the ground (e). What weeds take back of a patch in a year where nobody works.
pub const SPILLS: f32 = 0.01;
pub const COMES_UP: f32 = 0.03;
pub const PATCH: f32 = 0.002;
pub const SLEEPS: f32 = 0.3;
pub const WEEDS: f32 = 0.5;

/// Nobody.
pub const NONE: u32 = u32::MAX;
