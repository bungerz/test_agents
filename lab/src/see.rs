//! What stands where in a world, for drawing it. Reads only: the world goes on just as it would without it.
//! `lab see --load FILE --every 10 --years 50 > OUT.json`

use serde_json::json;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use world::world::World;

/// The largest group a home is in that really acts as one.
fn acting(w: &World, home: usize) -> Option<usize> {
    w.all_pacts(&w.hearths[home]).into_iter().map(|g| g as usize).filter(|&g| watch::acts(w, &w.pacts[g])).max_by_key(|&g| (w.pacts[g].folk.len(), Reverse(w.pacts[g].id)))
}

fn now(w: &mut World) -> serde_json::Value {
    let h = watch::height(w);
    let names: Vec<&str> = watch::names(w).iter().filter(|n| n.fits).map(|n| n.name).collect();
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
        homes.push(json!([x.id, x.sq, x.who.len(), g.map_or(-1, |g| w.pacts[g].id as i64), room.round(), herd]));
    }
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
        "year": h.year, "people": h.people, "storeys": h.tall, "names": names, "homes": homes, "groups": groups,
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
