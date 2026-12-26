//! What people do to the ground and with animals. Nature decides what comes of it, months later.

use crate::home::*;
use crate::mind::*;
use crate::world::{Shared, Square};
use nature::life::{Line, Patch, NO_KIND};
use nature::luck::Luck;
use nature::senses::USES;
use nature::things::Task;

/// Things that hands can do to a piece of ground, besides dropping seeds on it.
pub const LOOSEN: u8 = 1;
pub const CLEAN: u8 = 2;
pub const POUR: u8 = 4;
pub const DUNG: u8 = 8;
pub const CLOSE: u8 = 16;
pub const GROUND: [&str; 5] = ["loosen it", "pull out other plants", "bring water", "lay dung on it", "close it off"];

/// The season in which this plant's seeds are ripe.
pub fn ripe_in(s: &Shared, plant: usize) -> i32 {
    s.ripe[plant]
}

/// What was sown grows, falls or is overgrown.
pub fn grow(s: &Shared, sq: &mut Square, i: usize) {
    let g = &s.land.sq[i];
    let wet = sq.wet;
    let ditch = sq.water_brought;
    for p in &mut sq.patches {
        if p.ha <= 0.0 { continue; }
        if p.sown > 0.0 && s.q == ripe_in(s, p.line.kind as usize) && s.now - p.sown_month as i32 >= 0 {
            let dry = p.promise(&s.kinds, g.warm, g.rain * wet);
            p.water = p.water.max(ditch);
            let led = p.promise(&s.kinds, g.warm, g.rain * wet);
            p.led = if led > 0.0 { (1.0 - dry / led).max(0.0) } else { 0.0 };
            p.ripe = led * p.ha;
            p.stood = p.ripe;
            p.sown = 0.0;
            p.weeded = 0.0;
            p.idle = 0;
        } else {
            if p.ripe > 0.0 {
                p.ripe *= 0.1 + 0.3 * p.line.hold;
                if p.ripe < 5.0 { p.ripe = 0.0; }
            }
            p.idle += (p.sown <= 0.0) as u16;
        }
        p.ready *= 0.86;
        p.water *= 0.9;
        p.fenced *= if p.sown > 0.0 { 0.94 } else { 0.6 };
        if p.sown <= 0.0 { p.soil += 0.005 * (1.0 - p.soil).max(0.0); }
        // New mud, and what falls from the homes, feed it.
        p.soil += 0.02 * p.bare * (1.2 - p.soil).max(0.0);
        if p.idle > 120 { p.ha = 0.0; }
    }
}

/// ha that are bare by themselves and that nobody uses: mud that the river leaves every year (a strip about as wide as the
/// river is when it is full, about 16 m times the root of its flow, on 12 km of river; less where it is steep), and 500 m2 round each home.
fn bare_ground(s: &Shared, sq: &Square, i: usize) -> f32 {
    let g = &s.land.sq[i];
    let mud = if g.river > 0.0 { 19.0 * g.river.sqrt() * (60.0 / (g.steep + 30.0)).min(1.5) } else { 0.0 };
    (mud + 0.05 * sq.homes.len() as f32 - sq.patches.iter().map(|p| p.bare * p.ha).sum::<f32>()).max(0.0)
}

fn free_ground(s: &Shared, sq: &Square, i: usize) -> f32 {
    let g = &s.land.sq[i];
    10_000.0 * (1.0 - g.steep / 900.0).clamp(0.05, 0.75) - sq.ha
}

