//! What is seen from outside. Only reads: nobody in a world ever learns of it.
use crate::head::*;
use crate::world::*;
use std::collections::HashMap;

/// so many seasons are taken together
pub const SPAN: u32 = 100;
#[derive(Clone, Default)]
pub struct Watch {
    pub did: [f32; DEEDS], /// time spent on each kind of deed
    pub took: [f32; DEEDS], pub got: f32, /// days.rs: how often somebody fetched or made something, and with something given or lent, left lying, taken; days told and agreed on, lived to the end, broken; things taken
    pub uses: f32, pub via: [f32; 4], pub agreed: f32, pub kept: f32, pub broken: f32, /// why: gone away, hasn't got it (any more), doesn't want to any more, kept the other waiting
    pub why: [f32; 4], pub taken: f32, pub bare: f32, pub goes: f32, pub together: f32, pub looked: f32, pub ideas: f32, pub read: f32, pub read_old: f32, pub given: f32, pub felt: f32, pub lives: f32, /// what the feelings are made of; the best things people have (warm, heal, hurt, please)
    pub parts: [f32; 10], pub best: [f32; 4], pub born: u32, pub died: [u32; 3],
    /// foretelling: how much one gets, what a thing becomes. Off, spread, sum, number
    told: [[f64; 4]; 3],
    /// who was gone along with, by place and ten years
    with: HashMap<(usize, u32), HashMap<u32, f32>>,
}
impl Watch {
    pub fn follows(&mut self, c: usize, name: u32, now: u32) { *self.with.entry((c, now / 40)).or_default().entry(name).or_default() += 1.0; }
    pub fn gather(&mut self, got: f32, bare: f32, together: bool) { self.got += got; self.bare += bare; self.goes += 1.0; if together { self.together += 1.0; } }
    pub fn tell(&mut self, what: usize, came: f32, said: f32) { let t = &mut self.told[what]; let e = (came - said) as f64; t[0] += e * e; t[1] += (came as f64) * (came as f64); t[2] += came as f64; t[3] += 1.0; }
    fn foretold(&self, what: usize) -> f64 { let t = &self.told[what]; if t[3] < 20.0 { return f64::NAN; } let v = t[1] - t[2] * t[2] / t[3]; 1.0 - t[0] / v.max(1e-9) }
    /// Going along with somebody: which part of it goes to the one gone along with most, in places with at least ten people, on average over places and tens of years;
    /// and how often that one is still the one ten years later, against how often chance would have it.
    fn who(&self, w: &World) -> (f64, f64, f64, usize) {
        let (mut share, mut n, mut stays, mut luck, mut m) = (0.0, 0.0, 0.0, 0.0, 0usize);
        for ((c, t), s) in &self.with {
            let all: f32 = s.values().sum(); if all < 40.0 || w.places[*c].who.len() < 10 && s.len() < 10 { continue; }
            let top = s.iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).unwrap(); share += (*top.1 / all) as f64; n += 1.0;
            if let Some(o) = self.with.get(&(*c, t + 1)) { if o.values().sum::<f32>() >= 40.0 { let top2 = o.iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).unwrap().0; stays += (top2 == top.0) as u8 as f64; luck += 1.0 / o.len() as f64; m += 1; } }
        }
        (share / f64::max(n, 1.0), stays / f64::max(m as f64, 1.0), luck / f64::max(m as f64, 1.0), n as usize)
    }
}
pub const HEADS: &str = "year people places felt gain together goes with top still luck tellget tellmake tellfeel steps ideas deep dead_moments read read_old given wild work ground pick give take strike go rest twild twork tground tpick tgive ttake tstrike tgo trest born old hungry hurt hunger cold pain grief pleased children alone_ with_ faces tired warms heals hurts pleases";
/// One line for the last SPAN seasons. Then the counting begins anew.
pub fn line(w: &mut World) -> String {
    let k = &w.w; let n = w.alive().max(1) as f32; let time: f32 = k.took.iter().sum::<f32>().max(1.0);
    let who: Vec<&Person> = w.p.iter().filter(|p| p.alive).collect();
    let names: std::collections::HashSet<u32> = who.iter().map(|p| p.name).collect();
    let steps = who.iter().flat_map(|p| p.hold.iter().map(|h| h.t.steps)).max().unwrap_or(0);
    let ideas = who.iter().map(|p| p.head.ideas.iter().flatten().count()).sum::<usize>() as f32 / n; let deep = who.iter().map(|p| p.head.ideas.iter().flatten().map(|i| i.deep).max().unwrap_or(0) as f32).sum::<f32>() / n;
    let (mut dead, mut all) = (0.0, 0.0f32); for p in &who { for m in p.head.held.iter().flatten() { all += 1.0; if !names.contains(&m.who) { dead += 1.0; } } }
    let (share, still, luck, _) = k.who(w); let joined: f32 = k.with.values().flat_map(|s| s.values()).sum();
    let s = format!("{} {} {} {:.2} {:.2} {:.2} {:.0} {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} {} {:.1} {:.1} {:.2} {:.2} {:.2} {:.2} {} {} {} {} {}", w.now / 4, w.alive(), w.places.iter().filter(|p| p.who.len() > 1).count(), k.felt / k.lives.max(1.0), k.got / k.bare.max(1e-3), k.together / k.goes.max(1.0), k.goes, joined / k.looked.max(1.0), share, still, luck, k.foretold(0), k.foretold(1), k.foretold(2), steps, ideas, deep, dead / all.max(1.0), k.read / k.lives.max(1.0), k.read_old / k.read.max(1.0), k.given / k.did[GIVE].max(1.0),
        k.did.iter().map(|d| d / k.lives.max(1.0)).chain(k.took.iter().map(|t| t / time)).map(|d| format!("{d:.3}")).collect::<Vec<_>>().join(" "), k.born, k.died[0], k.died[1], k.died[2]) + &k.parts.iter().chain(&k.best).map(|v| format!(" {:.2}", v / k.lives.max(1.0))).collect::<String>();
    let last = (w.now - 1) / 40; let keep: HashMap<_, _> = w.w.with.drain().filter(|x| x.0.1 == last && x.0.1 * 40 + 40 > w.now).collect(); w.w = Watch { with: keep, ..Default::default() };
    s
}
