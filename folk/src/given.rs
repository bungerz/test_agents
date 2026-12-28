//! Everything with a number that people are given. Nothing else about people stands anywhere else.
//! (e): an estimate of mine. Numbers of nature and of the body as measured are in the crate `earth`.

// ---- body ----
/// Thousand kcal a grown body needs in a month.
pub const NEED: f32 = earth::body::EATS * 30.4 / 1000.0;
/// How a month feels: eight hours of work every day are 1, and it grows with the square (e).
pub const TIRED_AT: f32 = 8.0;
/// Kilograms a well-fed body weighs at so many years, in small societies on Earth. A hungry one grows less and catches up later, until so many months.
pub const WEIGHS: [(f32, f32); 13] = [(0.0, 3.2), (0.5, 6.0), (1.0, 8.5), (2.0, 10.5), (3.0, 12.5), (5.0, 16.0), (8.0, 21.5), (10.0, 26.0), (12.0, 32.0), (14.0, 40.0), (16.0, 47.0), (18.0, 52.0), (20.0, 53.0)];
pub const GROWS_UNTIL: i32 = 20 * 12;
fn along(table: &[(f32, f32)], x: f32) -> f32 { for k in 1..table.len() { if x < table[k].0 { return table[k - 1].1 + (table[k].1 - table[k - 1].1) * (x - table[k - 1].0).max(0.0) / (table[k].0 - table[k - 1].0); } } table[table.len() - 1].1 }
/// How large a body is at that age if it always had enough, 1 is grown.
pub fn grows_to(months: i32) -> f32 { along(&WEIGHS, months as f32 / 12.0) / WEIGHS[WEIGHS.len() - 1].1 }
/// kcal a day a body of so many kilograms needs, with what growing takes, as measured; small ones need more for their weight.
pub const NEEDS: [(f32, f32); 8] = [(3.2, 350.0), (6.0, 490.0), (8.5, 680.0), (10.5, 860.0), (16.0, 1250.0), (26.0, 1650.0), (40.0, 2000.0), (53.0, 2200.0)];
/// The same in parts of what a grown body needs.
pub fn needs(size: f32) -> f32 { along(&NEEDS, size * WEIGHS[WEIGHS.len() - 1].1) / NEEDS[NEEDS.len() - 1].1 }
/// A body has something to draw on: what was missing adds up, and a fifth of it is made good each month. How that feels, by the square of the months missing; from how much on one dies of it, and how many a month for each month more
/// (e; without any food a grown body lives about two months). What there is to draw on goes with the size, what is needed with `needs`: so a small body can go hungry for a shorter time.
pub const MENDS: f32 = 0.8;
pub const HUNGER: f32 = 9.0;
pub const STARVES: (f32, f32) = (1.0, 0.3);
pub fn lasts(size: f32) -> f32 { STARVES.0 * size / needs(size) }
/// So large a body has to be before anything it does brings something: about three and a half years. And so large before it can eat anything but milk: half a year.
pub const ACTS: f32 = 0.25;
pub const EATS_FROM: f32 = 0.113;
/// Milk: as much as is sucked, at most so much, in parts of a grown body's food (a litre and a half a day, 1000 kcal); how much more than it gives it costs. Until so many months a small one drinks all it needs, then a smaller and smaller part, until so many.
pub const MILK: (f32, f32) = (0.45, 1.25);
pub const MILK_LASTS: (f32, f32) = (12.0, 42.0);
pub fn milk(since: i32) -> f32 { ((MILK_LASTS.1 - since as f32) / (MILK_LASTS.1 - MILK_LASTS.0)).clamp(0.0, 1.0) }
/// A child is in the body for so many months, and costs so much of a grown body's food (280 kcal a day).
pub const BEFORE: (i32, f32) = (9, 0.13);
/// Fully grown at. Chance a month that a well-fed woman who gives no milk conceives, from two months after a birth on; how it goes with her age: from 18 to 20 up, from 35 to 46 down.
pub const GROWN: i32 = 18 * 12;
pub const CONCEIVES: f32 = 0.15;
pub fn bears(months: i32) -> f32 { let y = months as f32 / 12.0; if y < 18.0 { 0.0 } else { ((y - 17.0) / 3.0).min((46.0 - y) / 11.0).clamp(0.0, 1.0) } }
/// Chance to die in a year at that age, hunger, blows and crowds aside: high in the first year, lowest at ten, rising with age.
pub fn frail(months: i32) -> f32 { let y = months as f32 / 12.0; 0.28 * (-2.0 * y).exp() + 0.008 + 0.0002 * (0.085 * y).exp() }
/// What one can carry in one go, thousand kcal (25 kg of food).
pub const CARRIED: f32 = 85.0;
/// Fear: a danger to one's life feels as bad as its chance times this many tiring months, whatever the danger comes from; and the same for somebody close, as far as one feels with them (e: what a life has left).
pub const FEAR: f32 = 300.0;
/// Longer than this nobody can work in a day.
pub const DAY: f32 = 15.0;
/// How bad a month of hunger is: the hunger itself, and the fear for one's life. And how a month of so many hours of work feels.
pub fn hurts(hungry: f32, size: f32) -> f32 { HUNGER * hungry * hungry + FEAR * STARVES.1 * (hungry - lasts(size)).max(0.0) }
pub fn tires(hours: f32, fresh: f32) -> f32 { (hours / 30.4 / fresh / TIRED_AT).powi(2) }
/// How a month feels, all in all: one and the same for what is and for what one goes through in one's head. One's own hunger and hours, being alone, what those close to one suffer as far as one feels with them, and how many go along with what one said, as far as one likes that.
pub fn a_month(hungry: f32, size: f32, hours: f32, fresh: f32, alone: f32, with: f32, liked: f32) -> f32 { -(hurts(hungry, size) + tires(hours, fresh) + alone + with - liked) }
/// A hard blow hurts as much as this many tiring months, and one in so many dies of losing a fight (e).
pub const HURTS: f32 = 3.0;
pub const DIES: f32 = 0.03;
/// Hours a day: somebody has to stay with the fire; each mouth adds something; keeping oneself and what one has in order; somebody small, the more the smaller (e, after eight small societies). Those who eat there share it, each as far as their size goes.
pub const FIRE: f32 = 2.0;
pub const MOUTH: f32 = 0.4;
pub const ORDER: f32 = 1.0;
pub const CHILD: f32 = 0.55;
pub fn care(size: f32) -> f32 { (1.0 - size).max(0.0).powi(2) }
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
/// How many one can be close to.
pub const FRIENDS: usize = 40;
/// Being alone is as bad as half a month's food missing. Half of it is having nobody around, half is having nobody to love; a stranger is this much of what somebody close is (e).
pub const ALONE: f32 = 0.25 * HUNGER;
pub const STRANGER: f32 = 0.3;
/// Of the hunger and pain of a close one, one feels this part oneself; of what is seen in anybody's face, this part.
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
/// How many deeds one keeps in a life.
pub const DEEDS: usize = 14;
/// Kilometres one knows around one's place; and how often one hears of somebody from there instead of somebody at home (e).
pub const KNOWS: i32 = 3;
pub const AFAR: f32 = 0.2;
/// How far ideas reach that come by luck, smallest and largest. Hours a month out there, hours a day somewhere, hectares sown, parts of a harvest or of what a mouth needs, thousand kcal carried in a month,
/// months of food until one stops, months of food and people one waits for, how much somebody put in for each part they took. As wide as a life can be, not as wide as is good.
pub const OUT: (f32, f32) = (10.0, 400.0);
pub const STAYS: (f32, f32) = (0.5, 12.0);
pub const SOWS: (f32, f32) = (0.05, 3.0);
pub const PART: (f32, f32) = (0.05, 1.0);
pub const CARRY: (f32, f32) = (5.0, 500.0);
pub const TILL: (f32, f32) = (0.5, 24.0);
pub const LIES: (f32, f32) = (0.1, 12.0);
pub const CROWD: (f32, f32) = (1.0, 50.0);
pub const PUTS: (f32, f32) = (0.1, 10.0);