/// Takes a piece of ground for a plant: one that lies idle and has rested, or new ground.
fn take_ground(s: &Shared, sq: &mut Square, h: &Home, plant: u8, ha: f32) -> Option<u32> {
    let line = Line { kind: plant, ..best_line(sq, h, plant) };
    if let Some(i) = sq.patches.iter().position(|p| p.ha > 0.0 && p.sown <= 0.0 && p.ripe <= 0.0 && p.idle > 8 && p.soil > 0.8 && p.by != h.id as u32) {
        let p = &mut sq.patches[i];
        p.line = line;
        p.by = h.id as u32;
        p.ha = p.ha.min(ha.max(0.05));
        p.idle = 0;
        return Some(i as u32);
    }
    let i = h.sq as usize;
    if free_ground(s, sq, i) < ha { return None; }
    // They sow where they saw it come up: on bare ground, as long as there is some.
    let bare = (bare_ground(s, sq, i) / ha.max(0.01)).min(1.0);
    let p = Patch { sq: 0, by: h.id as u32, bare, ha, line, sown: 0.0, sown_month: 0, ready: 0.0, soil: (0.5 + 0.6 * s.land.sq[i].soil).min(1.3), water: 0.0, weeded: 0.0, fenced: 0.0, ripe: 0.0, stood: 0.0, led: 0.0, idle: 0 };
    Some(match sq.patches.iter().position(|p| p.ha <= 0.0) {
        Some(j) => { sq.patches[j] = p; j as u32 }
        None => { sq.patches.push(p); sq.patches.len() as u32 - 1 }
    })
}
fn best_line(sq: &Square, h: &Home, plant: u8) -> Line {
    h.plots.iter().filter(|p| p.plant == plant).filter_map(|p| sq.patches.get(p.at as usize)).map(|p| p.line).fold(Line::default(), |a, b| if b.big > a.big { b } else { a })
}

/// The signs of a piece of ground: what is done to it and how it is there.
fn signs(s: &Shared, sq: &Square, i: usize, acts: u8, soil: f32, bare: f32) -> u64 {
    let g = &s.land.sq[i];
    acts as u64 | ((sq.place.water as u64) << 8) | (((g.rain > 700.0) as u64) << 9) | (((g.warm > 12.0) as u64) << 10) | (((soil > 0.9) as u64) << 11) | (((soil < 0.5) as u64) << 12) | 1 << 13 | (((bare > 0.4) as u64) << 14)
}

/// kg of this food they do not eat because they mean to put it in the ground.
pub fn set_aside(s: &Shared, h: &Home, f: usize) -> f32 {
    let mut kg = 0.0;
    for k in &h.know {
        if let Way::Field(p) = k.way {
            if s.seed_food[p as usize] == f { kg += s.kinds.plants[p as usize].seed * h.plots.iter().find(|x| x.plant == p).map_or(0.06, |x| x.ha) * 1.3; }
        }
    }
    kg
}

