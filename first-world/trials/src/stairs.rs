//! A tireless search: starting from bare hands, it tries things day and night and keeps whatever makes life easier.
//! It asks one question about nature: is there always a next step that pays at once?

use crate::plan::*;
use std::collections::HashMap;
use world::acts::{Act, Nature, Try};
use world::facts::{bit, F, FACT_COUNT, FACT_TEXT};
use world::life::Kinds;
use world::luck::Luck;
use world::matter::{Kind, StuffId};
use world::things::*;
use world::ways::*;

pub struct Search<'a> {
    pub k: &'a Kinds,
    pub site: &'a Site,
    pub people: f32,
    pub rich: f32,
    pub luck: Luck,
    pub book: Book,
    pub known: HashMap<(DesignId, DesignId, DesignId), ()>,
    pub stuffs: Vec<StuffId>,
    pub pieces: Vec<DesignId>,
    pub rooms: Vec<DesignId>,
    pub tried: u64,
}

pub struct Step {
    pub tried: u64,
    pub hours: f32,
    pub what: String,
    pub depth: u16,
}

const FORMS: [Form; 11] = MAKEABLE;

impl<'a> Search<'a> {
    pub fn new(n: &mut Nature, k: &'a Kinds, site: &'a Site, people: f32, rich: f32, seed: u64) -> Self {
        let mut stuffs: Vec<StuffId> = site.stones.keys().copied().collect();
        stuffs.sort();
        for (j, p) in k.parts.iter().enumerate() {
            if site.parts[j].0 > 0.0 && k.food(p.stuff).cooked <= 0.0 {
                stuffs.push(p.stuff);
            }
        }
        for s in ["hide", "bone", "sinew", "horn", "hard wood", "soft wood"] {
            stuffs.push(n.m.id(s));
        }
        Search { k, site, people, rich, luck: Luck::new(seed, 0, 0, 9), book: Book::default(), known: HashMap::new(), stuffs, pieces: vec![], rooms: vec![], tried: 0 }
    }

    /// The steps that make a piece of this stuff in this form, as far as hands can do it now.
    fn make_piece(&mut self, n: &mut Nature, now: &Living, stuff: StuffId, form: Form, size: u8) -> Option<(DesignId, Vec<Try>)> {
        let raw = n.t.bulk(&n.m, stuff);
        let kind = n.m.get(stuff).kind;
        let p = n.m.get(stuff).p;
        let mut steps = vec![];
        let tool = |t: Task| now.tool[t as usize];
        let (act, with) = match (kind, form) {
            (_, Form::Cord) if p.fibre >= 0.3 => (Act::Twist, tool(Task::Spin)),
            (_, Form::Cloth) | (_, Form::Vessel) if p.fibre >= 0.15 && p.fibre < 0.75 && kind == Kind::Living && p.bendy < 0.9 => (Act::Cross, tool(Task::Weave)),
            (_, Form::Cloth) | (_, Form::Net) if p.fibre > 0.3 => {
                let z = if form == Form::Cloth { 0 } else { 1 };
                let t = Try { with: tool(Task::Spin), size: z, ..Try::new(Act::Twist, raw) };
                let o = n.attempt(&t).ok()?;
                steps.push(t);
                let t = Try { with: tool(Task::Weave), form, size, ..Try::new(Act::Cross, o.made[0].0) };
                let o = n.attempt(&t).ok()?;
                steps.push(t);
                return Some((o.made[0].0, steps));
            }
            (Kind::Living, _) => (Act::Cut, if p.bendy > 0.5 { tool(Task::CutSoft) } else { tool(Task::Carve) }),
            (Kind::Rock, Form::Lump) => (Act::Strike, NONE),
            (Kind::Rock, Form::Flake) if p.grain > 0.3 && size <= 4 && self.luck.chance(0.8) => (Act::Strike, tool(Task::Pound)),
            (Kind::Rock | Kind::Fired | Kind::Glass, _) => (Act::Rub, tool(Task::Peck)),
            (Kind::Metal, _) => {
                if form != Form::Cord && form != Form::Tube && self.luck.chance(0.5) {
                    return self.cast(n, stuff, form, size);
                }
                let coal = n.bulk("charcoal");
                let hot = p.ductile < 0.3 || self.luck.chance(0.3);
                let t = Try { with: tool(Task::Pound), form, size, fuel: if hot { coal } else { NONE }, also: if hot { tool(Task::Air) } else { NONE }, ..Try::new(Act::Hammer, raw) };
                let o = n.attempt(&t).ok()?;
                return Some((o.made[0].0, vec![t]));
            }
            (Kind::Earth, _) => {
                let t = Try { with: tool(Task::Wheel), form, size, ..Try::new(Act::Press, raw) };
                let o = n.attempt(&t).ok()?;
                steps.push(t);
                let made = o.made[0].0;
                let t = self.a_fire(n, made)?;
                let o = n.attempt(&t).ok()?;
                steps.push(t);
                return Some((o.made[0].0, steps));
            }
            _ => return None,
        };
        let t = Try { with, form, size, ..Try::new(act, raw) };
        let o = n.attempt(&t).ok()?;
        steps.push(t);
        let mut made = o.made[0].0;
        // An edge or a point.
        if matches!(form, Form::Rod | Form::Flake) && kind != Kind::Rock && self.luck.chance(0.6) {
            for (act, with) in [(Act::Cut, tool(Task::Carve)), (Act::Rub, self.rubber(n, now))] {
                let t = Try { with, ..Try::new(act, made) };
                if let Ok(o) = n.attempt(&t) {
                    made = o.made[0].0;
                    steps.push(t);
                    break;
                }
            }
        }
        Some((made, steps))
    }

