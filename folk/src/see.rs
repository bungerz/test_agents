//! What somebody can see, as it goes into their head: how it looks here, deeds, how somebody stands to them. Nothing about what any of it is good for, or what will come of it.
use crate::{deed::*, given::*, lived::*, mind::Around, place::*, world::*};
use earth::luck::*;

/// What those in one place do, as one of them sees it: deeds that touch what this one uses, the rest, and those that wait for what somebody does.
pub struct Near { mine: Others, n: f32, rest: Others, m: f32, waits: Vec<(u32, Deed, bool)> }
fn some(x: f32) -> f32 { (1.0 + x.max(0.0)).ln() }

impl World {
    /// How it looks to i in this place, with this life.
    pub fn sees(&self, i: u32, cell: u16, life: &[Deed]) -> [f32; SEES] {
        let p = &self.p[i as usize]; let c = &self.cells[cell as usize]; let m = self.month as usize % 12; let a = m as f32 / 12.0 * std::f32::consts::TAU; let food = self.meals(i, life).first().map_or(0.0, |h| self.lies(Spot::Heap(*h)));
        let stands: f32 = { let mut f: Vec<u32> = life.iter().flat_map(|d| [d.from, d.to]).filter_map(|s| if let Spot::Field(f) = s { Some(f) } else { None }).filter(|f| *f != NEW).collect(); f.sort(); f.dedup(); f.iter().map(|f| self.fields[*f as usize].stands / NEED + self.fields[*f as usize].sown).sum() };
        let wild: f32 = self.cells[stretch_of(cell) as usize].wild.iter().filter(|w| w.open[m]).map(|w| w.had / NEED).sum();
        [a.sin(), a.cos(), some(food), p.hungry, some(p.hurt), 0.5 * some(c.people.len() as f32), 0.5 * p.follow, self.strong(i), self.skilled(i, 1), some(self.arm(i)), some(p.dear.iter().filter(|d| self.p[d.0 as usize].on && self.p[d.0 as usize].cell == cell).map(|d| d.1).sum::<f32>()), some(stands), 0.3 * some(wild), some(self.made[p.hands[0] as usize].digs), self.made[p.hands[2] as usize].keeps]
    }
    /// One deed of `o`, as `i` sees it, who lives in `cell`, eats at `fire` and would live like this.
    fn seen(&self, i: u32, o: u32, d: &Deed, cell: u16, fire: Option<Spot>, life: &[Deed]) -> OneDeed {
        let mut u = [0.0; DEED]; let kind = |s: Spot| match s { Spot::None => 0, Spot::Wild(_) => 1, Spot::Field(_) => 2, Spot::Heap(_) => 3, Spot::Place(_) => 4, Spot::Body(_) => 5 }; let is_new = |s: Spot| matches!(s, Spot::Heap(NEW) | Spot::Field(NEW));
        u[0] = 1.0; u[1 + d.verb as usize] = 1.0; u[6 + kind(d.from)] = 1.0; u[12 + kind(d.to)] = 1.0; for (k, s) in [d.from, d.to].into_iter().enumerate() { if s != Spot::None && Some(s) == fire { u[18 + k] = 1.0; } if is_new(s) { u[22 + k] = 1.0; } }
        if let Spot::Body(b) = d.to { if b == i { u[20] = 1.0; } else if b != NEW { u[21] = 0.3 + self.dear(i, b); } }
        let a = d.month as f32 / 12.0 * std::f32::consts::TAU; let part = 1.0 - d.lasts as f32 / 12.0; u[24] = a.sin() * part; u[25] = a.cos() * part; u[26] = d.lasts as f32 / 12.0; u[27] = some(d.much) * if d.much > 5.0 { 0.4 } else { 1.0 }; if d.till.is_finite() { u[28] = some(d.till); u[29] = 1.0; }
        for (at, c) in [(30, &d.when), (35, &d.whom)] { let side = if c.above { 1.0 } else { -1.0 }; let k = match (at, c.see) { (_, See::Any) => continue, (30, See::Hungry) => 0, (30, See::Lies) => 1, (30, See::People) => 2, (30, _) => 3, (_, See::Close) => 0, (_, See::PutIn) => 1, (_, See::Here) => 2, _ => 3 }; u[at + k] = side; u[at + 4] = some(c.x); }
        u[40] = d.dares as u8 as f32; u[41] = (d.told != 0) as u8 as f32; if d.what > 0 { for k in 0..4 { u[43 + k] = 0.5 * fixed_bell(77, d.what as u64, k as u64); } }
        let at = self.where_is(d.from).min(self.where_is(d.to)); if at != u16::MAX { u[47] = 0.3 * apart(at, cell); } if d.verb == Verb::Press && o != i { u[48] = if self.is_against(o, d, i, life) { 1.0 } else { -1.0 }; }
        u[49] = if self.would(o, d, i, life) { 1.0 } else { -1.0 }; if o != i { u[50] = self.dear(i, o); u[51] = (self.p[o as usize].cell == cell) as u8 as f32; } u
    }
    /// Would o do this now, if i lived like this?
    fn would(&self, o: u32, d: &Deed, i: u32, life: &[Deed]) -> bool { match d.when.see { See::Asked(t) => { let n = self.doers.get(&t).map_or(0, |v| v.iter().filter(|q| **q != i).count()) + life.iter().any(|x| x.told == t && x.verb != Verb::Say) as usize; d.when.holds(n as f32) } _ => self.now(o, d) } }
    fn is_against(&self, o: u32, d: &Deed, i: u32, life: &[Deed]) -> bool { match d.whom.see { See::Asked(t) => d.whom.holds(life.iter().any(|x| x.told == t && x.verb != Verb::Say) as u8 as f32), _ => self.against(o, &d.whom, i, d.from) } }
    pub fn as_life(&self, i: u32, cell: u16, life: &[Deed]) -> Life { let fire = self.meals(i, life).first().map(|h| Spot::Heap(*h)); let mut v = [0.0; LIFE]; for d in life { into_life(&mut v, &self.seen(i, i, d, cell, fire, life), 1.0); } v }
    /// What those in this place do, for i who eats at this fire. `only`: as if everybody there lived like this one.
    pub fn near(&self, i: u32, cell: u16, fire: Option<Spot>, only: Option<u32>) -> Near {
        let mut x = Near { mine: [0.0; OTHERS], n: 0.0, rest: [0.0; OTHERS], m: 0.0, waits: vec![] }; let life = &self.p[i as usize].life; let people = &self.cells[cell as usize].people; let mut each = 1.0; let one; let who: &[u32] = match only { Some(o) => { one = [o]; each = people.len().saturating_sub(1).max(1) as f32; &one } None => people };
        for &o in who { if o == i || !self.p[o as usize].grown { continue; } for d in &self.p[o as usize].life {
            let mine = [d.from, d.to].iter().any(|s| *s == Spot::Body(i) || *s != Spot::None && Some(*s) == fire || matches!(s, Spot::Heap(_) | Spot::Field(_)) && life.iter().any(|x| x.from == *s || x.to == *s)) || d.verb == Verb::Press && [d.from, d.to].contains(&Spot::Place(cell)) || d.told != 0 && self.told[d.told as usize].by == i;
            if matches!(d.when.see, See::Asked(_)) || matches!(d.whom.see, See::Asked(_)) { x.waits.push((o, *d, mine)); continue; } let u = self.seen(i, o, d, cell, fire, life); if mine { into_others(&mut x.mine, &u, each); x.n += each; } else { into_others(&mut x.rest, &u, each); x.m += each; } } } x
    }
    /// The same as numbers, if i lived like this. The more deeds there are, the less each stands out.
    pub fn around(&self, near: &Near, i: u32, cell: u16, fire: Option<Spot>, life: &[Deed]) -> Others {
        let (mut a, mut n, mut b, mut m) = (near.mine, near.n, near.rest, near.m); for (o, d, mine) in &near.waits { let answers = [d.when.see, d.whom.see].iter().any(|s| matches!(s, See::Asked(t) if life.iter().any(|x| x.told == *t))); let u = self.seen(i, *o, d, cell, fire, life); if *mine || answers { into_others(&mut a, &u, 1.0); n += 1.0; } else { into_others(&mut b, &u, 1.0); m += 1.0; } }
        std::array::from_fn(|k| a[k] / n.max(1.0).sqrt() + b[k] / m.max(1.0))
    }
}