/// Work on their own ground this season.
pub fn tend(s: &Shared, sq: &mut Square, h: &mut Home, left: &mut f32, work: &mut [f32], l: &mut Luck) {
    if s.opts.cut.fields { h.plots.clear(); return; }
    let i = h.sq as usize;
    // Whoever knows that a plant comes where its seeds were dropped tries it, small at first.
    for k in 0..h.know.len() {
        let Way::Field(p) = h.know[k].way else { continue };
        let q = (ripe_in(s, p as usize) + 2) % 4;
        if s.q == q && !h.plots.iter().any(|x| x.plant == p) && h.plots.len() < 4 && h.food[s.seed_food[p as usize]] > 3.0 && l.chance(0.3 + 0.5 * h.curious(s.now)) {
            let ha = 0.06;
            if let Some(at) = take_ground(s, sq, h, p, ha) {
                // As they saw it done, or, where nobody showed them, as it comes to mind.
                let k = h.know[k];
                let acts = if k.from == 0 && k.n == 0 { if l.chance(0.5) { 1u8 << l.below(5) } else { 0 } } else { k.how };
                h.plots.push(Plot { at, plant: p, acts, before: acts, ha, hours: 0.0, seed: 0.0, got: 0.0, rate: 0.0, n: 0 });
            }
        }
    }
    let dig = h.speed[Task::Dig as usize] * crate::craft::practised(h.skill[Task::Dig as usize]);
    let lift = h.speed[Task::Water as usize];
    let beasts: f32 = h.herd.iter().map(|b| b.n * s.kinds.beasts[b.kind as usize].kg).sum();
    for j in 0..h.plots.len() {
        let mut p = h.plots[j];
        let q = ripe_in(s, p.plant as usize);
        let food = s.seed_food[p.plant as usize];
        let Some(g) = sq.patches.get(p.at as usize).copied() else { continue };
        if g.by != h.id as u32 && g.sown > 0.0 { p.ha = 0.0; h.plots[j] = p; continue; }
        let kg = s.kinds.plants[p.plant as usize].seed;
        if s.q == (q + 2) % 4 && g.sown <= 0.0 {
            let mut ha = p.ha.min(h.food[food] * 0.8 / kg.max(1.0)).min(g.ha + free_ground(s, sq, i).max(0.0));
            let each = 3.0 + if p.acts & LOOSEN > 0 { 150.0 / dig } else { 0.0 } + if p.acts & DUNG > 0 && beasts > 0.0 { 20.0 } else { 0.0 } + if p.acts & CLOSE > 0 { 60.0 } else { 0.0 };
            ha = ha.min(*left * 0.7 / each);
            if ha < 0.01 { continue; }
            let bare = bare_ground(s, sq, i);
            let x = &mut sq.patches[p.at as usize];
            // More ground than last time is fresh ground.
            if ha > x.ha { x.bare = (x.bare * x.ha + (ha - x.ha).min(bare)) / ha; x.soil = (x.soil * x.ha + (0.5 + 0.6 * s.land.sq[i].soil).min(1.3) * (ha - x.ha)) / ha; }
            x.ha = ha;
            x.by = h.id as u32;
            x.line.kind = p.plant;
            x.sown = kg * ha;
            x.sown_month = 0;
            if p.acts & LOOSEN > 0 { x.ready = 1.0; work[Task::Dig as usize] += 150.0 / dig * ha; }
            if p.acts & DUNG > 0 && beasts > 0.0 { x.soil = (x.soil + (beasts * 0.35 / 1000.0 / ha).min(0.35)).min(1.4); }
            if p.acts & CLOSE > 0 { x.fenced = 1.0; }
            h.food[food] -= kg * ha;
            *left -= each * ha;
            h.used += each * ha;
            p.hours += each * ha;
            p.seed += kg * ha;
            h.skill[Task::Dig as usize] += each * ha;
        } else if s.q == (q + 3) % 4 && g.sown > 0.0 {
            let clean = 150.0 * (0.3 / dig).powf(0.5).min(2.0);
            let pour = 1200.0 / lift.max(0.05) * (1.0 - sq.water_brought);
            let mut hours = 0.0;
            let x = &mut sq.patches[p.at as usize];
            if p.acts & CLEAN > 0 {
                let part = (*left * 0.6 / (clean * x.ha)).min(1.0);
                x.weeded = part;
                hours += clean * x.ha * part;
                work[Task::Dig as usize] += clean * x.ha * part * 0.4;
            }
            if p.acts & POUR > 0 && sq.place.water {
                let part = ((*left - hours).max(0.0) * 0.6 / (pour * x.ha).max(1.0)).min(1.0);
                x.water = x.water.max(part);
                hours += pour * x.ha * part;
                work[Task::Water as usize] += pour * x.ha * part;
            }
            *left -= hours;
            h.used += hours;
            p.hours += hours;
        }
        h.plots[j] = p;
    }
    h.plots.retain(|p| p.ha >= 0.01);
}

