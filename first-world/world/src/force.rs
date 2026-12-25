//! Taking what others have, being seen, getting it back, going out with friends, and fighting.
//! Nothing here says that anything belongs to anyone. People see who put a thing there,
//! and they are angry when something they counted on is gone.

use crate::deal::Good;
use crate::luck::Luck;
use crate::people::*;
use crate::plan::ripe_month;
use crate::things::*;
use crate::world::World;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, PartialOrd, Ord, Hash)]
pub enum Harm {
    /// helped themselves to what others keep
    Crossed,
    /// taken when nobody was meant to look
    Took,
    /// taken by those who were stronger
    Forced,
    /// did not do what they had said
    Failed,
    /// began to work ground that others had worked last
    Ground,
}
/// Something done to someone this month that at least the one it was done to knows of.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Deed {
    pub harm: Harm,
    pub doer: (u32, u32),
    pub to: (u32, u32),
    /// hours it cost the one it was done to
    pub hours: f32,
    /// who saw it, besides the two
    pub seen: bool,
    /// already made good by the doer
    pub settled: f32,
}

/// What was carried off: hours it was worth to the taker, and to the one who lost it.
#[derive(Clone, Copy, Default, Debug)]
pub struct Moved {
    pub won: f32,
    pub lost: f32,
    pub kg: f32,
}

/// Marks the heap of a group as the place something is taken from.
pub(crate) const HEAP: u32 = 1 << 30;
/// A taken animal is eaten at once.
const EATEN: u32 = NOBODY - 1;

/// What a death takes from those at home, in hours: half of what someone would still have worked in some thirty years
/// (the other half feeds themselves). People in poor lands today turn down dangers as if a life counted for even more.
const LIFE: f32 = 0.5 * 30.0 * 12.0 * 270.0;
const WOUND: f32 = 60.0;
/// Of so many wounds one kills. Most heal. With this, peoples without words to bind them lose about 5 in 1,000 a year, as measured ones do.
const DEADLY: f32 = 0.04;
/// How likely each one is wounded in a fight, on a side of so many homes that loses with this chance.
/// In a big fight only some come to blows; the losing side runs.
fn wounds(homes: usize, lose: f32) -> f32 {
    (3.0 / homes.max(1) as f32).min(1.0).sqrt() * (0.06 + 0.2 * lose)
}
/// What going into such a fight weighs for each grown one, in hours. Everybody has seen or heard how fights end.
pub(crate) fn peril(homes: usize, lose: f32) -> f32 {
    0.7 * wounds(homes, lose) * (DEADLY * LIFE + WOUND)
}
/// Others come and want what is worth so many hours. Do they fight for it, or let it go?
fn stands_firm(their_chance: f32, worth: f32, hands: f32, bold: f32) -> bool {
    (1.0 - their_chance) * worth > hands * peril(1, their_chance) * (1.5 - bold)
}

impl World {
    /// The fullest heap of the groups this hearth is in, if it lies where the hearth lives.
    fn heap_by(&self, o: &Hearth) -> Option<u32> {
        o.pacts.iter().copied().filter(|&p| self.pacts[p as usize].alive && self.pacts[p as usize].sq == o.sq).map(|p| (p, self.pacts[p as usize].food.iter().sum::<f32>())).filter(|x| x.1 > 10.0).max_by(|a, b| a.1.partial_cmp(&b.1).unwrap()).map(|x| x.0)
    }
    fn from_heap(&mut self, to: u32, g: u32, share: f32, kg: f32) -> Moved {
        let mut r = Moved::default();
        let mut kg = kg;
        for f in 0..self.foods.len() {
            let q = (self.pacts[g as usize].food[f] * share).min(kg);
            if q > 0.0 {
                self.pacts[g as usize].food[f] -= q;
                let h = &mut self.hearths[to as usize];
                h.food[f] += q;
                r.won += h.load_worth(f, q);
                r.kg += q;
                kg -= q;
            }
        }
        r.lost = r.won;
        r
    }
    /// Strength of a hearth if it comes to blows: grown people, their health and what is in their hands.
    pub fn might_of(&self, h: &Hearth) -> f32 {
        let arms = 1.0 + 0.6 * (h.own_speed[Task::Near as usize] / 0.35).min(3.0) + 0.6 * (h.own_speed[Task::Far as usize] / 0.35).min(3.0);
        h.who.iter().map(|&p| { let p = &self.people[p as usize]; let age = (self.month - p.born) as f32 / 12.0; if age < 13.0 { 0.0 } else { crate::body::strength(age) * p.health * if self.with_child(p) { 0.4 } else { 1.0 } } }).sum::<f32>() * arms
    }
    /// Whoever carries a child or nurses one cannot run and fight.
    fn with_child(&self, p: &Person) -> bool {
        p.woman && (p.due >= 0 || self.month - p.gave_birth < 18)
    }
    pub(crate) fn boldest(&self, h: &Hearth) -> f32 {
        h.who.iter().filter(|&&p| self.month - self.people[p as usize].born > 168).map(|&p| self.people[p as usize].bold).fold(0.0, f32::max)
    }
    /// Those nearby who would stand by this hearth, and how strong they are together.
    pub fn friends_at_hand(&self, slot: u32, against: u32) -> Vec<(u32, f32)> {
        let h = &self.hearths[slot as usize];
        let mut out = vec![];
        for t in &h.ties {
            if t.fond < 0.5 || t.slot == against {
                continue;
            }
            let o = &self.hearths[t.slot as usize];
            if !o.alive || o.id != t.id || self.land.km(o.sq as usize, h.sq as usize) > 7.5 {
                continue;
            }
            let back = o.tie(slot, h.id).map_or(0.0, |x| x.fond);
            let foe = o.tie(against, self.hearths[against as usize].id).map_or(0.0, |x| x.fond);
            if back > 0.4 && back > foe {
                out.push((t.slot, o.might * (back - foe.max(0.0)).min(1.0)));
            }
        }
        out
    }

