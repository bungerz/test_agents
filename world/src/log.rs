//! The record of what happened. Only written here, never read by anyone in the world.

use crate::deal::Good;
use crate::ideas::IdeaId;
use crate::pact::Rule;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Event {
    /// someone noticed a fact of nature that nobody alive at that hearth knew
    Noticed { fact: u8, who: u32, by_try: bool },
    /// someone found a new way of making something
    Found { idea: IdeaId, who: u32 },
    /// people agreed on something: how many of them, how many of these are groups themselves, and what was said
    Agreed { group: u32, from: u32, who: u16, groups: u16, rules: Vec<Rule>, forced: bool },
    Changed { group: u32, rules: Vec<Rule> },
    /// a set of signs can say more than any time before: 1 how many, 2 who and what, 3 anything
    Marks { hand: u32, said: u8 },
    /// a sickness that many have caught: where it came from, and how many had it and died of it so far
    Sickness { id: u32, beast: u32, parent: u32, over: bool, cases: u32, dead: u32 },
    Parted { group: u32, most: u32, years: u16 },
    /// a group made something for all its people: what, hours for it, hearths there
    Shared { group: u32, d: u32, cost: f32, folk: u16 },
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Year {
    pub year: i32,
    pub people: u32,
    pub hearths: u32,
    pub squares: u32,
    pub born: u32,
    pub died: u32,
    pub starved: u32,
    pub fed: f32,
    pub spare: f32,
    pub moves: f32,
    /// kcal eaten that came from sown ground, and from kept animals, as a share of all
    pub sown: f32,
    pub kept: f32,
    pub stored: f32,
    /// facts known to at least one in twenty hearths; ways used by at least one hearth
    pub facts: u32,
    pub ways: u32,
    pub biggest: u32,
    /// times something was taken unseen or not, times it was seen, times it was got back, hours lost by it
    pub taken: u32,
    pub seen: u32,
    pub back: u32,
    pub taken_hours: f32,
    /// times people went out to take by force, hours lost by it, fights and people killed in them
    pub raids: u32,
    pub raid_hours: f32,
    pub fights: u32,
    pub killed: u32,
    /// groups agreed on, joined, left, words changed, hours done as promised, promises broken, people punished, hours built together
    pub founded: u32,
    pub joined: u32,
    pub left: u32,
    pub changed: u32,
    pub word_hours: f32,
    pub word_broken: u32,
    pub punished: u32,
    pub built: f32,
    pub shared: u32,
    /// times someone was seen taking what others keep; how many came to meet; hours made and given out together
    #[serde(default)]
    pub crossed: u32,
    /// times someone began to work ground that others had worked last; couples that went apart
    pub dug: u32,
    /// times someone walked far to see who lives there
    pub trips: u32,
    /// times a group broke in two because some did not want what others wanted
    pub split: u32,
    /// the furthest anyone went to take something by force (km), the most hearths that went together, and how many were taken from
    pub raid_far: f32,
    pub raid_most: u32,
    pub raid_homes: u32,
    pub parted: u32,
    /// people who fell ill of something that goes round, and who died of it; small children who died of foul water
    #[serde(default)]
    pub ill: u32,
    #[serde(default)]
    pub died_ill: u32,
    #[serde(default)]
    pub died_dirt: u32,
    #[serde(default)]
    pub came: u32,
    #[serde(default)]
    pub made_together: f32,
    #[serde(default)]
    pub sold_together: f32,
    /// times food was got by asking for it
    pub asked: u32,
    /// kg of wood and coal burned, kcal of work done by beasts, water and wind, share of the food that came from others in return for something
    pub burned: f32,
    pub pulled: f32,
    pub from_others: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Log {
    pub events: Vec<(i32, u16, Event)>,
    pub years: Vec<Year>,
    pub now: Year,
    pub eaten: f64,
    pub eaten_sown: f64,
    pub eaten_kept: f64,
    pub eaten_stored: f64,
    pub tries: u64,
    pub plans: u64,
    /// seconds of computing by part of the month, for making the program faster
    pub time: [f64; 12],
    /// this year's deals: what was given for what, how often, and hours of the giver
    pub deals: std::collections::BTreeMap<(Good, Good), (u32, f32)>,
    pub last_deals: std::collections::BTreeMap<(Good, Good), (u32, f32)>,
    /// things given in return this year: times, times the giver had it from others, times the taker had no use for it
    pub pays: std::collections::BTreeMap<u32, [u32; 3]>,
    pub last_pays: std::collections::BTreeMap<u32, [u32; 3]>,
    /// sowing: patches wanted, no seed, no ground, no time, patches sown, ha ripened, kg ripened, kg reaped
    pub sow: [f64; 8],
    /// why people stopped laying food by, for each month: nothing worth it, enough for the lean time, no room, no time
    #[serde(skip)]
    pub stop: [[f64; 4]; 12],
    /// hours by what they went into, for hearths with little and with much at home, and hearth months
    #[serde(skip)]
    pub hours: [[f64; 12]; 3],
    /// kept animals, those that pull and the others: born, died, not cared for, run off, eaten in hunger, eaten as planned, eaten by chance, caught wild, taken by others alive, taken and eaten, months of animals, months times how well fed, months times part cared for, eaten while the home planned to have fewer than three; of those taken: unseen or in passing, to get even; lost and won by counting whole animals only
    #[serde(skip)]
    pub beasts: [[f64; 17]; 2],
    /// what was taken [in passing, openly by a band] from [one of a group that agreed to leave each other's things alone, one of the same group without such words, a neighbour, someone further off]: how often, hours lost
    /// kg of things from others that were used up without being there: has to stay near nothing
    #[serde(skip)]
    pub nothing: f64,
    /// kcal eaten, rotted, set aside for seed, given in deals by the one asked, gathered, hunted, reaped, taken from the store, given in deals as pay
    #[serde(skip)]
    pub flow: [f64; 9],
    #[serde(skip)]
    pub takes: [[[f64; 2]; 4]; 2],
    /// what became of wishes, how often and how many hours they would have taken: already there, not worth it any more,
    /// a part that others did not give, too long for what was left of the month, made
    #[serde(skip)]
    pub wishes: [[f64; 2]; 6],
    /// how talks about a thing or some work ended: nobody offered it, who offered is gone, it cannot be moved, they have it no more,
    /// they have no time, they lack the stuff for it, nothing to give in return that is worth it to both, too far to carry, agreed
    #[serde(skip)]
    pub talks: [f64; 9],
    /// kcal brought home this year and last: from each part of a wild plant, each kind of hunted animal, each sown plant, each kind of kept animal
    pub brought: Vec<[f64; 4]>,
    pub last_brought: Vec<[f64; 4]>,
}

impl Log {
    pub fn bring(&mut self, i: usize, kind: usize, kcal: f32) {
        if self.brought.len() < 48 {
            self.brought.resize(48, [0.0; 4]);
        }
        self.brought[i.min(47)][kind] += kcal as f64;
    }
    pub fn deal(&mut self, what: Good, back: Good, hours: f32) {
        let e = self.deals.entry((what, back)).or_default();
        e.0 += 1;
        e.1 += hours;
    }
}