/// When the harvest is in, or has failed: was it worth it? The next year differs a little from this one.
pub fn weigh(s: &Shared, sq: &mut Square, h: &mut Home, j: usize, l: &mut Luck) {
    let i = h.sq as usize;
    let mut p = h.plots[j];
    // The seed was food too: they had it in their hands and put it in the ground.
    let rate = (p.got - p.seed * h.kcal[s.seed_food[p.plant as usize]]).max(0.0) / p.hours.max(1.0);
    let (soil, bare) = (sq.patches[p.at as usize].soil, sq.patches[p.at as usize].bare);
    let sign = signs(s, sq, i, p.acts, soil, bare);
    // What they left standing says nothing about the ground. They had more than they could use, and sow less.
    let stood = sq.patches[p.at as usize].stood * h.kcal[s.seed_food[p.plant as usize]];
    if stood > 0.0 && p.got < 0.5 * stood {
        p.ha *= 0.8;
        (p.hours, p.seed, p.got) = (0.0, 0.0, 0.0);
        h.plots[j] = p;
        return;
    }
    let of = USES as u8 + p.plant;
    let first = p.n == 0;
    if s.opts.ideas {
        learn(&mut h.ideas, of, sign, if first { 0 } else { signs(s, sq, i, p.before, soil, bare) }, (rate / 1000.0).max(0.02).ln().clamp(-3.0, 3.0), s.now, s.opts.words, l);
    }
    if let Some(k) = h.knows(&Way::Field(p.plant)) {
        let k = &mut h.know[k];
        k.v = [rate; 4];
        k.n = k.n.saturating_add(1);
        k.last = s.now;
        k.good = (k.good * 0.8 + (rate / h.margin.max(100.0)).min(2.0) * 0.4).min(2.0);
    }
    // Compared with what else they could have done with these hours.
    p.ha = p.ha.min(sq.patches[p.at as usize].ha * 1.2);
    let better = rate / h.margin.max(100.0);
    p.ha *= if first { if better > 0.7 { 2.0 } else { 0.8 } } else if better > 1.1 { 1.4 } else if better > 0.9 { 1.1 } else { 0.75 };
    // What next year?
    p.before = p.acts;
    if l.chance(0.15 + 0.2 * h.curious(s.now)) {
        p.acts ^= 1 << l.below(5);
    } else if s.opts.ideas {
        let mut best = (guess(&h.ideas, of, sign), p.acts);
        for b in 0..5 {
            let a = p.acts ^ 1 << b;
            let g = guess(&h.ideas, of, signs(s, sq, i, a, soil, bare));
            if g > best.0 + 0.05 { best = (g, a); }
        }
        p.acts = best.1;
    } else if rate < p.rate * 0.9 { p.acts ^= 1 << l.below(5); }
    if let Some(k) = h.knows(&Way::Field(p.plant)) { h.know[k].how = p.acts; }
    // Tired ground is left for fresh ground.
    if !first && rate < p.rate * 0.7 && soil < 0.6 || soil < 0.35 {
        if let Some(at) = take_ground(s, sq, h, p.plant, p.ha) { p.at = at; }
    }
    p.rate = if first { rate } else { 0.6 * p.rate + 0.4 * rate };
    p.n = p.n.saturating_add(1);
    p.hours = 0.0;
    p.seed = 0.0;
    p.got = 0.0;
    h.plots[j] = p;
    h.forget(s.now, s.opts.hands);
}