    /// Friends, and those who gave their word.
    pub(crate) fn helpers(&self, slot: u32, against: u32, out: bool) -> Vec<(u32, f32)> {
        let mut v = self.friends_at_hand(slot, against);
        for x in self.sworn(slot, against, out) {
            match v.iter_mut().find(|y| y.0 == x.0) {
                Some(y) => y.1 = y.1.max(x.1),
                None => v.push(x),
            }
        }
        v
    }
    /// What they fear it would cost them to take from these others, in the open, something that is worth so many hours to those.
    pub(crate) fn trouble(&self, h: &Hearth, o: &Hearth, lost: f32) -> f32 {
        let fond = h.tie(o.slot, o.id).map_or(0.0, |t| t.fond.max(0.0));
        lost * (h.fear * (o.might / h.might.max(0.1)).clamp(0.3, 3.0) + 1.5 * fond) + self.pact_dread(h, o)
    }

    /// Everything of the month that people do to each other against their will.
    pub(crate) fn strife(&mut self, order: &[u32]) {
        self.deeds.clear();
        let crossed = std::mem::take(&mut self.crossed);
        for &i in order {
            if self.hearths[i as usize].alive {
                let x = self.might_of(&self.hearths[i as usize]);
                self.hearths[i as usize].might = x;
            }
        }
        for d in crossed {
            let there = |x: (u32, u32)| self.hearths[x.0 as usize].alive && self.hearths[x.0 as usize].id == x.1;
            if d.harm == Harm::Ground && there(d.doer) && there(d.to) {
                let mut l = self.luck(d.doer.1 as u64 ^ (d.to.1 as u64) << 32, 17);
                self.found_out(d.doer.0, d.to.0, d.harm, d.hours, &mut l);
            } else {
                self.deeds.push(d);
            }
        }
        // Whoever was told no goes to see to it.
        for (i, id, sq, more) in std::mem::take(&mut self.threats) {
            if self.hearths[i as usize].alive && self.hearths[i as usize].id == id {
                let mut l = self.luck(id as u64, 18);
                let bold = self.boldest(&self.hearths[i as usize]);
                self.go_out_and_take(i, &mut l, bold, Some((sq as usize, more)));
            }
        }
        for &i in order {
            if !self.hearths[i as usize].alive || self.hearths[i as usize].mouths <= 0.0 {
                continue;
            }
            let mut l = self.luck(self.hearths[i as usize].id as u64, 9);
            let bold = self.boldest(&self.hearths[i as usize]);
            let hungry = self.hearths[i as usize].fed < 0.95;
            if l.chance(0.15 + 0.5 * bold) {
                self.pilfer(i, &mut l, bold);
            }
            if l.chance((0.02 + 0.1 * bold) * if hungry { 3.0 } else { 1.0 }) {
                self.go_out_and_take(i, &mut l, bold, None);
            }
        }
    }

