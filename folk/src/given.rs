//! Everything with a number that people are given. Nothing else about people stands anywhere else.
//! (e): an estimate of mine. Numbers of nature and of the body as measured are in the crate `earth`.

// ---- body ----
/// Thousand kcal a grown body needs in a month.
pub const NEED: f32 = earth::body::EATS * 30.4 / 1000.0;
/// How a month feels: eight hours of work every day are 1, and it grows with the square (e).
pub const TIRED_AT: f32 = 8.0;
/// A body has something to draw on: what was missing adds up, and a fifth of it is made good each month. How that feels, by the square of the months missing; from how much on one dies of it,
/// grown ones and small ones, and how many a month for each month more (e; without any food a grown body lives about two months).
pub const MENDS: f32 = 0.8;
pub const HUNGER: f32 = 9.0;
pub const STARVES: (f32, f32, f32) = (1.0, 0.8, 0.3);
/// Fear: a danger to one's life feels as bad as its chance times this many tiring months, whatever the danger comes from; and the same for somebody close, as far as one feels with them (e: what a life has left).
pub const FEAR: f32 = 300.0;
/// Longer than this nobody can work in a day.
pub const DAY: f32 = 15.0;
/// A hard blow hurts as much as this many tiring months, and one in so many dies of losing a fight (e).
pub const HURTS: f32 = 3.0;
pub const DIES: f32 = 0.03;
/// What a lost fight is like, looked at beforehand.
pub const BEATEN: f32 = HURTS + DIES * FEAR;
/// Sending somebody off comes to blows this often: what that costs, for each time (e).
pub const SEEN_OFF: f32 = 0.3 * HURTS;
/// Hours a day: somebody has to stay with the fire; each mouth adds something; keeping oneself and what one has in order; each small child (e, after eight small societies).
pub const FIRE: f32 = 2.0;
pub const MOUTH: f32 = 0.4;
pub const ORDER: f32 = 1.0;
pub const CHILD: f32 = 0.4;
/// Grown at; a woman has children from and to, months between two at least, chance a month after that, with a man who isn't of her own kin.
pub const GROWN: i32 = 14 * 12;
pub const BEARS: (i32, i32) = (17 * 12, 42 * 12);
pub const BETWEEN: i32 = 30;
pub const CONCEIVES: f32 = 0.032;
/// Hours until two thirds of a practice are there, and how many times as long a beginner takes (e).
pub const PRACTICE: (f32, f32) = (1500.0, 2.5);
/// How long somebody is there where they live, part of the day; and at a field, if they work in it.
pub const AT_HOME: f32 = 0.5;
pub const AT_FIELD: f32 = 0.15;

// ---- feelings: the middle of how strongly people are born with them; everybody differs, children take after the one who had them ----
/// How close one is to somebody comes from days shared, the same way for everybody: up to 1 with those one shares a fire with, up to this with those one only lives next to. So much of the way in a year,
/// and so much of it fades in a year apart. Mother, father and child are close from birth, and so are the two who have it (e).
pub const NEXT: f32 = 0.2;
pub const GROWS: f32 = 0.4;
pub const FADES: f32 = 0.1;
/// How many one can be close to; and from how close one doesn't raise a hand against somebody.
pub const FRIENDS: usize = 40;
pub const DEAR: f32 = 0.5;
/// Being alone is as bad as half a month's food missing. Half of it is having nobody around, half is having nobody to love; a stranger is this much of what somebody close is (e).
pub const ALONE: f32 = 0.25 * HUNGER;
pub const STRANGER: f32 = 0.3;
/// Of what a close one feels, one feels this part oneself; of what is seen in anybody's face, this part.
pub const CLOSE: f32 = 0.5;
pub const FACES: f32 = 0.05;
/// Somebody goes along with what I said: as good as so much less tiredness, for a month (e).
pub const LIKED: f32 = 0.02;
/// How often a year one tries something for no reason.
pub const CURIOUS: f32 = 0.5;
/// How much people differ (spread of the logarithm), and how much a child differs from its parent.
pub const DIFFER: f32 = 0.7;
pub const SHIFTS: f32 = 0.15;

// ---- mind ----
/// One thinks one's life over once a year, and at once when a month feels worse than expected by as much as this (e).
pub const UPSET: f32 = 1.0;
/// One goes on thinking as long as something better comes: until this many ideas in a row brought nothing. Things one thinks of telling, how many can hear one at once, how many deeds one keeps in a life.
pub const IDEAS: usize = 40;
pub const TELLS: usize = 4;
pub const EARS: usize = 12;
pub const DEEDS: usize = 14;
/// Giving up what one knows costs as much as so many tiring months; and what isn't better by this much isn't noticed (e).
pub const LEAVES: f32 = 1.0;
pub const NOTICE: f32 = 0.02;
/// Every deed one has to think of costs a little, a year (e); so what is good for nothing is dropped.
pub const MINDS: f32 = 0.04;
/// Kilometres one knows around one's place.
pub const KNOWS: i32 = 3;
/// How alike a moment must be to count (one step of a doubling or so), and how much one expects before one has seen anything: a little (e).
pub const ALIKE: f32 = 0.8;
pub const BEFORE: (f32, f32) = (0.05, 0.5);
/// Before one has seen anything of somebody: do they do what they say, do others go along with them?
pub const KEEPS: f32 = 0.5;
pub const GOES: f32 = 0.2;

// ---- the head (lived.rs), taken over from meet/ ----
/// So many years back one remembers; how open a head is that knows nothing yet; how much less sure a child is of what it was told than who told it.
pub const BACK: f32 = 50.0;
pub const OPEN: f32 = 10.0;
pub const TOLD: f32 = 4.0;
/// A head that goes by likeness (years.rs): so many years one keeps in mind; how unlike two years must be to have little to do with each other, in parts of how unlike such years usually are;
/// how long one deed is; how much years differ that were lived alike, in parts of how much all differ.
pub const KEEPS_IN_MIND: usize = 120;
pub const ALIKE_BY: f32 = 1.0;
pub const ONE_DEED: f32 = 11.0;
pub const NOISE: f32 = 0.1;