    fn rubber(&self, n: &Nature, now: &Living) -> DesignId {
        // The roughest thing at hand.
        let mut best = (0.05, NONE);
        for &p in &self.pieces {
            let c = n.t.get(p).can;
            if c.rough > best.0 && now.cost.get(p as usize).map_or(false, |x| *x < 50.0) {
                best = (c.rough, p);
            }
        }
        best.1
    }

    fn cast(&mut self, n: &mut Nature, stuff: StuffId, form: Form, size: u8) -> Option<(DesignId, Vec<Try>)> {
        // Something of that form pressed into clay, baked, and filled.
        let clay = n.bulk("clay");
        let raw = n.t.bulk(&n.m, stuff);
        let wood = n.m.id("hard wood");
        let model = n.t.add(&n.m, Shape::Piece { stuff: wood, form, size, sharp: 0, worked: 0, fine: 0 });
        let t1 = Try { also: model, ..Try::new(Act::Press, clay) };
        let print = n.attempt(&t1).ok()?.made[0].0;
        let t2 = self.a_fire(n, print)?;
        let mould = n.attempt(&t2).ok()?.made[0].0;
        let mut t3 = self.a_fire(n, raw)?;
        t3 = Try { act: Act::Pour, also: mould, ..t3 };
        let mut made = n.attempt(&t3).ok()?.made[0].0;
        let hard = n.t.bulk(&n.m, wood);
        let t0 = Try { form, size, ..Try::new(Act::Cut, hard) };
        let mut steps = vec![t0, t1, t2, t3];
        if form == Form::Flake {
            let rub = self.pieces.iter().copied().find(|&p| n.t.get(p).can.rough > 0.4);
            if let Some(r) = rub {
                let t = Try { with: r, ..Try::new(Act::Rub, made) };
                if let Ok(o) = n.attempt(&t) {
                    made = o.made[0].0;
                    steps.push(t);
                }
            }
        }
        Some((made, steps))
    }

    fn a_fire(&mut self, n: &mut Nature, on: DesignId) -> Option<Try> {
        let fuels = [n.bulk("hard wood"), n.bulk("charcoal"), n.bulk("soft wood"), n.bulk("coal")];
        let fuel = fuels[self.luck.below(4)];
        let with = if self.rooms.is_empty() || self.luck.chance(0.3) { NONE } else { self.rooms[self.luck.below(self.rooms.len())] };
        Some(Try { fuel, with, air: if self.luck.chance(0.1) { 0 } else { 1 }, ..Try::new(Act::Heat, on) })
    }

