//! How much work things take. Shared by everyone who has to weigh one way of doing something against another:
//! the people in the world (with what they know) and the test programs (with everything known).

use crate::acts::{Act, Nature, Try};
use crate::facts::{has, Facts, F};
use crate::life::Kinds;
use crate::matter::{Kind, StuffId};
use crate::things::*;

/// Which kind of work the tool in the hand does in this act (None: no free choice of tool).
pub fn tool_work(n: &Nature, t: &Try) -> Option<Task> {
    let s = n.t.stuff_of(t.on).map(|s| n.m.get(s));
    match t.act {
        Act::Strike | Act::Hammer => Some(Task::Pound),
        Act::Cut => Some(if s.map_or(false, |s| s.p.bendy > 0.5 && s.p.stiff < 1.0) { Task::CutSoft } else { Task::Carve }),
        Act::Rub => Some(Task::Peck),
        Act::Press => Some(Task::Wheel),
        Act::Twist => Some(Task::Spin),
        Act::Cross => Some(Task::Weave),
        Act::Join => match t.joint {
            Joint::Socket | Joint::Pivot | Joint::Sewn => Some(Task::Carve),
            _ => None,
        },
        _ => None,
    }
}

/// Doing one thing often makes it quicker. `hours`: a month, for one person who has kept it up for years.
/// Each doubling of practice saves about 20%, the usual finding for hand work. 1 = someone who does it 20 hours a month,
/// which is what most measured rates come from. A beginner takes 2 to 3 times as long, a full-time worker about half.
pub fn practised(hours: f32) -> f32 {
    debug_assert!(hours >= 0.0);
    let hours = hours.max(0.0);
    ((1.0 + 1.2 * hours) / 25.0).powf(-0.32)
}

/// The same for each broad craft. Plain hard work (digging, carrying, reaping) is learned sooner, and there is less to learn.
pub fn eased(craft: usize, hours: f32) -> f32 {
    use crate::ideas::*;
    match craft {
        GATHER | ROOTS | FELL | EARTH | STONE | CARRY | GRINDING | COOK | BREAK_GROUND | TEND | REAP => practised(hours).sqrt(),
        _ => practised(hours),
    }
}

/// How food is made ready: what is done to it, hours of work per kg and kg of fuel per kg.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ready {
    pub cook: bool,
    pub grind: bool,
    pub soak: bool,
    pub hours: f32,
    pub fuel: f32,
    pub kcal: f32,
}

/// The best way to make this food ready with these tools and this knowledge. `fuel_cost`: hours per kg of fuel.
pub fn make_ready(k: &Kinds, s: StuffId, know: Facts, speed: &[f32; TASKS], fuel_cost: f32, take: f32) -> Ready {
    let f = k.food(s);
    let mut best = Ready::default();
    let mut best_rate = -1.0;
    for bits in 0..8u8 {
        let (cook, grind, soak) = (bits & 1 > 0, bits & 2 > 0, bits & 4 > 0);
        if cook && !has(know, F::FireCooks) || soak && (!f.bitter || !has(know, F::Soaking)) || grind && (!f.grind || speed[Task::Grind as usize] < 0.05) {
            continue;
        }
        let kcal = k.kcal(s, cook, grind, soak);
        let mut hours = f.free;
        let mut fuel = 0.0;
        if grind {
            hours += 1.0 / speed[Task::Grind as usize];
        }
        if cook {
            hours += 0.03;
            fuel += 0.5;
        }
        if soak {
            hours += 0.12;
        }
        let rate = kcal / (take + hours + fuel * fuel_cost);
        if rate > best_rate {
            best_rate = rate;
            best = Ready { cook, grind, soak, hours, fuel, kcal };
        }
    }
    best
}

/// Hours to bring in 1 kg of loose matter that lies `km` away.
pub fn bring(km: f32, speed: &[f32; TASKS]) -> f32 {
    km / speed[Task::Haul as usize]
}

/// Is this a fuel, and how many MJ per kg?
pub fn fuel_value(n: &Nature, d: DesignId) -> f32 {
    if !n.t.is_bulk(d) {
        return 0.0;
    }
    n.t.stuff_of(d).map_or(0.0, |s| {
        let s = n.m.get(s);
        if s.kind == Kind::Food { 0.0 } else { s.p.burn }
    })
}

/// How cold it is for a naked body doing light work: how many layers (1 = a good hide or wool coat) it lacks.
pub fn cold(warmth: f32) -> f32 {
    ((19.0 - warmth) / 11.0).clamp(0.0, 4.0)
}
