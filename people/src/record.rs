//! What happened, written down while it happens. Nothing here changes the world.

use crate::home::*;
use crate::mind::*;
use crate::together::{Act, Gid, Say, What, Who};
use crate::works;
use crate::world::World;
use nature::senses::{without, PLEASE, USES};
use nature::things::{DesignId, NONE, TASKS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A name for a person or a group, made from its number. Only for the reader: nobody in the world knows it.
pub fn name(id: u64) -> String {
    let (a, b) = (["k", "t", "m", "n", "s", "r", "l", "h", "b", "d", "w", "y"], ["a", "e", "i", "o", "u", "aa", "ei", "ua"]);
    let mut x = nature::luck::stir(id);
    let mut s = String::new();
    for _ in 0..2 + (x >> 60) % 2 {
        s += a[(x % 12) as usize];
        x /= 12;
        s += b[(x % 8) as usize];
        x /= 8;
    }
    s[..1].to_uppercase() + &s[1..]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Event {
    /// most of those who do this now take this thing for it, and what they took before
    Thing { of: u8, d: DesignId, homes: u32, instead: DesignId },
    Work { k: u8, at: u32 },
    Field { plant: u8, homes: u32 },
    Herd { kind: u8, homes: u32 },
    /// a group grew past 100, 300, 1000 … people
    Group { id: Gid, people: u32, squares: u32, parts: u32 },
    Say { say: Say, homes: u32, by: Id },
    /// for the first time anywhere at least ten homes use something that looks like this for this
    First { of: u8, d: DesignId, land: u8 },
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Page {
    pub year: i32,
    pub people: u32,
    pub homes: u32,
    pub squares: u32,
    pub fed: f32,
    pub spare: f32,
    pub cold: f32,
    /// deaths and hours worked for each person in a year
    pub died: f32,
    pub work: f32,
    pub kcal_hour: f32,
    pub field: f32,
    pub took: f32,
    pub answered: f32,
    pub killed: f32,
    pub filled: f32,
    pub things: f32,
    pub swaps: f32,
    pub toil: f32,
    /// rows of marks made, and things that marks brought to mind, for each person in a year; share of homes that have any
    pub marked: f32,
    pub read: f32,
    pub with_marks: f32,
    /// trips over the water and drowned, for each person in a year; share of homes with something that crosses it
    pub crossed: f32,
    pub drowned: f32,
    pub boats: f32,
    /// share of homes that get at least a quarter of what they eat, and at least half, for things they gave away
    pub quarter: f32,
    pub half: f32,
    /// how many looks of things, each for one use, at least ten homes use now; people by land
    pub kinds: u32,
    pub lands: Vec<u32>,
    pub groups: u32,
    pub largest: u32,
    pub largest_id: Gid,
    pub works: [u32; works::WORKS],
    /// how many times better than with bare hands each kind of work goes, on average
    pub better: Vec<f32>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Book {
    pub version: String,
    pub pages: Vec<Page>,
    pub events: Vec<(i32, Event)>,
    top: Vec<DesignId>,
    first: std::collections::BTreeSet<(u8, DesignId)>,
    seen_works: [bool; works::WORKS],
    seen_fields: u32,
    seen_herds: u32,
    size: u32,
    said: Vec<(What, Who, Act, Who, u8)>,
}
const EVERY: i32 = 10;

impl World {
    /// Called once a year.
    pub fn write_down(&mut self) {
        let year = self.s.now / 4;
        if year % EVERY != 0 { return; }
        let mut book = std::mem::take(&mut self.book);
        let homes: Vec<&Home> = self.homes().collect();
        let n = homes.len().max(1) as f32;
        let mean = |f: &dyn Fn(&Home) -> f32| homes.iter().map(|h| f(h)).sum::<f32>() / n;
        let l = &self.page;
        let lives = (l.lives / 4.0).max(1.0);
        let big = self.s.groups.values().filter(|g| g.lives()).max_by_key(|g| (g.people, g.id));
        book.pages.push(Page {
            year, people: homes.iter().map(|h| h.who.len() as u32).sum(), homes: homes.len() as u32, squares: self.sq.iter().filter(|s| !s.homes.is_empty()).count() as u32,
            fed: mean(&|h| h.fed), spare: mean(&|h| h.spare), cold: mean(&|h| h.cold), died: l.died as f32 / lives, work: l.used / lives, kcal_hour: l.kcal / l.food_hours.max(1.0), field: l.field / l.kcal.max(1.0),
            took: l.deals.took as f32 / lives, answered: l.deals.answered as f32 / (l.deals.took as f32).max(1.0), killed: l.deals.killed as f32 / lives, filled: l.deals.filled / l.deals.lack.max(1.0), things: l.deals.things as f32 / lives, swaps: l.deals.swaps as f32 / lives, toil: l.deals.toil / lives,
            marked: l.marked as f32 / lives, read: l.read as f32 / lives, with_marks: mean(&|h| !h.rows.is_empty() as u8 as f32),
            crossed: l.crossed as f32 / lives, drowned: l.drowned as f32 / lives, boats: mean(&|h| crate::world::crosses(h) as u8 as f32),
            quarter: mean(&|h| (earned(self, h) >= 0.25) as u8 as f32), half: mean(&|h| (earned(self, h) >= 0.5) as u8 as f32), kinds: 0,
            lands: (0..self.s.land.lands).map(|k| homes.iter().filter(|h| self.s.land.part[h.sq as usize] == k).map(|h| h.who.len() as u32).sum()).collect(),
            groups: self.s.groups.values().filter(|g| g.lives()).count() as u32, largest: big.map_or(0, |g| g.people), largest_id: big.map_or(0, |g| g.id), works: std::array::from_fn(|k| self.sq.iter().filter(|s| s.done[k] > 0.5).count() as u32),
            better: (0..USES).map(|u| mean(&|h| (h.speed[u] / without(u)).max(1.0))).collect(),
        });
        // What at least ten homes take for something, by how it looks.
        let mut c: BTreeMap<(u8, DesignId), (u32, u8)> = Default::default();
        for h in &homes { for u in 0..USES - 1 { if u != PLEASE && h.best[u] != NONE && h.speed[u] > without(u) * 1.05 && (u >= TASKS || h.work[u] > 1.0) { let e = c.entry((u as u8, self.s.nature.t.look(h.best[u]))).or_insert((0, self.s.land.part[h.sq as usize])); e.0 += 1; } } }
        c.retain(|_, x| x.0 >= 10);
        if let Some(p) = book.pages.last_mut() { p.kinds = c.len() as u32; }
        for ((of, d), (_, land)) in c { if book.first.insert((of, d)) { book.events.push((year, Event::First { of, d, land })); } }
        // What they take for each use.
        if book.top.is_empty() { book.top = vec![NONE; USES]; }
        for u in 0..USES {
            let mut c: BTreeMap<DesignId, u32> = Default::default();
            for h in &homes { if h.best[u] != NONE && (u >= TASKS || h.work[u] > 1.0) { *c.entry(h.best[u]).or_default() += 1; } }
            let Some((&d, &k)) = c.iter().max_by_key(|x| (*x.1, std::cmp::Reverse(*x.0))) else { continue };
            let old = c.get(&book.top[u]).copied().unwrap_or(0);
            if d != book.top[u] && k >= 10.max(homes.len() as u32 / 50) && k as f32 > old as f32 * 1.3 {
                book.events.push((year, Event::Thing { of: u as u8, d, homes: k, instead: book.top[u] }));
                book.top[u] = d;
            }
        }
        for k in 0..works::WORKS {
            if book.seen_works[k] { continue; }
            if let Some(at) = self.sq.iter().position(|s| s.done[k] > 0.5) { book.seen_works[k] = true; book.events.push((year, Event::Work { k: k as u8, at: at as u32 })); }
        }
        for p in 0..self.s.kinds.plants.len().min(32) {
            let k = homes.iter().filter(|h| h.plots.iter().any(|x| x.plant == p as u8 && x.n > 0)).count() as u32;
            if book.seen_fields >> p & 1 == 0 && k >= 10 { book.seen_fields |= 1 << p; book.events.push((year, Event::Field { plant: p as u8, homes: k })); }
        }
        for b in 0..self.s.kinds.beasts.len().min(32) {
            let k = homes.iter().filter(|h| h.herd.iter().any(|x| x.kind == b as u8 && x.n > 3.0)).count() as u32;
            if book.seen_herds >> b & 1 == 0 && k >= 10 { book.seen_herds |= 1 << b; book.events.push((year, Event::Herd { kind: b as u8, homes: k })); }
        }
        if let Some(g) = big {
            let step = [100, 300, 1000, 3000, 10_000, 30_000, 100_000, 300_000].iter().filter(|x| g.people >= **x).count() as u32;
            if step > book.size { book.size = step; book.events.push((year, Event::Group { id: g.id, people: g.people, squares: g.squares, parts: g.parts })); }
        }
        // Agreements that at least 50 homes really keep, each kind once.
        let mut c: BTreeMap<String, (Say, u32, Id)> = Default::default();
        for g in self.s.groups.values() { for x in &g.says { if x.kept > 0.5 && x.used > 10 { c.entry(x.say.text()).or_insert((x.say, 0, x.by)); } } }
        // A home that hears the same in two of its groups is still one home.
        for h in &homes {
            let mut v: Vec<String> = h.social.of.iter().filter_map(|g| self.s.groups.get(g)).flat_map(|g| &g.says).filter(|x| x.kept > 0.5 && x.used > 10).map(|x| x.say.text()).collect();
            v.sort(); v.dedup();
            for t in v { if let Some(e) = c.get_mut(&t) { e.1 += 1; } }
        }
        for (_, (say, k, by)) in c {
            let kind = (say.when, say.who, say.act, say.toward, if say.act == Act::Toil { say.kind() as u8 } else { 0 });
            if k >= 50 && !book.said.contains(&kind) { book.said.push(kind); book.events.push((year, Event::Say { say, homes: k, by })); }
        }
        self.page = Default::default();
        self.book = book;
    }
}
/// Which part of what they eat they get for things they gave away, lately.
fn earned(w: &World, h: &Home) -> f32 { h.social.earned / (h.mouths(w.s.now).max(0.3) * 198_000.0) }
/// How this thing is made here, step by step, going by what one home knows. The last step is the thing itself.
pub fn steps(w: &World, h: &Home, d: DesignId, out: &mut Vec<DesignId>) -> usize {
    if out.contains(&d) || out.len() > 40 { return 0; }
    let Some(t) = h.know.iter().find_map(|k| if k.gives == d { if let Way::Make(t) = k.way { Some(t) } else { None } } else { None }) else { return 0 };
    out.push(d);
    1 + [t.on, t.also, t.with, t.fuel].into_iter().filter(|x| *x != NONE).map(|x| steps(w, h, x, out)).max().unwrap_or(0)
}
