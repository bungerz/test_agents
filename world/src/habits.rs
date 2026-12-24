//! How much, how soon, how readily: things no plan tells and only living teaches.
//! Every hearth has its own habits. It looks back once a year, tries a little more or a little less,
//! keeps what went well, does as those do who live better, and hands its habits on with small mistakes.
//! Nothing here says which habit is good.

use crate::facts::{has, F};
use crate::luck::Luck;
use crate::people::*;
use crate::world::World;

/// How much is sown, against what the plan asks for.
pub const SOW: usize = 0;
/// How much is laid by, against what the coming dear months would take.
pub const STORE: usize = 1;
/// How much one keeps before letting others have food.
pub const KEEP: usize = 2;
/// How readily one goes out to take from others.
pub const TAKE: usize = 3;
/// How strongly one holds on to the place where one lives.
pub const STAY: usize = 4;
/// How much time goes into trying something new.
pub const TRY: usize = 5;
/// How empty the store must be before one asks others for food.
pub const ASK: usize = 6;
/// How much free time goes into things that others may want.
pub const OTHERS: usize = 7;
/// How far one keeps from those who are ill.
pub const AWAY: usize = 8;
/// How much trouble one takes over clean water and a clean place.
pub const CLEAN: usize = 9;
/// How much time goes into marks that keep a thought.
pub const SIGNS: usize = 10;
pub const HABITS: usize = 11;
pub const NAMES: [&str; HABITS] = ["sow", "store", "keep", "take", "stay", "try", "ask", "others", "away", "clean", "signs"];
const MOST: f32 = 2.3;
/// How much of a hard year is forgotten in each later one. After ten years it still counts for a third.
const FADES: f32 = 0.1;

/// What a hearth saw since it last looked back.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Seen {
    /// kg that stood ripe on their own ground, and kg they brought in
    pub ripe: f32,
    pub cut: f32,
    /// months in which more of the crop, or a fuller store, would have spared them hunger or long hours
    pub short: f32,
    pub empty: f32,
    /// months of food at home when there was least, and when there was most
    pub least: f32,
    pub most: f32,
    pub months: f32,
    /// how it felt, added up
    pub felt: f32,
}

impl Hearth {
    /// This habit as a number to multiply with.
    #[inline]
    pub fn way_of(&self, x: usize) -> f32 {
        self.habit[x].exp()
    }
    fn shift(&mut self, x: usize, by: f32) {
        self.habit[x] = (self.habit[x] + by).clamp(-MOST, MOST);
    }
    /// This year they would have needed so much more or less. A year of plenty does not make them forget a hard one:
    /// they go by the most they ever needed, and that fades with the years.
    fn remember(&mut self, x: usize, i: usize, more: f32, g: f32) {
        let now = self.habit[x] + more;
        let most = self.needed[i].map_or(now, |m| now.max(m - FADES));
        self.needed[i] = Some(most);
        self.shift(x, g * (most - self.habit[x]));
    }
    /// The habits of a new hearth: those of the homes its people come from, not quite the same.
    pub fn take_habits(&mut self, o: &Hearth, part: f32, l: &mut Luck) {
        for x in 0..HABITS {
            self.habit[x] += part * (o.habit[x] - self.habit[x]);
            self.shift(x, 0.08 * l.bell());
        }
        self.well = o.well;
        self.before = o.before;
        for i in 0..2 {
            // They tell each other of the hard years.
            self.needed[i] = match (self.needed[i], o.needed[i]) { (Some(a), Some(b)) => Some(a.max(b)), (a, b) => a.or(b) };
        }
    }
    /// How the month felt: well or worn, hungry or not, some time of one's own, fright.
    pub fn feels(&mut self, health: f32, free: f32, m: usize) {
        let s = &mut self.seen;
        s.felt += health + 0.5 * free - 2.0 * (1.0 - self.fed) - 0.5 * self.scare;
        let food = self.food.iter().zip(&self.ready).map(|(kg, r)| kg * r.kcal).sum::<f32>() / (66_000.0 * self.mouths.max(0.5));
        s.least = if s.months == 0.0 { food } else { s.least.min(food) };
        s.most = s.most.max(food);
        s.months += 1.0;
        if self.fed < 0.98 || self.lean[m] > 1.5 && food < 0.5 {
            s.short += 1.0;
            if food < 0.3 {
                s.empty += 1.0;
            }
        }
    }
}

