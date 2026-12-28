//! Somebody who knows all laws, acts for all, and whom everybody follows. An instrument for measuring nature, not a part of it: it knows sowing, storing, building
//! and guarding; nature only answers what comes of it. How each mark is counted: results/nature/STEP1.md.
//! cargo run --release -p earth --example knows -- <first world> <last world> [one world in detail: 1]
use earth::{body::*, flow::*, land::*, luck::*, stuff::*};
use rayon::prelude::*;

// ---------------------------------------------------------------- stuffs somebody has found, and what they cost
#[derive(Clone, Debug)]
struct Made { stuff: Stuff, raw: Vec<(usize, f32)>, heats: Vec<(f32, f32)>, steps: usize }
const GROUND: usize = 28;
/// What a stuff can be good for. The best few for each are remembered.
#[derive(Clone, Copy, PartialEq, Debug)]
enum For { Soil, Wood, Stalk, Grind, Store, Wall, Wear, Fuel, Pot, Kiln, Arm, HeatForce, HeatUnseen, UnseenForce, LightForce, LightUnseen, Ground }
const FOR: [For; 17] = [For::Soil, For::Wood, For::Stalk, For::Grind, For::Store, For::Wall, For::Wear, For::Fuel, For::Pot, For::Kiln, For::Arm, For::HeatForce, For::HeatUnseen, For::UnseenForce, For::LightForce, For::LightUnseen, For::Ground];
const KEEP: usize = 4;
type Best = Vec<Vec<(f32, Made)>>;
/// What is known: the best stuffs for each use, and how far each kind that is sown has come (0 as it grows wild, 1 as far as it can).
#[derive(Clone)]
struct Known { best: Best, bred: Vec<f32>, stone: Vec<(f32, Made)> }

#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(dead_code)]
enum Off { None, Size, Force, Practice, Presence, Luck, Way, Feed, Breed, Water, Strong, Edge, Keep }
const OFFS: [Off; 6] = [Off::Feed, Off::Breed, Off::Water, Off::Strong, Off::Edge, Off::Keep];
fn alone(n: f32, off: bool) -> f32 { if off { 4.0 } else { n } }

