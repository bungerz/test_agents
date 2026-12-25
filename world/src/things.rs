//! Things people make, and what each thing can do.
//!
//! There is no list of tools. A thing is a piece of stuff with a form and a size, or things put together.
//! What it can do is worked out from its stuff, its form, its weight and how its parts are joined.
//! The same sums serve for imagining a thing that does not exist yet, but then only with the
//! facts of nature that the person has grasped (`know`).

use crate::facts::{has, Facts, ALL_FACTS, F};
use crate::matter::{Kind, Matter, Props, StuffId};
use serde::{Deserialize, Serialize};
use crate::luck::{stir, FastMap};

pub type DesignId = u32;
pub const NONE: DesignId = u32::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Form {
    /// Loose matter, counted in kg: wood, grain, clay, ore, meat.
    Bulk,
    Lump,
    Flake,
    Rod,
    Sheet,
    /// size 0 is fine thread
    Cord,
    Cloth,
    /// cords knotted with open holes
    Net,
    Vessel,
    Disc,
    Block,
    Tube,
}
pub const MAKEABLE: [Form; 11] = [Form::Lump, Form::Flake, Form::Rod, Form::Sheet, Form::Cord, Form::Cloth, Form::Net, Form::Vessel, Form::Disc, Form::Block, Form::Tube];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Joint {
    Tied,
    Socket,
    Glued,
    Sewn,
    Pivot,
}
pub const JOINTS: [Joint; 5] = [Joint::Tied, Joint::Socket, Joint::Glued, Joint::Sewn, Joint::Pivot];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Shape {
    /// `sharp` 0 to 10. `worked`: 0 as it came, 1 hammered cold, 2 dipped hot in water.
    /// `fine` 0 to 9: how exact its form is. Hand and eye reach 2; a guided machine goes one step beyond its own parts.
    Piece { stuff: StuffId, form: Form, size: u8, sharp: u8, worked: u8, fine: u8 },
    /// A block with the print of another form in it.
    Hollow { stuff: StuffId, of: Form, size: u8 },
    Joined { a: DesignId, b: DesignId, joint: Joint },
    /// 2^n of the same, side by side.
    Many { of: DesignId, n: u8 },
    /// A closed room: a skin, held up by a frame if the skin cannot stand by itself.
    Shell { skin: DesignId, frame: DesignId, size: u8 },
}

/// kg of one piece of this size step.
#[inline]
pub fn size_kg(size: u8) -> f32 {
    0.01 * 4f32.powi(size as i32)
}
/// The size step nearest to a weight.
pub fn size_for(kg: f32) -> u8 {
    ((kg.max(0.005) / 0.01).log(4.0).round().max(0.0) as u8).min(14)
}
/// Inside space in m3 of a room of this size step.
#[inline]
pub fn room_m3(size: u8) -> f32 {
    0.01 * 4f32.powi(size as i32)
}

/// What a thing can do. Units in the names of the comments; the rest run from 0 to 1.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Can {
    pub kg: f32,
    /// m
    pub long: f32,
    /// m, width of the blade or thickness
    pub wide: f32,
    pub edge: f32,
    pub edge_hard: f32,
    pub edge_tough: f32,
    pub point: f32,
    /// J per swing
    pub blow: f32,
    /// m
    pub reach: f32,
    /// J
    pub spring: f32,
    /// N, for cords
    pub bind: f32,
    /// litres it holds dry, and wet
    pub dry: f32,
    pub wet: f32,
    /// K it stands in a fire
    pub heat_ok: f32,
    /// m2 of body it covers times how well it keeps warmth in
    pub warm: f32,
    /// m2 kept free from rain
    pub cover: f32,
    /// how well it closes a space, and the space in m3
    pub closed: f32,
    pub room: f32,
    /// m3 of air per second
    pub puff: f32,
    /// kg it carries on water beyond its own weight
    pub float: f32,
    pub roll: f32,
    /// how true a circle it is: 1 a disc, 0.3 a lump as it came
    pub round: f32,
    /// there is a part that turns; what is fixed on the turning part follows
    pub turn: f32,
    pub turn_kg: f32,
    pub catch: f32,
    pub beam: f32,
    pub mill: f32,
    pub hammer: f32,
    pub saw: f32,
    pub lift: f32,
    /// m2 of sheet, for sails and boards
    pub flat: f32,
    pub bendy: f32,
    /// how well it rubs, and the area in m2
    pub rough: f32,
    pub rough_area: f32,
    pub net: f32,
    pub pipe: f32,
    /// MJ if burnt
    pub fuel: f32,
    pub shine: f32,
    pub clear: f32,
    /// months it lasts lying about, and hours of hard use
    pub rots: f32,
    pub life: f32,
    /// how well its weakest part stands knocks
    pub frail: f32,
    /// how well the parts hold together
    pub holds: f32,
    /// how well it lies in the hand: 1 = good, 0 = cannot be wielded
    pub handy: f32,
    /// MPa, for rods: a weak handle breaks
    pub strong: f32,
    /// how many long stiff rods are in it
    pub rods: f32,
    /// how exact its stiff parts are, 0 to 9, taken together, and how many there are
    pub fine: f32,
    pub parts: f32,
    /// 1 = nothing but a stick, so it can serve as a handle, an axle or a bow
    pub stick: f32,
    /// litres that a close-fitting part sweeps when it slides in a pipe, and how little slips past it
    pub bore: f32,
    pub seal: f32,
    /// W of steam it gives over a fire when closed, and the pressure in bar it stands
    pub boil: f32,
    pub press: f32,
    /// W of push that its steam gives to other parts, and the kg of wood an hour that takes
    pub steam: f32,
    pub eats: f32,
}

/// Kinds of work. The number a thing gets for one is how much of it a person does in an hour with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Task {
    /// cutting soft stuff: reaping, butchering, hides (1 = a good flint flake in the hand)
    CutSoft,
    /// kg of wood
    Chop,
    /// kg of wood, bone or horn removed
    Carve,
    /// kg of hard stone removed
    Peck,
    /// m3 of soft ground
    Dig,
    /// kg of rock
    Mine,
    /// kg of dry seeds
    Grind,
    /// 1 = a good hammer in the hand
    Pound,
    /// m of thread
    Spin,
    /// m2 of cloth
    Weave,
    /// kg carried over 1 km
    Haul,
    /// kg carried over 1 km of water
    Float,
    /// chance of bringing down what is near, 1 = good spear
    Near,
    /// the same from afar, 1 = good bow
    Far,
    /// catching small quick things: fish, birds, hares (1 = good net)
    Snare,
    /// m3 of air per second
    Air,
    /// m3 of water lifted 1 m
    Water,
    /// 1 = a heavy turning disc for shaping clay
    Wheel,
}
pub const TASKS: usize = 18;
pub const ALL_TASKS: [Task; TASKS] = [
    Task::CutSoft, Task::Chop, Task::Carve, Task::Peck, Task::Dig, Task::Mine, Task::Grind, Task::Pound, Task::Spin,
    Task::Weave, Task::Haul, Task::Float, Task::Near, Task::Far, Task::Snare, Task::Air, Task::Water, Task::Wheel,
];
/// With bare hands.
pub const HANDS: [f32; TASKS] = [0.15, 4.0, 0.0, 0.0, 0.03, 0.0, 0.0, 0.05, 25.0, 0.03, 16.0, 0.0, 0.03, 0.02, 0.05, 0.02, 0.05, 0.0];

/// What else gives power besides the person's own hands.
#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Power {
    /// W per m2 of paddle in the water here, and of sail in the wind here
    pub water: f32,
    pub wind: f32,
    /// number of strong beasts at hand
    pub beasts: f32,
    /// hours of work it takes here to bring in fuel that burns like 1 kg of dry wood (0 = there is no fire)
    pub fire: f32,
}

