//! The one form of deed: move something from one spot to another, stay somewhere, press, go, say. When, how much, and if one likes only if one sees something.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot { None, Wild(u16), Field(u32), Heap(u32), Place(u16), Body(u32) }
/// Out into the wild without naming a spot: wherever the eyes find something that day, around where one lives.
pub const AROUND: u16 = u16::MAX;
/// Something that doesn't exist yet: it begins when somebody begins to live like this.
pub const NEW: u32 = u32::MAX;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Verb { Move, Stay, Press, Go, Say }
/// Something one can see. How things stand: how hungry one is, how many months of food lie at the spot, how many live here, whether anybody does what was asked.
/// Of somebody: how close they are, how much they put in here against what they take, whether they live here, whether they do what was asked.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum See { Any, Hungry, Lies, People, Close, PutIn, Here, Asked(u32) }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct If { pub see: See, pub above: bool, pub x: f32 }
pub const ALWAYS: If = If { see: See::Any, above: true, x: 0.0 };
impl If { pub fn holds(&self, seen: f32) -> bool { self.see == See::Any || (seen > self.x) == self.above } }
/// Go: to a place, somewhere nearby, or after somebody: live where they live, eat where they eat, as long as one does this.
/// All amounts of work are those of a grown body; a smaller one does as much less as it is smaller.
/// `much`. Move: out of the wild, hours a month; onto a field, hectares; off a field, the part of the harvest one wants; into somebody's mouth, the part of what they need; from heap to heap, thousand kcal.
/// Stay: hours a day. `till`: one goes on until so many months of food for all who eat there lie there.
/// `when`: only if things stand like this. `whom`: only against those of whom one sees this. `dares`: goes on when somebody stands in the way. `told`: which asking it answers, or what is said.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Deed { pub verb: Verb, pub what: u8, pub from: Spot, pub to: Spot, pub month: u8, pub lasts: u8, pub much: f32, pub till: f32, pub when: If, pub whom: If, pub dares: bool, pub told: u32 }
impl Deed {
    pub fn new(verb: Verb, what: u8, from: Spot, to: Spot, month: usize, lasts: usize, much: f32) -> Deed { Deed { verb, what, from, to, month: month as u8, lasts: lasts as u8, much, till: f32::INFINITY, when: ALWAYS, whom: ALWAYS, dares: false, told: 0 } }
    pub fn after(&self) -> bool { self.verb == Verb::Go && matches!(self.to, Spot::Body(_)) }
    pub fn at(&self, m: usize) -> bool { (m + 12 - self.month as usize) % 12 < self.lasts as usize }
}
/// Somebody gave others an idea: one of them, or everybody in the place.
#[derive(Clone, Copy, Debug)]
pub struct Told { pub by: u32, pub ask: Deed, pub to: Spot, pub gone: bool }
