//! Bodies: what they need, what they can do at each age, how they are born, fall ill and die.
//! Death rates by age: average of living gatherers (Gurven and Kaplan 2007), less the part that people do to each other, which happens in the world itself. Food needs: tables of the FAO, rounded.

/// Years, from the month of birth.
#[inline]
pub fn age(born: i32, month: i32) -> f32 {
    (month - born) as f32 / 12.0
}

/// How much of a grown person's work someone of this age can do.
#[inline]
pub fn strength(age: f32) -> f32 {
    if age < 6.0 {
        0.0
    } else if age < 18.0 {
        0.05 + 0.95 * ((age - 6.0) / 12.0).powf(1.3)
    } else if age < 50.0 {
        1.0
    } else {
        (1.0 - (age - 50.0) * 0.025).max(0.15)
    }
}

/// kcal a month.
#[inline]
pub fn hunger(age: f32) -> f32 {
    if age < 1.0 {
        12_000.0 // the rest comes with the mother's milk, counted with her
    } else if age < 18.0 {
        28_000.0 + 38_000.0 * ((age - 1.0) / 15.0).min(1.0)
    } else {
        66_000.0 * if age > 60.0 { 0.85 } else { 1.0 }
    }
}

/// Chance of dying within a year at this age, in ordinary times.
#[inline]
pub fn dying(age: f32) -> f32 {
    0.422 * (-1.131 * age).exp() + 0.009 + 1.47e-4 * (0.086 * age).exp()
}

/// Hours a grown healthy person can work in a month before it wears them out.
pub const HOURS: f32 = 270.0;
/// kg a grown person carries on a long walk.
pub const LOAD: f32 = 22.0;

/// Months after a birth before a woman can conceive again. Soft food for the small child shortens nursing.
#[inline]
pub fn nursing(soft_food: f32) -> f32 {
    26.0 - 12.0 * soft_food.min(1.0)
}
/// Chance each month to conceive for a woman of this age who eats enough and lives with a man.
#[inline]
pub fn conceive(age: f32) -> f32 {
    if !(15.5..46.0).contains(&age) {
        0.0
    } else if age < 20.0 {
        0.05
    } else if age < 30.0 {
        0.072
    } else {
        // Falls slowly at first: last births come around 40.
        0.072 * (1.0 - ((age - 30.0) / 16.0).powf(1.3))
    }
}

/// The same numbers by age in months, worked out once.
pub struct Ages {
    pub strength: Vec<f32>,
    pub hunger: Vec<f32>,
    /// chance of dying in a month
    pub dying: Vec<f32>,
    pub conceive: Vec<f32>,
}
pub const OLDEST: usize = 1260;
pub fn ages() -> &'static Ages {
    static A: std::sync::OnceLock<Ages> = std::sync::OnceLock::new();
    A.get_or_init(|| {
        let f = |g: &dyn Fn(f32) -> f32| (0..OLDEST).map(|m| g(m as f32 / 12.0)).collect::<Vec<f32>>();
        Ages { strength: f(&strength), hunger: f(&hunger), dying: f(&|a| 1.0 - (1.0 - dying(a).min(0.99)).powf(1.0 / 12.0)), conceive: f(&conceive) }
    })
}
