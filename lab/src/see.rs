//! What stands where in a world, for drawing it. Reads only: the world goes on just as it would without it.
//! `lab see --load FILE --every 10 --years 50 > OUT.json`

use serde_json::json;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use world::things::{bits, DesignId, Shape, HANDS, NONE, TASKS};
use world::world::World;

/// Is it a closed room, or a room with something fixed to it?
fn is_room(w: &World, d: DesignId) -> bool {
    match w.n.t.get(d).shape {
        Shape::Shell { .. } => true,
        Shape::Joined { a, b, .. } => is_room(w, a) || is_room(w, b),
        Shape::Many { of, .. } => is_room(w, of),
        _ => false,
    }
}

/// The largest group a home is in that really acts as one.
fn acting(w: &World, home: usize) -> Option<usize> {
    w.all_pacts(&w.hearths[home]).into_iter().map(|g| g as usize).filter(|&g| watch::acts(w, &w.pacts[g])).max_by_key(|&g| (w.pacts[g].folk.len(), Reverse(w.pacts[g].id)))
}

/// The three minerals or metals there is most of in it, with their shares.
fn mix(w: &World, s: &world::matter::Stuff) -> Vec<serde_json::Value> {
    let mut m = s.mix.clone();
    m.sort_by(|a, b| b.1.total_cmp(&a.1));
    m.iter().take(3).map(|x| json!([w.n.m.compounds[x.0 as usize].name, (x.1 * 100.0).round() / 100.0])).collect()
}

/// How a thing is put together, down to its single pieces. Whatever people make can be drawn from this alone.
fn recipe(w: &World, d: DesignId) -> serde_json::Value {
    let x = w.n.t.get(d);
    let r2 = |v: f32| (v * 1000.0).round() / 1000.0;
    match x.shape {
        Shape::Piece { stuff, form, sharp, worked, .. } => {
            let s = w.n.m.get(stuff);
            json!({ "f": format!("{form:?}"), "of": s.name, "is": format!("{:?}", s.kind), "mix": mix(w, s), "long": r2(x.can.long), "wide": r2(x.can.wide), "litres": r2(x.can.kg / s.p.dens.max(1.0) * 1000.0), "sharp": (sharp >= 4) as u8, "worked": worked, "shine": r2(s.p.shine) })
        }
        Shape::Hollow { stuff, .. } => {
            let s = w.n.m.get(stuff);
            json!({ "f": "Hollow", "of": s.name, "is": format!("{:?}", s.kind), "mix": mix(w, s), "long": r2(x.can.long), "wide": r2(x.can.wide), "litres": r2(x.can.kg / s.p.dens.max(1.0) * 1000.0) })
        }
        Shape::Joined { a, b, joint } => json!({ "a": recipe(w, a), "b": recipe(w, b), "by": format!("{joint:?}") }),
        Shape::Many { of, n } => json!({ "each": recipe(w, of), "n": 1u32 << n }),
        Shape::Shell { skin, frame, .. } => json!({ "skin": recipe(w, skin), "frame": if frame == NONE { json!(null) } else { recipe(w, frame) }, "m3": r2(x.can.room) }),
    }
}

/// The kinds of work it speeds up most, compared with bare hands.
fn good_for(w: &World, d: DesignId) -> Vec<&'static str> {
    const WORK: [&str; TASKS] = ["cutting", "felling trees", "carving", "shaping stone", "digging", "breaking rock", "grinding", "hammering", "spinning", "weaving", "carrying", "going by water", "hunting close by", "hunting from afar", "catching small animals", "blowing a fire", "lifting water", "shaping clay"];
    let speed = &w.n.t.get(d).speed;
    let mut v: Vec<usize> = bits(w.n.t.helps(d)).collect();
    v.sort_by(|&a, &b| (speed[b] / HANDS[b].max(1e-6)).total_cmp(&(speed[a] / HANDS[a].max(1e-6))));
    v.into_iter().take(4).map(|t| WORK[t]).collect()
}

