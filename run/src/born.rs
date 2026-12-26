//! Only to test, never a world that counts: what if some people already had a craft that these people never found?
//! Nobody's head is written. A few homes of a world that grew by itself see every step done, with what lies about where
//! they live, and have what came of it. Then their children grow up with it. What the grandchildren still do is theirs.

use nature::acts::{Act, Nature, Try};
use nature::matter::Kind;
use nature::senses::*;
use nature::things::*;
use people::craft::{self, Raw};
use people::mind::Way;
use people::world::World;
use rayon::prelude::*;

/// Is any part of it metal?
pub fn metal(n: &Nature, d: DesignId) -> bool {
    if d == NONE { return false; }
    let of = |s| n.m.get(s).kind == Kind::Metal;
    match n.t.get(d).shape {
        Shape::Piece { stuff, .. } | Shape::Hollow { stuff, .. } => of(stuff),
        Shape::Joined { a, b, .. } => metal(n, a) || metal(n, b),
        Shape::Many { of, .. } => metal(n, of),
        Shape::Shell { skin, frame, .. } => metal(n, skin) || metal(n, frame),
    }
}
/// Every step from ore to an axe and a knife of copper, with what lies about here. None: something is missing here.
fn copper(w: &mut World, i: usize) -> Option<Vec<Try>> {
    let raws = w.sq[i].place.raws.clone();
    let n = &mut w.s.nature;
    let named = |n: &mut Nature, s: &str| { let d = n.bulk(s); raws.iter().any(|r| r.0 == d).then_some(d) };
    let (ore, clay) = (named(n, "green stone")?, named(n, "clay")?);
    let wood = raws.iter().find(|r| matches!(r.1, Raw::Wood))?.0;
    let hard = |n: &Nature, d: DesignId| n.m.get(n.t.stuff_of(d).unwrap()).p.hard;
    // Whichever stone about does for blades and for grinding, the hardest first.
    let mut stones: Vec<DesignId> = raws.iter().filter(|r| matches!(r.1, Raw::Stone { loose: false, .. }) && r.0 != ore).map(|r| r.0).collect();
    stones.sort_by(|a, b| hard(n, *b).total_cmp(&hard(n, *a)));
    stones.into_iter().find_map(|stone| from(n, ore, clay, wood, stone))
}
fn from(n: &mut Nature, ore: DesignId, clay: DesignId, wood: DesignId, stone: DesignId) -> Option<Vec<Try>> {
    let mut steps = vec![];
    let mut go = |n: &mut Nature, t: Try| -> Option<DesignId> { let t = n.plain(&t); let d = match n.attempt(&t) { Ok(o) => o.made[0].0, Err(e) => { if std::env::var("WHY").is_ok() { println!("    {:?} {} with {}: {e:?}", t.act, n.name(t.on), n.name(t.with)); } return None; } }; steps.push(t); Some(d) };
    let lump = go(n, Try { form: Form::Lump, size: 4, ..Try::new(Act::Strike, stone) })?;
    let flake = go(n, Try { with: lump, form: Form::Flake, size: 2, ..Try::new(Act::Strike, stone) })?;
    let handle = go(n, Try { with: flake, form: Form::Rod, size: 3, ..Try::new(Act::Cut, wood) })?;
    let kiln = go(n, Try { size: 3, ..Try::new(Act::Enclose, clay) })?;
    let coal = go(n, Try { fuel: wood, air: 0, ..Try::new(Act::Heat, wood) })?;
    let metal_ = go(n, Try { fuel: coal, with: kiln, ..Try::new(Act::Heat, ore) })?;
    if !metal(n, metal_) { return None; }
    let grind = go(n, Try { with: lump, form: Form::Block, size: 4, ..Try::new(Act::Rub, stone) }).unwrap_or(lump);
    for size in [2, 4] {
        let form = go(n, Try { with: lump, form: Form::Flake, size, ..Try::new(Act::Rub, stone) }).or_else(|| go(n, Try { with: lump, form: Form::Flake, size, ..Try::new(Act::Strike, stone) }))?;
        let print = go(n, Try { also: form, ..Try::new(Act::Press, clay) })?;
        let mould = go(n, Try { fuel: wood, ..Try::new(Act::Heat, print) })?;
        let cast = go(n, Try { also: mould, fuel: coal, with: kiln, ..Try::new(Act::Pour, metal_) })?;
        // Where no stone about grinds copper it stays as it was poured.
        let blade = go(n, Try { with: grind, ..Try::new(Act::Rub, cast) }).unwrap_or(cast);
        go(n, Try { also: handle, with: flake, joint: Joint::Socket, ..Try::new(Act::Join, blade) })?;
    }
    Some(steps)
}
/// These homes see every step done.
fn show(w: &mut World, i: usize, homes: usize, steps: &[Try], tell: bool) {
    let World { s, sq, .. } = w;
    let mut homes_ = std::mem::take(&mut sq[i].homes);
    let q = &mut sq[i];
    for (j, h) in homes_.iter_mut().take(homes).enumerate() {
        let mut l = nature::luck::Luck::new(s.luck, s.now as u32, h.id, 77);
        for t in steps {
            let mut left = 500.0;
            let d = { let o = s.nature.known(t).unwrap().unwrap(); s.nature.outcome(o).made[0].0 };
            for _ in 0..12 { craft::see(s, q, h, t, 0, &mut left, &mut l, true); if h.know.iter().any(|k| k.gives == d) { break; } }
            if tell && j == 0 {
                let c = craft::cost(s, q, h, d, 6, None);
                let good: Vec<String> = (0..TASKS).filter(|&u| s.nature.t.get(d).speed[u] > h.know.iter().filter_map(|k| match k.way { Way::Use(x, e) if x as usize == u && e != d => Some(k.v[0]), _ => None }).fold(without(u), f32::max)).map(|u| format!("{} {:.1} times the best they knew", USE_NAMES[u], s.nature.t.get(d).speed[u] / h.know.iter().filter_map(|k| match k.way { Way::Use(x, e) if x as usize == u && e != d => Some(k.v[0]), _ => None }).fold(without(u), f32::max))).collect();
                println!("  {:?}: {} | {} hours{}", t.act, s.nature.name(d), if c < 1e6 { format!("{c:.1}") } else { "cannot be made here, no".into() }, if good.is_empty() || s.nature.t.is_bulk(d) { String::new() } else { format!(" | {}", good.join(", ")) });
            }
        }
    }
    sq[i].homes = homes_;
}
#[derive(Clone, Default)]
struct Look { year: i32, people: usize, know: usize, uses: usize, places: usize, kinds: usize, first: usize, steps: f32 }
fn look(w: &World, first: &[u64]) -> Look {
    let n = &w.s.nature;
    let (mut a, mut at, mut kinds) = (Look { year: w.s.now / 4, people: w.people(), ..Default::default() }, std::collections::BTreeSet::new(), std::collections::BTreeSet::new());
    let m = w.homes().count().max(1) as f32;
    for h in w.homes() {
        if h.know.iter().any(|k| matches!(k.way, Way::Make(_)) && metal(n, k.gives) && !n.t.is_bulk(k.gives)) { a.know += 1; }
        let mut any = false;
        for u in 0..USES { if metal(n, h.best[u]) && h.speed[u] > without(u) * 1.05 { any = true; kinds.insert((u, n.t.look(h.best[u]))); } }
        if any { a.uses += 1; at.insert(h.sq); }
        if h.who.iter().any(|p| first.contains(&p.id)) { a.first += 1; }
        a.steps += (0..USES).map(|u| (h.speed[u] / without(u)).max(1.0).ln()).sum::<f32>() / m;
    }
    a.places = at.len();
    a.kinds = kinds.len();
    a
}
/// Where people live and all of it lies about, most people first.
fn places(w: &mut World) -> Vec<(usize, Vec<Try>)> {
    let mut at: Vec<usize> = (0..w.sq.len()).filter(|&i| w.sq[i].homes.len() >= 5).collect();
    at.sort_by_key(|&i| std::cmp::Reverse(w.sq[i].homes.len()));
    at.into_iter().filter_map(|i| copper(w, i).map(|t| (i, t))).collect()
}
/// `lives`: each with and without, with the same luck to begin with. `ore`: put copper ore where most people live (in both).
pub fn run(w: &World, at_most: usize, homes: usize, years: i32, lives: u64, ore: bool) {
    let mut w = World::from_bytes(&w.bytes());
    if ore {
        let green = w.s.nature.bulk("green stone");
        let raw = w.s.nature.m.raw.iter().position(|r| Some(r.stuff) == w.s.nature.t.stuff_of(green)).unwrap() as u16;
        let mut at: Vec<usize> = (0..w.sq.len()).filter(|&i| w.sq[i].homes.len() >= 5).collect();
        at.sort_by_key(|&i| std::cmp::Reverse(w.sq[i].homes.len()));
        for &i in at.iter().take(at_most * 3) {
            if w.sq[i].stones.iter().any(|d| d.raw == raw) { continue; }
            w.sq[i].stones.push(nature::land::Deposit { raw, top: 2e4, deep: 2e7 });
            w.sq[i].place = craft::place(&w.s, &w.sq[i], i);
        }
    }
    let lived = w.sq.iter().filter(|q| q.homes.len() >= 5).count();
    let p = places(&mut w);
    println!("World {}, year {}, {} people. Of {lived} places with five homes or more, {} have ore, clay and wood.", w.s.seed, w.s.now / 4, w.people(), p.len());
    // How far is what is missing? Within one place, one day (15 km), three days (35 km).
    let has = |i: usize, f: &dyn Fn(&(DesignId, Raw)) -> bool| w.sq[i].place.raws.iter().any(|r| f(r));
    let (ore, tin, iron, clay) = { let mut n = w.s.nature.clone(); (n.bulk("green stone"), n.bulk("heavy black tin stone"), [n.bulk("red iron stone"), n.bulk("bog iron")], n.bulk("clay")) };
    let homes_at: Vec<usize> = (0..w.sq.len()).filter(|&i| w.sq[i].homes.len() >= 5).collect();
    let land: Vec<usize> = (0..w.sq.len()).filter(|&i| w.s.land.sq[i].land).collect();
    let what: [(&str, Box<dyn Fn(&(DesignId, Raw)) -> bool>); 5] = [("copper ore", Box::new(move |r| r.0 == ore)), ("tin ore", Box::new(move |r| r.0 == tin)), ("iron ore", Box::new(move |r| iron.contains(&r.0))), ("clay", Box::new(move |r| r.0 == clay)), ("wood", Box::new(|r| matches!(r.1, Raw::Wood)))];
    for (name, f) in &what {
        let share = |km: f32| 100.0 * homes_at.iter().filter(|&&i| land.iter().any(|&j| w.s.land.km(i, j) <= km && has(j, f))).count() as f32 / lived.max(1) as f32;
        println!("  {name}: in {:.0}% of the places, within 15 km of {:.0}%, within 35 km of {:.0}%, within 100 km of {:.0}%", share(0.0), share(15.0), share(35.0), share(100.0));
    }
    let p: Vec<_> = p.into_iter().take(at_most).collect();
    if p.is_empty() { return; }
    println!("{homes} homes in each of {} see how copper is made:", p.len());
    let b = w.bytes();
    { let mut x = World::from_bytes(&b); show(&mut x, p[0].0, 1, &p[0].1, true); }
    if std::env::var("FOLLOW").is_ok() {
        let mut x = World::from_bytes(&b);
        show(&mut x, p[0].0, homes, &p[0].1, false);
        let id = x.sq[p[0].0].homes[0].id;
        for k in 0..std::env::var("FOLLOW").unwrap().parse().unwrap_or(14) {
            if let Some(h) = x.homes().find(|h| h.id == id) {
                let n = &x.s.nature;
                println!("season {k}: square {} full {} work chop {:.0} speed chop {:.1} by {} left {:.0}h spare {:.2}", h.sq, h.full(), h.work[Task::Chop as usize], h.speed[Task::Chop as usize], n.name(h.best[Task::Chop as usize]), h.used, h.spare);
                for i in &h.items { if metal(n, i.d) { println!("    has {} x{} left {:.2}", n.name(i.d), i.n, i.left); } }
                for q in &h.know { match q.way { Way::Use(u, d) if metal(n, d) => println!("    knows use {} of {} v {:.1} good {:.2} since {} last {}", USE_NAMES[u as usize], n.name(d), q.v[0], q.good, x.s.now - q.since, x.s.now - q.last), Way::Make(_) if metal(n, q.gives) => println!("    knows making {} hours {:.0} good {:.2}", n.name(q.gives), q.v[0], q.good), _ => {} } }
            }
            x.season();
        }
        return;
    }
    let got: Vec<Vec<Look>> = (0..2 * lives).into_par_iter().map(|x| {
        let mut w = World::from_bytes(&b);
        w.s.luck = nature::luck::stir(w.s.seed ^ (x / 2 + 1) << 20);
        let mut first = vec![];
        if x % 2 == 1 { for (i, t) in &p { show(&mut w, *i, homes, t, false); first.extend(w.sq[*i].homes.iter().take(homes).flat_map(|h| h.who.iter().map(|p| p.id))); } }
        let mut v = vec![look(&w, &first)];
        for y in 1..=years { for _ in 0..4 { w.season(); } if y % 10 == 0 || y == years { v.push(look(&w, &first)); } }
        v
    }).collect();
    println!("| Year | Homes of the first who saw it | Homes that know how | that use it | in places | kinds | People, with | without | Tools, with | without |\n|---|---|---|---|---|---|---|---|---|---|");
    for k in 0..got[0].len() {
        let m = |odd: usize, f: fn(&Look) -> f32| got.iter().skip(odd).step_by(2).map(|v| f(&v[k])).sum::<f32>() / lives as f32;
        println!("| {} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} | {:.1} | {:.1} |", got[0][k].year, m(1, |x| x.first as f32), m(1, |x| x.know as f32), m(1, |x| x.uses as f32), m(1, |x| x.places as f32), m(1, |x| x.kinds as f32), m(1, |x| x.people as f32), m(0, |x| x.people as f32), m(1, |x| x.steps), m(0, |x| x.steps));
    }
    println!("Without anybody showing it, metal is used at the end by {:.0} homes.", got.iter().step_by(2).map(|v| v.last().unwrap().uses as f32).sum::<f32>() / lives as f32);
}