impl Around for World {
    fn people(&self, cell: u16) -> &[u32] { &self.cells[cell as usize].people }
    fn somebody(&self, l: &mut Luck, who: u32, cell: u16, far: i32) -> Option<u32> { let s = SIDE as i32; let (x, y) = (cell as i32 % s, cell as i32 / s); let mut there: Vec<u32> = vec![]; for y in (y - far).max(0)..=(y + far).min(s - 1) { for x in (x - far).max(0)..=(x + far).min(s - 1) { there.extend(self.cells[(x + y * s) as usize].people.iter().filter(|o| **o != who && self.p[**o as usize].grown)); } } if there.is_empty() { None } else { Some(there[l.below(there.len())]) } }
    fn lives_in(&self, who: u32) -> u16 { self.p[who as usize].cell }
    fn grown(&self, who: u32) -> bool { self.p[who as usize].grown }
    fn life(&self, who: u32) -> &[Deed] { &self.p[who as usize].life }
    fn wild(&self, cell: u16) -> (u16, Vec<u8>) { let s = stretch_of(cell); (s, self.cells[s as usize].wild.iter().map(|w| w.kind).collect()) }
    fn seeds(&self, cell: u16) -> &[u8] { &self.cells[stretch_of(cell) as usize].seeds }
    fn heaps(&self, cell: u16) -> &[u32] { &self.cells[cell as usize].heaps }
    fn fields(&self, cell: u16) -> &[u32] { &self.cells[cell as usize].fields }
    fn kind(&self, field: u32) -> u8 { self.fields[field as usize].kind }
    fn nearby(&self, l: &mut Luck, cell: u16, far: i32) -> u16 { let s = SIDE as i32; let (x, y) = (cell as i32 % s, cell as i32 / s); let mut go = |x: i32| (x + l.below(2 * far as usize + 1) as i32 - far).clamp(0, s - 1); let (x, y) = (go(x), go(y)); (x + y * s) as u16 }
    fn there_from(&self, spot: u16, from: u16, to: u16) -> u16 { let s = SIDE as i32; let go = |k: fn(i32, i32) -> i32| (k(to as i32, s) + k(spot as i32, s) - k(from as i32, s)).clamp(0, s - 1); (go(|a, s| a % s) + go(|a, s| a / s) * s) as u16 }
    fn eats(&self, who: u32) -> Option<Spot> { self.fire(who) }
    fn asked(&self, who: u32, cell: u16) -> Vec<(u32, Deed)> { self.says.iter().filter(|t| { let x = &self.told[**t as usize]; x.by != who && !x.gone && (x.to == Spot::Body(who) || x.to == Spot::Place(cell)) }).map(|t| (*t, self.told[*t as usize].ask)).collect() }
}