const WATER_STEPS: [f32; 4] = [0.0, 120.0, 400.0, 1200.0];
const WIND_STEPS: [f32; 4] = [0.0, 8.0, 18.0, 35.0];
const FIRE_STEPS: [f32; 8] = [0.0, 0.01, 0.025, 0.06, 0.15, 0.4, 1.0, 3.0];
impl Power {
    /// The powers of a place, rounded down to a few steps so that sums can be remembered.
    pub fn code(&self) -> u8 {
        let step = |v: f32, s: &[f32; 4]| s.iter().rposition(|x| v >= *x).unwrap_or(0) as u8;
        let fire = if self.fire <= 0.0 { 0 } else { FIRE_STEPS.iter().skip(1).position(|x| self.fire <= x * 1.6).map_or(0, |i| i as u8 + 1) };
        step(self.water, &WATER_STEPS) | step(self.wind, &WIND_STEPS) << 2 | (self.beasts >= 1.0) as u8 * 16 | fire << 5
    }
    pub fn from_code(c: u8) -> Power {
        Power { water: WATER_STEPS[(c & 3) as usize], wind: WIND_STEPS[(c >> 2 & 3) as usize], beasts: if c & 16 > 0 { 2.0 } else { 0.0 }, fire: FIRE_STEPS[(c >> 5) as usize] }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Design {
    pub shape: Shape,
    pub can: Can,
    /// how fast each kind of work goes with it, by hand
    pub speed: [f32; TASKS],
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Things {
    pub list: Vec<Design>,
    #[serde(skip)]
    index: FastMap<Shape, DesignId>,
    /// For each design the first one of the same kind: made in the same way of the same stuffs, only more or less exact,
    /// or of a metal that came a little different out of the fire. Whoever can use the one can use the other.
    #[serde(skip)]
    kin: Vec<DesignId>,
    #[serde(skip)]
    kins: FastMap<u64, DesignId>,
    /// For each design the first one that looks the same to the eye: of the same stuffs in the same forms, whatever the size.
    #[serde(skip)]
    look: Vec<DesignId>,
    #[serde(skip)]
    looks: FastMap<u64, DesignId>,
    /// How much of each want one of them fills (see `plan::good_for`).
    #[serde(skip)]
    good: Vec<[f32; crate::plan::WANTS]>,
    /// Months a thing lasts in daily use before it breaks, tears or rots.
    #[serde(skip)]
    month: Vec<f32>,
    /// For which kinds of work it is better than bare hands: one bit for each.
    #[serde(skip)]
    helps: Vec<u32>,
}
/// For which kinds of work these speeds are better than bare hands.
#[inline]
pub fn helps(speed: &[f32; TASKS]) -> u32 {
    (0..TASKS).filter(|&t| speed[t] > HANDS[t] * 1.02).fold(0, |a, t| a | 1 << t)
}
/// One after the other, the bits that are set.
#[inline]
pub fn bits(mut x: u32) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || if x == 0 { None } else { let i = x.trailing_zeros(); x &= x - 1; Some(i as usize) })
}

const SOIL: f32 = 60.0; // MPa, how hard firm soil is to a blade

fn warmth(p: &Props) -> f32 {
    // Still air in fibres keeps warmth in: fur 0.05 W/m/K and thick, wool 0.035, bare leather 0.08 and thin.
    // Only what drapes over arms and legs lets no wind in: a sheet of bark (0.6) gapes and cracks where one moves.
    let drapes = ((p.bendy - 0.5) / 0.4).clamp(0.0, 1.0);
    (0.05 / p.conduct.max(0.03)).powi(2).min(1.6) * drapes
}

impl Things {
    pub fn new() -> Self {
        Self::default()
    }
    /// The lookup table is not saved. Call this after loading.
    pub fn reindex(&mut self, m: &Matter) {
        self.index = self.list.iter().enumerate().map(|(i, d)| (d.shape, i as DesignId)).collect();
        self.kin.clear();
        self.kins.clear();
        self.look.clear();
        self.looks.clear();
        for i in 0..self.list.len() {
            self.file(m, self.list[i].shape, i as DesignId);
        }
        self.good = self.list.iter().map(|d| Self::all_good(&d.can)).collect();
        self.helps = self.list.iter().map(|d| helps(&d.speed)).collect();
        self.month = self.list.iter().map(|d| Self::holds_out(&d.can)).collect();
    }
    fn all_good(c: &Can) -> [f32; crate::plan::WANTS] {
        std::array::from_fn(|g| crate::plan::good_for(c, g, ALL_FACTS))
    }
    /// How much of each want one of these fills, for those who know all that is to know.
    #[inline]
    pub fn good(&self, d: DesignId) -> &[f32; crate::plan::WANTS] {
        &self.good[d as usize]
    }
    fn file(&mut self, m: &Matter, shape: Shape, id: DesignId) {
        let k = self.kind_key(m, shape);
        self.kin.push(*self.kins.entry(k).or_insert(id));
        let k = self.look_key(m, shape);
        self.look.push(*self.looks.entry(k).or_insert(id));
    }
    /// Which stuffs people take for the same: a metal that came a little different out of the fire is still that metal.
    fn stuff_key(m: &Matter, s: StuffId) -> u64 {
        let x = m.get(s);
        if x.kind == Kind::Living { s as u64 } else { x.name.split(" #").next().unwrap().bytes().fold(x.kind as u64 + 1000, |a, b| stir(a ^ (b as u64) << 8)) }
    }
    fn look_key(&self, m: &Matter, s: Shape) -> u64 {
        let look = |d: DesignId| if d == NONE { u64::MAX } else { self.look[d as usize] as u64 };
        let all: [u64; 3] = match s {
            Shape::Piece { stuff: x, form, .. } => [1, Self::stuff_key(m, x), form as u64],
            Shape::Hollow { stuff: x, of, .. } => [2, Self::stuff_key(m, x), of as u64],
            Shape::Joined { a, b, .. } => [3, look(a).min(look(b)), look(a).max(look(b))],
            Shape::Many { of, .. } => return stir(look(of) ^ 91),
            Shape::Shell { skin, .. } => [5, look(skin), 0],
        };
        all.iter().fold(78, |a, b| stir(a ^ b).wrapping_add(*b))
    }
    /// The first thing anyone made that looks the same.
    #[inline]
    pub fn look(&self, d: DesignId) -> DesignId {
        self.look.get(d as usize).copied().unwrap_or(d)
    }
    fn kind_key(&self, m: &Matter, s: Shape) -> u64 {
        let stuff = |s: StuffId| Self::stuff_key(m, s);
        let kin = |d: DesignId| if d == NONE { u64::MAX } else { self.kin[d as usize] as u64 };
        let all: [u64; 5] = match s {
            Shape::Piece { stuff: x, form, size, sharp, worked, .. } => [1, stuff(x), form as u64, size as u64, (sharp as u64) << 8 | worked as u64],
            Shape::Hollow { stuff: x, of, size } => [2, stuff(x), of as u64, size as u64, 0],
            Shape::Joined { a, b, joint } => [3, kin(a), kin(b), joint as u64, 0],
            Shape::Many { of, n } => [4, kin(of), n as u64, 0, 0],
            Shape::Shell { skin, frame, size } => [5, kin(skin), kin(frame), size as u64, 0],
        };
        all.iter().fold(77, |a, b| stir(a ^ b).wrapping_add(*b))
    }
    /// The first thing of the same kind that anyone made.
    #[inline]
    pub fn kin(&self, d: DesignId) -> DesignId {
        self.kin.get(d as usize).copied().unwrap_or(d)
    }
    #[inline]
    pub fn get(&self, id: DesignId) -> &Design {
        &self.list[id as usize]
    }
    /// Forgets the designs added after there were `count` of them.
    pub fn undo(&mut self, m: &Matter, count: usize) {
        while self.list.len() > count {
            let shape = self.list[self.list.len() - 1].shape;
            let (k, l) = (self.kind_key(m, shape), self.look_key(m, shape));
            self.list.pop();
            self.good.pop();
            self.month.pop();
            self.helps.pop();
            self.index.remove(&shape);
            if self.kin.pop() == Some(self.list.len() as DesignId) {
                self.kins.remove(&k);
            }
            if self.look.pop() == Some(self.list.len() as DesignId) {
                self.looks.remove(&l);
            }
        }
    }
    pub fn find(&self, s: &Shape) -> Option<DesignId> {
        self.index.get(s).copied()
    }
    pub fn add(&mut self, m: &Matter, shape: Shape) -> DesignId {
        if let Some(&id) = self.index.get(&shape) {
            return id;
        }
        let can = self.can(m, shape, ALL_FACTS);
        let speed = speeds(&can, ALL_FACTS, &Power::default(), false);
        let id = self.list.len() as DesignId;
        self.file(m, shape, id);
        self.good.push(Self::all_good(&can));
        self.helps.push(helps(&speed));
        self.month.push(Self::holds_out(&can));
        self.list.push(Design { shape, can, speed });
        self.index.insert(shape, id);
        id
    }
    pub fn bulk(&mut self, m: &Matter, stuff: StuffId) -> DesignId {
        self.add(m, Shape::Piece { stuff, form: Form::Bulk, size: 0, sharp: 0, worked: 0, fine: 0 })
    }
    /// The one stuff a simple piece is made of.
    pub fn stuff_of(&self, id: DesignId) -> Option<StuffId> {
        match self.get(id).shape {
            Shape::Piece { stuff, .. } | Shape::Hollow { stuff, .. } => Some(stuff),
            Shape::Many { of, .. } => self.stuff_of(of),
            _ => None,
        }
    }
    pub fn is_bulk(&self, id: DesignId) -> bool {
        matches!(self.get(id).shape, Shape::Piece { form: Form::Bulk, .. })
    }