    /// Sees something at a neighbour's and thinks of taking it while nobody looks.
    fn pilfer(&mut self, slot: u32, l: &mut Luck, bold: f32) {
        let sq = self.hearths[slot as usize].sq as usize;
        let at = if self.here[sq].len() > 1 && l.chance(0.8) { sq } else {
            let near: Vec<usize> = self.land.near(sq).filter(|&j| !self.here[j].is_empty()).collect();
            match l.pick(&near) { Some(&j) => j, None => return }
        };
        let other = self.here[at][l.below(self.here[at].len())];
        if other == slot || !self.hearths[other as usize].alive {
            return;
        }
        let h = std::mem::take(&mut self.hearths[slot as usize]);
        let o = std::mem::take(&mut self.hearths[other as usize]);
        let m = self.month.rem_euclid(12) as usize;
        let fond = h.tie(other, o.id).map_or(0.0, |t| t.fond);
        // What would be worth it, how much, and how easily one is seen.
        let mut best: (f32, Good, f32, f32, u32) = (5.0, Good::Hands, 0.0, 0.0, NOBODY);
        if fond < 0.5 {
            let eyes = (0.6 + 0.08 * o.who.len() as f32).min(1.4);
            let watch = self.pact_watch(&o);
            // Many free hours make a saved hour worth less.
            let need = if h.fed < 0.95 { 1.6 } else { 1.0 - 0.5 * h.spare.clamp(0.0, 1.0) };
            let dread = h.fear * (o.might / h.might.max(0.1)).clamp(0.3, 3.0);
            let word = self.pact_dread(&h, &o);
            let far = if at == sq { 2.0 } else { 6.0 };
            let mut think = |v: f32, effort: f32, p: f32, g: Good, q: f32, patch: u32| {
                let p = (p * eyes + watch).clamp(0.08, 0.95);
                let score = v * need * (1.0 - 1.5 * fond.max(0.0)) - effort - far - p * (dread * v + word);
                if score > best.0 {
                    best = (score, g, q, p, patch);
                }
            };
            for f in 0..self.foods.len() {
                if o.food[f] > 5.0 {
                    let kg = (o.food[f] * 0.4).min(h.hands * 15.0);
                    think(h.load_worth(f, kg), 0.5, 0.5, Good::Food(f as u8), kg, NOBODY);
                }
            }
            if let Some(g) = self.heap_by(&o) {
                let p = &self.pacts[g as usize];
                if let Some(f) = (0..self.foods.len()).max_by(|&a, &b| (p.food[a] * h.dear[a]).partial_cmp(&(p.food[b] * h.dear[b])).unwrap()) {
                    let kg = (p.food[f] * 0.4).min(h.hands * 15.0);
                    // Many come and go there.
                    think(h.load_worth(f, kg), 0.5, 0.4, Good::Food(f as u8), kg, HEAP + g);
                }
            }
            for &p in &self.fields_at[at] {
                let q = &self.patches[p as usize];
                if q.by == o.id && q.ripe > 5.0 {
                    let Some(pt) = self.k.parts.iter().find(|x| x.plant == q.line.kind && self.k.food(x.stuff).cooked > 0.0) else { continue };
                    let f = self.food_of[pt.stuff as usize];
                    let per = 1.0 / (pt.hand * q.reaping(q.ripe / q.ha)).max(0.1);
                    let kg = q.ripe.min(30.0 / per).min(h.hands * 30.0);
                    think(h.load_worth(f as usize, kg), kg * per * (1.0 + q.fenced), 0.3 + 0.2 * q.fenced, Good::Food(f), kg, p);
                    break;
                }
            }
            for s in &o.herd {
                if s.n >= 2.0 {
                    let b = &self.k.beasts[s.kind as usize];
                    let meat = b.kg * b.meat * h.dear[self.food_of[self.k.meat as usize] as usize] * 0.6;
                    // Alive it stands in the open where everyone comes by, no two look the same, and some walk home again.
                    think(self.worth(&h, Good::Beast(s.kind), m), 1.0, 0.9, Good::Beast(s.kind), 1.0, NOBODY);
                    // Eaten at once it is gone, but a big one means blood, smoke and a feast.
                    think(meat, 1.0, 0.35 + 0.25 * (b.kg / 300.0).min(1.0), Good::Beast(s.kind), 1.0, EATEN);
                }
            }
            for _ in 0..3 {
                if let Some(g) = l.pick(&o.gear) {
                    if self.n.t.get(g.d).can.kg < 40.0 && g.n >= 0.5 {
                        let q = g.n.min(1.0);
                        think(self.worth(&h, Good::Thing(g.d), m) * q, 0.5, 0.5, Good::Thing(g.d), q, NOBODY);
                    }
                }
            }
        }
        self.hearths[slot as usize] = h;
        self.hearths[other as usize] = o;
        let (_, what, q, p, patch) = best;
        if what == Good::Hands || !l.chance(0.3 + 0.7 * bold) {
            return;
        }
        let moved = self.carry_off(slot, other, what, q, patch);
        if let Good::Beast(b) = what {
            self.log.beasts[(self.k.beasts[b as usize].pull < 1.0) as usize][14] += q as f64;
        }
        self.log.now.taken += 1;
        self.log.now.taken_hours += moved.lost;
        self.note_taking(0, slot, other, moved.lost);
        self.hearths[other as usize].hurt += 0.3 * moved.lost;
        self.hearths[slot as usize].loot += 0.3 * moved.won;
        if !l.chance(p) {
            // Nobody knows who it was.
            return;
        }
        self.log.now.seen += 1;
        self.found_out(slot, other, Harm::Took, moved.lost, l);
    }

    /// It is known who did it. Those who lost by it are angry, tell others, and may go and get it back.
    fn found_out(&mut self, slot: u32, other: u32, harm: Harm, lost: f32, l: &mut Luck) {
        let (hid, oid, month) = (self.hearths[slot as usize].id, self.hearths[other as usize].id, self.month);
        self.hearths[other as usize].feel(slot, hid, -0.2 - 0.3 * (lost / 100.0).min(1.0), -0.4, month);
        self.talk_about(other, slot, 0.05, 0.12, l);
        let mut deed = Deed { harm, doer: (slot, hid), to: (other, oid), hours: lost, seen: true, settled: 0.0 };
        // Anger: will they go and get it back?
        let anger = (lost / 30.0).min(2.0) * (0.3 + self.boldest(&self.hearths[other as usize]));
        let ours: f32 = self.hearths[other as usize].might + self.helpers(other, slot, false).iter().map(|x| x.1).sum::<f32>();
        let theirs: f32 = self.hearths[slot as usize].might + self.helpers(slot, other, false).iter().map(|x| x.1).sum::<f32>();
        let mut cost = 3.0;
        if ours * anger > theirs * 0.6 {
            let ask = lost * (1.0 + 0.5 * anger);
            let got = self.demand(other, slot, ask, ours, theirs, l);
            deed.settled = got.1;
            cost += got.0;
            self.log.now.back += (got.1 > 0.0) as u32;
        }
        let h = &mut self.hearths[slot as usize];
        h.fear += 0.3 * ((cost / lost.max(3.0)).min(10.0) - h.fear);
        h.feel(other, oid, -0.05, -0.05, month);
        self.deeds.push(deed);
    }

