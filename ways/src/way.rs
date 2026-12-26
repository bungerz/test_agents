//! A way of doing things: a small scene with empty places. There are no kinds of ways and none has a name.

use std::collections::HashMap;

/// Things and marks alike. Which ones there are is the business of the world's law.
pub type Kind = u16;
pub const NONE: Kind = u16::MAX;
/// In a step: whatever of theirs helps most.
pub const ANY: Kind = u16::MAX - 1;
pub type WayId = u32;

/// What a body can do. Nature answers what comes of it.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Deed {
    /// fetch from the land
    Get,
    /// do something to a thing, perhaps with another
    Work,
    /// lay into the ground, and pick up again what lies there
    Lay, Pick,
    Give, Take, Strike,
    /// say of somebody that they are something, or that they no longer are
    Mark, Unmark,
    /// show somebody how something is done; put that on a thing; learn it from a thing
    Show, Write, Read,
    /// go and live where somebody lives, or (to oneself) where nobody does
    Go,
}
pub const DEEDS: [Deed; 13] = [Deed::Get, Deed::Work, Deed::Lay, Deed::Pick, Deed::Give, Deed::Take, Deed::Strike, Deed::Mark, Deed::Unmark, Deed::Show, Deed::Write, Deed::Read, Deed::Go];

/// Whom one thinks of, seen from the first place.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Near { Anyone, Camp, Close, Angry }

/// Who can take a place.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Who { pub near: Near, pub holds: Kind, pub lacks: Kind }
pub const ME: Who = Who { near: Near::Anyone, holds: NONE, lacks: NONE };

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Step {
    /// which places do it, one bit each
    pub by: u8,
    pub deed: Deed,
    pub what: Kind,
    pub with: Kind,
    pub to: u8,
    pub n: u8,
    /// in the same moment as the step before: nobody can walk off in between
    pub once: bool,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Way {
    /// only where nobody in the camp bears this
    pub unless: Kind,
    pub who: Vec<Who>,
    pub steps: Vec<Step>,
}
pub const PLACES: usize = 4;
pub const STEPS: usize = 8;

impl Way {
    /// Does this place do anything? Whoever does nothing is not asked.
    pub fn acts(&self, p: usize) -> bool { self.steps.iter().any(|s| s.by >> p & 1 == 1) }
    /// Leaves out what makes no difference to what is done, so that the same way is not taken for two.
    pub fn plain(&mut self) {
        for (j, s) in self.steps.iter_mut().enumerate() {
            if j == 0 { s.once = false; }
            if !matches!(s.deed, Deed::Get | Deed::Work | Deed::Write) { s.with = NONE; }
            if matches!(s.deed, Deed::Show | Deed::Go | Deed::Strike) { s.what = ANY; }
            if matches!(s.deed, Deed::Get | Deed::Work | Deed::Write | Deed::Read | Deed::Lay | Deed::Pick) && s.by != 0 { s.to = s.by.trailing_zeros() as u8; }
            if matches!(s.deed, Deed::Write | Deed::Read | Deed::Go | Deed::Strike | Deed::Mark | Deed::Unmark) { s.n = 1; }
        }
    }
    pub fn fine(&self) -> bool {
        let n = self.who.len();
        n >= 1 && n <= PLACES && !self.steps.is_empty() && self.steps.len() <= STEPS
            && self.steps.iter().all(|s| s.by != 0 && (s.by >> n) == 0 && (s.to as usize) < n && s.n > 0)
            && (0..n).all(|p| self.acts(p) || self.steps.iter().any(|s| s.to as usize == p))
            && self.steps.iter().all(|s| !matches!(s.deed, Deed::Give | Deed::Take | Deed::Strike | Deed::Show) || s.by >> s.to & 1 == 0)
    }
}

/// All ways anybody ever thought of, each kept once.
#[derive(Default)]
pub struct Ways { pub all: Vec<Way>, find: HashMap<Way, WayId> }
impl Ways {
    pub fn id(&mut self, w: Way) -> WayId {
        if let Some(&i) = self.find.get(&w) { return i; }
        let i = self.all.len() as WayId;
        self.all.push(w.clone());
        self.find.insert(w, i);
        i
    }
}