#[allow(dead_code)]
struct Home<'a> { w: &'a World, x: f32, y: f32, c: Cell, km: Vec<f32>, lives: Vec<f32>, ups: f32, sight: f32, hides: f32, foes: f32 }
impl<'a> Home<'a> {
    fn new(w: &'a World) -> Home<'a> {
        let mut l = Luck(mix(w.seed, 0x40AE, 2)); let mut best = (-1.0, 0.0, 0.0);
        for _ in 0..80 { let (x, y) = (40.0 * l.unit() - 20.0, 40.0 * l.unit() - 20.0); let c = w.cell(x, y); if c.river > 3.0 { continue; }
            let food: f32 = (0..40).map(|k| w.lives(k, &c, x, y) * w.kinds[k].wild).sum::<f32>() * (0.4 + c.soil); if food > best.0 { best = (food, x, y); } }
        let (_, x, y) = best; let c = w.cell(x, y);
        // how far one has to go for each stuff: rings around the home, up to 300 km
        let far = |test: &dyn Fn(f32, f32) -> bool| { let mut r = 0.3f32; while r < 300.0 { for a in 0..16 { let t = a as f32 * std::f32::consts::TAU / 16.0 + r; if test(x + r * t.cos(), y + r * t.sin()) { return r; } } r *= 1.15; } 1000.0 };
        let mut km: Vec<f32> = (0..GROUND).map(|g| far(&|a, b| w.lies(g, a, b))).collect();
        for k in 0..40 { km.push(far(&|a, b| { let c = w.cell(a, b); w.lives(k, &c, a, b) > 0.25 })); }
        // what lives here is what lives in the land around, not in one square km
        let lives = (0..40).map(|k| { let mut s = 0.0; for a in 0..12 { let t = a as f32 * std::f32::consts::TAU / 12.0; let r = 2.0 + a as f32 * 0.7; let (p, q) = (x + r * t.cos(), y + r * t.sin()); s += w.lives(k, &w.cell(p, q), p, q) / 12.0; } s }).collect();
        Home { w, x, y, c, km, lives, ups: 0.15 + 0.35 * l.unit(), sight: 30.0 * 10f32.powf(l.unit()), hides: 0.02 * 25f32.powf(l.unit()), foes: 20.0 }
    }
    fn raw(&self, i: usize) -> Stuff { if i < GROUND { self.w.ground[i].stuff } else { self.w.kinds[i - GROUND].rest } }
}

/// What it knows at one moment, with the prices that follow for some size of group.
struct Shop<'a> { h: &'a Home<'a>, n: f32, off: Off, best: &'a Best, bred: &'a [f32], edge: [Stuff; 4], fuel: f32, fuel_stuff: Stuff, force: f32, still: f32, heats: Vec<[f32; NEEDS]>, tight: Option<Tight> }
/// A full land: the group has only so many square km, a part of it for sowing, and spares ground as if a square km cost so many hours.
#[derive(Clone, Copy)]
struct Tight { area: f32, sown: f32, spare: f32 }
const NEEDS: usize = 7;
const HEATS: usize = 14;
fn heat_at(i: usize) -> f32 { 60.0 * (3300.0f32 / 60.0).powf(i as f32 / (HEATS - 1) as f32) }
const HAND: f32 = 1.0 / 0.27; // hours for a megajoule of strength, by hand

impl<'a> Shop<'a> {
    fn new(h: &'a Home<'a>, n: f32, off: Off, best: &'a Best, bred: &'a [f32]) -> Shop<'a> {
        let e = |f: For| best[f as usize][0].1.stuff;
        let mut s = Shop { h, n, off, best, bred, edge: [e(For::Soil), e(For::Wood), e(For::Stalk), e(For::Grind)], fuel: 0.02, fuel_stuff: e(For::Fuel), force: HAND, still: HAND, heats: vec![[f32::INFINITY; NEEDS]; HEATS], tight: None };
        for _ in 0..3 {
            s.heat_prices();
            let (c, i) = (0..best[For::Fuel as usize].len()).map(|i| (s.fuel_price(&best[For::Fuel as usize][i].1), i)).fold((f32::INFINITY, 0), |a, b| if b.0 < a.0 { b } else { a });
            s.fuel = c; s.fuel_stuff = best[For::Fuel as usize][i].1.stuff;
            for f in [For::Soil, For::Wood, For::Stalk, For::Grind] { let (hard, vol) = s.typical(f); let (_, i) = (0..best[f as usize].len()).map(|i| (s.work(&best[f as usize][i].1, hard, vol, if f == For::Grind { 50.0 } else { 1.0 }), i)).fold((f32::INFINITY, 0), |a, b| if b.0 < a.0 { b } else { a }); s.edge[f as usize] = best[f as usize][i].1.stuff; }
            s.powers();
        }
        s
    }
    fn typical(&self, f: For) -> (f32, f32) { let n = alone(self.n, self.off == Off::Size); match f { For::Soil => (0.3, 60.0 * n), For::Wood => (15.0, 0.02 * n), For::Stalk => (5.0, 0.07 * n), _ => (1.5, 0.15 * n) } }
    /// Hours for a kg of a raw stuff, if so many kg are needed each year.
    fn fetch(&self, i: usize, need: f32) -> f32 {
        let need = if self.off == Off::Way { need * 4.0 / self.n } else { need }; let km = self.h.km[i]; if km > 300.0 { return f32::INFINITY; }
        let trip = 2.0 * km / WALKS / (need * 5.0).clamp(0.2, CARRIES) * if need > 100.0 { self.haul() } else { 1.0 }; let s = self.h.raw(i);
        // stone breaks along its cracks, a trunk falls when a notch is cut
        trip + 0.1 / s.get(HEAVY) / press(&self.edge[if i < GROUND { 0 } else { 1 }], &s, WATTS, 1.0).max(1e-7)
    }
    /// Hours to bring a kg to each heat, for needs of 0.1, 1, ... 100,000 kg a year.
    fn heat_prices(&mut self) {
        let kilns: Vec<(Stuff, f32)> = self.best[For::Kiln as usize].iter().map(|(_, m)| (m.stuff, m.stuff.get(STANDS))).collect(); let fuels: Vec<Stuff> = self.best[For::Fuel as usize].iter().map(|(_, m)| m.stuff).collect();
        let mut table = vec![[f32::INFINITY; NEEDS]; HEATS];
        for v in [0.01f32, 0.03, 0.1, 0.4, 1.5, 6.0, 25.0] { for blown in [0.0f32, 75.0, 600.0] { if blown > 75.0 && v < 0.1 { continue; }
            for fuel in &fuels { for (k, stands) in kilns.iter().map(|k| (Some(&k.0), k.1)).chain([(None, 1200.0)]) {
                let top = fire(fuel, v, k.map(|k| (k, 0.2, 0.05)), blown).min(stands);
                let mj = (3.0e5 * v * (fuel.get(BURNS) / 15.0).min(1.5) + 3000.0 * blown) * 6.0 * 3600.0 / 1e6;
                let hours = mj * self.fuel + 1.0 + 6.0 * blown / 75.0 * (self.still / HAND) + if k.is_some() { v.powf(2.0 / 3.0) * 1.0 } else { 0.0 };
                for (i, row) in table.iter_mut().enumerate() { if heat_at(i) <= top { for (j, p) in row.iter_mut().enumerate() { let kg = (0.1 * 10f32.powi(j as i32)).min(v * 300.0); *p = p.min(hours / kg); } } }
            } }
        } }
        self.heats = table;
    }
    fn heating(&self, heat: f32, need: f32) -> f32 {
        let i = ((heat / 60.0).ln() / (3300.0f32 / 60.0).ln() * (HEATS - 1) as f32).ceil().clamp(0.0, (HEATS - 1) as f32) as usize; let j = ((need / 0.1).max(1.0).log10() as usize).min(NEEDS - 1); self.heats[i][j]
    }
    /// How many times as long a step of making takes those who do it for so many hours a year (in the whole group), one or two of them doing it for all.
    fn unskilled(&self, step: u64, hours: f32) -> f32 {
        let (hard, most) = (300.0 * 10f32.powf(fixed(self.h.w.seed, step, 17)), 1.5 + 2.5 * fixed(self.h.w.seed, step, 18)); let each = if self.off == Off::Practice { hours / (self.n / 2.0).max(1.0) } else { hours.min(1500.0) };
        1.0 / practised(each * 5.0, hard, most)
    }
    fn price(&self, m: &Made, need: f32) -> f32 {
        let need = need.max(0.05); let part = if self.off == Off::Size { 4.0 / self.n } else { 1.0 };
        m.raw.iter().map(|(i, s)| { let p = s * self.fetch(*i, need * s); p * self.unskilled(*i as u64, p * need) }).sum::<f32>() + m.heats.iter().map(|(t, s)| { let p = s * self.heating(*t, need * s * part); p * self.unskilled(1000 + (t.ln() * 4.0) as u64, p * need) }).sum::<f32>()
    }
    fn fuel_price(&self, m: &Made) -> f32 { let r = m.stuff.get(BURNS); if r < 5.0 { f32::INFINITY } else { self.price(m, 3000.0 * self.n / 10.0) / r } }
    /// Hours a year to break up so many cubic metres with this edge, making new edges included.
    fn work(&self, m: &Made, hard: f32, vol: f32, fine: f32) -> f32 {
        let hand = vol / press_on(&m.stuff, hard, WATTS, fine).max(1e-9);
        let power = if fine > 10.0 { self.still.min(self.force) } else { self.force };
        // whoever guides something stronger than a body still has to be there: up to a hundred times the strength of one
        let h = if power < HAND { hand * (power / HAND + 0.01) } else { hand };
        let shape = 0.5 + 2.0e-4 / press_on(&m.stuff, m.stuff.get(HARD), WATTS, 1.0).max(1e-7);
        let new = hand / edge_lasts(&m.stuff, hard); h + new * (shape.min(30.0) + 0.4 * self.price(m, 0.4 * new))
    }
    fn edge_work(&self, f: For, hard: f32, vol: f32, fine: f32) -> f32 { self.best[f as usize].iter().map(|(_, m)| self.work(m, hard, vol, fine)).fold(f32::INFINITY, f32::min) }
    /// Strength that doesn't come from people: animals that let others come near, running water, wind, and stuffs that turn flows. Hours for a megajoule.
    fn powers(&mut self) {
        let mut any = HAND; let c = &self.h.c; let n = alone(self.n, self.off == Off::Size);
        for k in 0..40 { let a = &self.h.w.kinds[k]; if a.calm > 0.4 && a.kg > 100.0 && self.h.lives[k] > 0.1 { let watts = a.kg * 1.2; any = any.min(1.0 / (2.0 * watts * 0.0036) + 300.0 / (watts * 0.0036 * 900.0)); } }
        // a wheel or a sail, or anything that moves: as heavy as its strength asks for, lasts twenty years with a twentieth of the work each year again
        let need = 40.0 * n; let mut still = any;
        for (heavy, fast, near) in [(1000.0, c.fast, c.river < 3.0), (1.2, c.wind, true)] { if near { for a in [1.0f32, 4.0, 16.0, 64.0] { let watts = takes_from(heavy, fast, a); let mj = (watts * 0.0036 * 3000.0).min(need); if mj > 0.0 { still = still.min(self.mover(watts) / 10.0 / mj); } } } }
        let b = |f: For, from, to| self.best[f as usize].iter().map(|(_, m)| (m.stuff.turns(from, to), self.price(m, 5.0))).fold((0.0f32, 0.0f32), |a, b| if b.0 > a.0 && b.1.is_finite() { b } else { a });
        let (hf, hu, uf, lf, lu) = (b(For::HeatForce, HEAT, FORCE), b(For::HeatUnseen, HEAT, UNSEEN), b(For::UnseenForce, UNSEEN, FORCE), b(For::LightForce, LIGHT, FORCE), b(For::LightUnseen, LIGHT, UNSEEN));
        // per kg some 1000 W of heat go through it, or 60 W of light a layer of a third of a mm; it works 3000 hours a year for five years
        let mj_kg = 0.0036 * 3000.0 * 5.0;
        for (turn, cost, heat) in [(hf.0, hf.1, true), (hu.0 * uf.0, hu.1 + uf.1, true), (lf.0, lf.1, false), (lu.0 * uf.0, lu.1 + uf.1, false)] { if turn > 1e-5 {
            let through = if heat { 1000.0 } else { c.sun * 0.3 }; let kg = (need * 5.0 / (through * turn * mj_kg)).max(1.0); any = any.min((cost + 3.0) * kg / (need * 5.0) + self.mover(need / 0.0036 / 3000.0) / 10.0 / need + if heat { self.fuel / turn } else { 0.0 }); } }
        self.force = any.min(HAND); self.still = still.min(any).min(HAND); if self.off == Off::Strong { self.force = HAND; self.still = HAND; }
    }
    /// Hours to make something that moves with so many watts. Shaped with an edge, or in the heat in which it gives way.
    fn mover(&self, watts: f32) -> f32 {
        self.best[For::Soil as usize].iter().chain(&self.best[For::Wood as usize]).chain(&self.best[For::Wall as usize]).chain(&self.best[For::Store as usize]).map(|(_, m)| { let kg = bears(&m.stuff, watts); let by_edge = 1.0 / m.stuff.get(HEAVY) / press(&self.edge[1], &m.stuff, WATTS, 8.0).max(1e-9); let by_heat = 1.0 + self.heating(m.stuff.get(STANDS) * 1.05, kg); let shape = kg * by_edge.min(by_heat); 20.0 + kg * self.price(m, kg / 20.0) + shape * self.unskilled(2000, shape / 20.0) }).fold(f32::INFINITY, f32::min)
    }
    /// Carrying is strength too. Somebody still has to lead what pulls; with a cart one leads twenty times what one carries.
    fn haul(&self) -> f32 { (self.force / HAND).max(0.05) }
    /// How good a stuff is for one use: hours a year it would take (less is better).
    fn worth(&self, f: For, m: &Made) -> f32 {
        let n = self.n;
        match f {
            For::Soil | For::Wood | For::Stalk => { let (h, v) = self.typical(f); self.work(m, h, v, 1.0) }
            For::Grind => { let (h, v) = self.typical(f); self.work(m, h, v, 50.0) }
            For::Store => { let kg = 100.0 * n; self.store(m, kg, &self.h.w.kinds[self.grain()].food).1 }
            For::Wall => self.house(m, 8.0f32.min(n), 1.0).0,
            For::Wear => self.wear(m, n),
            For::Fuel => self.fuel_price(m),
            For::Pot => if !holds_water(&m.stuff, 0.01) || m.stuff.get(STANDS) < 250.0 { f32::INFINITY } else { (0.01 / m.stuff.get(WARMTH)) * 20.0 + self.price(m, n) + 3.0 / (m.stuff.get(TOUGH) * m.stuff.get(HARD)).sqrt() },
            For::Kiln => 1.0e4 / m.stuff.get(STANDS) + 0.05 * self.price(m, 20.0 * n).min(100.0) + 0.2 * m.stuff.get(WARMTH).sqrt(),
            For::Arm => (1.0 + 0.1 * self.price(m, 0.3 * n)) / armed(&m.stuff),
            For::HeatForce => self.turner(m, HEAT, FORCE), For::HeatUnseen => self.turner(m, HEAT, UNSEEN), For::UnseenForce => self.turner(m, UNSEEN, FORCE), For::LightForce => self.turner(m, LIGHT, FORCE), For::LightUnseen => self.turner(m, LIGHT, UNSEEN),
            For::Ground => if m.stuff.get(HARMS) > 0.5 { f32::INFINITY } else { self.price(m, 20.0 * n / m.stuff.get(TENDS)) / m.stuff.get(TENDS) + 0.02 / m.stuff.get(TENDS) },
        }
    }
    fn turner(&self, m: &Made, a: usize, b: usize) -> f32 { (1.0 + 0.02 * self.price(m, 5.0)) / m.stuff.turns(a, b) }
    fn grain(&self) -> usize { (19..26).max_by(|a, b| self.h.lives[*a].total_cmp(&self.h.lives[*b])).unwrap() }
    /// Building one hull a year out of `m`: thickness, and hours a year with it lasting as long as its stuff does.
    fn build(&self, m: &Made, h: &Hull) -> f32 {
        let vol = h.stuff(); let kg = vol * m.stuff.get(HEAVY); let lasts = (0.3 / (365.0 * m.stuff.get(ROTS) + 0.01)).min(20.0).max(0.5);
        kg * (self.price(m, kg / lasts) + 0.01) / lasts + 2.0 * h.skin() * 0.2 / lasts
    }
    /// A store for so many kg: part lost in a year, and hours a year for it and for what is lost. As many small ones as there are families, or one.
    fn store(&self, m: &Made, kg: f32, food: &Stuff) -> (f32, f32) {
        let many = if self.off == Off::Size { self.n / 4.0 } else { 1.0 }; let v = (kg / 600.0 / many).max(0.02); let mut best = (1.0, f32::INFINITY);
        for t in [0.01f32, 0.03, 0.1, 0.3] { let h = Hull { volume: v, thick: t, open: 0.0 }; let lost = lost_in_a_year(&h, &m.stuff, food, self.h.c.rain, self.h.c.warm, 1.0); let hours = many * self.build(m, &h) + kg * lost * food.get(FEEDS) / 1500.0; if hours < best.1 { best = (lost, hours); } }
        best
    }
    /// Houses for all, so many under each roof: hours a year, and the heat in MJ.
    fn house(&self, m: &Made, under: f32, extra: f32) -> (f32, f32) {
        // a beam reaches across, and somebody has to lift it
        let hands = if self.off == Off::Force { 2.0 } else { (self.n / 2.0).min(under / 2.0).max(2.0) }; let volume = 8.0 * under; let across = volume.cbrt() * 1.1; if 1.3 * across.powi(3) > LIFTS * hands * 1.5 { return (f32::INFINITY, 0.0); }
        let mut best = (f32::INFINITY, 0.0); let c = &self.h.c;
        for t in [0.02f32, 0.05, 0.15, 0.4] {
            let h = Hull { volume, thick: t, open: 0.0 }; let per = leaks_warmth(&h, &m.stuff) + 0.35 * volume; let mut mj = 0.0;
            for q in 0..4 { let out = c.warm + c.swing * [-1.0, 0.0, 1.0, 0.0][q]; mj += ((16.0 - out).max(0.0) * per - WARM * under).max(0.0) * 7.9; }
            let mj = mj / 0.3; let hours = self.build(m, &h) + mj * self.fuel; if hours < best.0 { best = (hours, mj); }
        }
        (best.0 * self.n / under * extra, best.1 * self.n / under)
    }
    fn wear(&self, m: &Made, n: f32) -> f32 {
        let c = &self.h.c; let cold = 31.0 - (c.warm - c.swing).max(-25.0); let t = m.stuff.get(WARMTH) * (1.7 * cold / WARM - 0.17).max(0.0); if m.stuff.get(HARD) > 60.0 { return f32::INFINITY; }
        let kg = t * 1.7 * m.stuff.get(HEAVY) * 0.27; let lasts = (2.0 * (m.stuff.get(TOUGH) / 10.0).sqrt()).clamp(0.3, 6.0); n * (kg * self.price(m, kg * n / lasts) + if kg > 0.05 { 10.0 + 6.0 * kg.min(8.0) } else { 3.0 }) / lasts
    }
}