    /// For the record: how near do those stand to each other who take and who lose?
    fn note_taking(&mut self, how: usize, doer: u32, from: u32, lost: f32) {
        let (h, o) = (&self.hearths[doer as usize], &self.hearths[from as usize]);
        let (a, b) = (self.all_pacts(h), self.all_pacts(o));
        let both: Vec<u32> = a.iter().copied().filter(|x| b.contains(x)).collect();
        let near = if both.iter().any(|&g| self.pacts[g as usize].rules.iter().any(|r| r.act == crate::pact::Do::Leave)) { 0 } else if !both.is_empty() { 1 } else if h.sq == o.sq { 2 } else { 3 };
        self.log.takes[how][near][0] += 1.0;
        self.log.takes[how][near][1] += lost as f64;
    }

    /// Word gets round: those near think less of `about`, if they do not like them better than the one who tells.
    pub(crate) fn talk_about(&mut self, teller: u32, about: u32, fond: f32, trust: f32, l: &mut Luck) {
        let (sq, tid, aid, month) = (self.hearths[teller as usize].sq as usize, self.hearths[teller as usize].id, self.hearths[about as usize].id, self.month);
        for _ in 0..4 {
            let x = self.here[sq][l.below(self.here[sq].len().max(1)).min(self.here[sq].len() - 1)];
            if x == teller || x == about || !self.hearths[x as usize].alive {
                continue;
            }
            let h = &mut self.hearths[x as usize];
            let (a, b) = (h.tie(teller, tid).map_or(0.0, |t| t.trust), h.tie(about, aid).map_or(0.0, |t| t.trust));
            if a >= b {
                h.feel(about, aid, -fond, -trust, month);
            }
        }
    }

    /// Moves things from one hearth to another.
    pub(crate) fn carry_off(&mut self, to: u32, from: u32, what: Good, q: f32, patch: u32) -> Moved {
        let m = self.month.rem_euclid(12) as usize;
        let mut h = std::mem::take(&mut self.hearths[to as usize]);
        let mut o = std::mem::take(&mut self.hearths[from as usize]);
        let mut r = match what {
            Good::Food(f) => Moved { won: h.load_worth(f as usize, q), lost: o.loss_worth(f as usize, q), kg: 0.0 },
            _ => Moved { won: self.worth(&h, what, m) * q, lost: self.worth(&o, what, m) * q, kg: 0.0 },
        };
        match what {
            Good::Food(f) => {
                let f = f as usize;
                if patch != NOBODY && patch >= HEAP {
                    let p = &mut self.pacts[(patch - HEAP) as usize];
                    let kg = q.min(p.food[f]);
                    p.food[f] -= kg;
                    h.food[f] += kg;
                } else if patch != NOBODY {
                    let p = &mut self.patches[patch as usize];
                    let kg = q.min(p.ripe);
                    p.ripe -= kg;
                    let ha = p.ha;
                    p.tire(&self.k, kg / ha);
                    o.crop_lost += kg;
                    // What others took was not too much.
                    o.seen.ripe = (o.seen.ripe - kg).max(0.0);
                    h.lay_by(f, kg, 1.0);
                } else {
                    let kg = q.min(o.food[f]);
                    let all: f32 = o.food.iter().sum();
                    o.food[f] -= kg;
                    h.lay_by(f, kg, o.grew(f));
                    // What is gone counts as a share of one month's store, remembered over about two years (see `robbed`).
                    o.robbed += 0.04 * kg / all.max(1.0);
                }
            }
            Good::Beast(b) => {
                if let Some(s) = o.herd.iter_mut().find(|s| s.kind == b) {
                    let n = q.min(s.n);
                    let t = Stock { n, ..*s };
                    s.n -= n;
                    let x = &self.k.beasts[b as usize];
                    let meat = self.food_of[self.k.meat as usize] as usize;
                    r.lost = r.lost.max(n * x.kg * x.meat * 0.5 * o.dear[meat]);
                    if patch != EATEN && (h.herd.len() < 3 || h.herd.iter().any(|y| y.kind == b)) && crate::facts::has(h.facts, crate::facts::F::FedStay) {
                        self.log.beasts[(x.pull < 1.0) as usize][8] += n as f64;
                        h.add_stock(t);
                        h.stale = true;
                    } else {
                        self.log.beasts[(x.pull < 1.0) as usize][9] += n as f64;
                        h.food[meat] += n * x.kg * x.meat;
                        r.won = r.won.max(n * x.kg * x.meat * h.dear[meat]);
                    }
                    // Less than one that is left over is settled with the next month (see `herd`).
                    o.herd.retain(|s| s.n > 0.01);
                }
            }
            Good::Thing(d) => {
                let n = q.min(o.has(d));
                // To replace it takes what it costs.
                r.lost = r.lost.max(o.cost_of(d).min(300.0) * n);
                o.take_gear(d, n);
                h.give_gear(d, n);
            }
            _ => {}
        }
        self.hearths[to as usize] = h;
        self.hearths[from as usize] = o;
        r
    }