fn now(w: &mut World) -> serde_json::Value {
    let h = watch::height(w);
    let names: Vec<&str> = watch::names(w).iter().filter(|n| n.fits).map(|n| n.name).collect();
    let (_, _, depth) = watch::chain(w);
    let storey = |d: DesignId| depth.get(d as usize).copied().filter(|&s| s < u16::MAX).unwrap_or(0);
    let mut things: Vec<serde_json::Value> = vec![];
    let mut place: BTreeMap<DesignId, usize> = Default::default();
    let mut have: BTreeMap<DesignId, u32> = Default::default();
    let mut sizes: BTreeMap<usize, u32> = Default::default();
    let mut homes = vec![];
    for i in 0..w.hearths.len() {
        let x = &w.hearths[i];
        if !x.alive {
            continue;
        }
        let g = acting(w, i);
        if let Some(g) = g {
            *sizes.entry(g).or_default() += 1;
        }
        // The largest closed room they have, in m3.
        let room = x.gear.iter().filter(|i| i.n >= 0.34).map(|i| w.n.t.get(i.d).can.room).fold(0.0f32, f32::max);
        let herd: Vec<_> = x.herd.iter().filter(|s| s.n >= 1.0).map(|s| json!([w.k.beasts[s.kind as usize].name, s.n.round()])).collect();
        for i in x.gear.iter().filter(|i| i.n >= 0.34) {
            *have.entry(i.d).or_default() += 1;
        }
        // The most elaborate thing they have that is no room and weighs at least half a kilo.
        let best = x.gear.iter().filter(|i| i.n >= 0.34 && !w.n.t.is_bulk(i.d) && w.n.t.get(i.d).can.kg >= 0.5 && !is_room(w, i.d)).map(|i| (storey(i.d), Reverse(i.d))).max().filter(|b| b.0 > 1).map_or(-1, |b| {
            let d = b.1 .0;
            let n = place.len();
            *place.entry(d).or_insert(n) as i64
        });
        homes.push(json!([x.id, x.sq, x.who.len(), g.map_or(-1, |g| w.pacts[g].id as i64), room.round(), herd, best]));
    }
    let mut order: Vec<_> = place.iter().collect();
    order.sort_by_key(|x| x.1);
    for (&d, _) in order {
        things.push(recipe(w, d));
    }
    // For the list: the most elaborate and the most common ones, one of each kind.
    let need = (homes.len() as u32 / 100).max(3);
    let mut show: Vec<DesignId> = vec![];
    let mut all: Vec<_> = have.iter().map(|(&d, &n)| (d, n)).filter(|x| x.1 >= need && !w.n.t.is_bulk(x.0)).collect();
    for most in [false, true] {
        all.sort_by_key(|&(d, n)| Reverse(if most { (n, 0) } else { (storey(d) as u32, n) }));
        let mut kinds = std::collections::BTreeSet::new();
        for &(d, _) in all.iter().filter(|x| kinds.insert(w.n.t.kin(x.0))).take(6) {
            if !show.contains(&d) {
                show.push(d);
            }
        }
    }
    let show: Vec<_> = show.into_iter().map(|d| json!({ "r": recipe(w, d), "homes": have[&d], "storey": storey(d), "for": good_for(w, d), "kg": w.n.t.get(d).can.kg, "name": w.n.name(d) })).collect();
    // Ground dug this year: how many patches of a quarter hectare, by square and plant. Fallow ones have no plant.
    let mut fields: BTreeMap<(u32, &str), u32> = Default::default();
    for p in w.patches.iter().filter(|p| p.ha > 0.0) {
        if p.sown > 0.0 || p.ripe > 0.0 {
            *fields.entry((p.sq as u32, &w.k.plants[p.line.kind as usize].name)).or_default() += 1;
        } else if p.idle < 24 {
            *fields.entry((p.sq as u32, "")).or_default() += 1;
        }
    }
    let mut groups: Vec<_> = sizes.into_iter().collect();
    groups.sort_by_key(|&(g, n)| (Reverse(n), g));
    let groups: Vec<_> = groups.into_iter().take(6).map(|(g, n)| {
        let p = &w.pacts[g];
        json!({ "id": p.id, "homes": n, "since": p.born / 12, "words": p.rules.iter().map(|r| r.say()).collect::<Vec<_>>() })
    }).collect();
    json!({
        "year": h.year, "people": h.people, "storeys": h.tall, "names": names, "homes": homes, "groups": groups, "things": things, "show": show,
        "fields": fields.into_iter().map(|((s, k), n)| json!([s, k, n])).collect::<Vec<_>>(),
        "works": w.works.iter().enumerate().filter(|x| x.1.iter().any(|&v| v >= 1.0)).map(|(i, x)| json!([i, x[0].round(), x[1].round(), x[2].round()])).collect::<Vec<_>>(),
    })
}

pub fn see() {
    let mut w = World::load(&crate::word("--load").expect("--load FILE")).unwrap();
    let (every, years) = (crate::arg("--every", 10.0) as i32, crate::arg("--years", 0.0) as i32);
    let mut out = vec![now(&mut w)];
    for y in 1..=years {
        for _ in 0..12 {
            w.step();
        }
        if y % every == 0 {
            out.push(now(&mut w));
        }
    }
    let land = json!({ "w": w.land.w, "h": w.land.h, "sq": w.land.sq.iter().map(|s| json!([s.land as u8, s.height.round(), (s.warm * 10.0).round() / 10.0, s.rain.round(), (s.river * 10.0).round() / 10.0, (s.open * 100.0).round() / 100.0, s.rocks])).collect::<Vec<_>>() });
    println!("{}", json!({ "land": land, "years": out }));
}

/// Do two saved worlds hold the same people, homes, groups and things? `lab alike A B`
pub fn alike() {
    let f: Vec<String> = std::env::args().skip(2).collect();
    let mut w: Vec<World> = f.iter().map(|f| World::load(f).unwrap()).collect();
    for w in &mut w {
        w.log.time = Default::default();
        println!("month {}, {} people, stamp {:x}", w.month, w.count(), w.stamp());
    }
    let parts = |w: &World| [
        ("people", bincode::serialize(&w.people).unwrap()), ("homes", bincode::serialize(&w.hearths).unwrap()), ("groups", bincode::serialize(&w.pacts).unwrap()),
        ("things", bincode::serialize(&w.n.t).unwrap()), ("fields", bincode::serialize(&w.patches).unwrap()), ("log", bincode::serialize(&w.log).unwrap()),
    ];
    for (a, b) in parts(&w[0]).iter().zip(&parts(&w[1])) {
        println!("  {:<8} {}", a.0, if a.1 == b.1 { "the same, byte for byte" } else { "DIFFERENT" });
    }
}
