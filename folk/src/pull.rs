//! What one feels moves one's feet, and one's own mouth, also without a thought: towards what would feel better now, away from what feels worse. One sum for all feelings, the same with which a month feels (`a_month`).
//! It knows only what one senses at this moment, and that roughly. It doesn't look ahead, and it gives nobody anything. What one has learned goes before it.
use crate::{deed::*, given::*, mind::Around, place::*, world::*};
use earth::{body::*, luck::*};

impl World {
    /// How strongly hunger, tiredness, being alone and fear pull this one.
    pub fn pulls(&self, i: u32) -> [f32; 4] { std::array::from_fn(|k| self.way.pull * self.p[i as usize].heart[5 + k]) }
    /// What looks best around there for whoever lives in `home`: of this kind, or of anything. `hours`: how many are put in there. Seen roughly. (what an hour seems to bring with the way there, where, which)
    pub fn eyes(&self, l: &mut Luck, i: u32, home: u16, m: usize, what: Option<u8>, many: f32, hours: impl Fn(u16, usize) -> f32) -> Option<(f32, u16, usize)> {
        let arm = self.arm(i); let mut best: Option<(f32, u16, usize)> = None;
        for c in near_stretches(home) { let far = (1.0 - 2.0 * roams(c, home) / WALKS / 8.0).max(0.0); for (w, k) in self.cells[c as usize].wild.iter().enumerate() { if !k.open[m] || what.is_some_and(|x| x != k.kind) { continue; }
            let r = far * self.an_hour(c, w, m, hours(c, w), many, arm) * (ROUGHLY * l.bell()).exp(); if r > best.map_or(0.0, |b| b.0) { best = Some((r, c, w)); } } } best
    }
    /// How it would feel to live there now, as far as one senses it: hunger, tiredness, being alone, fear. How picked over it is one sees from last month.
    fn senses(&self, l: &mut Luck, i: u32, cell: u16, m: usize) -> [f32; 4] {
        let p = &self.p[i as usize]; let before = (m + 11) % 12; let r = self.eyes(l, i, cell, m, None, 1.0, |c, w| self.cells[c as usize].wild[w].last[before]).map_or(0.0, |x| x.0) * self.able(i, 0);
        let need = NEED * self.mouth(i); let lies = if cell == p.cell { if let Some(Spot::Heap(h)) = self.fire(i) { let x = &self.heaps[h as usize]; (x.much * self.mouth(i) / x.mouths.max(1.0)).min(need) } else { 0.0 } } else { 0.0 };
        let keeps = (FIRE + MOUTH + ORDER * p.size) * 30.4; let out = if r > 0.0 { ((need - lies) / r).min(DAY * 30.4 - keeps) } else { 0.0 }; let hungry = p.hungry * MENDS + (1.0 - ((lies + out * r) / NEED + p.gets) / self.whole(i)).max(0.0);
        let fear: f32 = self.cells[cell as usize].ready.iter().filter(|r| r.0 != i && self.p[r.0 as usize].on && self.against(r.0, &r.1, i, Spot::Place(cell))).map(|r| r.2 * (HURTS + DIES * FEAR)).sum();
        [-hurts(hungry, p.size), -tires(keeps + out, self.fresh(i)), -self.alone_at(i, cell), -fear]
    }
    /// Where one is drawn to, and how strongly. `away`: one goes in any case, only where to is open.
    pub fn drawn(&self, l: &mut Luck, i: u32, m: usize, away: bool) -> Option<(u16, f32)> {
        let home = self.p[i as usize].cell; let pull = self.pulls(i); let sum = |v: [f32; 4]| (0..4).map(|k| pull[k] * v[k]).sum::<f32>(); let here = if away { 0.0 } else { sum(self.senses(l, i, home, m)) };
        let mut there: Vec<u16> = cells_near(home, KNOWS).filter(|c| !self.cells[*c as usize].people.is_empty()).collect(); there.extend(near_stretches(home)); there.sort(); there.dedup(); there.retain(|c| *c != home);
        let mut best: Option<(u16, f32)> = None; for c in there { let x = sum(self.senses(l, i, c, m)) - here; if best.is_none_or(|b| x > b.1) { best = Some((c, x)); } } best
    }
    /// Has this one learned something that says where they are now: stay, stand ready, a certain place, a field where they live?
    fn bound(&self, i: u32, m: usize) -> bool {
        let p = &self.p[i as usize]; let is_here = |s: Spot| self.where_is(s) == p.cell; p.life.iter().any(|d| match d.verb { Verb::Stay => is_here(d.to) && d.at(m) && self.now(i, d), Verb::Press => is_here(d.from) && d.at(m) && self.now(i, d), Verb::Go => d.to == Spot::Place(p.cell) && d.at(m) && self.now(i, d), _ => [d.from, d.to].iter().any(|s| matches!(s, Spot::Field(_)) && is_here(*s)) })
    }
    /// Where somebody goes now who goes after nobody: where what they learned says; if it only says elsewhere, or says nothing, where they are drawn to.
    pub fn where_to(&self, l: &mut Luck, i: u32, m: usize) -> Option<u16> {
        let p = &self.p[i as usize]; let says = p.life.iter().find(|d| d.verb == Verb::Go && !d.after() && d.at(m) && self.now(i, d) && d.to != Spot::Place(p.cell)); let pull = self.way.pull > 0.0;
        match says.map(|d| d.to) { Some(Spot::Place(c)) => Some(c), Some(_) if pull => self.drawn(l, i, m, true).map(|x| x.0), Some(_) => Some(self.nearby(l, p.cell, KNOWS)), None if pull && !self.bound(i, m) => self.drawn(l, i, m, false).filter(|x| l.chance(1.0 - (-x.1.max(0.0)).exp())).map(|x| x.0), None => None }
    }
}