    /// Takes things worth about this many hours (to the one who gets them) from one hearth: what is easiest to carry first.
    /// Nobody can take half an ox: who wants half of what one is worth gets one half of the time.
    pub(crate) fn seize(&mut self, to: u32, from: u32, hours: f32, kg: f32, l: &mut Luck) -> Moved {
        let m = self.month.rem_euclid(12) as usize;
        let mut all = Moved::default();
        let mut kg = kg;
        let dice = l.unit();
        for _ in 0..8 {
            let left = hours - all.won;
            if left < 1.0 {
                break;
            }
            let (h, o) = (&self.hearths[to as usize], &self.hearths[from as usize]);
            let mut best: Option<(f32, Good, f32, f32)> = None;
            let mut put = |v: f32, w: f32, g: Good, q: f32| {
                // Value for its weight.
                let x = v / (w + 2.0);
                if v > 0.5 && q > 0.0 && best.map_or(true, |b| x > b.0) {
                    best = Some((x, g, q, w));
                }
            };
            for s in &o.herd {
                if s.n >= 1.0 {
                    let b = &self.k.beasts[s.kind as usize];
                    let v = self.worth(h, Good::Beast(s.kind), m).max(b.kg * b.meat * 0.5 * h.dear[self.food_of[self.k.meat as usize] as usize]);
                    let q = (left / v.max(1.0) + dice).floor().min(s.n.floor());
                    // Animals walk by themselves.
                    put(v * q, 3.0 * q, Good::Beast(s.kind), q);
                }
            }
            for f in 0..self.foods.len() {
                let v = h.dear[f] * h.plenty();
                let q = o.food[f].min(kg).min(left / v.max(1e-3));
                put(v * q, q, Good::Food(f as u8), q);
            }
            for g in &o.gear {
                let w = self.n.t.get(g.d).can.kg.max(0.1);
                let v = self.worth(h, Good::Thing(g.d), m);
                if w <= kg && v > 0.0 {
                    let q = g.n.min((left / v + dice).floor()).min(kg / w);
                    put(v * q, w * q, Good::Thing(g.d), q);
                }
            }
            let Some((_, g, q, w)) = best else { break };
            let r = self.carry_off(to, from, g, q, NOBODY);
            all.won += r.won.max(0.1);
            all.lost += r.lost;
            all.kg += w;
            kg -= w;
        }
        all
    }

    /// `who` comes with all their strength and asks for this much. Gives back what it cost the other in all, and what was handed over.
    pub(crate) fn demand(&mut self, who: u32, from: u32, hours: f32, ours: f32, theirs: f32, l: &mut Luck) -> (f32, f32) {
        let bold = self.boldest(&self.hearths[from as usize]);
        let (a, b, month) = (self.hearths[who as usize].id, self.hearths[from as usize].id, self.month);
        if ours > theirs * (0.4 + 1.2 * bold) {
            // They give in.
            let was = [self.log.beasts[0][8] + self.log.beasts[0][9], self.log.beasts[1][8] + self.log.beasts[1][9]];
            let r = self.seize(who, from, hours, 100.0, l);
            for i in 0..2 {
                self.log.beasts[i][15] += self.log.beasts[i][8] + self.log.beasts[i][9] - was[i];
            }
            self.hearths[from as usize].feel(who, a, -0.1, 0.0, month);
            (r.lost, r.won)
        } else {
            let friends: Vec<u32> = std::iter::once(who).chain(self.helpers(who, from, false).iter().map(|x| x.0)).collect();
            let foes: Vec<u32> = std::iter::once(from).chain(self.helpers(from, who, false).iter().map(|x| x.0)).collect();
            let (won, hurt_a, hurt_b) = self.clash(&friends, &foes, ours, theirs, l);
            let _ = hurt_a;
            self.hearths[from as usize].feel(who, a, -0.3, -0.1, month);
            self.hearths[who as usize].feel(from, b, -0.3, -0.1, month);
            if won && self.hearths[from as usize].alive && self.hearths[who as usize].alive {
                let r = self.seize(who, from, hours * 1.5, 100.0, l);
                (r.lost + hurt_b, r.won)
            } else {
                (hurt_b, 0.0)
            }
        }
    }

