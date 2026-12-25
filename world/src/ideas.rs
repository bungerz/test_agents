//! Thoughts. Every thought has one shape: "when this, then that".
//! A way of making something is one: "when I beat this stone, then I get a sharp blade".
//! Each remembers what it was made from, who had it first, when and where.

use crate::acts::{Act, Nature, Try};
use crate::luck::FastMap;
use crate::matter::Kind;
use crate::things::*;
use crate::ways::tool_work;
use serde::{Deserialize, Serialize};

pub type IdeaId = u32;
/// In a way of making: "whichever fire is hot enough", "whichever fuel does it".
pub const ANY: DesignId = u32::MAX - 1;

/// How a thought came up.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Origin {
    Tried,
    Miscopied,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Idea {
    pub way: Try,
    /// the main thing that comes of it
    pub made: DesignId,
    /// what kind of work the tool in the hand does (255: no free choice of tool)
    pub work: u8,
    pub craft: u8,
    pub special: u16,
    /// what it was made from (u32::MAX: nothing)
    pub from: [IdeaId; 2],
    pub who: u32,
    pub month: i32,
    pub sq: u16,
    pub origin: Origin,
    /// hearths that used it at the last count, and the most there ever were
    pub users: u32,
    pub peak: u32,
    /// month of the first and the last count at which someone used it
    pub first: i32,
    pub last: i32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Ideas {
    pub list: Vec<Idea>,
    #[serde(skip)]
    index: FastMap<Try, IdeaId>,
}

/// Kinds of skill: 40 broad ones, and one for each way of working, kind of stuff and form.
/// Practice in one helps little in another, so the more different things people use, the more there is to be good at.
pub const BROAD: usize = 40;
pub const CRAFTS: usize = BROAD + 15 * 8 * 12;
pub const BUILD: usize = 11;
pub const GATHER: usize = 20;
pub const ROOTS: usize = 21;
pub const HUNT: usize = 22;
pub const SNARING: usize = 23;
pub const FELL: usize = 24;
pub const EARTH: usize = 25;
pub const STONE: usize = 26;
pub const CARRY: usize = 27;
pub const GRINDING: usize = 28;
pub const COOK: usize = 29;
pub const BREAK_GROUND: usize = 30;
pub const TEND: usize = 31;
pub const REAP: usize = 32;
pub const HERDING: usize = 33;
pub const CRAFT_NAMES: [&str; BROAD] = [
    "breaking stone", "cutting hides", "cutting wood and bone", "cutting stone", "grinding and pecking stone", "forming clay", "beating metal", "casting", "twisting thread",
    "weaving", "putting together", "building", "burning charcoal", "firing clay", "smelting", "other fires", "mixing", "tanning", "", "", "gathering", "digging roots", "hunting", "fishing and snaring",
    "felling", "digging earth", "digging stone", "carrying", "grinding seeds", "cooking", "breaking ground", "sowing and weeding", "reaping", "herding", "", "", "", "", "", "",
];

pub fn craft_of(n: &Nature, t: &Try) -> usize {
    use Kind::*;
    let k = n.t.stuff_of(t.on).map(|s| n.m.get(s).kind);
    match (t.act, k) {
        (Act::Strike, _) => 0,
        (Act::Cut, Some(Living)) => if n.t.stuff_of(t.on).map_or(false, |s| n.m.get(s).p.bendy > 0.5) { 1 } else { 2 },
        (Act::Cut, _) => 3,
        (Act::Rub, _) => 4,
        (Act::Press, _) => 5,
        (Act::Hammer, _) | (Act::Dip, _) => 6,
        (Act::Pour, _) => 7,
        (Act::Twist, _) => 8,
        (Act::Cross, _) => 9,
        (Act::Join, _) | (Act::Lay, _) => 10,
        (Act::Enclose, _) => 11,
        (Act::Heat, Some(Living)) => 12,
        (Act::Heat, Some(Earth)) => 13,
        (Act::Heat, Some(Rock)) => 14,
        (Act::Heat, _) => 15,
        (Act::Mix, _) => 16,
        (Act::Soak, _) => 17,
    }
}
pub fn special_of(n: &Nature, t: &Try) -> usize {
    let k = n.t.stuff_of(t.on).map_or(7, |s| (n.m.get(s).kind as usize).min(6));
    let f = match t.act {
        Act::Join => t.joint as usize,
        Act::Enclose | Act::Lay => (t.size as usize / 2).min(11),
        Act::Heat | Act::Mix | Act::Soak => n.t.stuff_of(t.on).map_or(0, |s| s as usize % 12),
        _ => t.form as usize,
    };
    BROAD + ((t.act as usize) * 8 + k) * 12 + f
}

/// Two ways are the same if they do the same with the same kinds of things.
fn same_way(n: &Nature, t: &Try) -> Try {
    let k = |d: DesignId| if d < ANY { n.t.kin(d) } else { d };
    Try { on: k(t.on), also: k(t.also), with: k(t.with), fuel: k(t.fuel), ..*t }
}

impl Ideas {
    pub fn get(&self, i: IdeaId) -> &Idea {
        &self.list[i as usize]
    }
    pub fn reindex(&mut self, n: &Nature) {
        self.index.clear();
        for (i, x) in self.list.iter().enumerate() {
            self.index.entry(same_way(n, &x.way)).or_insert(i as u32);
        }
    }
    pub fn find(&self, n: &Nature, t: &Try) -> Option<IdeaId> {
        self.index.get(&same_way(n, t)).copied()
    }
    /// Files a way of making. If someone had it before, it keeps the first one who did.
    #[allow(clippy::too_many_arguments)]
    pub fn add(&mut self, n: &Nature, way: Try, made: DesignId, from: [IdeaId; 2], who: u32, month: i32, sq: u16, origin: Origin) -> IdeaId {
        if let Some(i) = self.find(n, &way) {
            return i;
        }
        let i = self.list.len() as IdeaId;
        let work = tool_work(n, &way).map_or(255, |w| w as u8);
        self.list.push(Idea { way, made, work, craft: craft_of(n, &way) as u8, special: special_of(n, &way) as u16, from, who, month, sq, origin, users: 0, peak: 0, first: -1, last: -1 });
        self.index.insert(same_way(n, &way), i);
        i
    }
    /// The thought as a sentence.
    pub fn say(&self, n: &Nature, i: IdeaId) -> String {
        let x = self.get(i);
        let t = &x.way;
        let act = match t.act {
            Act::Strike => "strike", Act::Cut => "cut", Act::Rub => "rub", Act::Press => "press", Act::Hammer => "beat", Act::Pour => "melt and pour", Act::Twist => "twist",
            Act::Cross => "weave", Act::Join => "join", Act::Lay => "lay together many of", Act::Enclose => "close in a room with", Act::Heat => "put in the fire", Act::Mix => "mix", Act::Soak => "soak", Act::Dip => "heat and dip in water",
        };
        let also = if t.also == NONE || t.also == ANY { String::new() } else { format!(" and {}", n.name(t.also)) };
        format!("when I {act} {}{also}, then I get {}", n.name(t.on), n.name(x.made))
    }
}