    /// One new thing to try, as a chain of steps ending in a design.
    fn think(&mut self, n: &mut Nature, now: &Living) -> Option<(DesignId, Vec<Try>)> {
        let r = self.luck.unit();
        let stuff = self.stuffs[self.luck.below(self.stuffs.len())];
        let form = FORMS[self.luck.below(FORMS.len())];
        let size = self.luck.below(8) as u8;
        if r < 0.30 {
            return self.make_piece(n, now, stuff, form, size);
        }
        if r < 0.42 {
            // Put some loose matter in some fire, perhaps with something else.
            let on = n.t.bulk(&n.m, stuff);
            let mut t = self.a_fire(n, on)?;
            if self.luck.chance(0.35) {
                let s = self.stuffs[self.luck.below(self.stuffs.len())];
                t.also = n.t.bulk(&n.m, s);
                t.size = self.luck.below(5) as u8;
            }
            let o = n.attempt(&t).ok()?;
            for (d, _) in &o.made {
                let s = n.t.stuff_of(*d)?;
                if !self.stuffs.contains(&s) && self.stuffs.len() < 260 {
                    self.stuffs.push(s);
                    self.add(t);
                }
            }
            return Some((o.made[0].0, vec![t]));
        }
        if r < 0.46 {
            let (a, b) = (n.t.bulk(&n.m, stuff), self.stuffs[self.luck.below(self.stuffs.len())]);
            let b = n.t.bulk(&n.m, b);
            let t = Try { also: b, size: self.luck.below(4) as u8, ..Try::new(if self.luck.chance(0.5) { Act::Mix } else { Act::Soak }, a) };
            let o = n.attempt(&t).ok()?;
            let s = n.t.stuff_of(o.made[0].0)?;
            if !self.stuffs.contains(&s) && self.stuffs.len() < 260 {
                self.stuffs.push(s);
                self.add(t);
            }
            return Some((o.made[0].0, vec![t]));
        }
        if r < 0.60 {
            // Close in a space.
            let (skin, mut steps) = if self.luck.chance(0.5) { (n.t.bulk(&n.m, stuff), vec![]) } else if self.luck.chance(0.5) && !self.pieces.is_empty() { (self.pieces[self.luck.below(self.pieces.len())], vec![]) } else { self.make_piece(n, now, stuff, form, size)? };
            let size = self.luck.below(9) as u8;
            let mut t = Try { size, ..Try::new(Act::Enclose, skin) };
            if !n.t.stands(&n.m, skin) || self.luck.chance(0.2) {
                let s = self.stuffs[self.luck.below(self.stuffs.len())];
                let z = 2 + self.luck.below(5) as u8;
                let (f, more) = self.make_piece(n, now, s, Form::Rod, z)?;
                steps.extend(more);
                t.also = f;
            }
            let o = n.attempt(&t).ok()?;
            steps.push(t);
            return Some((o.made[0].0, steps));
        }
        // Change something that is in use, or put two things together.
        let tasks: Vec<usize> = (0..TASKS).filter(|&t| now.tool[t] != NONE).collect();
        let base = if !tasks.is_empty() && self.luck.chance(0.6) {
            now.tool[tasks[self.luck.below(tasks.len())]]
        } else if !self.pieces.is_empty() {
            self.pieces[self.luck.below(self.pieces.len())]
        } else {
            return None;
        };
        if self.luck.chance(0.55) {
            // Join it with another piece, old or new.
            let (b, mut steps) = if self.luck.chance(0.4) && !self.pieces.is_empty() { (self.pieces[self.luck.below(self.pieces.len())], vec![]) } else { self.make_piece(n, now, stuff, form, size)? };
            let mut b = b;
            if self.luck.chance(0.15) {
                let t = Try { size: 1 + self.luck.below(4) as u8, ..Try::new(Act::Lay, b) };
                b = n.attempt(&t).ok()?.made[0].0;
                steps.push(t);
            }
            let (x, y) = if self.luck.chance(0.5) { (base, b) } else { (b, base) };
            let made = self.put_together(n, now, x, y, &mut steps)?;
            return Some((made, steps));
        }
        // Change one part.
        let mut steps = vec![];
        let made = self.change(n, now, base, &mut steps, 0)?;
        Some((made, steps))
    }

    fn put_together(&mut self, n: &mut Nature, now: &Living, a: DesignId, b: DesignId, steps: &mut Vec<Try>) -> Option<DesignId> {
        let joint = JOINTS[self.luck.below(5)];
        let with = match joint {
            Joint::Tied => {
                let cords: Vec<DesignId> = self.pieces.iter().copied().filter(|&p| n.t.get(p).can.bind > 0.0).collect();
                if cords.is_empty() { NONE } else { cords[self.luck.below(cords.len())] }
            }
            Joint::Glued => {
                let s = self.stuffs.iter().copied().filter(|&s| n.m.get(s).p.sticky > 0.4).next();
                s.map_or(NONE, |s| n.t.bulk(&n.m, s))
            }
            _ => now.tool[if self.luck.chance(0.6) { Task::Carve } else { Task::Peck } as usize],
        };
        let t = Try { also: b, with, joint, ..Try::new(Act::Join, a) };
        let o = n.attempt(&t).ok()?;
        steps.push(t);
        Some(o.made[0].0)
    }