    /// A fight. Did the first side win, and hours lost through wounds on both sides.
    pub(crate) fn clash(&mut self, a: &[u32], b: &[u32], sa: f32, sb: f32, l: &mut Luck) -> (bool, f32, f32) {
        self.log.now.fights += 1;
        let p = sa * sa / (sa * sa + sb * sb).max(1e-6);
        let won = l.chance(p);
        let mut hurt = [0.0, 0.0];
        for (side, list) in [a, b].into_iter().enumerate() {
            let danger = wounds(list.len(), if side == 0 { 1.0 - p } else { p }) * if (side == 0) == won { 0.7 } else { 1.3 };
            for &x in list {
                for i in self.hearths[x as usize].who.clone() {
                    let (age, stays) = { let q = &self.people[i as usize]; ((self.month - q.born) / 12, self.with_child(q)) };
                    if age < 14 || age > 60 || stays || !l.chance(danger) {
                        continue;
                    }
                    // Most wounds heal. With this, peoples without words to bind them lose about 5 in 1,000 a year, as measured ones do.
                    if l.chance(DEADLY) {
                        hurt[side] += LIFE;
                        self.log.now.killed += 1;
                        self.log.now.died += 1;
                        self.gone(i);
                    } else {
                        hurt[side] += WOUND;
                        let q = &mut self.people[i as usize];
                        q.health = (q.health - 0.35).max(0.05);
                    }
                }
            }
        }
        (won, hurt[0], hurt[1])
    }

    /// What a hearth can carry away, in kg.
    fn can_carry(&self, h: &Hearth) -> f32 {
        25.0 * h.hands + if crate::facts::has(h.facts, crate::facts::F::BeastsPull) { h.herd.iter().map(|x| x.n * self.k.beasts[x.kind as usize].pull * 60.0).sum::<f32>() } else { 0.0 }
    }
    /// What lies in store and stands about at this hearth, as `h` sees it: hours' worth of food, kg of it, and hours' worth of animals.
    fn looks_rich(&self, h: &Hearth, o: &Hearth) -> (f32, f32, f32) {
        ((0..self.foods.len()).map(|f| o.food[f] * h.dear[f]).sum(), o.food.iter().sum(), o.herd.iter().map(|s| s.n * self.worth(h, Good::Beast(s.kind), 0).max(5.0)).sum())
    }

