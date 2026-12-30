//! Only to compare with, and to measure what there is to gain. Nobody raised ever goes through here.
//! `Feels`: whoever does at each moment what promises to feel best at once, by inborn feelings alone. The other ways are played by hand, with full knowledge or without, each on their own or all together: they show what could be gained and count as nothing else.
use crate::{deeds::*, given::*, land::*, world::*};
use earth::{body::armed, flow::edge_lasts, luck::Luck, stuff::*};
use folk::given::{hurts, DIES, FEAR, HURTS, NEED, TIRED_AT};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Life { Feels, Hermit { knows: bool }, Together { knows: bool } }
/// Thousand kcal one takes a kilogram of something unknown for.
const LIKELY: f32 = 1.5;
const AHEAD: f32 = 0.3;

impl World {
    /// Only for measuring: whoever knows everything has a sharp stone. The best one that lies around is made for them, and costs them an hour.
    pub fn sharpens(&mut self) { for i in 0..self.p.len() as u32 { if !self.p[i as usize].on || self.p[i as usize].size < 0.7 || self.sharp(i).is_some() { continue; } let c = self.p[i as usize].place; let best = self.near(c).flat_map(|s| self.places[s as usize].raw.iter().copied()).max_by(|a, b| (armed(a) * (0.2 + edge_lasts(a, 1.0).min(10.0))).total_cmp(&(armed(b) * (0.2 + edge_lasts(b, 1.0).min(10.0))))); if let Some(s) = best { let x = self.new_thing(s, 1.0, 255, 0.0, At::Hand(i), vec![i]); self.things[x as usize].edge = edge_lasts(&s, 1.0); self.renames(x); self.p[i as usize].hours += 1.0; } } }
    pub fn plain_turn(&mut self, life: Life) { self.plain_turn_but(life, &|_, _, _| true); }
    /// The same, but some of what comes to mind some never do: to measure what a single deed is worth to whoever does it.
    pub fn plain_turn_but(&mut self, life: Life, may: &dyn Fn(&World, u32, &Idea) -> bool) {
        let mut l = self.l.clone(); let mut all = vec![]; for i in 0..self.p.len() as u32 { if !self.p[i as usize].on || !self.acts(i) { continue; } let v = self.comes_to_mind(&mut l, i); let mut best: Option<(f32, usize)> = None; for (k, x) in v.iter().enumerate() { if !may(self, i, x) { continue; } let d = self.draws(i, x, life); if d > best.map_or(0.0, |b| b.0) { best = Some((d, k)); } } if let Some((_, k)) = best { all.push((i, v[k].clone(), 0)); } }
        self.l = l; self.acts_out(all); self.turn_ends();
    }
    pub fn plain_moment(&mut self, life: Life) { self.plain_moment_but(life, &|_, _, _| true); }
    pub fn plain_moment_but(&mut self, life: Life, may: &dyn Fn(&World, u32, &Idea) -> bool) { self.begins(); if !matches!(life, Life::Feels | Life::Hermit { knows: false } | Life::Together { knows: false }) { self.sharpens(); } for _ in 0..TURNS { self.plain_turn_but(life, may); } }
    fn takes_for(&self, kind: u8, kg: f32, knows: bool) -> f32 { if kind == 255 { 0.0 } else if !knows { LIKELY * kg } else if self.land.harms[kind as usize] > 0.0 { 0.0 } else { kg * self.n.kinds[kind as usize].food.get(FEEDS) / 1000.0 } }
    fn draws(&self, i: u32, x: &Idea, life: Life) -> f32 {
        let p = &self.p[i as usize]; let (knows, hand, all) = match life { Life::Feels => (false, false, false), Life::Hermit { knows } => (knows, true, false), Life::Together { knows } => (knows, true, true) }; let ahead = if hand { AHEAD } else { 0.0 };
        let relief = |q: u32, food: f32, ahead: f32| { let o = &self.p[q as usize]; let h = o.hungry + ahead; let less = (food / (NEED * self.whole(q))).min(h); p.heart[4] * (hurts(h, o.size) - hurts(h - less, o.size)) };
        let food = |x: u32| { let y = &self.things[x as usize]; self.takes_for(y.kind, y.kg, knows) }; let here = &self.places[p.place as usize]; let n = here.people.len() as f32;
        // whoever lives together by hand counts what lies in the camp and what all of them lack
        let have = if all { (here.heaps.iter().map(|x| food(*x)).sum::<f32>() + here.people.iter().flat_map(|q| &self.p[*q as usize].hands).map(|x| food(*x)).sum::<f32>()) / n } else { self.in_reach(i, true, hand).iter().map(|x| food(*x)).sum() }; let heads = if all { n } else { 1.0 }; let mean = if all { here.people.iter().map(|q| self.p[*q as usize].hungry).sum::<f32>() / n } else { p.hungry };
        let v = |f: f32| { let h = mean + ahead; let less = (f / NEED).min(h); p.heart[4] * (hurts(h, 1.0) - hurts(h - less, 1.0)) }; let gets = |g: f32| heads * (v(have + g / heads) - v(have)); let loses = |g: f32| if all { 0.0 } else { v(have) - v((have - g).max(0.0)) };
        let tired = { let f = self.fresh(i).powi(2); let (a, b) = (p.hours / DAYS / TIRED_AT, (p.hours + x.hours) / DAYS / TIRED_AT); p.heart[5] * (b * b - a * a) / MOMENTS as f32 / f }; let danger = |h: f32| HURTS * h + DIES * h * h * FEAR; let close = |q: u32| if all { 1.0 } else { self.close(i, q) };
        let at = self.at_it(i, x).count() as f32; let wild = |s: u16, w: u8, seen: f32, hours: f32, with: Option<u32>, from: u16| { let k = &self.places[s as usize].wild[w as usize]; if k.large { let one = self.n.kinds[k.kind as usize].kg * 0.5; let many = if all { 1.0 + 0.3 * n } else { 1.0 + at }; let arms = many * self.arm(i, with); let kcal = self.takes_for(k.kind, one, knows); (1.0 - (-self.brings(s, w as usize, hours * self.far(s, from) * self.able(i, 0), arms, many)).exp()) * gets(kcal.min(heads * 12.0)) } else { gets(self.takes_for(k.kind, seen * hours * self.able(i, 0), knows)) } };
        -tired + match (x.verb, x.to) {
            (PUT, To::Mouth) => { let y = x.with.unwrap(); let kind = self.things[y as usize].kind; if knows && self.land.harms[kind as usize] > 0.0 { return -1.0; } relief(i, food(y).min(self.belly_left(i)), 0.0) }
            (_, To::Wild(s, w)) => wild(s, w, x.seen, x.hours, x.with, p.place),
            (TAKE, To::Field(f)) => gets((x.hours / self.brings_in(i, f, x.with)).min(self.fields[f as usize].stands)),
            (PUT, To::Fire) if x.with.is_none() => { let cold = nights(&here.c, self.month_of_year()); let left = 1.0 - here.fire.min(1.0); heads * p.heart[11] * COLD * cold * cold * left / MOMENTS as f32 * 4.0 }
            (TAKE, To::Thing(t)) => { let q = self.holder(t); let g = food(t).min(self.room(i) * 1.5); if q == NONE { if hand { 0.0 } else { gets(g) } } else if q == i || all { 0.0 } else { let wins = if self.acts(q) { self.wins(i, None, q) } else { 1.0 }; wins * (gets(g) - close(q) * relief(q, g, 0.3)) } }
            (TAKE, To::Person(q)) => if hand { if self.p[q as usize].from == i { 1.0 } else { 0.1 } } else if self.held(i) > 0.0 { 0.0 } else { p.heart[6] * HOLDS },
            (PUT, To::Person(q)) => { let y = x.with.unwrap(); let kind = self.things[y as usize].kind; if kind == 255 || knows && self.land.harms[kind as usize] > 0.0 { return -1.0; } let g = food(y).min(self.belly_left(q)); close(q) * relief(q, g, 0.0) - loses(g) }
            (PUT, To::Here) if all && x.with.is_some() => if food(x.with.unwrap()) > 0.0 { 0.01 } else { 0.0 },
            (PRESS, To::Person(q)) if !hand => { let lose = 1.0 - self.wins(i, x.with, q); let h = if x.how == 0 { PULLS } else { 1.0 }; -p.heart[7] * (lose * danger(h) + (1.0 - lose) * danger(0.2 * h)) }
            (GO, To::Place(c, _)) => {
                let slot = self.slot(i); let m = self.month_of_year(); let best = |c: u16, hours: f32| self.near(c).flat_map(|s| (0..self.places[s as usize].wild.len()).map(move |w| (s, w))).filter(|(s, w)| { let k = &self.places[*s as usize].wild[*w]; k.open[m] && !k.large }).map(|(s, w)| { let k = &self.places[s as usize].wild[w]; let kg = self.an_hour(&self.places[s as usize], k); wild(s, w as u8, kg * self.far(s, c), hours, None, c) }).fold(0.0, f32::max);
                let more = if hand { heads * (v(have + self.supply(c, heads, knows) / heads) - v(have + self.supply(p.place, heads, knows) / heads)) } else { best(c, (slot - x.hours).max(0.0)) - best(p.place, slot) };
                match life { Life::Hermit { .. } => { let more = more - 0.05; let people = self.places[c as usize].people.len() as f32; let small = here.people.iter().filter(|q| self.p[**q as usize].carried == i).count() as f32; more - 5.0 * people + 5.0 * (n - 1.0 - small) }
                    // all stay with the oldest of them, and the oldest goes where there is more
                    Life::Together { .. } => { let lead = self.p.iter().position(|q| q.on && q.size > 0.9).unwrap_or(0); if lead as u32 == i { more - 0.05 * heads } else if self.p[lead].place == c { 10.0 } else { -1.0 } }
                    Life::Feels => more + p.heart[6] * (p.alone - self.alone_at(i, c)) } }
            _ => return -1.0 }
    }
}
impl World {
    /// Thousand kcal that so many can get around there in what is left of a moment, if they share out their hours as well as they can.
    pub fn supply(&self, c: u16, many: f32, knows: bool) -> f32 {
        let m = self.month_of_year(); let mut of: Vec<(f32, f32, f32)> = vec![]; for s in self.near(c) { let far = self.far(s, c); let k = &self.places[s as usize]; for w in k.wild.iter().filter(|w| !w.large && w.open[m]) { let kcal = self.n.kinds[w.kind as usize].food.get(FEEDS).max(50.0) / 1000.0; let worth = self.takes_for(w.kind, 1.0, knows) / kcal; if worth > 0.0 { let had = (w.had * k.year).max(1e-3); of.push((w.hand * far * worth * (-w.hand * w.hours / had).exp(), w.hand * far / had, 0.0)); } } }
        let step = many * 6.0 * DAYS / 8.0; let mut got = 0.0; for _ in 0..8 { let Some(b) = of.iter_mut().max_by(|a, b| (a.0 * (-a.1 * a.2).exp()).total_cmp(&(b.0 * (-b.1 * b.2).exp()))) else { break }; got += b.0 * (-b.1 * (b.2 + 0.5 * step)).exp() * step; b.2 += step; } got
    }
}
/// Only to measure: grown people who know each other a little, all in the middle.
pub fn camp(land: Country, luck: u64, many: usize) -> World { let mut w = World::on(land, luck, How::default()); let c = w.land.start; let mut l = Luck(luck ^ 0xCA); for k in 0..many { w.grown_one(c, 18 * 12 + l.below(15 * 12) as i32, k % 2 == 0); } w }