    fn change(&mut self, n: &mut Nature, now: &Living, d: DesignId, steps: &mut Vec<Try>, deep: u8) -> Option<DesignId> {
        if deep > 6 {
            return None;
        }
        match n.t.get(d).shape {
            Shape::Piece { stuff, form, size, .. } => {
                let (mut s, mut f, mut z) = (stuff, form, size);
                match self.luck.below(5) {
                    0 | 1 => s = self.stuffs[self.luck.below(self.stuffs.len())],
                    2 => f = FORMS[self.luck.below(FORMS.len())],
                    _ => z = (z as i32 + if self.luck.chance(0.5) { 1 } else { -1 }).clamp(0, 9) as u8,
                }
                let (made, more) = self.make_piece(n, now, s, f, z)?;
                steps.extend(more);
                Some(made)
            }
            Shape::Joined { a, b, .. } => {
                let (x, y) = if self.luck.chance(0.5) { (self.change(n, now, a, steps, deep + 1)?, b) } else { (a, self.change(n, now, b, steps, deep + 1)?) };
                self.put_together(n, now, x, y, steps)
            }
            Shape::Many { of, n: k } => {
                let of = if self.luck.chance(0.5) { self.change(n, now, of, steps, deep + 1)? } else { of };
                let t = Try { size: (k as i32 + self.luck.below(3) as i32 - 1).clamp(1, 7) as u8, ..Try::new(Act::Lay, of) };
                let o = n.attempt(&t).ok()?;
                steps.push(t);
                Some(o.made[0].0)
            }
            Shape::Shell { skin, frame, size } => {
                let t = Try { also: frame, size: (size as i32 + self.luck.below(3) as i32 - 1).clamp(0, 10) as u8, ..Try::new(Act::Enclose, skin) };
                let o = n.attempt(&t).ok()?;
                steps.push(t);
                Some(o.made[0].0)
            }
            _ => None,
        }
    }

    fn add(&mut self, t: Try) {
        // The tool is left open: whoever does it takes the best one there is.
        let t = match t.act {
            Act::Strike if t.form == Form::Lump => t,
            Act::Strike | Act::Cut | Act::Rub | Act::Press | Act::Hammer | Act::Twist | Act::Cross => Try { with: NONE, ..t },
            Act::Join if !matches!(t.joint, Joint::Tied | Joint::Glued) => Try { with: NONE, ..t },
            _ => t,
        };
        if !self.book.ways.contains(&t) {
            self.book.ways.push(t);
        }
    }

    /// Is it worth keeping? Cheaper to work with, warmer, a better roof, or a hotter fire.
    fn worth(&self, n: &Nature, now: &Living, d: DesignId, cost: f32, best_fire: f32) -> bool {
        let x = n.t.get(d);
        let c = &x.can;
        let sp = speeds(c, self.book.facts, &Power { beasts: 2.0, ..self.site.power }, true);
        let wear = 1.0 + cost / c.life.max(0.2);
        if (0..TASKS).any(|t| sp[t] > HANDS[t] && wear / sp[t] < now.each[t] * 0.97) {
            return true;
        }
        let wants = [4.0, 8.0, 150.0, 2.0, 0.05];
        for g in 0..GOODS {
            let v = good_for(c, g, self.book.facts);
            if v > 0.0 && cost / v / n.t.months(d) * wants[g] * self.rich < now.goods[g].1 * 0.97 {
                return true;
            }
        }
        if c.closed > 0.5 && c.heat_ok > 900.0 {
            let coal = n.t.find(&Shape::Piece { stuff: n.m.id("charcoal"), form: Form::Bulk, size: 0, sharp: 0, worked: 0, fine: 0 }).unwrap();
            let (h, _) = n.fire(d, coal, 1);
            if h > best_fire + 15.0 {
                return true;
            }
        }
        false
    }

    fn cost_of(&self, n: &mut Nature, now: &Living, steps: &[Try]) -> f32 {
        let mut local: HashMap<DesignId, f32> = HashMap::new();
        let mut last = FAR;
        for t in steps {
            let Ok(o) = n.attempt(t) else { return FAR };
            let get = |d: DesignId, local: &HashMap<DesignId, f32>| local.get(&d).copied().unwrap_or(FAR).min(now.cost.get(d as usize).copied().unwrap_or(FAR));
            let mut h = o.hours;
            for &(d, q) in &o.uses {
                h += q * if d == t.fuel { get(d, &local).min(if n.t.stuff_of(d).map_or(false, |s| n.m.get(s).kind == Kind::Living) { 0.1 } else { FAR }) } else { get(d, &local) };
            }
            for &(d, u) in &o.wears {
                h += get(d, &local) * u / n.t.get(d).can.life.max(0.2);
            }
            let (d, q) = o.made[0];
            last = (h / q.max(0.001)).min(get(d, &local));
            local.insert(d, last);
        }
        last
    }