    /// Goes out with friends to take from others openly, one home after the other, as long as it seems worth it and there are
    /// hands to carry. How far they go is only a matter of hours. Everyone takes what they can get hold of.
    /// `to`: a place they have threatened, and what it would bring them in a year if their word counted there.
    fn go_out_and_take(&mut self, slot: u32, l: &mut Luck, bold: f32, to: Option<(usize, f32)>) {
        let home = self.hearths[slot as usize].sq as usize;
        let mut spots: Vec<usize> = vec![];
        if let Some((s, _)) = to {
            spots.extend([s; 6]);
        } else {
            let around: Vec<usize> = std::iter::once(home).chain(self.land.near(home)).filter(|&s| !self.here[s].is_empty()).collect();
            for _ in 0..4 {
                let Some(&s) = l.pick(&around) else { break };
                let s = if l.chance(0.3) { let far: Vec<usize> = self.land.near(s).filter(|&j| !self.here[j].is_empty()).collect(); l.pick(&far).copied().unwrap_or(s) } else { s };
                spots.push(s);
            }
            // They also think of places further off that they have heard of or where they know someone.
            let h = &self.hearths[slot as usize];
            spots.push(h.round[l.below(12)].0 as usize);
            if let Some(t) = l.pick(&h.ties) {
                let o = &self.hearths[t.slot as usize];
                if o.alive && o.id == t.id {
                    spots.push(o.sq as usize);
                }
            }
        }
        let mut target: (f32, u32) = (0.0, NOBODY);
        for s in spots {
            if self.here[s].is_empty() {
                continue;
            }
            let t = self.here[s][l.below(self.here[s].len())];
            let o = &self.hearths[t as usize];
            let h = &self.hearths[slot as usize];
            if t == slot || !o.alive || h.tie(t, o.id).map_or(0.0, |x| x.fond) > 0.15 {
                continue;
            }
            // How rich do they look, and how weak? And is it far?
            let rich = self.looks_rich(h, o);
            let v = (rich.0 + rich.2) / (1.0 + o.might) / (1.0 + self.land.km(home, s) / 40.0);
            if v > target.0 {
                target = (v, t);
            }
        }
        let t = target.1;
        if t == NOBODY {
            return;
        }
        let at = self.hearths[t as usize].sq as usize;
        let km = self.land.km(home, at);
        // Hours it takes each of them, there and back.
        let toll = 4.0 + 0.5 * km;
        // All who live there, and what a few of them seem to have.
        let mut prey: Vec<u32> = self.here[at].iter().copied().filter(|&x| x != t && x != slot && { let o = &self.hearths[x as usize]; o.alive && self.hearths[slot as usize].tie(x, o.id).map_or(0.0, |y| y.fond) <= 0.15 }).collect();
        prey.push(t);
        let n = prey.len();
        prey.swap(0, n - 1);
        let mut seen = [0.0f32; 3];
        for i in 0..n.min(5) {
            let x = self.looks_rich(&self.hearths[slot as usize], &self.hearths[prey[i * n / n.min(5)] as usize]);
            seen = [seen[0] + x.0, seen[1] + x.1, seen[2] + x.2];
        }
        let some = n.min(5) as f32;
        let (each, all_kg, all_beasts) = ((seen[0] + seen[2]) / some, seen[1] / some * n as f32, seen[2] / some * n as f32);
        let for_kg = seen[0] / seen[1].max(1.0);

        // Who comes along? Those who are fond of them and have time, and those who gave their word, if they keep it.
        let mut band = vec![slot];
        let mut ours = self.hearths[slot as usize].might;
        for (f, s) in self.friends_at_hand(slot, t) {
            let o = &self.hearths[f as usize];
            if o.spare > 0.1 && l.chance(0.3 + 0.7 * self.boldest(o)) && self.hearths[t as usize].tie(f, o.id).map_or(0.0, |x| x.fond) < 0.3 {
                band.push(f);
                ours += s;
            }
        }
        let called = self.called(slot, t, true);
        let wall = crate::pact::wall_help(self.works[at][0]);
        let strength = |w: &World, t: u32, beaten: &[u32]| (w.hearths[t as usize].might + w.helpers(t, slot, false).iter().filter(|x| !beaten.contains(&x.0)).map(|x| x.1 * 0.8).sum::<f32>()) * wall;
        let theirs = strength(self, t, &[]);
        let mut word: Vec<(u32, usize, bool)> = vec![];
        {
            let hope = ours + called.iter().filter(|x| !band.contains(&x.0)).map(|x| x.1).sum::<f32>();
            let p = hope * hope / (hope * hope + theirs * theirs).max(1e-6);
            let many = band.len() + called.len();
            for &(x, s, g, r) in &called {
                if band.contains(&x) {
                    word.push((g, r, true));
                    continue;
                }
                let o = &self.hearths[x as usize];
                let gain = p * (for_kg * self.can_carry(o).min(all_kg / many as f32) * o.plenty() + all_beasts / many as f32);
                let risk = o.hands * (toll * (1.0 - 0.7 * o.spare.clamp(0.0, 1.0)) + 0.4 * peril(many, 1.0 - p) * (1.5 - self.boldest(o)));
                let goes = self.will(&self.pacts[g as usize], x, risk - gain);
                word.push((g, r, goes));
                if goes {
                    band.push(x);
                    ours += s;
                }
            }
        }
        // Each of them thinks of what they can carry home themselves, on top of what lies there, and of what it may cost them.
        let p = ours * ours / (ours * ours + theirs * theirs).max(1e-6);
        let h = &self.hearths[slot as usize];
        let o = &self.hearths[t as usize];
        let kg = self.can_carry(h).min(all_kg / band.len() as f32);
        let kcal = (0..self.foods.len()).map(|f| o.food[f] * h.ready.get(f).map_or(0.0, |r| r.kcal)).sum::<f32>() / o.food.iter().sum::<f32>().max(1.0);
        let worth = for_kg * kg * h.plenty_with(kg * kcal) + all_beasts / band.len() as f32;
        let common = self.heap_by(o).map_or(0.0, |g| { let p = &self.pacts[g as usize]; let all: f32 = p.food.iter().sum(); (0..self.foods.len()).map(|f| p.food[f] * h.dear[f]).sum::<f32>() * (self.can_carry(h) / all.max(1.0)).min(1.0 / band.len() as f32) * h.plenty() });
        let worth = worth.max(common);
        // Will it come to blows? They put themselves in the others' place. Some of them may not come back.
        let fight = if stands_firm(p, each.max(common), o.hands, 0.5) { 0.9 } else { 0.15 };
        let cost = h.hands * (toll + fight * peril(band.len(), 1.0 - p) * (1.5 - bold)) + self.pact_dread(h, o) * 0.8;
        let need = if h.fed < 0.95 { 1.6 } else { 1.0 - 0.5 * h.spare.clamp(0.0, 1.0) };
        if p * (worth * h.raid * need * h.way_of(crate::habits::TAKE) + to.map_or(0.0, |x| x.1)) < cost * 1.2 + 10.0 {
            return;
        }

        // They go.
        self.log.now.raids += 1;
        self.log.now.raid_far = self.log.now.raid_far.max(km);
        self.log.now.raid_most = self.log.now.raid_most.max(band.len() as u32);
        for (g, r, goes) in word {
            if let Some(k) = self.pacts[g as usize].kept.get_mut(r) {
                k[!goes as usize] += 1.0;
            }
            if goes {
                self.pacts[g as usize].did += toll;
            }
        }
        let month = self.month;
        let hid = self.hearths[slot as usize].id;
        let mut load: Vec<f32> = band.iter().map(|&x| self.can_carry(&self.hearths[x as usize])).collect();
        let mut got = vec![0.0f32; band.len()];
        for &x in &band {
            let h = &mut self.hearths[x as usize];
            h.helped -= toll * h.hands;
        }
        let full: f32 = load.iter().sum();
        let mut beaten: Vec<u32> = vec![];
        let mut hurt = 0.0;
        for (i, &t) in prey.iter().enumerate() {
            let alive = |w: &World, x: u32| w.hearths[x as usize].alive;
            let free: f32 = load.iter().sum();
            if !alive(self, slot) || free < 0.1 * full {
                break;
            }
            if !alive(self, t) || band.contains(&t) {
                continue;
            }
            let theirs = strength(self, t, &beaten);
            let ours = if i == 0 { ours } else { band.iter().filter(|&&x| alive(self, x)).map(|&x| self.might_of(&self.hearths[x as usize])).sum() };
            let p = ours * ours / (ours * ours + theirs * theirs).max(1e-6);
            let (h, o) = (&self.hearths[slot as usize], &self.hearths[t as usize]);
            let rich = self.looks_rich(h, o);
            let heap = self.heap_by(o);
            let lose = (rich.0 + rich.2).max(heap.map_or(0.0, |g| (0..self.foods.len()).map(|f| self.pacts[g as usize].food[f] * h.dear[f]).sum()));
            if i > 0 {
                // On to the next one?
                let there = lose * (free / rich.1.max(1.0)).min(1.0) * h.plenty() / band.len() as f32;
                let fight = if stands_firm(p, lose, o.hands, 0.5) { 0.9 } else { 0.15 };
                let cost = h.hands * (0.5 + fight * peril(band.len(), 1.0 - p) * (1.5 - bold)) + self.pact_dread(h, o) * 0.8 / band.len() as f32;
                if p * there * h.raid * need * h.way_of(crate::habits::TAKE) < 1.2 * cost + 1.0 {
                    continue;
                }
            }
            let mut won = true;
            if stands_firm(p, lose, o.hands, self.boldest(o)) {
                let mut foes = vec![t];
                for x in self.helpers(t, slot, false) {
                    if !beaten.contains(&x.0) && !band.contains(&x.0) {
                        foes.push(x.0);
                    }
                }
                for (x, _, g, r) in self.called(t, slot, false) {
                    if foes.contains(&x) {
                        if let Some(k) = self.pacts[g as usize].kept.get_mut(r) {
                            k[0] += 0.3;
                        }
                        self.pacts[g as usize].did += 3.0;
                    }
                }
                let us: Vec<u32> = band.iter().copied().filter(|&x| alive(self, x)).collect();
                let r = self.clash(&us, &foes, ours, theirs, l);
                hurt += r.1;
                won = r.0;
                beaten.extend(foes);
            }
            let mut lost = 0.0;
            if won {
                self.log.now.raid_homes += 1;
                // Whoever is strong and quick gets there first.
                let mut turn: Vec<(f32, usize)> = band.iter().enumerate().map(|(j, &x)| (self.hearths[x as usize].might * l.unit(), j)).collect();
                turn.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
                for (_, j) in turn {
                    let x = band[j];
                    if !alive(self, x) || load[j] < 1.0 {
                        continue;
                    }
                    if let Some(g) = heap {
                        let r = self.from_heap(x, g, 1.0, load[j]);
                        load[j] -= r.kg;
                        got[j] += r.won;
                        lost += r.lost;
                    }
                    if alive(self, t) && load[j] >= 1.0 {
                        let r = self.seize(x, t, 1e6, load[j], l);
                        load[j] = (load[j] - r.kg).max(0.0);
                        got[j] += r.won;
                        lost += r.lost;
                    }
                }
            }
            self.log.now.raid_hours += lost;
            self.note_taking(1, slot, t, lost);
            let oid = self.hearths[t as usize].id;
            if alive(self, t) {
                for &x in &band {
                    if alive(self, x) {
                        let id = self.hearths[x as usize].id;
                        self.hearths[t as usize].feel(x, id, -0.8, -0.6, month);
                        self.hearths[x as usize].feel(t, oid, -0.2, 0.0, month);
                    }
                }
                let o = &mut self.hearths[t as usize];
                o.scare = 1.0;
                o.hurt += 0.3 * lost + 20.0;
                o.band += 0.3 * (ours - o.band);
                if alive(self, slot) {
                    self.talk_about(t, slot, 0.15, 0.2, l);
                }
            }
            self.deeds.push(Deed { harm: Harm::Forced, doer: (slot, hid), to: (t, oid), hours: lost, seen: true, settled: 0.0 });
            if !won {
                break;
            }
        }
        // How did it turn out for each of them, against what they had hoped?
        let hurt = hurt / band.len() as f32;
        for (j, &x) in band.iter().enumerate() {
            if !self.hearths[x as usize].alive {
                continue;
            }
            let real = ((got[j] - hurt) / (worth * p).max(20.0)).clamp(-1.0, 2.0);
            let h = &mut self.hearths[x as usize];
            h.loot += 0.3 * got[j];
            h.raid = (h.raid + 0.25 * (real - h.raid)).clamp(0.05, 1.5);
            for &y in band.iter().take(30) {
                if x != y && self.hearths[y as usize].alive {
                    let id = self.hearths[y as usize].id;
                    self.hearths[x as usize].feel(y, id, 0.03, 0.03, month);
                }
            }
        }
    }

    /// At harvest time they see how much of it was gone.
    pub(crate) fn count_crop(&self, h: &mut Hearth, stood: f32) {
        let share = (h.crop_lost / stood.max(1.0)).clamp(0.0, 1.0);
        h.safe += 0.3 * ((1.0 - share) * 0.95 - h.safe);
        h.crop_lost = 0.0;
        let _ = ripe_month;
    }
}