/// Seeds that lay about come up. Whoever sees that, and remembers what lay there, may think that one comes from the other.
pub fn notice(s: &Shared, sq: &mut Square, h: &mut Home, l: &mut Luck) {
    for (p, plant) in s.kinds.plants.iter().enumerate() {
        if !plant.sow { continue; }
        // Where they shell, grind and eat them, some always fall.
        if h.brought >> p & 1 == 1 || h.food[s.seed_food[p]] > 5.0 {
            // What came up is noticed from the first time they lay there, not from the last.
            if s.now - sq.spilt[p] >= 8 { sq.spilt[p] = s.now; }
            match h.deeds.iter_mut().find(|d| d.sq == h.sq && d.plant == p as u8) {
                Some(d) => d.when = s.now,
                None => {
                    if h.deeds.len() >= 8 { h.deeds.remove(0); }
                    h.deeds.push(Deed { sq: h.sq, when: s.now, plant: p as u8 });
                }
            }
        }
        // It stands thicker by the hearth than it should.
        let up = ripe_in(s, p) == s.q && s.now - sq.spilt[p] >= 2 && s.now - sq.spilt[p] < 8 && nature::life::grows(plant, s.land.sq[h.sq as usize].warm, s.land.sq[h.sq as usize].rain, 0.0) > 0.2;
        if up && h.knows(&Way::Field(p as u8)).is_none() && l.chance(s.opts.notice * h.curious(s.now)) {
            // What was different here? Many things were. The likest and latest comes to mind most easily.
            let w = |d: &Deed| if d.sq != h.sq || s.now - d.when > 8 { 0.0 } else { (if d.plant == p as u8 { 3.0 } else { 1.0 }) / (1.0 + (s.now - d.when) as f32 * 0.2) };
            let all: f32 = h.deeds.iter().map(w).sum::<f32>() + 6.0;
            let mut x = l.unit() * all;
            for d in h.deeds.clone() {
                x -= w(&d);
                if x <= 0.0 {
                    // They can be wrong. Then they lay out the seeds of something else, and see.
                    if h.knows(&Way::Field(d.plant)).is_none() { h.know.push(Known::new(Way::Field(d.plant), h.margin, s.now)); h.forget(s.now, s.opts.hands); }
                    break;
                }
            }
        }
    }
    let _ = NO_KIND;
}

