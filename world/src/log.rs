//! The record of what happened. Only written here, never read by anyone in the world.

use crate::ideas::IdeaId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Event {
    /// someone noticed a fact of nature that nobody alive at that hearth knew
    Noticed { fact: u8, who: u32, by_try: bool },
    /// someone found a new way of making something
    Found { idea: IdeaId, who: u32 },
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
    /// sowing: patches wanted, no seed, no ground, no time, patches sown, ha ripened, kg ripened, kg reaped
    pub sow: [f64; 8],
}