/// A new thing is tried with this part of what it would take, beside the life that feeds one (e).
pub const TRY: f32 = 0.1;

// ---- the head (years.rs): remembers whole years and goes by likeness ----
/// So many years back one remembers what usually comes of new things; so many years one keeps in mind; how unlike two years must be to have little to do with each other, in parts of how unlike such
/// years usually are; how long one deed is; how much years differ that were lived alike, in parts of how much all differ.
pub const BACK: f32 = 50.0;
pub const KEEPS_IN_MIND: usize = 120;
pub const ALIKE_BY: f32 = 1.0;
pub const ONE_DEED: f32 = 11.0;
pub const NOISE: f32 = 0.1;

// ---- the pull: what one feels moves one's feet and one's own mouth, also without a thought (pull.rs) ----
/// How strongly hunger, tiredness, being alone and fear pull: in the middle of all people. They differ and are born like all other feelings.
pub const PULL: f32 = 1.0;
/// How roughly one sees how much there is to eat somewhere (spread of the logarithm, e).
pub const ROUGHLY: f32 = 0.5;

// ---- copying ----
/// Whoever copies doesn't get it quite right: amounts are off by about so much; so often a month is one off, or a deed is forgotten (e).
pub const COPIES: (f32, f32) = (0.05, 0.02);

// ---- how much one thinks ----
/// How many ideas come to somebody in a year, however often they think their life over: the first people from least to most, every size as likely. Born like the feelings.
pub const THINKS: (f32, f32) = (0.02, 40.0);

// ---- the first people: they gather whatever there is until some food lies there, eat, and go somewhere else when they are hungry ----
/// How many (about 150 foragers don't die out by bad luck alone, after White 2017), and within how many kilometres of the place where the leanest month is the least lean: a day's walk there and back.
pub const FIRST: usize = 150;
pub const FIRST_NEAR: f32 = 9.0;
/// Hours a month for each of the two sorts of small things that grow wild, until so many months of food lie there, and gone when so many months of food are missing.
pub const FIRST_OUT: f32 = 200.0;
pub const FIRST_TILL: f32 = 1.0;
pub const FIRST_GOES: f32 = 0.25;