impl World {
    /// Once a year: what was too much, what was too little, and was the new way any better?
    pub(crate) fn look_back(&mut self, slot: u32) {
        let mut l = self.luck(self.hearths[slot as usize].id as u64, 12);
        // How the year went for some others: a bad year for all says nothing about one's own ways.
        let sq = self.hearths[slot as usize].sq as usize;
        let (mut n, mut turn) = (0.0f32, 0.0f32);
        for _ in 0..6 {
            if let Some(&o) = l.pick(&self.here[sq]) {
                let o = &self.hearths[o as usize];
                if o.alive && o.slot != slot && o.before > -9.0 && o.well > -9.0 {
                    n += 1.0;
                    turn += o.well - o.before;
                }
            }
        }
        let curious = { let h = &self.hearths[slot as usize]; h.who.iter().map(|&p| self.people[p as usize].curious).fold(0.0, f32::max) };
        let bold = { let h = &self.hearths[slot as usize]; h.who.iter().map(|&p| self.people[p as usize].bold).sum::<f32>() / h.who.len().max(1) as f32 };
        let learn = self.knobs.learn * !self.knobs.rigid as i32 as f32;
        let h = &mut self.hearths[slot as usize];
        let s = std::mem::take(&mut h.seen);
        if s.months < 10.0 {
            h.seen = s;
            return;
        }
        let year = s.felt / s.months;
        let better = year - h.well - turn / n.max(1.0);
        let first = h.well <= -9.0;
        h.before = h.well;
        h.well = year;
        if learn <= 0.0 {
            return;
        }
        // What lay about unused was too much, what ran out was too little.
        // Who used a quarter of it needed only a quarter. Who ran short does not know by how much, and wants somewhat more.
        let g = (0.6 * learn * l.between(0.5, 1.5)).min(1.0);
        let used = |part: f32| part.clamp(0.05, 1.0).ln();
        // Whoever ran short without any crop can think of that too, if they know that seeds grow.
        let left = if s.ripe > 20.0 { used(s.cut / s.ripe) } else { 0.0 };
        if s.ripe > 20.0 || s.short > 0.0 && has(h.facts, F::SeedsGrow) {
            h.remember(SOW, 0, 0.5 * (s.short / 3.0).min(1.0) + left, g);
        }
        if s.most > 0.3 {
            // Who has gone hungry likes to have some left when the new food comes: bolder people less.
            let spare = 1.5 - bold;
            h.remember(STORE, 1, 0.5 * (s.empty / 2.0).min(1.0) + used(1.0 - (s.least - spare).max(0.0) / s.most), g);
        }
        // For most ways of living nobody can see at once what they bring. They are tried for a year.
        if let Some((x, step)) = h.trying.take() {
            if !first && better < 0.0 {
                h.shift(x as usize, -step);
            }
        }
        if l.chance(0.35 + 0.5 * curious.min(1.0)) {
            let x = KEEP + l.below(HABITS - KEEP);
            let step = 0.25 * l.bell();
            h.shift(x, step);
            h.trying = Some((x as u8, step));
        }
    }

    /// Sees that others live better, and does a little more as they do.
    pub(crate) fn do_as_they_do(&mut self, h: &mut Hearth, o: &Hearth, l: &mut Luck) {
        if self.knobs.rigid || h.well <= -9.0 || o.well <= h.well + 0.02 {
            return;
        }
        if l.chance(0.4 * self.knobs.learn * ((o.well - h.well) * 5.0).min(1.0)) {
            let x = l.below(HABITS);
            if h.trying.map_or(false, |t| t.0 as usize == x) {
                h.trying = None;
            }
            let d = 0.5 * (o.habit[x] - h.habit[x]) + 0.08 * l.bell();
            h.shift(x, d);
        }
    }
}