    /// A plain description, for people reading the record.
    pub fn name(&self, m: &Matter, id: DesignId) -> String {
        if id == NONE {
            return "bare hands".into();
        }
        const SIZE: [&str; 13] = ["tiny", "very small", "small", "", "big", "heavy", "very heavy", "huge", "huge", "giant", "giant", "giant", "giant"];
        let sized = |s: u8, t: String| if SIZE[s.min(12) as usize].is_empty() { t } else { format!("{} {t}", SIZE[s.min(12) as usize]) };
        match self.get(id).shape {
            Shape::Piece { stuff, form, size, sharp, worked, fine } => {
                let n = &if fine >= 3 { format!("{} {}", ["exact", "very exact", "finely exact", "finest"][((fine - 3) / 2).min(3) as usize], m.get(stuff).name) } else { m.get(stuff).name.clone() };
                let w = match worked { 1 => "hammered ", 2 => "quenched ", _ => "" };
                let s = if sharp >= 4 { match form { Form::Rod => "pointed ", _ => "sharp " } } else { "" };
                match form {
                    Form::Bulk => n.clone(),
                    Form::Lump => sized(size, format!("{w}lump of {n}")),
                    Form::Flake => sized(size, format!("{s}{w}{n} blade")),
                    Form::Rod => sized(size, format!("{s}{w}{n} rod")),
                    Form::Sheet => sized(size, format!("{s}{w}sheet of {n}")),
                    Form::Cord if size == 0 => format!("{n} thread"),
                    Form::Cord => sized(size, format!("{n} cord")),
                    Form::Net => sized(size, format!("{n} net")),
                    Form::Cloth => sized(size, format!("woven {n}")),
                    Form::Vessel => sized(size, format!("{w}{n} vessel")),
                    Form::Disc => sized(size, format!("{s}{w}{n} disc")),
                    Form::Block => sized(size, format!("{n} block")),
                    Form::Tube => sized(size, format!("{n} tube")),
                }
            }
            Shape::Hollow { stuff, of, size } => format!("{} with the print of a {}", m.get(stuff).name, sized(size, format!("{of:?}").to_lowercase())),
            Shape::Joined { a, b, joint } => {
                let how = match joint { Joint::Tied => "tied to", Joint::Socket => "set in", Joint::Glued => "glued to", Joint::Sewn => "sewn to", Joint::Pivot => "turning on" };
                format!("({} {how} {})", self.name(m, a), self.name(m, b))
            }
            Shape::Many { of, n } => format!("{} x {}", 1u32 << n, self.name(m, of)),
            Shape::Shell { skin, frame, size } => {
                let r = room_m3(size);
                let r = if r < 1.0 { format!("{:.0} litre", r * 1000.0) } else { format!("{r:.0} m3") };
                if frame == NONE { format!("{r} room of {}", self.name(m, skin)) } else { format!("{r} room of {} on {}", self.name(m, skin), self.name(m, frame)) }
            }
        }
    }

    #[inline]
    pub fn helps(&self, d: DesignId) -> u32 {
        self.helps[d as usize]
    }
    /// Months a thing lasts in daily use before it breaks, tears or rots.
    #[inline]
    pub fn months(&self, id: DesignId) -> f32 {
        self.month[id as usize]
    }
    fn holds_out(c: &Can) -> f32 {
        let tough = c.frail.max(0.3);
        if c.room > 1.0 { c.rots.min(1200.0) } else if c.bendy > 0.5 { c.rots.min(10.0 + 0.5 * c.frail.min(28.0)) } else { (20.0 * tough.powf(0.6)).min(c.rots).min(300.0) }
    }

    /// How many of `skin` (and of `frame`) a room of this size takes.
    pub fn shell_needs(&self, m: &Matter, skin: DesignId, frame: DesignId, size: u8) -> (f32, f32) {
        let area = 5.0 * room_m3(size).powf(2.0 / 3.0);
        let c = &self.get(skin).can;
        let thick = |p: &Props| if p.loose > 0.5 || p.wetsoft > 0.5 { 0.10 } else { 0.08 };
        let n = match self.get(skin).shape {
            Shape::Piece { stuff, form: Form::Bulk, .. } => {
                let p = &m.get(stuff).p;
                // earth walls: solid. Grass, reeds, branches: a loose thick layer.
                area * thick(p) * p.dens.min(2000.0) * if m.get(stuff).kind == Kind::Living { 0.6 } else { 1.0 }
            }
            Shape::Piece { stuff, form: Form::Block, .. } => area * 0.2 * m.get(stuff).p.dens / c.kg,
            _ => area / c.flat.max(c.cover).max(0.01),
        };
        let f = if frame == NONE { 0.0 } else { (1.6 * area / self.get(frame).can.long.max(0.2)).max(3.0) };
        (n.max(1.0), f)
    }

    /// Can this skin stand without a frame?
    pub fn stands(&self, m: &Matter, skin: DesignId) -> bool {
        match self.get(skin).shape {
            Shape::Piece { stuff, form, .. } => {
                let s = m.get(stuff);
                form == Form::Block || (form == Form::Bulk && s.p.wetsoft > 0.5)
            }
            _ => false,
        }
    }

    /// Works out what a thing can do, using only the facts in `know`.
    pub fn can(&self, m: &Matter, shape: Shape, know: Facts) -> Can {
        match shape {
            Shape::Piece { stuff, form, size, sharp, worked, fine } => {
                let mut c = piece(m, stuff, form, size, sharp, worked, know);
                c.fine = fine as f32;
                c.parts = if c.bendy > 0.5 || c.bind > 0.0 { 0.0 } else { 1.0 };
                c
            }
            Shape::Hollow { stuff, of: _, size } => {
                let s = m.get(stuff);
                let kg = size_kg(size) * 3.0;
                let l = size_kg(size) / 8.0;
                Can { kg, dry: l, wet: if s.p.wetsoft < 0.5 { l } else { 0.0 }, heat_ok: stands_heat(m, stuff), rots: s.p.rots, life: 40.0, holds: 1.0, ..Default::default() }
            }
            Shape::Many { of, n } => many_of(&self.get(of).can, n),
            Shape::Shell { skin, frame, size } => self.shell(m, skin, frame, size, know),
            Shape::Joined { a, b, joint } => joined(&self.get(a).can, &self.get(b).can, joint, know),
        }
    }

