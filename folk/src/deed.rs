//! The one form of deed: move something from one spot to another, stay somewhere, or press. When, how much, and if one likes only if something happens.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Spot { None, Wild(u16), Field(u32), Heap(u32), Place(u16), Body(u32) }
/// A field or a heap that doesn't exist yet: it begins where the one who thinks of it lives.
pub const NEW: u32 = u32::MAX;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Verb { Move, Stay, Press }
/// Always; whenever somebody takes something at that spot; if those who were told that do it; if they don't.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum If { Always, Touched, Does(u32), Not(u32) }
/// `much`. Move: out of the wild, hours a month; onto a field, hectares; off a field, the part one wants; into a mouth, the part of what one needs; from heap to heap, thousand kcal.
/// A deed that brings something to a heap has an aim: one goes on, up to `much`, until so much lies there (`till`). What goes into a mouth ends when it has had enough.
/// Stay: hours a day. Press, if touched: on whoever has put in less than so many times what they take.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Deed { pub verb: Verb, pub what: u8, pub from: Spot, pub to: Spot, pub month: u8, pub lasts: u8, pub much: f32, pub till: f32, pub when: If, pub told: u32 }
impl Deed {
    pub fn new(verb: Verb, what: u8, from: Spot, to: Spot, month: usize, lasts: usize, much: f32) -> Deed { Deed { verb, what, from, to, month: month as u8, lasts: lasts as u8, much, till: f32::INFINITY, when: If::Always, told: 0 } }
    pub fn at(&self, m: usize) -> bool { (m + 12 - self.month as usize) % 12 < self.lasts as usize }
}
/// Several bring something to the same place at the same time, each (how much in the whole month, until how much lies there); how far through the month does each go on?
pub fn fill(mut lies: f32, who: &mut [(f32, f32, f32)]) {
    let mut t = 0.0f32; for w in who.iter_mut() { w.2 = if w.1 > lies { -1.0 } else { 0.0 }; }
    loop { let (mut rate, mut next) = (0.0f32, f32::INFINITY); for w in who.iter().filter(|w| w.2 < 0.0) { rate += w.0; next = next.min(w.1); } if next == f32::INFINITY && rate <= 0.0 { break; }
        let dt = if rate > 0.0 { (next - lies) / rate } else { f32::INFINITY }; if t + dt >= 1.0 { break; } t += dt; lies = next; for w in who.iter_mut() { if w.2 < 0.0 && w.1 <= lies { w.2 = t; } } }
    for w in who.iter_mut() { if w.2 < 0.0 { w.2 = 1.0; } }
}
/// Somebody told others a deed that hasn't happened, and perhaps one of their own with it.
#[derive(Clone, Debug)]
pub struct Told { pub by: u32, pub since: i32, pub ask: Deed, pub mine: Option<Deed>, pub yes: Vec<u32>, pub no: Vec<u32>, pub open: bool }
