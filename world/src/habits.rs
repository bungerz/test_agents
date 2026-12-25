//! How much, how soon, how readily: things no plan tells and only living teaches.
//! Every hearth has its own habits. It looks back once a year, tries a little more or a little less,
//! keeps what went well, does as those do who live better, and hands its habits on with small mistakes.
//! Nothing here says which habit is good.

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

/// What a hearth saw since it last looked back.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Seen {
    /// kg that stood ripe on their own ground, and kg they brought in
    pub ripe: f32,
    pub cut: f32,
    /// kg of their own crop that would have spared them food which took more work than the crop does
    pub dear: f32,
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
    /// The habits of a new hearth: those of the homes its people come from, not quite the same.
    pub fn take_habits(&mut self, o: &Hearth, part: f32, l: &mut Luck) {
        for x in 0..HABITS {
            self.habit[x] += part * (o.habit[x] - self.habit[x]);
            self.shift(x, 0.08 * l.bell());
        }
        self.well = o.well;
        self.before = o.before;
    }
    /// How the month felt: well or worn, hungry or not, some time of one's own, fright.
    /// `comfort`: what their things save them of trouble, as a share of all their hours.
    pub fn feels(&mut self, health: f32, free: f32, comfort: f32, m: usize) {
        let s = &mut self.seen;
        // Hours of one's own and comforts are felt in the same way: each doubling is one step more.
        let own = 0.25 * (1.0 + (free.max(0.03) / 0.25).ln());
        s.felt += health + 0.5 * (own + comfort) - 2.0 * (1.0 - self.fed) - 0.5 * self.scare;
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
        // What lay about unused was too much, what ran out was too little. They weigh in hours what either cost them,
        // and next time lean a little to the side that hurt more: one hungry spring counts for several years of needless work.
        let g = (0.6 * learn * l.between(0.5, 1.5)).min(1.0);
        let dearest = { let mut v = h.lean; v.sort_unstable_by(|a, b| b.total_cmp(a)); (v[0] + v[1] + v[2]) / 3.0 } * (1.5 - bold);
        let lean = |short: bool, much: f32| { let c = (much / dearest.max(0.01)).min(1.0); if short { 1.0 - c } else { -c } };
        let left = (s.ripe - s.cut).max(0.0);
        if let Some(c) = h.crop {
            // More on the field helps nobody who did not even bring in what stood there.
            let short = (s.dear > left || s.short > 0.0) && left <= 0.15 * s.ripe;
            if s.ripe <= 20.0 {
                // Without a crop there was nothing to learn from. Who sowed less than they had planned comes back to the plan.
                if short {
                    h.shift(SOW, g * (-h.habit[SOW]).max(0.0));
                }
            } else {
                // Dear food less the work of bringing in and readying their own: that is what one more basket would have spared.
                h.shift(SOW, g * lean(short, c.sow / (1.0 - ((c.all - c.sow) / dearest.max(0.01)).min(0.9))));
            }
        }
        if s.most > 0.3 {
            let bring = h.crop.map_or(0.5, |c| c.all - c.sow);
            if s.empty > 0.0 || s.dear.min(left) > 0.05 * s.cut.max(20.0) {
                h.shift(STORE, g * lean(true, bring));
            } else {
                // What is left when the new food comes is not lost, only older.
                h.shift(STORE, g * lean(false, 0.5 * bring) * (s.least / s.most).min(1.0));
            }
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