    pub fn run(&mut self, n: &mut Nature, tries: u64, talk: bool) -> (Vec<Step>, Living) {
        let planner = Planner { k: self.k, site: self.site, people: self.people, rich: self.rich };
        let mut now = planner.live(n, &self.book);
        let mut log = vec![Step { tried: 0, hours: now.hours, what: "bare hands".into(), depth: 0 }];
        let mut best_fire = 1150.0;
        let mut seen: std::collections::HashSet<DesignId> = Default::default();
        while self.tried < tries {
            let mut fresh = vec![];
            for _ in 0..400 {
                self.tried += 1;
                if let Some((d, steps)) = self.think(n, &now) {
                    let cost = self.cost_of(n, &now, &steps);
                    if cost >= FAR {
                        continue;
                    }
                    let good = self.worth(n, &now, d, cost, best_fire);
                    // Simple parts are remembered now and then: they may serve later.
                    let part = !n.t.is_bulk(d) && matches!(n.t.get(d).shape, Shape::Piece { .. }) && cost < 60.0 && self.pieces.len() < 500 && seen.insert(d);
                    if good || part {
                        for t in &steps {
                            self.add(*t);
                        }
                        if part && !self.pieces.contains(&d) {
                            self.pieces.push(d);
                        }
                    }
                    if good {
                        let c = n.t.get(d).can;
                        if c.closed > 0.5 && c.heat_ok > 900.0 && c.room >= 0.005 {
                            let coal = n.bulk("charcoal");
                            best_fire = n.fire(d, coal, 1).0.max(best_fire);
                            self.rooms.push(d);
                        }
                        if !self.pieces.contains(&d) && !n.t.is_bulk(d) {
                            self.pieces.push(d);
                        }
                        fresh.push(d);
                    }
                }
            }
            // Notice one more fact of nature, if it helps now.
            let mut law = None;
            for _ in 0..3 {
                let l = self.luck.below(FACT_COUNT) as u8;
                if self.book.facts >> l & 1 == 0 {
                    self.book.facts |= 1 << l;
                    law = Some(l);
                    break;
                }
            }
            if fresh.is_empty() && law.is_none() {
                continue;
            }
            let mut next = planner.live(n, &self.book);
            if next.hours > now.hours {
                // Nobody has to change their ways for the worse.
                next.hours = now.hours;
                next.goods = now.goods;
            }
            if next.hours < now.hours * 0.995 {
                // What is new among the things in use?
                let mut words = vec![];
                let mut deep = 0;
                for t in 0..TASKS {
                    if next.tool[t] != now.tool[t] && next.tool[t] != NONE {
                        let d = next.depth[next.tool[t] as usize];
                        deep = deep.max(d);
                        words.push(format!("{:?}: {}", ALL_TASKS[t], short(&n.name(next.tool[t]))));
                    }
                }
                if let Some(l) = law {
                    words.push(format!("noticed: {}", FACT_TEXT[l as usize]));
                }
                for g in 0..GOODS {
                    let d = next.goods[g].0;
                    if d != now.goods[g].0 && d != NONE {
                        deep = deep.max(next.depth[d as usize]);
                        words.push(format!("{}: {}", GOOD_NAMES[g], short(&n.name(d))));
                    }
                }
                let _ = deep;
                let place = Power { beasts: 2.0, ..self.site.power }.code();
                let all = storeys(n, &self.book, place);
                let top = next.tool.iter().chain(next.goods.iter().map(|g| &g.0)).filter(|d| **d != NONE).map(|d| (all.get(*d as usize).copied().unwrap_or(0), *d)).filter(|d| d.0 < 999).max().unwrap_or((0, NONE));
                let deep = top.0;
                words.insert(0, format!("[highest storey {deep}: {}]", short(&n.name(top.1))));
                log.push(Step { tried: self.tried, hours: next.hours, what: words.join("; "), depth: deep });
                if talk {
                    println!("{:>7} tries  {:>6.1} h a month  {}", self.tried, next.hours, log.last().unwrap().what);
                }
            }
            now = next;
        }
        (log, now)
    }
}

fn short(s: &str) -> String {
    if s.len() > 70 { format!("{}...", s.chars().take(67).collect::<String>()) } else { s.into() }
}

pub fn start_facts() -> u64 {
    // What every hand feels from childhood.
    bit(F::Heavy) | bit(F::HardSoft)
}

/// Is this way the same as another but for the tool?
pub fn generic(n: &Nature, t: &Try) -> bool {
    tool_work(n, t).is_some()
}
