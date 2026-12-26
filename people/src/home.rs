//! People and the homes they live in: a few persons round one fire who eat together.

use crate::mind::{Idea, Known, Way};
use nature::acts::{Try, Why};
use nature::senses::USES;
use nature::things::{DesignId, TASKS};
use serde::{Deserialize, Serialize};

pub type Id = u64;
pub const FOODS: usize = 28;
/// Seasons in a year.
pub const Q: i32 = 4;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Person {
    pub id: Id,
    pub mother: Id,
    pub father: Id,
    /// season of birth
    pub born: i32,
    pub woman: bool,
    pub health: f32,
    /// inborn, 0 to 1: how much new things draw them, how little danger scares them
    pub curious: f32,
    pub bold: f32,
    /// with whom they live as a pair (0: nobody)
    pub with: Id,
    /// season of the next birth (-1: none on the way), and of the last one
    pub due: i32,
    pub gave_birth: i32,
}
impl Person {
    #[inline]
    pub fn age(&self, now: i32) -> f32 {
        (now - self.born) as f32 / Q as f32
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Item {
    pub d: DesignId,
    pub n: f32,
    /// how much of its life is left, 1 to 0
    pub left: f32,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Herd {
    pub kind: u8,
    pub n: f32,
    pub tame: f32,
}
/// Something they did or left somewhere: remembered for a few years, in case something comes of it.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Deed {
    pub sq: u32,
    pub when: i32,
    /// which plant's seeds lay there
    pub plant: u8,
}
/// How they work a field of one plant: habit, not knowledge of what is right.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Plot {
    /// which piece of ground of the square
    pub at: u32,
    pub plant: u8,
    /// what they do to it (see `ground.rs`)
    pub acts: u8,
    pub ha: f32,
    /// what they did to it the year before
    pub before: u8,
    /// since they last looked back: hours put in, kg of seed put in, kcal brought home
    pub hours: f32,
    pub seed: f32,
    pub got: f32,
    /// kcal an hour, all work counted, last time and as a rule
    pub rate: f32,
    pub n: u16,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Home {
    pub id: Id,
    pub sq: u32,
    pub who: Vec<Person>,
    /// kg of each food, and of hide, bone, sinew, horn and fat
    pub food: [f32; FOODS],
    pub game: [f32; 5],
    pub items: Vec<Item>,
    pub herd: Vec<Herd>,
    pub know: Vec<Known>,
    pub ideas: Vec<Idea>,
    /// for each thing they learn about: what it looked like the last time
    pub lately: Vec<(u8, u64)>,
    pub deeds: Vec<Deed>,
    /// marks that bring something to their mind; rows of marks on their things; how often they scratch such rows, by habit (0 to 1)
    pub links: Vec<crate::marks::Link>,
    pub rows: Vec<crate::marks::Row>,
    pub marking: f32,
    /// what they lately set out to do because of a mark
    pub tried: Vec<Try>,
    pub plots: Vec<Plot>,
    /// of which plants they brought seeds home last season (one bit each)
    pub brought: u32,
    /// how fast each kind of work goes with the things they have and know how to use
    pub speed: [f32; USES],
    /// which of their things they take for it
    pub best: [DesignId; USES],
    /// kcal they get from a kg of each food as they prepare it, and hours it takes
    pub kcal: [f32; FOODS],
    pub prep: [f32; FOODS],
    /// something changed: work out `speed` and `kcal` again
    pub stale: bool,
    /// hours a season spent on each kind of work, lately, and how much they wished they could do it better
    pub work: [f32; TASKS],
    pub wish: [f32; USES],
    /// hours of practice
    pub skill: [f32; TASKS],
    /// how much more food than they need they try to bring in, by season
    pub aim: [f32; 4],
    /// lately: share of hunger stilled, share of time to spare, layers missing in the cold, kcal spoilt a season
    pub fed: f32,
    pub spare: f32,
    pub cold: f32,
    pub spoilt: f32,
    /// layers of clothing each of them wears
    pub worn: f32,
    /// looks of things they are used to, and how much (0: new to them, 1: they no longer see it)
    pub used_to: Vec<(DesignId, f32)>,
    /// how cold it is where they live, over the year and at its worst, and how wet
    pub sky: [f32; 3],
    /// what they were trying when something stood in the way, and what they set out to do next
    pub stuck: Option<(Try, Why, u8)>,
    pub next: Option<(Try, u8)>,
    pub since: i32,
    /// this season: hours used, hunger stilled, kcal an hour of the last food they had to go for
    pub used: f32,
    pub now_fed: f32,
    pub margin: f32,
    pub social: crate::together::Social,
    /// What the others here feel for them, taken together, and what they feel for an ordinary home here. Worked out anew every
    /// season from what is in the others' minds, so it is not saved.
    #[serde(skip)]
    pub up: [f32; 2],
}

impl Home {
    pub fn mouths(&self, now: i32) -> f32 {
        self.who.iter().map(|p| nature::body::hunger(p.age(now)) / 66_000.0).sum()
    }
    /// Grown people's worth of hands.
    pub fn hands(&self, now: i32) -> f32 {
        self.who.iter().map(|p| nature::body::strength(p.age(now)) * (0.4 + 0.6 * p.health)).sum()
    }
    pub fn curious(&self, now: i32) -> f32 {
        self.who.iter().filter(|p| p.age(now) > 12.0).map(|p| p.curious).fold(0.0, f32::max)
    }
    pub fn bold(&self, now: i32) -> f32 {
        self.who.iter().filter(|p| p.age(now) > 14.0).map(|p| p.bold).fold(0.0, f32::max)
    }
    #[inline]
    pub fn knows(&self, w: &Way) -> Option<usize> {
        self.know.iter().position(|k| k.way == *w)
    }
    pub fn store(&self) -> f32 {
        (0..FOODS).map(|f| self.food[f] * self.kcal[f]).sum()
    }
    pub fn has(&self, d: DesignId) -> bool {
        self.items.iter().any(|i| i.d == d)
    }
    pub fn add_item(&mut self, d: DesignId, n: f32) {
        match self.items.iter_mut().find(|i| i.d == d) {
            Some(i) => {
                i.left = (i.left * i.n + n) / (i.n + n);
                i.n += n;
            }
            None => self.items.push(Item { d, n, left: 1.0 }),
        }
        self.stale = true;
    }
    /// How many things they have in mind.
    pub fn full(&self) -> usize {
        self.know.len() + self.ideas.len() + self.social.size() + self.links.len() / 4
    }
    /// What a thing is good for one sees when one has it: that takes no room in the head.
    fn seen(&self) -> usize {
        self.know.iter().filter(|k| matches!(k.way, crate::mind::Way::Use(_, d) if self.has(d))).count()
    }
    /// What has not been of any use for longest goes first. `hands`: see `Opts`.
    pub fn forget(&mut self, now: i32, hands: bool) {
        // What turned out to make no difference is not kept in mind.
        if self.ideas.len() > 20 { self.ideas.retain(|i| i.sign == 0 || i.w.abs() > 0.12 || i.n < 6); }
        let mut free = if hands { self.seen() } else { 0 };
        while self.full() > crate::mind::HEAD + free {
            let worth = |k: &Known| {
                let of_a_thing = hands && matches!(k.way, crate::mind::Way::Use(..));
                if of_a_thing && matches!(k.way, crate::mind::Way::Use(_, d) if self.has(d)) { return 99.0; }
                (k.good + 0.02) / (1.0 + (now - k.last) as f32 * 0.15) + if now - k.since < 12 && !of_a_thing { 0.3 } else { 0.0 }
            };
            let a = self.know.iter().enumerate().map(|(i, k)| (i, worth(k))).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            let useful = |i: &Idea| i.w.abs().min(2.0) * 0.3 * (i.n as f32 / 5.0).min(1.0) / (1.0 + (now - i.last) as f32 * 0.06) + if now - i.last < 6 { 0.05 } else { 0.0 };
            let b = self.ideas.iter().enumerate().map(|(i, k)| (i, useful(k))).min_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            match (a, b) {
                (Some(a), Some(b)) if b.1 < a.1 => { self.ideas.swap_remove(b.0); }
                (Some(a), _) => {
                    if a.1 >= 99.0 { free = free.saturating_sub(1); }
                    self.know.swap_remove(a.0);
                    self.stale = true;
                }
                (None, Some(b)) => { self.ideas.swap_remove(b.0); }
                _ => break,
            }
        }
    }
}
