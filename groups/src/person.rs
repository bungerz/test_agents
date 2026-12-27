//! One person: a body, a head, what they hold and whom they know.
use crate::given::*;
use crate::mind::Head;
/// Whom one knows; the dead know nobody.
pub type Ties = Vec<Tie>;
/// The dead have no head any more, which keeps long histories small.
#[derive(Clone, Default)]
pub struct Mind(Option<Box<Head>>);
impl From<Head> for Mind { fn from(h: Head) -> Self { Mind(Some(Box::new(h))) } }
impl std::ops::Deref for Mind { type Target = Head; #[inline] fn deref(&self) -> &Head { self.0.as_ref().expect("dead") } }
impl std::ops::DerefMut for Mind { #[inline] fn deref_mut(&mut self) -> &mut Head { self.0.as_mut().expect("dead") } }

/// Two kinds of food, something useful, something well made (a hard craft), something that is good for nothing.
pub const GOODS: usize = 5;
pub const NOBODY: u32 = u32::MAX;
/// Not among those who do something together.
pub const APART: u8 = u8::MAX;

#[derive(Clone, Copy)]
pub struct Tie {
    pub who: u32,
    /// how much more (or less) their word counts than that of others who look like them; and how much better it is to deal with them
    pub word: f32,
    pub hazy: f32,
    /// their word is one of those they listen to
    pub known: bool,
    pub deal: f32,
    /// how unsure they are of that
    pub open: f32,
    /// what I last did to them, what came of it so far, and when
    pub bits: u64,
    pub came: f32,
    pub at: i32,
}
pub const NO_TIE: Tie = Tie { who: NOBODY, word: 0.0, hazy: 1.0, known: false, deal: 0.0, open: 1.0, bits: 0, came: 0.0, at: -1000 };

#[derive(Clone)]
pub struct Person {
    pub alive: bool,
    pub place: u16,
    pub born: i32,
    pub mother: u32,
    pub strong: f32,
    pub sight: f32,
    pub skill: f32,
    /// pieces of the next season already gone
    pub busy: f32,
    /// what the least good piece of the last season was worth to them
    pub least: f32,
    pub hold: [f32; GOODS],
    /// what one of it brought when they gave it away, lately; how much of it they gave away in a season
    pub worth: [f32; GOODS],
    /// the same, counting only what the body got out of it
    pub plain: [f32; GOODS],
    pub gave: [f32; GOODS],
    /// which of the things there is only one of: three bands and the big thing
    pub thing: u8,
    pub felt: f32,
    pub hurt: f32,
    pub right: f32,
    /// what is done together: what they want, what they did, what it brought them, what each usually brings
    pub wish: u8,
    pub act: u8,
    pub pay: f32,
    pub usual: [f32; crate::land::TOGETHER],
    pub names: u32,
    pub named: u16,
    pub signs: u64,
    pub head: Mind,
    pub ties: Ties,
}
impl Person {
    pub fn new(place: u16, born: i32, mother: u32) -> Person {
        Person { alive: true, place, born, mother, strong: 1.0, sight: 1.0, skill: 0.0, busy: 0.0, least: 0.0, hold: [0.0; GOODS], worth: [0.0; GOODS], plain: [0.0; GOODS], gave: [0.0; GOODS], thing: 0, felt: 0.0, hurt: 0.0, right: 0.0, wish: 0, act: APART, pay: 0.0, usual: [0.0; crate::land::TOGETHER],
            names: NOBODY, named: 0, signs: 0, head: Head::default().into(), ties: [NO_TIE; TIES].into() }
    }
    /// How much one more of it does for them: what it does for the body, or what it would bring.
    #[inline]
    pub fn more(&self, k: usize) -> f32 { self.body(k).max(self.worth[k] * LATER * ((1.0 + self.gave[k]) / (1.0 + self.hold[k])).min(1.0)) }
    /// What so much of it does for them.
    #[inline]
    pub fn good(&self, k: usize, n: f32) -> f32 { n * (NEEDS[k] / (1.0 + self.hold[k] + 0.5 * n)).max(self.worth[k] * LATER * ((1.0 + self.gave[k]) / (1.0 + self.hold[k])).min(1.0)) }
    #[inline]
    pub fn body(&self, k: usize) -> f32 { NEEDS[k] / (1.0 + self.hold[k]) }
    pub fn tie(&self, who: u32) -> Option<&Tie> { self.ties.iter().find(|t| t.who == who) }
    pub fn deal(&self, who: u32) -> f32 { self.tie(who).map_or(0.0, |t| t.deal) }
    pub fn tie_mut(&mut self, who: u32, now: i32) -> &mut Tie {
        let j = match self.ties.iter().position(|t| t.who == who) {
            Some(j) => j,
            None => {
                let j = (0..TIES).min_by(|&a, &b| { let f = |t: &Tie| if t.who == NOBODY { -1e9 } else { t.word.abs() + t.deal.abs() - LEARN * (now - t.at) as f32 }; f(&self.ties[a]).total_cmp(&f(&self.ties[b])) }).unwrap();
                self.ties[j] = Tie { who, at: now, ..NO_TIE };
                j
            }
        };
        &mut self.ties[j]
    }
}