/// A season with the animals they keep.
pub fn herd(s: &Shared, sq: &mut Square, h: &mut Home, left: &mut f32, l: &mut Luck) {
    if s.opts.cut.herds { h.herd.clear(); }
    if h.herd.is_empty() { return; }
    let grass = (nature::land::KM2 * 100.0 * (0.2 + 0.6 * s.land.sq[h.sq as usize].open) - sq.ha).max(1.0);
    let fed = (grass * sq.wet / sq.grazed.max(0.1)).min(1.0);
    let mut herd = std::mem::take(&mut h.herd);
    for b in &mut herd {
        let x = &s.kinds.beasts[b.kind as usize];
        let quiet = (x.calm + (1.0 - x.calm) * b.tame).min(1.0);
        let care = 15.0 + b.n * 1.5 * (x.kg / 40.0).sqrt() * (2.0 - quiet);
        let part = (*left / care).clamp(0.0, 1.0);
        *left -= care * part;
        h.used += care * part;
        sq.graze += b.n * x.kg / 40.0 * 1.2 * (x.grass + x.seeds).max(0.2);
        b.n += b.n * (x.young / 4.0 * (2.0 * fed - 1.0) * part * quiet - 0.012 - 0.12 * (1.0 - part) - 0.06 * (1.0 - quiet));
        b.tame += 0.008 * (x.young / 0.3).min(1.5) * (1.0 - b.tame);
        // Eaten: when they are hungry, or when there are more than they can look after.
        let many = (*left * 0.15 / (1.5 * (x.kg / 40.0).sqrt())).max(4.0);
        let need = h.mouths(s.now) * 198_000.0;
        let kcal = x.kg * (x.meat * h.kcal[s.meat].max(900.0) + x.fat * 7500.0);
        let kill = if h.store() < need * 0.5 { (need * 0.5 / kcal).min(b.n * 0.5) } else if b.n > many { b.n - many } else if b.n > 6.0 { b.n * x.young / 4.0 * 0.6 } else { 0.0 };
        let kill = l.count(kill) as f32;
        if kill > 0.0 {
            let kill = kill.min(b.n);
            b.n -= kill;
            h.food[s.meat] += kill * x.kg * x.meat;
            h.food[s.fat] += kill * x.kg * x.fat;
            for (g, part) in [x.hide, x.bone, x.sinew, x.horn, 0.0].into_iter().enumerate() { h.game[g] += kill * x.kg * part; }
        }
        if x.milk > 0.0 && quiet > 0.5 { h.food[s.milk] += b.n * 0.4 * x.milk * 90.0 * quiet * part; }
        if let Some(k) = h.know.iter_mut().find(|k| k.way == Way::Keep(b.kind)) {
            k.last = s.now;
            k.good = (k.good * 0.9 + 0.1).min(1.5);
        } else if b.n >= 3.0 {
            // They have stayed, and there are more of them than there were.
            h.know.push(Known::new(Way::Keep(b.kind), 0.0, s.now));
        }
    }
    herd.retain(|b| b.n >= 1.0);
    h.herd = herd;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    /// A home with a small field of einkorn that stands ripe, at a place where it grows, and a year's food in the store.
    fn field(store: f32) -> (World, usize, usize, Home) {
        let mut w = World::new(61, 8, 4, Default::default());
        let plant = w.s.kinds.plants.iter().position(|p| p.name == "einkorn").unwrap();
        let (i, j) = (0..w.sq.len()).find_map(|i| w.sq[i].homes.iter().position(|h| h.who.iter().any(|p| p.age(w.s.now) > 16.0)).map(|j| (i, j))).unwrap();
        let mut h = w.sq[i].homes[j].clone();
        let food = w.s.seed_food[plant];
        let now = w.s.now;
        h.know.push(Known::new(Way::Field(plant as u8), 500.0, now));
        h.kcal[food] = h.kcal[food].max(2500.0);
        h.food = [0.0; FOODS];
        h.food[w.s.fat] = store * h.mouths(now) * 198_000.0 / h.kcal[w.s.fat].max(1.0);
        let line = Line { kind: plant as u8, ..Default::default() };
        w.sq[i].patches = vec![Patch { sq: 0, by: h.id as u32, bare: 1.0, ha: 0.1, line, sown: 0.0, sown_month: 0, ready: 1.0, soil: 1.0, water: 0.0, weeded: 1.0, fenced: 1.0, ripe: 80.0, stood: 80.0, led: 0.0, idle: 0 }];
        h.plots = vec![Plot { at: 0, plant: plant as u8, acts: LOOSEN, before: LOOSEN, ha: 0.1, hours: 60.0, seed: 6.0, got: 0.0, rate: 800.0, n: 3 }];
        (w, i, plant, h)
    }
    /// The harvest is brought in also when there is enough to eat.
    #[test]
    fn a_full_store_does_not_leave_the_harvest_standing() {
        let (mut w, i, plant, mut h) = field(8.0);
        w.s.q = ripe_in(&w.s, plant);
        let mut sq = std::mem::take(&mut w.sq[i]);
        crate::live::season(&w.s, &mut sq, i, &mut h, 1.0);
        assert!(sq.patches[0].ripe < 8.0, "{} kg of 80 still stand there", sq.patches[0].ripe);
    }
    /// Nobody learns that a field brings nothing because they left it standing.
    #[test]
    fn what_was_left_standing_is_no_lesson() {
        let (mut w, i, plant, mut h) = field(8.0);
        let mut sq = std::mem::take(&mut w.sq[i]);
        let before = (h.ideas.clone(), h.know.iter().find(|k| k.way == Way::Field(plant as u8)).unwrap().v);
        weigh(&w.s, &mut sq, &mut h, 0, &mut Luck::new(1, 1, 1, 1));
        assert!(h.ideas == before.0 && h.know.iter().find(|k| k.way == Way::Field(plant as u8)).unwrap().v == before.1);
        // If nothing had stood there, it would be one.
        sq.patches[0].stood = 0.0;
        h.plots[0].hours = 60.0;
        weigh(&w.s, &mut sq, &mut h, 0, &mut Luck::new(1, 1, 1, 1));
        assert!(h.know.iter().find(|k| k.way == Way::Field(plant as u8)).unwrap().v[0] < before.1[0]);
    }
}
