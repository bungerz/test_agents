//! Marks. A head can let a scratch stand for a thought: one stroke for one basket, a sign for a neighbour.
//! Nobody has to. The first ones cost little and say little; to say more takes more signs, and those take years to learn.
//! Which signs mean what is only good among those who know the same ones.

use crate::facts::{has, F};
use crate::habits::SIGNS;
use crate::ideas::IdeaId;
use crate::luck::Luck;
use crate::people::*;
use crate::world::World;
use serde::{Deserialize, Serialize};

/// Hours to learn one sign from someone who knows it.
const LEARN: f32 = 1.2;
/// Most ways one home keeps on marks.
const NOTES: usize = 150;

/// One set of signs, as some people use it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Hand {
    pub parent: u32,
    pub since: i32,
    pub sq: u16,
    /// what it could say so far: 1 how many, 2 who and what, 3 anything
    pub said: u8,
}

/// What this many signs can say: how many, who and what, anything at all (0 to 1 each).
/// A sign for every word takes hundreds. Once people see that a sign can stand for a sound, some thirty do.
pub fn can_say(signs: f32, know: crate::facts::Facts) -> [f32; 3] {
    let all = if has(know, F::SignSounds) { ((signs - 20.0) / 10.0).clamp(0.0, 1.0) } else { ((signs - 150.0) / 350.0).clamp(0.0, 1.0) };
    [(signs / 4.0).min(1.0), ((signs - 4.0) / 40.0).clamp(0.0, 1.0).max(all), all]
}

impl Hearth {
    /// How many others they can keep in mind, one by one.
    pub fn most_ties(&self) -> usize {
        let [n, who, _] = can_say(self.signs, self.facts);
        40 + (10.0 * n + 50.0 * who) as usize
    }
}

impl World {
    /// More to remember than heads hold? 0 not at all, 1 a good deal.
    fn need_marks(&self, h: &Hearth) -> f32 {
        let owing = h.ties.iter().filter(|t| t.owes.abs() > 1.0).count() as f32;
        let mut need = ((owing - 6.0) / 20.0).clamp(0.0, 1.0);
        for &g in &h.pacts {
            let p = &self.pacts[g as usize];
            // Whoever speaks for many has to know who gave and who did not.
            if p.first.and_then(|f| p.who.get(f as usize)).map_or(false, |m| !m.group && m.slot == h.slot) {
                need = need.max(((p.who.len() as f32 - 25.0) / 60.0).clamp(0.0, 1.0));
            }
        }
        need
    }

    /// Every month: a new sign where one is missed, the young learn, and what is worth keeping is put down.
    pub(crate) fn marks(&mut self, h: &mut Hearth, left: &mut f32, l: &mut Luck) {
        if *left < 5.0 || self.knobs.still {
            return;
        }
        let need = self.need_marks(h);
        if h.hand == 0 {
            if need > 0.0 && l.chance(0.003 * need * self.knobs.wonder) {
                // One stroke for each, so as not to forget.
                if let Some(p) = self.someone(h, l) {
                    let hand = self.new_hand(0, h.sq);
                    let x = &mut self.people[p as usize];
                    x.hand = hand;
                    x.signs = 2;
                    self.know_signs(h);
                    *left -= 4.0;
                }
            }
            return;
        }
        let [_, _, all] = can_say(h.signs, h.facts);
        let hours = (1.5 * h.way_of(SIGNS) * (need + all).min(1.0).max(0.1)).min(0.3 * *left);
        if hours < 0.05 {
            return;
        }
        *left -= hours;
        let mut time = hours;
        // Those who know fewer learn from who knows more, here or from others they met.
        let top = h.signs.max(h.met_signs);
        h.met_signs *= 0.99;
        for &p in &h.who {
            let x = &mut self.people[p as usize];
            if self.month - x.born < 6 * 12 || time <= 0.0 {
                continue;
            }
            if x.hand != h.hand {
                x.hand = h.hand;
                x.signs = 0;
            }
            let want = top - x.signs as f32;
            if want >= 1.0 {
                let n = (time / LEARN).min(want);
                let n = n.floor() + l.chance(n.fract()) as i32 as f32;
                x.signs += n as u16;
                time -= n * LEARN;
            }
        }
        // A thought that no sign stands for yet.
        if need > 0.0 && l.chance(0.12 * need * (time / hours)) {
            if let Some(&p) = h.who.iter().max_by_key(|&&p| self.people[p as usize].signs) {
                if (self.people[p as usize].signs as f32) >= top - 1.0 && self.people[p as usize].signs < 900 {
                    self.people[p as usize].signs += 1;
                }
            }
        }
        self.know_signs(h);
        // What they know how to make, put down for later and for others.
        if all >= 1.0 && time > 0.5 {
            h.notes.retain(|_| !l.chance(1.0 / 720.0));
            let n = (time / 1.5).min(4.0);
            for _ in 0..l.count(n) {
                if let Some(&i) = l.pick(&h.ways) {
                    if h.notes.len() < NOTES && !h.notes.contains(&i) {
                        h.notes.push(i);
                    }
                }
            }
        }
        let said = { let [a, b, c] = can_say(h.signs, h.facts); if c >= 1.0 { 3 } else if b >= 1.0 { 2 } else { (a >= 1.0) as u8 } };
        let x = &mut self.hands[h.hand as usize - 1];
        if said > x.said {
            x.said = said;
            self.log.events.push((self.month, h.sq, crate::log::Event::Marks { hand: h.hand, said }));
        }
    }

    fn new_hand(&mut self, parent: u32, sq: u16) -> u32 {
        self.hands.push(Hand { parent, since: self.month, sq, said: 0 });
        self.hands.len() as u32
    }

    /// The most signs anyone at home knows, of the set they use.
    pub(crate) fn know_signs(&self, h: &mut Hearth) {
        let mut best = (0u16, 0u32);
        for &p in &h.who {
            let x = &self.people[p as usize];
            if x.hand != 0 && (x.signs > best.0 || best.1 == 0) {
                best = (x.signs, x.hand);
            }
        }
        h.hand = best.1;
        h.signs = best.0 as f32;
    }

    /// Sees the marks of another home. Signs that say more, or that more people know, win.
    pub(crate) fn see_marks(&mut self, h: &mut Hearth, o: &Hearth, l: &mut Luck) {
        if o.hand == 0 {
            return;
        }
        if h.hand == o.hand {
            h.met_signs = h.met_signs.max(o.signs);
            // What stands there in signs they know can be taken over without mistakes.
            if !o.notes.is_empty() && can_say(h.signs, h.facts)[2] >= 1.0 && l.chance(0.5 * self.knobs.learn) {
                for _ in 0..4 {
                    let i: IdeaId = o.notes[l.below(o.notes.len())];
                    if h.notes.len() < NOTES && !h.notes.contains(&i) {
                        h.notes.push(i);
                        h.stale = true;
                    }
                }
            }
            return;
        }
        let need = self.need_marks(h);
        let better = o.signs > 1.3 * h.signs + 3.0;
        if l.chance(self.knobs.learn * if h.hand == 0 { 0.02 + 0.3 * need } else if better { 0.05 } else { 0.0 }) {
            if let Some(p) = self.someone(h, l) {
                // Now and then they make it their own, a little different.
                let hand = if l.chance(0.004) { self.new_hand(o.hand, h.sq) } else { o.hand };
                let x = &mut self.people[p as usize];
                x.hand = hand;
                x.signs = 1;
                h.hand = hand;
                h.signs = 1.0;
                h.met_signs = o.signs;
                h.notes.clear();
            }
        }
    }
}