    pub fn shell(&self, m: &Matter, skin: DesignId, frame: DesignId, size: u8, know: Facts) -> Can {
        let room = room_m3(size);
        let (n, f) = self.shell_needs(m, skin, frame, size);
        let s = self.get(skin).can;
        let stuff = self.stuff_of(skin);
        let p = stuff.map(|x| m.get(x).p).unwrap_or_default();
        let fr = if frame == NONE { Can::default() } else { self.get(frame).can };
        let floor = room.powf(2.0 / 3.0) * 1.2;
        let is_earth = stuff.map_or(false, |x| matches!(m.get(x).kind, Kind::Earth | Kind::Rock | Kind::Fired));
        let gaps = match self.get(skin).shape {
            Shape::Piece { form: Form::Bulk, .. } if is_earth => 0.12,
            Shape::Piece { form: Form::Block, .. } => 0.2,
            Shape::Piece { form: Form::Bulk, .. } => 0.45,
            _ => 0.35,
        };
        let mut c = Can { kg: n * s.kg + f * fr.kg, long: room.cbrt(), holds: 0.9, ..Default::default() };
        c.room = room;
        c.dry = room * 600.0;
        c.closed = if has(know, F::ClosedHotter) || has(know, F::CoverDry) { 1.0 - gaps } else { 0.0 };
        c.cover = if has(know, F::CoverDry) { floor * if p.tight > 0.5 || is_earth || p.fibre < 0.5 { 1.0 } else { 0.7 } } else { 0.0 };
        c.warm = if has(know, F::FurWarms) || has(know, F::CoverDry) { floor * (1.0 - gaps) } else { 0.0 };
        c.heat_ok = if is_earth { stuff.map_or(0.0, |x| stands_heat(m, x)) } else { 330.0 };
        c.rots = if frame == NONE { p.rots.min(1500.0) } else { p.rots.min(fr.rots * 1.5).min(1500.0) } * if is_earth && p.wetsoft > 0.5 { 0.08 } else { 1.0 };
        c.life = 1e6;
        // A tight skin on a frame keeps water out: it floats.
        if has(know, F::Floating) && s.bendy > 0.5 || s.flat > 0.0 {
            if p.tight > 0.6 && !is_earth {
                c.float = (room * 1000.0 * 0.6 - c.kg).max(0.0);
            }
        }
        c.shine = p.shine;
        c
    }
}

/// 2^n of the same, side by side.
pub fn many_of(one: &Can, n: u8) -> Can {
    let k = (1u32 << n) as f32;
    let mut c = *one;
    c.kg *= k;
    c.cover *= k;
    c.flat *= k;
    c.warm *= k;
    c.dry *= k;
    c.wet *= k;
    c.fuel *= k;
    c.bind *= k;
    c.rods *= k;
    c.handy = c.handy / k.sqrt() / (1.0 + (c.kg / 12.0).powi(2));
    c.net *= k;
    c.float *= k;
    c.boil *= k;
    c.bore *= k;
    c.steam *= k;
    c.eats *= k;
    // Stones side by side do not make one bigger rubbing face.
    c.spring = 0.0;
    c.blow = 0.0;
    c.stick = 0.0;
    c
}

/// K a stuff stands in a fire before it burns, cracks or runs.
pub fn stands_heat(m: &Matter, id: StuffId) -> f32 {
    let s = m.get(id);
    match s.kind {
        Kind::Fired => (s.fired + 250.0).min(1750.0),
        Kind::Earth if s.p.wetsoft > 0.3 => 1650.0,
        Kind::Rock => 1300.0,
        Kind::Metal => 0.85 * s.p.melts,
        Kind::Glass => 800.0,
        _ => 0.0,
    }
}

fn piece(m: &Matter, stuff: StuffId, form: Form, size: u8, sharp: u8, worked: u8, know: Facts) -> Can {
    let s = m.get(stuff);
    let p = if worked > 0 && has(know, if worked == 2 { F::Quench } else { F::HammerHard }) { m.worked(stuff, worked == 2) } else { s.p };
    let kg = if form == Form::Bulk { 1.0 } else { size_kg(size) };
    let vol = kg / p.dens.max(1.0);
    let sharp = sharp as f32 / 10.0;
    let mut c = Can { kg, rots: p.rots, holds: 1.0, handy: 1.0 / (1.0 + (kg / 12.0).powi(2)), strong: p.strong, shine: p.shine, fuel: p.burn * kg, ..Default::default() };
    c.edge_hard = p.hard;
    c.edge_tough = if has(know, F::Tough) { p.tough } else { 10.0 };
    c.frail = c.edge_tough;
    let swing = |kg: f32| if has(know, F::Heavy) { let v = 7.0 / (1.0 + kg / 3.0); 0.5 * kg.min(40.0) * v * v } else { 5.0 };
    let quality = if has(know, F::Sharp) { sharp } else { sharp.min(0.3) };
    let raw_clay = p.wetsoft > 0.5 && p.sets < 0.3;
    match form {
        Form::Bulk => {
            c.life = 0.0;
            c.rough = p.rough;
            return c;
        }
        Form::Lump => {
            c.wide = 1.24 * vol.cbrt();
            c.long = c.wide;
            c.blow = swing(kg);
            c.rough = p.rough;
            c.rough_area = c.wide * c.wide * 0.6;
            c.round = 0.3;
        }
        Form::Flake => {
            c.long = (vol / 0.06).cbrt();
            c.wide = c.long * 0.6;
            c.edge = quality;
            c.point = quality * 0.85;
            c.blow = swing(kg) * 0.7;
        }
        Form::Rod => {
            c.long = (vol * 2037.0).cbrt();
            c.wide = c.long / 40.0;
            c.point = if has(know, F::Sharp) { sharp } else { sharp.min(0.3) };
            c.reach = c.long.min(4.0);
            c.blow = swing(kg.min(3.0)) * 0.8;
            c.rods = if c.long > 0.7 && p.stiff > 1.0 && p.strong > 15.0 { 1.0 } else { 0.0 };
            c.stick = if c.long > 0.25 && p.stiff > 1.0 { 1.0 } else { 0.0 };
        }
        Form::Sheet => {
            if p.bendy > 0.5 {
                c.flat = kg / (p.dens * 0.0018);
                c.bendy = 1.0;
                c.warm = if has(know, F::FurWarms) { c.flat * warmth(&p) } else { 0.0 };
            } else {
                let t = 0.02 * (kg / 5.0).cbrt() * if s.kind == Kind::Metal { 0.12 } else { 1.0 };
                c.flat = vol / t;
                c.edge = quality * 0.8;
            }
            c.long = c.flat.sqrt() * 1.4;
            c.wide = c.flat.sqrt() * 0.7;
            c.cover = if has(know, F::CoverDry) { c.flat * p.tight } else { 0.0 };
        }
        Form::Cord => {
            // Fine thread is a third of a millimetre thick, cords get thicker with their weight.
            let d = if size == 0 { 0.0003 } else { (vol / 3927.0).cbrt() };
            c.long = vol / (0.785 * d * d);
            c.wide = d;
            // Pa x m2 = N
            let twist = if has(know, F::Twisting) { 0.35 } else { 0.05 };
            c.bind = p.strong * 1e6 * 0.785 * d * d * if s.kind == Kind::Metal { 1.0 } else { twist * p.fibre.max(p.bendy * 0.3) };
        }
        Form::Cloth => {
            let per_m2 = if p.fibre > 0.6 { 0.35 } else { 5.0 };
            c.flat = if has(know, F::Crossing) { kg / per_m2 } else { 0.0 };
            c.bendy = p.bendy;
            // One layer of cloth is thin. (Allen's yearly baskets hold 3 to 5 m of linen a head, Munro 2008 counts 12 m2 for a man.)
            c.warm = if has(know, F::FurWarms) && p.fibre > 0.5 { 0.4 * c.flat * warmth(&p) } else { 0.0 };
            c.cover = if has(know, F::CoverDry) { c.flat * if p.fibre > 0.6 { 0.35 } else { 0.6 } } else { 0.0 };
            c.long = c.flat.sqrt();
            c.wide = c.long;
        }
        Form::Net => {
            // About 80 g of cord for one m2 of net.
            c.net = if has(know, F::Crossing) { kg / 0.08 } else { 0.0 };
            c.bendy = 1.0;
            c.long = c.net.sqrt();
            c.dry = if has(know, F::Hollow) { kg * 30.0 } else { 0.0 };
        }
        Form::Vessel => {
            c.round = 0.8;
            // Wall thickness as a share of the width: thin for metal and woven stuff, thick for clay and wood.
            let thin = match s.kind {
                Kind::Metal => 0.012,
                Kind::Fired | Kind::Earth => 0.05,
                Kind::Rock => 0.12,
                Kind::Glass => 0.03,
                _ if p.bendy > 0.5 => 0.008,
                _ if p.fibre > 0.3 => 0.03,
                _ => 0.07,
            };
            let d = (vol / (3.0 * thin)).cbrt();
            let litres = 0.45 * d * d * d * 1000.0;
            c.long = d;
            c.wide = d;
            c.dry = if has(know, F::Hollow) { litres } else { 0.0 };
            c.wet = if has(know, F::Tight) && p.tight > 0.55 && !raw_clay { litres } else { 0.0 };
            c.heat_ok = stands_heat(m, stuff);
            c.closed = 0.3;
            c.room = litres / 1000.0;
            c.bendy = p.bendy;
            if has(know, F::Floating) && c.wet > 0.0 {
                c.float = (litres * 0.6 - kg).max(0.0);
            }
            if c.wet > 1.0 && c.heat_ok > 650.0 {
                // The wall of a round vessel tears at 2 x strength x thickness / width. Eight times weaker counts as safe,
                // and what is brittle bursts much sooner. A good fire gives about 13 kW to each m2 of wetted wall.
                c.press = 20.0 * p.strong * thin / 8.0 * if p.tough < 4.0 { 0.15 } else { 1.0 };
                c.boil = 13_000.0 * 1.9 * d * d;
            }
        }
        Form::Disc => {
            let d = (vol / 0.0785).cbrt();
            c.long = d;
            c.wide = d;
            c.round = 1.0;
            c.edge = quality;
            c.rough = p.rough;
            c.rough_area = 0.785 * d * d;
            c.blow = swing(kg) * 0.5;
        }
        Form::Block => {
            c.long = vol.cbrt() * 1.5;
            c.wide = vol.cbrt();
            c.rough = p.rough;
            c.rough_area = c.wide * c.long;
            c.blow = swing(kg);
        }
        Form::Tube => {
            c.long = (vol * 600.0).cbrt();
            c.wide = c.long / 12.0;
            c.pipe = c.wide;
            c.heat_ok = stands_heat(m, stuff);
        }
    }
    if raw_clay {
        // Unbaked: it softens in the rain and breaks at a knock.
        c.rots = 2.0;
        c.blow = 0.0;
        c.edge = 0.0;
        c.point = 0.0;
    }
    let edged = c.edge > 0.0 || c.point > 0.0;
    let t = p.tough;
    let last = if has(know, F::Tough) { (t / (t + 15.0)).powf(1.5) } else { 0.1 };
    let h = (p.hard / 1000.0).max(0.4);
    c.life = 80.0 * last * h * (1.0 + kg / 0.1).sqrt() * if edged { 1.0 } else { 6.0 };
    c
}

/// Two things put together keep what each could do. Some pairs can do something neither could.
fn joined(a: &Can, b: &Can, joint: Joint, know: Facts) -> Can {
    // Where two stiff parts meet, the less exact one decides how well they fit. Soft parts always fit.
    let exact = |x: &Can| if x.parts == 0.0 { 9.0 } else { x.fine };
    let fine = exact(a).min(exact(b)).min(9.0);
    let parts = a.parts + b.parts;
    let hold = match joint {
        Joint::Tied => 0.6,
        Joint::Socket => 0.8 + 0.02 * fine,
        Joint::Glued => 0.5,
        Joint::Sewn => 0.75,
        Joint::Pivot => 0.8 + 0.02 * fine,
    } * a.holds.min(b.holds);
    let mut c = Can { kg: a.kg + b.kg, holds: hold, parts, fine: if parts > 0.0 { (a.fine * a.parts + b.fine * b.parts) / parts } else { 0.0 }, ..Default::default() };
    macro_rules! best { ($($f:ident),*) => { $( c.$f = a.$f.max(b.$f); )* } }
    macro_rules! sum { ($($f:ident),*) => { $( c.$f = a.$f + b.$f; )* } }
    best!(long, wide, reach, spring, bind, heat_ok, closed, room, puff, roll, round, net, rough, pipe, shine, clear, lift, bendy, bore, seal);
    // Steam: the vessel that boils most leads, and an engine keeps its push.
    let (kettle, engine) = (if a.boil >= b.boil { a } else { b }, if a.steam >= b.steam { a } else { b });
    c.boil = kettle.boil;
    c.press = kettle.press;
    c.steam = engine.steam;
    c.eats = engine.eats;
    sum!(dry, wet, warm, cover, flat, fuel, rough_area, float);
    c.float = c.float.max(0.0);
    if a.room > 0.5 || b.room > 0.5 {
        // A pot tied to a house makes neither of them bigger.
        best!(dry, wet, cover, rough_area);
    }
    c.rots = a.rots.min(b.rots);
    c.frail = a.frail.min(b.frail);
    let life = |x: &Can| if x.life <= 0.0 { 1e6 } else { x.life };
    c.life = life(a).min(life(b) * 4.0).min(life(b).max(life(a) * 0.25) * 4.0) * (0.4 + 0.6 * hold);
    // Things hung on a tool make it clumsy, unless one of them is its handle (see below).
    let share = |x: &Can| (x.kg / (a.kg + b.kg)).sqrt();
    c.handy = (a.handy * share(a)).max(b.handy * share(b)).min(1.0 / (1.0 + (c.kg / 12.0).powi(2)));
    if c.room > 1.0 {
        c.handy = 0.0;
    }
    c.strong = a.strong.min(b.strong);
    c.rods = a.rods + b.rods;
    // The better blade of the two leads.
    let lead = if a.edge.max(a.point) >= b.edge.max(b.point) { a } else { b };
    c.edge = lead.edge;
    c.point = a.point.max(b.point);
    c.edge_hard = lead.edge_hard;
    c.edge_tough = lead.edge_tough;
    c.wide = if lead.edge.max(lead.point) > 0.0 { lead.wide } else { c.wide };
    c.blow = a.blow.max(b.blow);
    if lead.edge.max(lead.point) == 0.0 && a.blow.max(b.blow) > 0.0 {
        let head = if a.blow >= b.blow { a } else { b };
        c.edge_hard = head.edge_hard;
        c.edge_tough = head.edge_tough;
    }
    // Turning parts: what sits on them, and new parts fixed to them.
    c.turn = a.turn.max(b.turn);
    c.turn_kg = a.turn_kg.max(b.turn_kg);
    sum!(catch, beam, mill, hammer, saw);
    let rod = |x: &Can| x.stick > 0.0;
    let fast = joint != Joint::Pivot;
    // Do the two parts do something together, or does one just hang on the other and get in the way?
    let mut fits = false;

    // 1. A handle.
    if fast && has(know, F::LongSwing) {
        for (head, stick) in [(a, b), (b, a)] {
            if rod(stick) && stick.long >= 0.3 && (head.edge > 0.0 || head.point > 0.0 || head.blow > 0.0 || head.flat > 0.0 && head.bendy < 0.5) && !(rod(head) && head.kg > 0.3 * stick.kg) {
                fits = true;
                let firm = (stick.strong / 60.0).min(1.0);
                let l = stick.long.min(1.0);
                let kg = head.kg + 0.2 * stick.kg.min(1.5);
                c.holds = hold * (0.2 + 0.8 * firm);
                c.handy = c.handy.max(head.handy.max(0.5) * firm / (1.0 + (c.kg / 9.0).powi(2)));
                let v = 7.0 * (1.0 + 1.2 * l) / (1.0 + kg * (1.0 + l) / 5.0);
                let e = 0.5 * kg.min(40.0) * v * v * (0.4 + 0.6 * hold);
                c.blow = c.blow.max(e * if has(know, F::Heavy) { 1.0 } else { 0.5 });
                c.reach = c.reach.max(stick.long.min(4.0) + head.long * 0.5);
                if head.flat > 0.0 && head.bendy < 0.5 {
                    c.wide = c.wide.max(head.wide);
                    if head.edge.max(head.point) == 0.0 {
                        c.edge_hard = head.edge_hard;
                        c.edge_tough = head.edge_tough;
                    }
                }
            }
        }
    }
    // 2. A bent rod held by a cord.
    if fast && has(know, F::Springs) {
        for (r, s) in [(a, b), (b, a)] {
            if rod(r) && s.bind > 200.0 && r.long > 0.8 && r.edge_hard < 600.0 {
                fits = true;
                // Energy a rod gives back: about 80 J per kg of good wood, limited by the cord and by the arm that draws it.
                c.spring = c.spring.max((80.0 * r.kg).min(80.0).min(s.bind * 0.35));
            }
        }
    }
    // 3. A wide thing on a rod catches wind and water, and pushes against water.
    // 4. A soft tight bag or box with a pipe blows air.
    if fast && has(know, F::AirHotter) {
        for (bag, pipe) in [(a, b), (b, a)] {
            if pipe.pipe > 0.0 && pipe.pipe < 0.2 && (bag.flat > 0.3 && bag.bendy > 0.5 || bag.bendy > 0.5 && bag.dry > 5.0) {
                fits = true;
                let size = bag.flat.max((bag.dry / 1000.0).powf(2.0 / 3.0) * 5.0).min(4.0);
                c.puff = c.puff.max(0.02 * size);
            }
        }
    }
    // 5. A lid closes a pot.
    let covers = b.flat > 0.55 * a.wide * a.wide || b.dry > 0.0 && b.wide > 0.8 * a.wide;
    if fast && a.dry > 0.0 && a.wide > 0.0 && covers && a.room < 2.0 && a.closed < 0.9 {
        fits = true;
        c.closed = c.closed.max(0.9);
        // Steam finds every gap: only a lid that fits well holds it in.
        c.press = a.press * match joint { Joint::Socket => 0.3 + 0.075 * fine, _ => 0.1 };
        if b.dry > 0.0 && b.dry < 2.5 * a.dry && a.dry < 2.5 * b.dry {
            c.dry = a.dry.max(b.dry);
            c.wet = a.wet.max(b.wet);
        }
    }
    // What slides in a pipe or a hollow of its own width pushes and sucks what is in it.
    let mut slides = false;
    if joint == Joint::Pivot && has(know, F::CloseFit) && a.room.max(b.room) < 2.0 {
        for (h, x) in [(a, b), (b, a)] {
            let hollow = h.bendy < 0.5 && h.turn == 0.0 && h.closed < 0.5 && (h.pipe > 0.03 || h.dry > 0.5);
            let plug = x.bendy < 0.5 && x.dry == 0.0 && x.pipe == 0.0 && x.bind == 0.0 && x.turn == 0.0 && x.stick == 0.0 && x.wide > 0.5 * h.wide && x.wide < 1.6 * h.wide && x.edge == 0.0;
            if hollow && plug {
                fits = true;
                slides = true;
                c.turn = 0.0;
                c.bore = if h.pipe > 0.03 { 628.0 * h.pipe * h.pipe * h.long } else { 0.7 * h.dry };
                c.seal = 1.0 - 0.75f32.powf(exact(h).min(exact(x)).min(9.0));
                c.dry = 0.0;
                c.wet = 0.0;
                if has(know, F::AirHotter) {
                    c.puff = c.puff.max(c.seal * (c.bore * 0.0005).min(0.12));
                }
            }
        }
    }
    // 6. A thing that turns on a pin.
    let round = a.bendy < 0.5 && a.wide >= 0.25 * a.long;
    // A cord gives way: it is no pin.
    let pin = b.bind == 0.0 && b.stick > 0.0 || b.bind == 0.0 && b.kg > 0.4 * a.kg && b.flat == 0.0 && b.dry == 0.0;
    let house = a.room > 0.5 || b.room > 0.5;
    if joint == Joint::Pivot && has(know, F::Turning) && !house && !slides && round && pin && b.bendy < 0.5 && b.strong > 3.0 {
        fits = true;
        c.turn = 1.0;
        c.turn_kg = a.kg;
        // What is not round shakes itself loose.
        c.holds *= 0.6 + 0.4 * a.round;
        put_on_turning(&mut c, a, know);
        if a.round > 0.7 && a.wide > 0.3 && a.wide >= 0.3 * a.long && a.rough_area > 0.0 && has(know, F::Rolling) && b.edge == 0.0 {
            c.roll = 1.0;
        }
    } else if joint == Joint::Socket && !house && (a.turn > 0.0) != (b.turn > 0.0) && has(know, F::Turning) {
        // Fixed on the turning part.
        let x = if a.turn > 0.0 { b } else { a };
        fits = true;
        c.turn_kg += x.kg;
        put_on_turning(&mut c, x, know);
    }
    // Steam that is held in pushes a close-fitting part along, or blows out of a pipe onto a wheel.
    if fast && has(know, F::SteamPushes) && kettle.boil > 0.0 && kettle.closed >= 0.9 && kettle.press > 0.05 && a.steam.max(b.steam) == 0.0 {
        let x = if a.boil >= b.boil { b } else { a };
        // Of the heat that goes in, half reaches the water, and the more the steam is pressed the more of it can turn into push.
        let most = 0.5 * 0.07 * (1.0 + kettle.press).ln();
        let mut share = 0.0;
        let mut limit = f32::MAX;
        if x.bore > 0.0 && x.boil == 0.0 {
            share = most * x.seal * x.seal;
            // J for each stroke, and how many strokes a second.
            limit = kettle.press.min(20.0) * 100.0 * x.bore * x.seal * (0.2 + 0.1 * fine);
        } else if x.catch > 0.0 && x.turn > 0.0 && kettle.pipe > 0.0 {
            // Steam rushes at 500 m/s and more. A wheel that is not true shakes itself to pieces long before it goes that fast.
            let rush = 480.0 * kettle.press.powf(0.25);
            let r = (4.0 * 1.6f32.powf(x.fine.min(9.0)) / rush).min(0.5);
            share = most * 0.6 * 4.0 * r * (1.0 - r);
        }
        let w = (kettle.boil * share / 0.5).min(limit);
        if w > 1.0 {
            fits = true;
            c.steam = w;
            // 16 MJ for each kg of dry wood
            c.eats = w / share * 3.6 / 16_000.0;
        }
    }
    if fast && kettle.closed >= 0.9 && kettle.boil > 0.0 && (a.pipe > 0.0) != (b.pipe > 0.0) || a.steam.max(b.steam) > 0.0 && (a.turn.max(b.turn) > 0.0 || a.float.max(b.float) > 80.0 || a.roll.max(b.roll) > 0.0) {
        fits = true;
    }
    // 7. A small round weight on a thin rod keeps spinning.
    if joint == Joint::Socket && has(know, F::Turning) {
        for (w, r) in [(a, b), (b, a)] {
            if rod(r) && r.kg < 0.3 && w.kg < 0.3 && w.kg > 0.008 && w.rough_area > 0.0 && w.edge == 0.0 && w.long < 0.15 {
                fits = true;
                c.turn = c.turn.max(0.5);
                c.turn_kg = w.kg;
            }
        }
    }
    // 8. Boards round a disc, a bed or a basket on wheels, a cord to pull or lift by, a sail on a boat, a hearth with bellows.
    for (x, y) in [(a, b), (b, a)] {
        if x.bind > 0.0 && x.bendy < 0.5 && x.flat == 0.0 && x.dry == 0.0 && x.edge == 0.0
            || x.flat > 0.0 && y.wide > 0.3 && y.rough_area > 0.0 && y.edge == 0.0 && y.flat == 0.0
            || (x.flat > 0.3 || x.dry > 5.0) && y.roll > 0.0
            || x.flat > 0.0 && (y.stick > 0.0 || y.float > 80.0)
            || x.puff > 0.0 && y.room > 0.0
        {
            fits = true;
        }
    }
    if !fits {
        c.handy *= 0.5;
        c.holds *= 0.8;
    }
    c
}

/// What a part gives when it goes round.
fn put_on_turning(c: &mut Can, x: &Can, know: Facts) {
    if has(know, F::WideCatches) && x.flat > 0.05 {
        c.catch += x.flat * 0.5;
    }
    if x.long > 1.2 && x.flat == 0.0 && x.bind == 0.0 {
        c.beam = c.beam.max(x.long.min(5.0));
    }
    // Only something solid rubs well: grain falls into a hollow one.
    if has(know, F::RoughRubs) && x.rough > 0.0 && x.rough_area > 0.03 && x.edge == 0.0 && x.dry == 0.0 {
        c.mill += x.rough * (x.edge_hard / (x.edge_hard + 1500.0)) * x.rough_area;
    }
    if x.blow > 0.0 && x.kg > 1.5 && x.rough_area < 0.03 {
        c.hammer += x.kg;
    }
    if x.edge > 0.0 {
        c.saw += x.edge * x.edge_tough / (x.edge_tough + 8.0) * x.wide.max(0.05);
    }
    if x.dry > 1.0 && x.dry < 200.0 {
        c.lift += x.wet;
    }
}

/// What two things would do if they were put together, as far as someone who knows these facts can tell.
pub fn together(a: &Can, b: &Can, joint: Joint, know: Facts) -> Can {
    joined(a, b, joint, know)
}
/// What a piece of this stuff in this form would do, as far as someone who knows these facts can tell.
#[allow(clippy::too_many_arguments)]
pub fn a_piece(m: &Matter, stuff: StuffId, form: Form, size: u8, sharp: u8, worked: u8, fine: u8, know: Facts) -> Can {
    let mut c = piece(m, stuff, form, size, sharp, worked, know);
    c.fine = fine as f32;
    c.parts = if c.bendy > 0.5 || c.bind > 0.0 { 0.0 } else { 1.0 };
    c
}

/// A long stiff thing with a point or blade that beasts can drag through the ground.
#[inline]
pub fn drawn(c: &Can, power: &Power) -> bool {
    power.beasts >= 1.0 && c.turn == 0.0 && c.reach > 1.2 && c.point.max(c.edge) > 0.0 && c.kg > 1.0
}
/// Does it do more here than by hand alone, because of water, wind or beasts?
#[inline]
pub fn driven(c: &Can, power: &Power) -> bool {
    c.turn > 0.0 && (c.turn_kg > 1.0 || c.rods >= 6.0) || drawn(c, power) || power.beasts >= 1.0 && c.roll > 0.0 || power.fire > 0.0 && c.steam > 0.0
}

/// W that beasts, water, wind or fire put into this work through this thing, and the kg of wood that burns in an hour of it.
pub fn outside(c: &Can, power: &Power, t: usize) -> (f32, f32) {
    let team = 380.0 * power.beasts.min(4.0);
    let steam = if power.fire > 0.0 { c.steam } else { 0.0 };
    let by_steam = |w: f32| if steam > w && steam > 75.0 { let k = 1.0 / (1.0 + c.eats * power.fire); (steam * k, c.eats * k) } else if w > 75.0 { (w, 0.0) } else { (0.0, 0.0) };
    if t == Task::Dig as usize {
        return by_steam(if drawn(c, power) || power.beasts >= 1.0 && c.bind > 800.0 && c.reach > 0.6 { team } else { 0.0 });
    }
    if t == Task::Haul as usize {
        return by_steam(if power.beasts >= 1.0 && (c.roll > 0.0 || c.bind > 800.0) { team } else { 0.0 });
    }
    if t == Task::Float as usize || t == Task::Water as usize && c.turn == 0.0 {
        return by_steam(0.0);
    }
    let by = [(Task::Grind, c.mill), (Task::Pound, c.hammer), (Task::Carve, c.saw), (Task::Water, c.lift), (Task::Air, c.puff), (Task::Spin, c.bind), (Task::Weave, c.rods)];
    if c.turn == 0.0 || c.turn_kg <= 1.0 || !by.iter().any(|x| x.0 as usize == t && x.1 > 0.0) {
        return (0.0, 0.0);
    }
    by_steam((c.catch * power.water).max(c.catch * power.wind).max(if c.beam > 1.5 { team.min(760.0) } else { 0.0 }))
}

/// How fast each kind of work goes. `drive`: also count power from water, wind and beasts here.
pub fn speeds(c: &Can, know: Facts, power: &Power, drive: bool) -> [f32; TASKS] {
    let mut s = HANDS;
    let mut set = |t: Task, v: f32| {
        let i = t as usize;
        if v > s[i] {
            s[i] = v;
        }
    };
    let hold = c.holds.powf(0.8);
    let hand = c.handy;
    let harder = |target: f32| if has(know, F::HardSoft) { c.edge_hard / (c.edge_hard + target) } else { 0.4 };
    let rate = |target: f32| if has(know, F::HardSoft) { (c.edge_hard / target).clamp(0.0, 1.3).powf(1.5) } else { 0.5 };
    let tough = |half: f32| c.edge_tough / (c.edge_tough + half);
    let handled = c.reach > 0.2 && c.reach > c.wide * 1.5;
    if c.edge > 0.0 {
        let len = (c.wide / 0.06).clamp(0.4, 3.0).sqrt();
        set(Task::CutSoft, 0.15 + 1.6 * c.edge * harder(10.0) * (c.edge_tough + 1.0) / (c.edge_tough + 3.0) * len * hand * if handled { 1.3 } else { 1.0 });
        set(Task::Chop, 4.0 + 200.0 * c.edge * harder(130.0) * tough(8.0) * (c.blow / 50.0).min(1.2) * hold * hand);
        set(Task::Carve, 0.5 * c.edge * harder(100.0) * (c.edge_tough + 0.5) / (c.edge_tough + 4.0) * (1.0 + 2.0 * (c.blow / 30.0).min(1.0)) * hold * hand);
    }
    if c.blow > 0.0 || c.rough > 0.0 {
        let r = rate(6500.0);
        set(Task::Peck, (0.4 * (c.blow / 20.0).min(2.5) * r * (c.edge_tough / (c.edge_tough + 2.0)) + 0.02 * c.rough * r) * hold * hand);
    }
    if c.blow > 0.0 {
        set(Task::Pound, (c.blow / 55.0).min(1.3) * hold * hand);
        set(Task::Mine, 150.0 * (c.blow / 50.0).min(1.3) * rate(4000.0).min(1.0) * tough(10.0) * (0.3 + 0.7 * c.point.max(c.edge)) * hold * hand);
        set(Task::Near, 0.15 * (c.blow / 40.0).min(1.3) * hand);
    }
    if c.point > 0.0 || c.flat > 0.0 && c.bendy < 0.5 || c.edge > 0.0 {
        let blade = if has(know, F::WideDigs) { if c.wide >= 0.05 { (c.wide / 0.15).min(1.0) } else { 0.25 } } else { 0.25 };
        let lever = if c.reach > 0.6 { 1.0 } else { 0.35 };
        set(Task::Dig, 0.03 + 1.2 * blade * tough(5.0) * harder(SOIL) * lever * hold * hand);
        // Dragged through the ground by strong beasts.
        if drive && drawn(c, power) && has(know, F::BeastsPull) {
            set(Task::Dig, 4.0 * blade * tough(5.0) * harder(SOIL) * hold);
        }
    }
    if c.point > 0.0 {
        set(Task::Near, c.point * harder(15.0) * (c.reach / 2.0).min(1.0) * (0.5 + 0.5 * tough(3.0)) * hold.max(0.7) * hand);
        // thrown by hand
        set(Task::Far, 0.3 * c.point * (c.kg / 0.4).min(1.0).min(2.0 / c.kg.max(0.01)) * if c.reach > 0.8 { 1.0 } else { 0.4 } * hand);
    }
    if c.spring > 0.0 {
        set(Task::Far, (c.spring / 45.0).min(1.3) * (0.5 + 0.5 * c.point) * hand);
    }
    if c.net > 0.0 {
        set(Task::Snare, (c.net / 16.0).min(1.3) * hand);
    }
    if c.rough_area > 0.0 && has(know, F::RoughRubs) {
        let r = c.rough * (c.edge_hard / (c.edge_hard + 1500.0));
        set(Task::Grind, 1.6 * r * (c.rough_area / 0.06).min(1.0) * (c.kg / 12.0).min(1.0) * hold);
    } else if c.blow > 0.0 {
        set(Task::Grind, 0.12);
    }
    if c.turn > 0.0 {
        if c.turn_kg < 0.3 {
            set(Task::Spin, 90.0 * hold * hand);
        } else {
            set(Task::Wheel, (c.turn_kg / 15.0).min(1.0) * hold);
            if c.bind > 0.0 {
                set(Task::Spin, (90.0 + 220.0 * (c.turn_kg / 2.0).min(1.0)) * hold);
            }
        }
    }
    // A stiff frame holds the threads while weaving.
    if c.rods >= 2.0 && c.room < 1.0 && c.holds < 1.0 {
        // More rods lift many threads at once.
        let w = (0.09 + 0.025 * (c.rods - 2.0).min(14.0)) * (hold + 0.3).min(1.0);
        set(Task::Weave, w);
        // A turning wheel can lift the rods and throw the thread.
        if drive && c.turn > 0.0 && c.rods >= 6.0 && c.bind > 0.0 {
            let by = |x: f32| if x > 150.0 { w * (x / 75.0 * 2.0 * hold).min(12.0) } else { 0.0 };
            set(Task::Weave, by(c.catch * power.water.max(power.wind)));
            if has(know, F::SteamPushes) && power.fire > 0.0 && c.steam > 0.0 {
                // One loom needs little of a big engine.
                set(Task::Weave, by(c.steam) / (1.0 + c.eats * power.fire * (450.0 / c.steam).min(1.0)));
            }
        }
    }
    // Carrying: a load on the back, a load dragged, a load on wheels.
    let carry = if c.room > 0.0 || c.kg > 20.0 { 0.0 } else { c.dry.min(60.0) * 0.45 };
    set(Task::Haul, carry.min(25.0) * 2.0);
    if c.roll > 0.0 && (c.flat > 0.3 || c.dry > 60.0) && c.kg < 400.0 {
        set(Task::Haul, 120.0 * 1.6);
        if drive && power.beasts >= 1.0 && has(know, F::BeastsPull) {
            set(Task::Haul, 400.0 * 2.5 * hold);
        }
    } else if c.bind > 500.0 && (c.flat > 0.5 && c.bendy < 0.5 || c.dry > 60.0) {
        set(Task::Haul, 45.0 * 1.5);
    }
    if c.float > 80.0 {
        // One person paddles about 700 kg. A sail of 1 m2 moves about 150 kg, and one hand tends 5 t of ship.
        let sail = if has(know, F::WindPushes) { (c.flat * 150.0).min(c.float) * 6.0 / (c.float / 5000.0).max(1.0) } else { 0.0 };
        set(Task::Float, (c.float.min(700.0) * 1.8).max(sail));
    }
    if c.puff > 0.0 {
        set(Task::Air, c.puff);
    }
    if c.wet > 0.0 {
        set(Task::Water, 0.05 + 0.25 * (c.wet / 10.0).min(1.0));
    }
    // Machines: a turning part driven by hand, beast, water, wind or steam does the work of what is fixed on it.
    let hand = 75.0;
    let steam = if drive && power.fire > 0.0 && has(know, F::SteamPushes) { c.steam } else { 0.0 };
    if c.turn > 0.0 && c.turn_kg > 1.0 {
        let mut free: f32 = hand;
        if drive {
            if has(know, F::WaterPushes) { free = free.max(c.catch * power.water); }
            if has(know, F::WindPushes) { free = free.max(c.catch * power.wind); }
            if has(know, F::BeastsPull) && c.beam > 1.5 { free = free.max(power.beasts.min(2.0) * 380.0); }
        }
        // Parts that fit badly rub and shake: most of the power is lost.
        let gear = (0.35 + 0.07 * c.fine.min(9.0)) * hold;
        // Water and wind cost nothing. A fire has to be fed, and only as much as the work takes.
        for (w, eats) in [(free, 0.0), (steam, c.eats * power.fire)] {
            if w <= 0.0 {
                continue;
            }
            let mut go = |t: Task, full: f32, most: f32| {
                let v = full.min(most);
                if v > 0.0 {
                    set(t, v / (1.0 + eats * v / full));
                }
            };
            if c.mill > 0.0 {
                // About 80 kJ of rubbing for each kg of flour.
                go(Task::Grind, w * 3.6 / 80.0 * gear, c.mill * 60.0);
            }
            if c.hammer > 0.0 {
                go(Task::Pound, w / 75.0 * gear, c.hammer * 0.5);
            }
            if c.saw > 0.0 {
                go(Task::Carve, w / 75.0 * 1.2 * gear, c.saw * 60.0);
            }
            if c.lift > 0.0 {
                go(Task::Water, w * 3.6 / 9.81 * 0.5, 1e9);
            }
            if c.puff > 0.0 {
                go(Task::Air, w / 75.0 * c.puff, 20.0 * c.puff);
            }
            if c.bind > 0.0 && w > hand {
                go(Task::Spin, 300.0 * w / 75.0 * (0.5 + 0.055 * c.fine) * hold, 1e9);
            }
        }
    }
    // A sliding part lifts water, by hand or by steam.
    if c.bore > 0.0 && c.steam == 0.0 {
        set(Task::Water, (hand * 3.6 / 9.81 * 0.7).min(c.bore * 1.5) * c.seal);
    }
    if steam > 0.0 {
        let eats = c.eats * power.fire;
        set(Task::Water, steam * 3.6 / 9.81 * 0.6 / (1.0 + eats));
        // What rolls on a rough road needs a push of about a twentieth of its weight, the engine's own weight included.
        if c.roll > 0.0 && (c.flat > 0.3 || c.dry > 60.0) {
            set(Task::Haul, (steam * 7.3 * hold - c.kg * 6.0).max(0.0) * 0.5 / (1.0 + eats));
        }
        // On water the same push moves far more, as long as there is room in the hull.
        if c.float > 80.0 && c.catch > 0.0 {
            set(Task::Float, (steam * 60.0 * hold).min(c.float * 12.0) / (c.float / 5000.0).max(1.0) / (1.0 + eats));
        }
        // A blade dragged by it through the ground.
        if c.roll > 0.0 && c.point.max(c.edge) > 0.0 && c.reach > 1.2 {
            set(Task::Dig, 4.0 * (steam / 760.0).min(8.0) * tough(5.0) * harder(SOIL) * hold / (1.0 + eats));
        }
    }
    if drive && power.beasts > 0.0 && has(know, F::BeastsPull) && c.bind > 800.0 {
        // A cord strong enough to pull by.
        let w = 380.0 * power.beasts.min(4.0);
        if s[Task::Dig as usize] > 0.05 && c.reach > 0.6 {
            s[Task::Dig as usize] = s[Task::Dig as usize].max(0.45 * w / 75.0 * (s[Task::Dig as usize] / 0.5).min(1.2));
        }
        if c.roll > 0.0 && (c.flat > 0.3 || c.dry > 60.0) {
            s[Task::Haul as usize] = 500.0 * 1.5 * (w / 760.0).min(2.0);
        } else if c.dry > 20.0 {
            s[Task::Haul as usize] = s[Task::Haul as usize].max(90.0 * 2.0 * power.beasts.min(3.0));
        } else if c.flat > 0.5 {
            s[Task::Haul as usize] = s[Task::Haul as usize].max(200.0 * 1.2);
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(t: &mut Things, m: &Matter, stuff: &str, form: Form, size: u8, sharp: u8) -> DesignId {
        t.add(m, Shape::Piece { stuff: m.id(stuff), form, size, sharp, worked: 0, fine: 1 })
    }

    #[test]
    fn things_do_what_they_do_on_earth() {
        let mut m = Matter::new();
        let mut t = Things::new();
        let (ore, tin, coal) = (m.id("green stone"), m.id("heavy black tin stone"), m.id("charcoal"));
        let copper = m.burn_together(&[(ore, 1.0), (coal, 1.0)], 1450.0, 1.0, 1.0).iter().find(|o| o.2).unwrap().0;
        let tin = m.burn_together(&[(tin, 1.0), (coal, 1.0)], 1400.0, 1.0, 1.0).iter().find(|o| m.get(o.0).name.starts_with("tin")).unwrap().0;
        let bronze = m.burn_together(&[(copper, 0.9), (tin, 0.1)], 1450.0, 1.0, 1.0)[0].0;
        let iron = m.burn_together(&[(m.id("red iron stone"), 1.0), (coal, 1.5)], 1530.0, 1.0, 1.0).iter().find(|o| m.get(o.0).name.contains("iron")).unwrap().0;
        let flake = p(&mut t, &m, "flint", Form::Flake, 2, 10);
        let handle = p(&mut t, &m, "hard wood", Form::Rod, 3, 0);
        let stick = p(&mut t, &m, "hard wood", Form::Rod, 4, 6);
        let stone_head = p(&mut t, &m, "basalt", Form::Flake, 4, 7);
        let axe = t.add(&m, Shape::Joined { a: stone_head, b: handle, joint: Joint::Tied });
        let mut metal_axe = |stuff, worked| {
            let head = t.add(&m, Shape::Piece { stuff, form: Form::Flake, size: 3, sharp: 8, worked, fine: 1 });
            t.add(&m, Shape::Joined { a: head, b: handle, joint: Joint::Socket })
        };
        let (cu, br, fe, st) = (metal_axe(copper, 1), metal_axe(bronze, 1), metal_axe(iron, 1), metal_axe(iron, 2));
        println!("{:<46}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}", "", "soft", "chop", "carve", "peck", "dig", "mine", "near", "life");
        for id in [flake, stick, axe, cu, br, fe, st] {
            let d = t.get(id);
            println!("{:<46}{:>7.2}{:>7.1}{:>7.2}{:>7.2}{:>7.2}{:>7.1}{:>7.2}{:>7.0}", t.name(&m, id).chars().take(45).collect::<String>(), d.speed[0], d.speed[1], d.speed[2], d.speed[3], d.speed[4], d.speed[5], d.speed[12], d.can.life);
        }
        let chop = |id: DesignId| t.get(id).speed[Task::Chop as usize];
        assert!(chop(axe) > 3.0 * chop(flake), "a handled axe beats a flake");
        assert!(chop(cu) > 2.0 * chop(axe), "a copper axe beats a stone one");
        assert!(t.get(br).can.life > 1.2 * t.get(cu).can.life, "bronze lasts longer than copper");
        assert!(t.get(st).speed[Task::Peck as usize] > 1.5 * t.get(fe).speed[Task::Peck as usize], "quenched iron bites hard stone");
    }

    #[test]
    fn parts_together_do_new_things() {
        let m = Matter::new();
        let mut t = Things::new();
        let bow_rod = p(&mut t, &m, "hard wood", Form::Rod, 3, 0);
        let string = p(&mut t, &m, "sinew", Form::Cord, 2, 0);
        let bow = t.add(&m, Shape::Joined { a: bow_rod, b: string, joint: Joint::Tied });
        println!("bow: {:.0} J, cord holds {:.0} N, far {:.2}", t.get(bow).can.spring, t.get(string).can.bind, t.get(bow).speed[Task::Far as usize]);
        assert!(t.get(bow).can.spring > 25.0);
        let hide = p(&mut t, &m, "hide", Form::Sheet, 4, 0);
        let pipe = p(&mut t, &m, "bone", Form::Tube, 2, 0);
        let bellows = t.add(&m, Shape::Joined { a: hide, b: pipe, joint: Joint::Tied });
        println!("bellows: {:.3} m3/s", t.get(bellows).can.puff);
        assert!(t.get(bellows).can.puff > 0.005);
        // A water mill: boards round a disc, turning on a pole, with a grindstone fixed to it.
        let board = p(&mut t, &m, "hard wood", Form::Sheet, 4, 0);
        let boards = t.add(&m, Shape::Many { of: board, n: 3 });
        let disc = p(&mut t, &m, "hard wood", Form::Disc, 6, 0);
        let wheel = t.add(&m, Shape::Joined { a: disc, b: boards, joint: Joint::Tied });
        let pole = p(&mut t, &m, "hard wood", Form::Rod, 6, 0);
        let turning = t.add(&m, Shape::Joined { a: wheel, b: pole, joint: Joint::Pivot });
        let stone = p(&mut t, &m, "sandstone", Form::Disc, 7, 0);
        let mill = t.add(&m, Shape::Joined { a: turning, b: stone, joint: Joint::Socket });
        let c = t.get(mill).can;
        let by_hand = t.get(mill).speed[Task::Grind as usize];
        let by_water = speeds(&c, ALL_FACTS, &Power { water: 400.0, ..Default::default() }, true)[Task::Grind as usize];
        let quern = p(&mut t, &m, "sandstone", Form::Block, 5, 0);
        println!("grain ground per hour: quern {:.1} kg, mill turned by hand {:.1}, by water {:.0}", t.get(quern).speed[Task::Grind as usize], by_hand, by_water);
        // By hand a clumsy first mill is no better than a good quern. With water it is.
        assert!(by_water > 3.0 * t.get(quern).speed[Task::Grind as usize]);
        let pot = p(&mut t, &m, "clay", Form::Vessel, 4, 0);
        println!("raw clay vessel: {:.1} l dry, {:.1} l wet", t.get(pot).can.dry, t.get(pot).can.wet);
        assert!(t.get(pot).can.wet == 0.0 && t.get(pot).can.dry > 2.0);
    }

    /// Measured on Earth: Newcomen's first engines gave about 0.5% of the heat as push, Watt's 2 to 4%, good ones of 1850 about 8%.
    #[test]
    fn steam_pushes_as_it_did_on_earth() {
        let mut m = Matter::new();
        let mut t = Things::new();
        let (ore, coal) = (m.id("green stone"), m.id("charcoal"));
        let copper = m.burn_together(&[(ore, 1.0), (coal, 1.0)], 1450.0, 1.0, 1.0).iter().find(|o| o.2).unwrap().0;
        let red = m.id("red iron stone");
        let iron = m.burn_together(&[(red, 1.0), (coal, 1.0)], 1500.0, 1.0, 1.0).iter().find(|o| m.get(o.0).name.contains("iron")).unwrap().0;
        let mut engine = |metal: StuffId, fine: u8, size: u8, wheel: bool| {
            let mut q = |stuff, form, size| t.add(&m, Shape::Piece { stuff, form, size, sharp: 0, worked: 0, fine });
            let (pot, lid) = (q(metal, Form::Vessel, size), q(metal, Form::Sheet, size - 1));
            let kettle = t.add(&m, Shape::Joined { a: pot, b: lid, joint: Joint::Socket });
            if wheel {
                let mut q = |stuff, form, size| t.add(&m, Shape::Piece { stuff, form, size, sharp: 0, worked: 0, fine });
                let (pipe, boards, disc, pole) = (q(metal, Form::Tube, 3), q(metal, Form::Sheet, 4), q(metal, Form::Disc, 5), q(metal, Form::Rod, 5));
                let kettle = t.add(&m, Shape::Joined { a: kettle, b: pipe, joint: Joint::Socket });
                let w = t.add(&m, Shape::Joined { a: disc, b: boards, joint: Joint::Socket });
                let w = t.add(&m, Shape::Joined { a: w, b: pole, joint: Joint::Pivot });
                t.add(&m, Shape::Joined { a: w, b: kettle, joint: Joint::Tied })
            } else {
                let mut q = |stuff, form, size| t.add(&m, Shape::Piece { stuff, form, size, sharp: 0, worked: 0, fine });
                let (pipe, plug) = (q(metal, Form::Tube, size), q(metal, Form::Disc, size - 3));
                let slide = t.add(&m, Shape::Joined { a: pipe, b: plug, joint: Joint::Pivot });
                println!("   pipe of {:.1} l, slips {:.0}%, blows {:.3} m3/s, lifts {:.1} m3", t.get(slide).can.bore, 100.0 - 100.0 * t.get(slide).can.seal, t.get(slide).can.puff, t.get(slide).speed[Task::Water as usize]);
                t.add(&m, Shape::Joined { a: kettle, b: slide, joint: Joint::Socket })
            }
        };
        let mut all = vec![];
        for (what, metal, fine, size, wheel) in [("copper, rough", copper, 2, 7, false), ("iron, better", iron, 5, 7, false), ("iron, exact", iron, 8, 7, false), ("iron, exact and big", iron, 8, 8, false), ("a rough wheel in the jet", copper, 2, 7, true), ("an exact wheel in the jet", iron, 9, 7, true)] {
            let d = engine(metal, fine, size, wheel);
            all.push((what, d));
        }
        let share: Vec<f32> = all.iter().map(|x| { let c = t.get(x.1).can; let e = if c.eats > 0.0 { c.steam * 3.6 / 16_000.0 / c.eats } else { 0.0 }; println!("{:<28}{:>8.0} kg {:>8.0} W, {:>6.1} kg of wood an hour, {:.2}% of the heat, {:.1} bar", x.0, c.kg, c.steam, c.eats, e * 100.0, c.press); e }).collect();
        assert!(share[0] > 0.002 && share[0] < 0.015);
        assert!(share[2] > 0.03 && share[2] < 0.1);
        assert!(share[4] < 0.002, "Hero's toy did no work worth the wood");
        assert!(share[5] > 0.02);
    }
}