// ---------------------------------------------------------------- trying things out
fn raws(h: &Home) -> Vec<Made> { (0..GROUND + 40).filter(|i| h.km[*i] < 300.0).map(|i| Made { stuff: h.raw(i), raw: vec![(i, 1.0)], heats: vec![], steps: 0 }).collect() }
/// Tries things, one after another, always from the best it has so far. Gives back what was known after each number in `stops`.
fn search(h: &Home, stops: &[usize], l: &mut Luck) -> Vec<Known> {
    let start = raws(h); let mut best: Best = FOR.iter().map(|_| vec![]).collect(); let mut out = vec![]; let mut bred = vec![0.0f32; 40];
    // the few kinds that give most of a field here are the ones it goes on sowing
    let mut sown: Vec<usize> = (0..40).filter(|k| h.w.kinds[*k].alone > 0.0 && h.km[GROUND + *k] < 100.0).collect(); let gives = |k: usize| h.w.kinds[k].alone * (-0.5 * ((h.c.warm - h.w.kinds[k].warm) / 9.0).powi(2)).exp(); sown.sort_by(|a, b| gives(*b).total_cmp(&gives(*a))); let some = sown.len() as f32 / (sown.len() + start.len()) as f32; sown.truncate(KEEP);
    // with bare raw stuffs first; prices need edges and fuel, so the first round uses the hardest stone and any wood
    let hard = start.iter().max_by(|a, b| a.stuff.x[HARD].total_cmp(&b.stuff.x[HARD])).unwrap().clone(); let burns = start.iter().max_by(|a, b| a.stuff.x[BURNS].total_cmp(&b.stuff.x[BURNS])).unwrap().clone(); let stands = start.iter().max_by(|a, b| a.stuff.x[STANDS].total_cmp(&b.stuff.x[STANDS])).unwrap().clone();
    for f in FOR { best[f as usize].push((f32::INFINITY, match f { For::Fuel => burns.clone(), For::Kiln => stands.clone(), _ => hard.clone() })); }
    let mut tops = vec![f32::INFINITY; FOR.len()]; let mut fresh = true; let mut done = 0; let last = *stops.last().unwrap();
    while done < last {
        let known = best.clone(); let shop = Shop::new(h, 128.0, Off::None, &known, &[]); let top = (0..HEATS).rev().find(|i| shop.heats[*i][3].is_finite()).map(heat_at).unwrap_or(60.0);
        // prices change as more is known, so what is known is weighed anew from time to time
        let mut next: Best = FOR.iter().map(|_| vec![]).collect();
        let put = |next: &mut Best, m: &Made, tops: &mut Vec<f32>| { for f in FOR { let v = shop.worth(f, m); let list = &mut next[f as usize]; if v.is_finite() && (list.len() < KEEP || v < list[KEEP - 1].0) && !list.iter().any(|(_, o)| o.stuff == m.stuff) { let at = list.partition_point(|(o, _)| *o <= v); list.insert(at, (v, m.clone())); list.truncate(KEEP); tops[f as usize] = list[0].0; } } };
        if fresh { for m in &start { put(&mut next, m, &mut tops); } fresh = false; }
        for list in &known { for (v, m) in list { if v.is_finite() || done == 0 { put(&mut next, m, &mut tops); } } }
        for m in start.iter().take(if done == 0 { 0 } else { start.len() }) { put(&mut next, m, &mut tops); }
        for (k, list) in next.iter_mut().enumerate() { if list.is_empty() { list.push(known[k][0].clone()); } }
        let pause = (done / 4).clamp(100, 4000); let until = stops.iter().copied().find(|s| *s > done).unwrap().min(done + pause);
        while done < until {
            done += 1;
            // one season of keeping the best for seed: 0.35% more, as measured with wheat over a hundred years, without an end in sight there
            if l.chance(some) { let k = sown[l.below(sown.len())]; bred[k] = (bred[k] + 0.0035 / h.w.kinds[k].shifts.ln()).min(1.0); continue; }
            let pick = |l: &mut Luck, next: &Best| -> Made { if l.chance(0.35) { start[l.below(start.len())].clone() } else { let f = &next[l.below(FOR.len())]; f[l.below(f.len())].1.clone() } };
            let a = pick(l, &next); let b = if l.chance(0.6) { Some((pick(l, &next), 0.02 * 25f32.powf(l.unit()))) } else { None };
            let (heat, wet, force) = if l.chance(0.85) { (60.0 * (top / 60.0).powf(l.unit()), 0.0, 0.0) } else { (15.0, 200.0 * l.unit(), 200.0 * l.unit()) }; let air = l.chance(0.5);
            let stuff = h.w.change.become_(&a.stuff, b.as_ref().map(|(b, s)| (&b.stuff, *s)), Done { heat, air, wet, press: force });
            // a part of it goes up in smoke
            let left = if heat > 200.0 && a.stuff.get(BURNS) > 3.0 { if air { 0.1 } else { 0.3 } } else { 0.9 };
            let mut raw = a.raw.clone(); let mut heats = a.heats.clone(); let s = b.as_ref().map_or(0.0, |b| b.1); for r in raw.iter_mut() { r.1 *= (1.0 - s) / left; } for r in heats.iter_mut() { r.1 *= (1.0 - s) / left; }
            if let Some((b, s)) = &b { for (i, p) in &b.raw { match raw.iter_mut().find(|r| r.0 == *i) { Some(r) => r.1 += p * s / left, None => raw.push((*i, p * s / left)) } } for (t, p) in &b.heats { heats.push((*t, p * s / left)); } }
            if heat > 60.0 { heats.push((heat, 1.0 / left)); } if heats.len() > 24 || raw.len() > 12 { continue; }
            let m = Made { stuff, raw, heats, steps: 1 + a.steps.max(b.as_ref().map_or(0, |b| b.0.steps)) }; put(&mut next, &m, &mut tops);
        }
        best = next; if stops.contains(&done) { out.push(Known { best: best.clone(), bred: bred.clone(), stone: vec![(1.0, hard.clone())] }); }
    }
    out
}

