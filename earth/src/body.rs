//! What a body can do and what it needs. Strength adds up when several press at the same moment; nobody can be in two places.
/// Watts somebody can press all day, kg one can lift, kg one carries far, and km an hour while carrying.
pub const WATTS: f32 = 75.0;
pub const LIFTS: f32 = 45.0;
pub const CARRIES: f32 = 25.0;
pub const WALKS: f32 = 4.5;
/// kcal a head and day, children and old ones together
pub const EATS: f32 = 2200.0;
/// watts of warmth a body gives off
pub const WARM: f32 = 100.0;

/// How fast somebody is who has done it for so many hours: 1 is somebody who has done it all their life, which is what was measured on Earth; a beginner needs `most` times as long.
/// Quick to learn at first, then hardly any more. `hard`: hours until two thirds of it is learned.
pub fn practised(hours: f32, hard: f32, most: f32) -> f32 { (1.0 + (most - 1.0) * (1.0 - (-hours / hard).exp())) / most }
/// How much of the practice is left after so many years without it.
pub fn forgets(years: f32) -> f32 { (-years / 5.0).exp() }

/// Chance that the first side prevails. Each side: how many are there at that moment, and how much what they hold adds. Several against one count more than their number.
pub fn struggle(a: f32, with_a: f32, b: f32, with_b: f32) -> f32 { let (x, y) = ((a * with_a).powi(2), (b * with_b).powi(2)); if x + y <= 0.0 { 0.5 } else { x / (x + y) } }
/// How much a thing in the hand adds to a body: how deep a good edge goes, from 1 with bare hands to about 4.
pub fn armed(edge: &crate::stuff::Stuff) -> f32 { let r = crate::flow::press_on(edge, 1.0, WATTS, 1.0) / 0.27; 1.0 + 3.0 * r.min(1.0) }

/// Hours to bring one kg from so many km away; what is dragged through water needs a tenth.
pub fn bring(km: f32) -> f32 { 2.0 * km / WALKS / CARRIES }