// ---------------------------------------------------------------- a year of life
#[derive(Clone, Debug, Default)]
struct Life { hours: f32, tasks: Vec<(String, f32)>, eats: [f32; 4], stored: f32, power: f32, under: f32, how: &'static str }
#[derive(Clone, Copy, PartialEq)]
enum Taken { Nobody, Guard, Wall, Hide, Nothing }

const SLOTS: usize = 12;
fn add(task: &mut Vec<(String, f32)>, k: impl Into<String>, v: f32) { let k = k.into(); match task.iter_mut().find(|t| t.0 == k) { Some(t) => t.1 += v, None => task.push((k, v)) } }
fn year(s: &Shop, n: f32, off: Off, way: Taken, herd: f32, ditch: bool, fields: bool) -> Option<Life> {
    let (h, w, c) = (s.h, s.h.w, &s.h.c); let workers = n / 2.0; let needs = EATS * 365.0 * n; let mut task: Vec<(String, f32)> = vec![];
    let mut eats = [0.0f32; 4];
    // animals that let others come near: somebody has to be with them all day, with ten as with a hundred
    let mut left = 1.0;
    if herd > 0.0 {
        let k = (33..40).filter(|k| w.kinds[*k].calm > 0.4 && h.lives[*k] > 0.1).max_by(|a, b| (w.kinds[*a].herd).total_cmp(&w.kinds[*b].herd))?; let a = &w.kinds[k];
        let want = needs * herd / if way != Taken::Nobody && way != Taken::Guard { workers / (workers + h.foes) } else { 1.0 }; let area = want / (a.herd * c.grass.max(0.05)) / 100.0; let r = (area / 3.14).sqrt(); if r > 60.0 || s.tight.is_some_and(|t| area > t.area * (1.0 - t.sown)) { return None; }
        let beasts = want / (a.kg * 700.0); let herds = if off == Off::Presence { (n / 4.0) * (beasts / (n / 4.0) / 100.0).ceil() } else { (beasts / 100.0).ceil() };
        add(&mut task, "herding", herds * 3650.0 + want / 8000.0); left -= herd; eats[3] = herd;
    }
    // what grows and runs wild, and what is sown: for each kind what a kcal costs at the margin, more the further one has to go
    struct Src { k: usize, sown: bool, supply: f32, base: f32, trip: f32, open: Vec<usize>, used: f32, cap: f32, ha: f32 }
    let mut src: Vec<Src> = vec![]; let stick = press_on(&earth(3), 0.3, WATTS, 1.0); let faster = 1.0 / (s.edge_work(For::Soil, 0.3, 100.0, 1.0) / 100.0) / stick;
    let grind = |k: &Kind| if k.fine > 0.0 { let kg = 1000.0; s.edge_work(For::Grind, k.food.get(HARD), kg / k.food.get(HEAVY), k.fine) / (kg * k.food.get(FEEDS)) } else { 0.0 };
    let dry = (c.rain / 0.9).min(1.0); let water = if ditch && off != Off::Water { 1.0 } else { dry };
    let apart = if off == Off::Luck { 1.0 } else { (n / 4.0).max(1.0) }; let even = h.ups * (w.common + (1.0 - w.common) / apart).sqrt();
    let arm = s.best[For::Arm as usize].iter().map(|(_, m)| armed(&m.stuff)).fold(1.0, f32::max);
    let reap_stalk = s.edge_work(For::Stalk, 5.0, 0.35 * 100.0, 1.0) / 100.0; let near = |k: &usize| w.kinds[*k].alone > 0.0 && h.km[GROUND + *k] < 100.0 && (c.warm - w.kinds[*k].warm).abs() < 14.0; let air = (0..40).filter(near).map(|k| w.kinds[k].brings).fold(0.0, f32::max);
    // the cheapest stuff that feeds the ground: hours for a kg of what growing things need, and how much of it is in a kg
    let tend = s.best[For::Ground as usize].iter().map(|(_, m)| { let t = m.stuff.get(TENDS); (s.price(m, 20.0 * n / t) / t, t) }).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    for k in 0..40 {
        let a = &w.kinds[k]; if h.lives[k] < 0.03 && !(a.alone > 0.0 && h.km[GROUND + k] < 100.0) { continue; } let feeds = a.food.get(FEEDS) * (1.0 - 0.5 * a.food.get(HARMS)); if feeds < 50.0 { continue; }
        let open: Vec<usize> = (0..SLOTS).filter(|t| { let d = ((*t as f32 + 0.5) / SLOTS as f32 - a.ripe).rem_euclid(1.0); d < a.lasts.max(1.0 / SLOTS as f32) }).collect();
        let days = 365.0 * a.lasts.max(0.03); let g = grind(a);
        if h.lives[k] >= 0.03 {
            let supply = a.wild * h.lives[k];
            if a.kg > 0.0 {
                // a large animal: several close in on it at the same moment; what they can't eat before it rots is lost
                let one = a.kg * 0.5 * feeds; let there = supply / (0.15 * one); let mut rate = 0.0f32; let most = if off == Off::Force { 2.0 } else { workers.min(40.0) };
                for m in [1.0f32, 2.0, 4.0, 8.0, 16.0, 32.0] { if m > most { break; } let meet = 0.4 * there * 0.1 * (0.3 + a.calm); let win = struggle(m, arm, a.kg / 70.0, 1.0); rate = rate.max(one * meet * win / (m * (1.0 + 3.0 * meet))); }
                let eaters = if off == Off::Luck { 4.0 } else { n }; let good = (eaters * EATS * (0.7 / a.food.get(ROTS)).min(60.0) / one).min(1.0); rate *= good;
                if rate > 20.0 { src.push(Src { k, sown: false, supply: supply * good, base: 1.0 / rate, trip: (6.0 * rate).min(CARRIES * feeds), open: open.clone(), used: 0.0, cap: f32::INFINITY, ha: 0.0 }); }
            } else {
                let rate = 1.0 / ((1.0 - a.hard) / a.hand + a.hard / (a.hand * faster.max(1.0))); src.push(Src { k, sown: false, supply, base: 1.0 / rate + g, trip: (6.0 * rate).min(CARRIES * feeds), open: open.clone(), used: 0.0, cap: workers * 10.0 * days * rate, ha: 0.0 });
            }
        }
        if fields && a.alone > 0.0 && h.km[GROUND + k] < 100.0 && (c.warm - a.warm).abs() < 14.0 {
            let fit = (-0.5 * ((c.warm - a.warm) / 9.0).powi(2)).exp(); let light = (a.alone * a.shifts.powf(if off == Off::Breed { 0.0 } else { s.bred[k] })).min(3.5e7) * (0.5 + 0.5 * c.soil.min(1.0)) * water * fit; if light < 1.0e5 { continue; }
            let bears = a.waits > 0.0; let feed = off != Off::Feed; let spare = s.tight.map_or(0.0, |t| t.spare); let dung = if feed && herd > 0.0 { s.tight.map_or(60.0, |t| (0.25 * c.gives * (1.0 - t.sown) / t.sown.max(0.05)).min(100.0)) } else { 0.0 };
            let dig = s.edge_work(For::Soil, 0.3, 40000.0, 1.0) / 40000.0; let strong = 0.3 + 0.7 * s.force / HAND; let mut best: Option<(f32, Src)> = None;
            // how often the ground rests, how much is brought to it, and whether something that takes from the air grows there every third year
            for rest in [0.15f32, 0.4, 1.0] { for brought in [0.0f32, 40.0, 150.0, 400.0] { for turn in [false, true] { if (!feed && (brought > 0.0 || turn)) || (turn && air <= 0.0) || (bears && rest < 1.0) { continue; }
                let saved = if rest < 1.0 { 0.8 * (c.gives / rest).min(160.0) } else { c.gives }; let own = saved + a.brings + 0.5 * (brought + dung) + if turn { 0.17 * air } else { 0.0 };
                // what people leave behind goes back too, half of it is lost on the way
                let mut gives = grows(light, own, a.takes); if feed { for _ in 0..3 { gives = grows(light, own + 0.4 * a.takes * gives / 1.0e6, a.takes); } }
                let gives = gives * (1.0 - a.seed) * if turn { 0.8 } else { 1.0 }; let kg = gives / a.food.get(FEEDS); let carry = 2.0 * 0.5 / WALKS / CARRIES * s.haul();
                let loosen = if bears { 30.0 } else { 400.0 }; let reap = if bears { gives / (a.hand * 3.0) } else if a.hard > 0.5 { 100.0 * dig + kg / 60.0 * strong } else { reap_stalk + 30.0 + kg / 60.0 * strong };
                let per = loosen * dig + 20.0 + if rest < 0.2 { 100.0 } else { 0.0 } + reap + if brought > 0.0 { brought * (tend.0 + carry / tend.1) } else { 0.0 } + 200.0 * dung * carry + if feed { 620.0 * gives / 1.0e6 * carry } else { 0.0 };
                let supply = gives * 100.0 * rest; let cost = per / gives + spare / supply; if gives > 5.0e4 && best.as_ref().is_none_or(|b| cost < b.0) { best = Some((cost, Src { k, sown: true, supply, base: per / gives + g, trip: 12.0 * gives / per, open: open.clone(), used: 0.0, cap: workers * 10.0 * days.max(15.0) / reap * gives, ha: gives })); }
            } } }
            if let Some((_, x)) = best { src.push(x); }
        }
    }
    if src.is_empty() { return None; }
    // fields and herds can't be hidden: whoever is nearby takes of what is ripe as fast as those who sowed it
    let open_kept = if way != Taken::Nobody && way != Taken::Guard { workers / (workers + h.foes) } else { 1.0 };
    // the store: how much of each kind is lost in a year. How large it gets is only known afterwards, so once with a guess and once more
    let can_store = way != Taken::Nothing && off != Off::Keep; let mut kg_stored = 60.0 * n; let mut result = None;
    for _ in 0..2 {
        for x in src.iter_mut() { x.used = 0.0; } let mut ground = 0.0;
        let hull = s.best[For::Store as usize].iter().map(|(_, m)| (s.store(m, kg_stored.max(1.0), &w.kinds[s.grain()].food).1, m)).min_by(|a, b| a.0.total_cmp(&b.0))?.1;
        let lost: Vec<f32> = src.iter().map(|x| s.store(hull, kg_stored.max(1.0), &w.kinds[x.k].food).0.min(0.9999)).collect(); let found = if way == Taken::Hide { 1.0 - (-180.0 * h.hides / 12.0f32 * h.foes / 20.0).exp() } else { 0.0 };
        let mut in_store = [0.0f32; SLOTS]; let mut stored = 0.0; let chunk = needs * left / (SLOTS * 8) as f32; let mut hours = vec![0.0f32; src.len()];
        for t in 0..SLOTS { for _ in 0..8 {
            let mut b = (f32::INFINITY, 0, 0.0, 0);
            for (i, x) in src.iter().enumerate() {
                let wait = x.open.iter().map(|o| (t + SLOTS - o) % SLOTS).min().unwrap(); if wait > 0 && !can_store { continue; }
                let keeps = (1.0 - lost[i]).powf((wait as f32 + 0.3 * (wait > 0) as u8 as f32) / SLOTS as f32) * if wait > 0 { 1.0 - found } else { 1.0 }; if keeps < 0.05 { continue; }
                let more = chunk / keeps * if x.sown { (1.0 + even) / open_kept } else { 1.0 }; if x.used + more > x.cap { continue; }
                if let Some(l) = s.tight { if x.sown { if ground + more / x.supply > l.area * l.sown { continue; } } else if x.used + more > x.supply * l.area * (1.0 - l.sown) { continue; } }
                let r = ((x.used + more) / x.supply / 3.14).sqrt() * 0.67; if r > 25.0 { continue; }
                let cost = (more / chunk) * (x.base + 2.0 * r * 1.5 / WALKS / x.trip) + if wait > 0 { 1e-5 } else { 0.0 } + if let (true, Some(l)) = (x.sown, s.tight) { more / chunk / x.supply * l.spare } else { 0.0 };
                if cost < b.0 { b = (cost, i, more, wait); }
            }
            if b.0.is_infinite() { return result; }
            let (_, i, more, wait) = b; let x = &mut src[i]; x.used += more; if x.sown { ground += more / x.supply; } let kg = more / w.kinds[x.k].food.get(FEEDS); for d in 0..wait { in_store[(t + SLOTS - 1 - d) % SLOTS] += kg; } if wait > 0 { stored += chunk; } hours[i] += 0.0;
        } }
        kg_stored = in_store.iter().copied().fold(0.0, f32::max) * if fields { 1.0 + even } else { 1.0 };
        result = Some(Life { stored: stored / needs, ..Default::default() }); let _ = hours;
    }
    let mut ha = 0.0;
    for x in &src { if x.used > 0.0 { let r = (x.used / x.supply / 3.14).sqrt() * 0.67; let v = x.used * (x.base + 2.0 * r / WALKS / x.trip * if x.sown { s.haul() } else { 1.0 }); add(&mut task, format!("{}{}", if x.sown { "field " } else if w.kinds[x.k].kg > 0.0 { "hunt " } else { "gather " }, x.k), v); let part = x.used / needs; if x.sown { eats[2] += part; ha += x.used / x.ha; } else if w.kinds[x.k].kg > 0.0 { eats[1] += part; } else { eats[0] += part; } } }
    if fields && ha == 0.0 { return None; }
    if ditch { // a ditch from the river to the fields, and small ones in them; a fifth silts up each year
        let own = if off == Off::Size { n / 4.0 } else { 1.0 }; let vol = own * c.river.max(0.05) * 1000.0 * 0.5 * (1.0 + (ha / own / 50.0).sqrt()) + 40.0 * ha; add(&mut task, "ditch", s.edge_work(For::Soil, 0.3, vol * 0.2, 0.5));
    }
    let many = if off == Off::Size { 4.0 } else { n };
    if kg_stored > 1.0 { let hull = s.best[For::Store as usize].iter().map(|(_, m)| s.store(m, kg_stored, &w.kinds[s.grain()].food).1 - kg_stored * s.store(m, kg_stored, &w.kinds[s.grain()].food).0 * w.kinds[s.grain()].food.get(FEEDS) / 1500.0).fold(f32::INFINITY, f32::min); add(&mut task, "store", hull.max(0.0)); }
    let mut house = (f32::INFINITY, 0.0, 4.0); for u in sizes() { if u > many { break; } for (_, m) in &s.best[For::Wall as usize] { let (v, mj) = s.house(m, u, 1.0); if v < house.0 { house = (v, mj, u); } } } if house.0.is_infinite() { return None; }
    add(&mut task, "fuel", house.1 * s.fuel); add(&mut task, "house", house.0 - house.1 * s.fuel);
    add(&mut task, "clothes", s.best[For::Wear as usize].iter().map(|(_, m)| s.wear(m, n)).fold(f32::INFINITY, f32::min).min(200.0 * n));
    // cooking: a pot, or without one three times the fire; somebody has to stay with it
    let pot = s.best[For::Pot as usize].iter().any(|(v, _)| v.is_finite()); let mut cook = (f32::INFINITY, 0.0); for u in sizes() { if u > many { break; } let fire = (0.6 * u + 3.0 * u.powf(0.67)) * if pot { 1.0 } else { 3.0 } * 365.0 * s.fuel; let by = (if off == Off::Presence { u / 4.0 } else { 1.0 } + 0.4 * u * (0.5 + 0.5 * s.haul())) * 365.0; let v = (fire + by) * n / u; if v < cook.0 { cook = (v, fire * n / u); } }
    add(&mut task, "fuel", cook.1); add(&mut task, "cooking", cook.0 - cook.1);
    add(&mut task, "home", 0.5 * n * 365.0 * (0.5 + 0.5 * s.haul()));
    add(&mut task, "water", n * 4.0 * 365.0 * bring(c.river + 0.1) * s.haul());
    let at_home: f32 = task.iter().filter(|t| ["cooking", "clothes", "house", "home"].contains(&t.0.as_str())).map(|t| t.1).sum(); let out: f32 = task.iter().map(|t| t.1).sum::<f32>() - at_home;
    // small children: carried along they slow one down, or somebody stays with them, with one as with eight
    let small = 0.12 * n; let carry = small * 0.4 * out / workers; let groups = if off == Off::Presence { n / 4.0 } else { 1.0 }; let stay = (groups * (small / groups / 8.0).ceil().max(1.0) * 12.0 * 365.0 - 0.7 * at_home).max(0.0); add(&mut task, "children", carry.min(stay));
    let mut how = "";
    if way == Taken::Guard || way == Taken::Wall {
        // others who are armed as well as anybody here. In the open they stay away from 1.75 times as many; behind a wall each counts three times. Only those count who can be there in time: an hour's way.
        let dense = s.tight.map_or(f32::INFINITY, |t| n / t.area); let there = workers.min(dense / 2.0 * 3.14 * 36.0); if there < 1.75 * h.foes / if way == Taken::Wall { 3.0 } else { 1.0 } { return None; }
        let edge = 2.0 * (3.14 * n / 150.0 * 1.0e4f32).sqrt(); let watch = 24.0 * 365.0 * (edge / h.sight).max(1.0); let r = (n * 0.4 / 100.0f32 / 3.14).sqrt() + 0.5; let back = r / WALKS + 0.2; let axe = s.edge[1]; let mut wall = f32::INFINITY;
        for (_, m) in s.best[For::Store as usize].iter().chain(&s.best[For::Wall as usize]) { for t in [0.1f32, 0.3, 1.0, 2.0] { if 0.5 * t / (press(&axe, &m.stuff, WATTS, 0.3) * 4.0) > back { let kg = edge * 2.5 * t * m.stuff.get(HEAVY); let lasts = (0.3 / (365.0 * m.stuff.get(ROTS) + 0.01)).clamp(0.5, 20.0); wall = wall.min(kg * (s.price(m, kg / lasts) + 0.02) / lasts); } } }
        let stay = if way == Taken::Wall { f32::INFINITY } else { (1.75 * h.foes * 10.0 * 365.0 - 0.7 * at_home).max(0.0) }; if wall.min(stay).is_infinite() { return None; } how = if wall < stay { "wall" } else { "many at home" }; add(&mut task, "watching", watch + wall.min(stay));
    }
    if way == Taken::Hide { how = "hidden"; add(&mut task, "hiding", 0.02 * kg_stored); }
    // what lies in a house can be taken too, and has to be made again: clothes, pots, tools
    if way == Taken::Hide || way == Taken::Nothing { let part = h.foes / (workers + h.foes); let c = task.iter().find(|t| t.0 == "clothes").map_or(0.0, |t| t.1); add(&mut task, "made again", part * (c + 10.0 * n)); }
    if way == Taken::Nothing { how = "nothing to take"; }
    // practice: with others each does few things and those often; alone everybody does everything
    let speed = |name: &str, yearly: f32| { let id = name.bytes().fold(0u64, |a, b| a.wrapping_mul(131).wrapping_add(b as u64)); let (hard, most) = (300.0 * 10f32.powf(fixed(w.seed, id, 7)), 1.5 + 2.5 * fixed(w.seed, id, 8)); if ["watching", "children"].contains(&name) { 1.0 } else { practised(yearly * 5.0, hard, most) } };
    let first = task.clone(); let mut per = first.iter().map(|t| t.1).sum::<f32>() / workers;
    for _ in 0..4 { let mut sum = 0.0; for (i, t) in first.iter().enumerate() { let own = if off == Off::Practice { task[i].1 / workers } else { task[i].1.min(per) }; task[i].1 = t.1 / speed(&t.0, own); sum += task[i].1; } per = sum / workers; }
    let l = result.unwrap(); let ill = w.ill(n); let hours = per / 365.0 / (1.0 - ill); for t in task.iter_mut() { t.1 /= workers * 365.0; } task.push(("ill".into(), hours * ill)); task.sort_by(|a, b| b.1.total_cmp(&a.1));
    Some(Life { hours, tasks: task, eats, stored: l.stored, power: HAND / s.force, under: house.2, how })
}

// ---------------------------------------------------------------- learning
/// So many changes seen; how much of what comes of 200 new ones is foretold. By what shows alone, or (`inside`) with the whole make-up known, as in tables of measured stuffs.
/// Gives back the part of the variation foretold, and the mean error against plain guessing; means over the properties.
fn learned(w: &World, seen: usize, inside: bool) -> (f32, f32) {
    let mut l = Luck(mix(w.seed, 0x1EA2, 3)); let raw: Vec<Stuff> = w.ground.iter().map(|g| g.stuff).chain(w.kinds.iter().map(|k| k.rest)).chain(w.kinds.iter().map(|k| k.food)).collect(); let mut pool = raw.clone();
    let mut one = |pool: &mut Vec<Stuff>| { let a = pool[l.below(pool.len())]; let b = pool[l.below(pool.len())]; let s = if l.chance(0.5) { 0.0 } else { 0.5 * l.unit() }; let heat = 60.0 * (1500.0f32 / 60.0).powf(l.unit()); let air = l.chance(0.5);
        let y = w.change.become_(&a, if s > 0.0 { Some((&b, s)) } else { None }, Done { heat, air, wet: 0.0, press: 0.0 }); let see = |a: &Stuff| -> Vec<f32> { if inside { a.x.iter().map(|v| v / 3.0).collect() } else { w.change.signs(a).to_vec() } };
        let mut x: Vec<f32> = see(&a); x.extend(see(&b).iter().map(|v| v * s * 2.0)); x.extend([s * 2.0, (heat / 300.0).ln() * 0.4, air as u8 as f32 * 0.5]); for v in x.iter_mut() { *v += 0.03 * l.bell(); } if pool.len() < 400 { pool.push(y); } (x, scaled(&y)) };
    let seen: Vec<_> = (0..seen).map(|_| one(&mut pool)).collect(); let new: Vec<_> = (0..200).map(|_| one(&mut pool)).collect();
    let near = |a: &[f32], b: &[f32], r: f32| (-a.iter().zip(b).map(|(p, q)| (p - q) * (p - q)).sum::<f32>() / (2.0 * r * r)).exp();
    // what is alike comes out alike: weights over all it has seen, with how near is near chosen on what it has seen itself
    let solve = |train: &[(Vec<f32>, [f32; MAIN])], ask: &[(Vec<f32>, [f32; MAIN])], r: f32| -> (f32, f32) {
        let n = train.len(); let mean: [f32; MAIN] = std::array::from_fn(|d| train.iter().map(|t| t.1[d]).sum::<f32>() / n as f32); let mut a = vec![0.0f64; n * n]; for i in 0..n { for j in 0..n { a[i * n + j] = near(&train[i].0, &train[j].0, r) as f64 + if i == j { 0.05 } else { 0.0 }; } }
        for i in 0..n { for j in 0..=i { let mut s = a[i * n + j]; for k in 0..j { s -= a[i * n + k] * a[j * n + k]; } a[i * n + j] = if i == j { s.max(1e-9).sqrt() } else { s / a[j * n + j] }; } }
        let mut good = 0.0; let mut err = 0.0; for d in 0..MAIN { let mut y: Vec<f64> = train.iter().map(|t| (t.1[d] - mean[d]) as f64).collect(); for i in 0..n { for k in 0..i { y[i] -= a[i * n + k] * y[k]; } y[i] /= a[i * n + i]; } for i in (0..n).rev() { for k in i + 1..n { y[i] -= a[k * n + i] * y[k]; } y[i] /= a[i * n + i]; }
            let (mut off, mut all, mut e, mut f) = (0.0, 0.0, 0.0f32, 0.0f32); for q in ask { let g: f32 = mean[d] + train.iter().zip(&y).map(|(t, w)| near(&q.0, &t.0, r) * *w as f32).sum::<f32>(); off += (g - q.1[d]).powi(2); all += (mean[d] - q.1[d]).powi(2); e += (g - q.1[d]).abs(); f += (mean[d] - q.1[d]).abs(); } good += 1.0 - off / all.max(1e-6); err += e / f.max(1e-6); }
        (good / MAIN as f32, err / MAIN as f32) };
    let cut = seen.len() * 3 / 4; let r = [0.5f32, 1.0, 2.0, 4.0, 8.0].into_iter().max_by(|a, b| solve(&seen[..cut], &seen[cut..], *a).0.total_cmp(&solve(&seen[..cut], &seen[cut..], *b).0)).unwrap(); solve(&seen, &new, r)
}

/// Earth itself, with what people there knew. Lives that were measured: the only thing the planner may be fitted to.
fn on_earth() {
    let mut w = World::new(1); for (i, g) in w.ground.iter_mut().enumerate() { *g = Ground { stuff: earth(match i { 0..=4 => 0, 5..=12 => 1, _ => 2 }), often: 0.1 }; }
    let class = |i: usize| match i { 0..=6 => 6, 7..=11 => 7, 12..=18 => 8, 19..=25 => 9, _ => 10 };
    for (i, k) in w.kinds.iter_mut().enumerate() { let c = class(i); k.food = earth(c); k.rest = earth(match c { 6 | 7 => 3, 8 | 9 => 4, _ => 5 }); k.warm = 11.0; k.wet = 0.8; k.ripe = [0.5, 0.65, 0.7, 0.55, 0.3][c - 6]; k.lasts = [0.15, 0.12, 0.6, 0.1, 1.0][c - 6]; k.hand = [1500.0, 1800.0, 1100.0, 700.0, 1300.0][c - 6]; k.wild = [25000.0, 25000.0, 25000.0, 25000.0, 40000.0][c - 6]; k.alone = [1.5e6, 1.5e6, 2.2e6, 1.7e6, 0.0][c - 6]; k.takes = [4.0, 7.0, 4.0, 7.0, 0.0][c - 6]; k.brings = if i == 20 { 80.0 } else { 0.0 }; k.shifts = 16.0; k.seed = 0.2; if i >= 33 { k.kg = [30.0, 60.0, 120.0, 250.0, 400.0, 600.0, 1500.0][i - 33]; k.calm = if i == 37 { 0.6 } else { 0.1 }; } }
    let made = |s: Stuff, raw: Vec<(usize, f32)>, heats: Vec<(f32, f32)>| Made { stuff: s, raw, heats, steps: 0 };
    let with = |s: Stuff, v: &[(usize, f32)]| { let mut s = s; for (k, v) in v { s.x[*k] = stretch(*k, *v); } s };
    let flint = made(with(earth(1), &[(HARD, 250.0), (TOUGH, 0.05)]), vec![(5, 1.0)], vec![]); let wood = made(earth(3), vec![(GROUND, 1.0)], vec![]); let hide = made(earth(5), vec![(GROUND + 33, 1.0)], vec![]); let clay = made(earth(0), vec![(0, 1.0)], vec![]);
    let pot = made(with(earth(1), &[(HARD, 25.0), (STANDS, 1000.0), (WARMTH, 0.8), (WATER, 1e-3)]), vec![(0, 1.2)], vec![(800.0, 1.2)]); let kiln = made(with(earth(1), &[(HARD, 25.0), (STANDS, 1500.0), (WARMTH, 0.9)]), vec![(0, 1.2)], vec![(1000.0, 1.2)]);
    let salt = made(with(earth(2), &[(TENDS, 0.4)]), vec![(16, 1.0)], vec![(600.0, 5.0)]);
    let iron = made(with(earth(2), &[(HEAVY, 7800.0), (HARD, 1200.0), (TOUGH, 40.0), (STANDS, 1450.0)]), vec![(15, 4.0), (GROUND, 60.0)], vec![(300.0, 60.0), (1250.0, 4.0)]);
    let mut c = Cell { warm: 10.0, swing: 8.0, rain: 0.8, soil: 0.9, wood: 0.6, grass: 0.6, river: 0.5, fast: 1.5, wind: 4.5, sun: 150.0, gives: 25.0, level: 0.4 };
    let mut km = vec![5.0; GROUND + 40]; km[0] = 0.3; km[5] = 4.0; km[15] = 10.0; km[GROUND] = 0.7; km[GROUND + 33] = 3.0;
    let mut h = Home { w: &w, x: 0.0, y: 0.0, c, km, lives: (0..40).map(|k| if k % 2 == 0 || k == 37 { 0.8 } else { 0.0 }).collect(), ups: 0.25, sight: 100.0, hides: 0.1, foes: 20.0 };
    println!("Earth, hours a day for each working person; measured in eight small societies: 6.5 to 8 with everything at home");
    for (what, n, set, fields, own_wild) in [("camp of 25, stone and hides, nobody sows", 25.0, 0, false, 1.0f32), ("family of 5, stone, pots, hoes", 5.0, 1, true, 1.0), ("village of 150, stone, pots, hoes", 150.0, 1, true, 1.0), ("village of 500, iron, oxen, a mill", 500.0, 2, true, 0.3), ("the same, and saltpetre or ammonia made in great heat", 500.0, 3, true, 0.3)] {
        h.lives = (0..40).map(|k| if k % 2 == 0 || k == 37 { 0.8 * own_wild } else { 0.0 }).collect(); if set < 2 { c.fast = 0.0; c.wind = 0.0; } else { c.fast = 1.5; c.wind = 4.5; } h.c = c;
        let edge = if set >= 2 { &iron } else { &flint }; let list = |v: Vec<&Made>| v.into_iter().map(|m| (1.0, m.clone())).collect::<Vec<_>>(); let mut best: Best = FOR.iter().map(|f| match f { For::Ground => list(vec![if set == 3 { &salt } else { &wood }]), For::Soil => list(vec![&wood, edge]), For::Wood | For::Stalk | For::Arm => list(vec![edge]), For::Grind => list(vec![&flint]), For::Store => list(if set > 0 { vec![&clay, &pot, &wood] } else { vec![&wood] }), For::Wall => list(vec![&wood, &hide]), For::Wear => list(vec![&hide]), For::Fuel => list(vec![&wood]), For::Pot => list(vec![&pot]), For::Kiln => list(vec![&kiln]), _ => list(vec![&wood]) }).collect(); if set == 0 { for m in best[For::Pot as usize].iter_mut() { m.0 = f32::INFINITY; } }
        if set < 2 { let mut v = w.clone(); for k in v.kinds.iter_mut() { k.calm = 0.0; } let h2 = Home { w: &v, km: h.km.clone(), lives: h.lives.clone(), ..h }; print_life(what, &earth_life(&h2, n, &best, fields), &Shop::new(&h2, n, Off::None, &best, &[])); land_carries(&h2, n, &best, fields, 0.2); } else { print_life(what, &earth_life(&h, n, &best, fields), &Shop::new(&h, n, Off::None, &best, &[])); land_carries(&h, n, &best, fields, if set == 3 { 1.0 } else { 0.35 }); }
    }
}
fn land_carries(h: &Home, n: f32, best: &Best, fields: bool, bred: f32) { let k = Known { best: best.clone(), bred: vec![bred; 40], stone: vec![] }; println!("    the land carries {:.1} people a square km, {:.1} if nothing is brought to the ground", carries(h, n, &k, Off::None, fields, false), carries(h, n, &k, Off::Feed, fields, false)); }
fn earth_life(h: &Home, n: f32, best: &Best, fields: bool) -> Life { let s = Shop::new(h, n, Off::None, best, &[0.4; 40]); let mut top = Life { hours: f32::INFINITY, ..Default::default() }; for f in if fields { vec![true] } else { vec![false] } { for herd in [0.0, 0.1] { if let Some(l) = year(&s, n, Off::None, Taken::Nobody, herd, false, f) { if l.hours < top.hours { top = l; } } } } top }
fn print_life(what: &str, l: &Life, s: &Shop) {
    println!("{what}: {:.1} h; eats {:.2} gathered {:.2} hunted {:.2} sown {:.2} herds, {:.2} stored; {} under a roof\n    {}", l.hours, l.eats[0], l.eats[1], l.eats[2], l.eats[3], l.stored, l.under, l.tasks.iter().map(|t| format!("{} {:.2}", t.0, t.1)).collect::<Vec<_>>().join(", "));
    let ha = s.edge_work(For::Soil, 0.3, 400.0 * 100.0, 1.0) / 100.0; println!("    a hectare loosened and weeded {ha:.0} h; wood {:.3} h a kg; an MJ of heat {:.4} h, of strength {:.2} h (by hand {HAND:.2}), standing still {:.2}; a mill of 2 kW {:.0} h", s.price(&s.best[For::Fuel as usize][0].1, 1000.0), s.fuel, s.force, s.still, s.mover(2000.0));
}

fn sizes() -> Vec<f32> { (0..12).map(|k| 4.0 * 2f32.powi(k)).collect() }
/// Hours a day where every group has only its share of a land that is full: so many people live on each square km.
fn crowded(s: &mut Shop, n: f32, dense: f32, sows: bool, takers: bool, enough: f32) -> (f32, Life) {
    let mut best = (f32::INFINITY, Life::default()); let ways: &[Taken] = if takers { &[Taken::Guard, Taken::Wall, Taken::Hide, Taken::Nothing] } else { &[Taken::Nobody] };
    for sown in if sows { [0.1f32, 0.3, 0.6, 1.0].iter().map(|p| p * s.h.c.level).chain([0.0]).collect() } else { vec![0.0] } { for spare in if sown > 0.0 { vec![0.0f32, 1e4, 1e5, 1e6, 1e7] } else { vec![0.0] } { s.tight = Some(Tight { area: n / dense, sown, spare });
        for way in ways { for herd in [0.0, 0.03, 0.3] { for ditch in if sown > 0.0 { vec![false, true] } else { vec![false] } { if let Some(l) = year(s, n, s.off, *way, herd, ditch, sown > 0.0) { if l.hours < best.0 { best = (l.hours, l); if best.0 <= enough { return best; } } } } } } } }
    best
}
/// How many people a square km carries if nobody has to work more than eight hours a day.
const DAY: f32 = 8.0;
fn carries(h: &Home, n: f32, known: &Known, off: Off, sows: bool, takers: bool) -> f32 {
    let raw = if off == Off::Edge { let mut b = known.best.clone(); for f in [For::Soil, For::Wood, For::Stalk, For::Grind, For::Arm] { b[f as usize] = known.stone.clone(); } Some(b) } else { None };
    let mut s = Shop::new(h, n, off, raw.as_ref().unwrap_or(&known.best), &known.bred); let mut ok = |d: f32| crowded(&mut s, n, d.exp(), sows, takers, DAY).0 <= DAY;
    let (mut lo, mut hi) = (-7.0f32, 10.0f32); if !ok(lo) { return 0.0; } for _ in 0..9 { let m = 0.5 * (lo + hi); if ok(m) { lo = m } else { hi = m } } lo.exp()
}
/// The smallest group that lives on half of what the land carries where nobody takes.
fn smallest(h: &Home, known: &Known, free: f32) -> f32 { sizes().into_iter().find(|n| { let mut s = Shop::new(h, *n, Off::None, &known.best, &known.bred); crowded(&mut s, *n, 0.5 * free, true, true, DAY).0 <= DAY }).unwrap_or(1.0e5) }

struct Row { world: u64, wild: f32, ladder: [f32; 3], alone: (f32, f32), best: (f32, f32), size: f32, small: [f32; 3], loss: [f32; 6], largest: usize, learned: (f32, f32), text: String }
fn count(world: u64, tell: bool) -> Row {
    let w = World::new(world); let mut h = Home::new(&w); let known = search(&h, &[1000, 10000, 100000], &mut Luck(mix(world, 0x7281, 4))); let k = &known[1];
    let wild = carries(&h, 512.0, &known[0], Off::None, false, false); let ladder: [f32; 3] = std::array::from_fn(|i| carries(&h, 512.0, &known[i], Off::None, true, false));
    let alone = (carries(&h, 4.0, k, Off::None, true, false), carries(&h, 4.0, k, Off::None, true, true));
    let mut best = (0.0f32, 0.0f32, 0.0f32); for n in [128.0, 512.0, 2048.0] { let d = carries(&h, n, k, Off::None, true, true); if d > best.1 { best = (0.0, d, n); } } best.0 = carries(&h, best.2.max(4.0), k, Off::None, true, false);
    let small = [5.0f32, 20.0, 320.0].map(|f| { h.foes = f; smallest(&h, k, ladder[1]) }); h.foes = 20.0;
    let loss = OFFS.map(|o| 1.0 - carries(&h, 512.0, &known[2], o, true, false) / ladder[2]); let largest = (0..6).max_by(|a, b| loss[*a].total_cmp(&loss[*b])).unwrap();
    let mut text = String::new(); if tell { text += &format!("world {world}: {:?}\n", h.c); for (n, i, t) in [(4.0, 1, false), (4.0, 1, true), (512.0, 0, false), (512.0, 1, false), (512.0, 1, true), (512.0, 2, false)] { let b = &known[i]; let d = carries(&h, n, b, Off::None, true, t); let mut s = Shop::new(&h, n, Off::None, &b.best, &b.bred); let l = crowded(&mut s, n, d * 0.98, true, t, 0.0).1; let g = &b.best[For::Ground as usize][0].1;
        text += &format!(" {n:>4} people, {} tries{}: {d:.1} a square km; {:.1} h; eats {:.2} gathered {:.2} hunted {:.2} sown {:.2} herds; strength x{:.0}; ground fed with {:.4} in a kg, {:.2} h a kg; bred {:.2} {}\n      {}\n", [1000, 10000, 100000][i], if t { ", takers" } else { "" }, l.hours, l.eats[0], l.eats[1], l.eats[2], l.eats[3], l.power, g.stuff.get(TENDS), s.price(g, 1000.0) / g.stuff.get(TENDS), b.bred.iter().cloned().fold(0.0, f32::max), l.how, l.tasks.iter().take(8).map(|t| format!("{} {:.2}", t.0, t.1)).collect::<Vec<_>>().join(", ")); } }
    Row { world, wild, ladder, alone, best: (best.0, best.1), size: best.2, small, loss, largest, learned: (learned(&w, 200, false).0, learned(&w, 200, true).0), text }
}

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); if a.is_empty() { return on_earth(); }
    let (from, to) = (a[0], a[1]); let rows: Vec<Row> = (from..=to).into_par_iter().map(|w| count(w, a.len() > 2)).collect(); for r in &rows { print!("{}", r.text); }
    println!("world | people a square km: nobody sows; 512 together after 1k, 10k, 100k tries | family, with takers | best size with takers, without | smallest group against 5, 20, 320 | loss without {} | learned by what shows, by all", OFFS.map(|o| format!("{o:?}")).join(" "));
    for r in &rows { println!("{:5} | {:6.2}; {:6.0} {:6.0} {:6.0} | {:6.0} {:6.1} | {:5}: {:6.0} {:6.0} | {:6} {:6} {:6} | {} -> {:?} | {:.2} {:.2}", r.world, r.wild, r.ladder[0], r.ladder[1], r.ladder[2], r.alone.0, r.alone.1, r.size, r.best.1, r.best.0, r.small[0], r.small[1], r.small[2], r.loss.map(|l| format!("{l:.2}")).join(" "), OFFS[r.largest], r.learned.0, r.learned.1); }
    let n = rows.len(); let need = (n as f32 * 0.76).ceil() as usize; let count = |f: &dyn Fn(&Row) -> bool| rows.iter().filter(|r| f(r)).count(); let mut s: Vec<f32> = rows.iter().map(|r| r.small[1]).collect(); s.sort_by(|a, b| a.total_cmp(b)); let (lo, hi) = (s[(n / 5).min(n - 1)], s[(n * 4 / 5).max(1) - 1]);
    println!("\nmarks, {n} worlds, {need} needed");
    println!("1 the ladder goes on: {} (first step {}, second step {})", count(&|r| r.ladder[1] >= 1.3 * r.ladder[0] && r.ladder[2] >= 1.3 * r.ladder[1]), count(&|r| r.ladder[1] >= 1.3 * r.ladder[0]), count(&|r| r.ladder[2] >= 1.3 * r.ladder[1]));
    println!("2 alone nobody can hold land: {} (family at most a quarter {}, best size at least three quarters {})", count(&|r| r.alone.1 <= 0.25 * r.alone.0 && r.best.1 >= 0.75 * r.best.0), count(&|r| r.alone.1 <= 0.25 * r.alone.0), count(&|r| r.best.1 >= 0.75 * r.best.0));
    println!("3 smallest group against twenty, 11th and 40th of 50: {lo} and {hi}, {:.1} times (4 needed)", hi / lo);
    println!("4 more takers, larger groups: {}", count(&|r| r.small[2] >= 4.0 * r.small[0]));
    println!("5 largest loss: {} (at most {})", OFFS.iter().enumerate().map(|(i, o)| format!("{o:?} {}", count(&|r| r.largest == i))).collect::<Vec<_>>().join(", "), n / 2);
    println!("6 can be learned: {}", count(&|r| r.learned.0 >= r.learned.1 * 2.0 / 3.0));
}
