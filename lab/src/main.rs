use trials::plan::*;
use trials::stairs::*;
use world::acts::Nature;
use world::land::Land;
use world::life::{Kinds, Life};

fn arg(name: &str, default: f64) -> f64 {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn main() {
    let what = std::env::args().nth(1).unwrap_or_default();
    match what.as_str() {
        "stairs" => {
            let seed = arg("--seed", 1.0) as u64;
            let mut n = Nature::new();
            let k = Kinds::new(&mut n.m);
            let land = Land::new(seed, 48, 48, &n.m);
            let life = Life::new(&k, &land, seed);
            let home = good_home(&land, &life);
            let site = Site::from_map(&n, &k, &land, &life, home, 2);
            let people = arg("--people", 200.0) as f32;
            let site = site.for_people(people, arg("--per-km2", 2.0) as f32);
            let mut s = Search::new(&mut n, &k, &site, people, arg("--rich", 1.0) as f32, seed);
            s.book.facts = start_facts();
            let t = std::time::Instant::now();
            let (log, now) = s.run(&mut n, arg("--tries", 40000.0) as u64, true);
            println!("{} steps, {} ways known, {} stuffs, deepest storey in use {}, {:.0} s", log.len(), s.book.ways.len(), s.stuffs.len(), (0..now.tool.len()).filter(|&t| now.tool[t] != u32::MAX).map(|t| now.depth[now.tool[t] as usize]).max().unwrap_or(0), t.elapsed().as_secs_f32());
            for (f, share, rate) in now.foods.iter().take(12) {
                println!("  food: {f} {:.0}%  {rate:.0} kcal an hour", share * 100.0);
            }
            let mut c: Vec<(f32, &str)> = now.craft.iter().take(40).zip(CRAFT_NAMES).map(|(h, n)| (*h, n)).collect();
            c.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            println!("  hours: {}", c.iter().take(12).map(|x| format!("{} {:.1}", x.1, x.0)).collect::<Vec<_>>().join(", "));
        }
        "earth" => {
            let seed = arg("--seed", 1.0) as u64;
            let mut n = Nature::new();
            let k = Kinds::new(&mut n.m);
            let land = Land::new(seed, 48, 48, &n.m);
            let life = Life::new(&k, &land, seed);
            let home = good_home(&land, &life);
            let people = arg("--people", 200.0) as f32;
            let site = Site::from_map(&n, &k, &land, &life, home, 2).for_people(people, arg("--per-km2", 10.0) as f32);
            let s = &land.sq[home];
            println!("home: {:.1} C, {:.0} mm, river {:.1} m3/s, soil {:.2}", s.warm, s.rain, s.river, s.soil);
            trials::earth::ladder(&mut n, &k, &site, people, arg("--rich", 5.0) as f32, true);
        }
        "together" => {
            let seed = arg("--seed", 1.0) as u64;
            let mut n = Nature::new();
            let k = Kinds::new(&mut n.m);
            let land = Land::new(seed, 48, 48, &n.m);
            let life = Life::new(&k, &land, seed);
            let home = good_home(&land, &life);
            let site = Site::from_map(&n, &k, &land, &life, home, 2);
            trials::earth::together(&mut n, &k, &site, arg("--per-km2", 10.0) as f32, arg("--rich", 3.0) as f32);
        }
        _ => println!("lab stairs | earth | together"),
    }
}

/// A square with a river, enough rain and gentle ground.
fn good_home(land: &Land, life: &Life) -> usize {
    (0..land.sq.len())
        .filter(|&i| land.sq[i].land)
        .max_by(|&a, &b| {
            let v = |i: usize| {
                let s = &land.sq[i];
                let food: f32 = (0..life.npl).map(|p| life.plant_fit[i * life.npl + p].min(1.0)).sum();
                food + if s.river > 1.0 { 2.0 } else { 0.0 } - s.steep / 300.0 + s.soil + land.near(i).count() as f32 * 0.1
            };
            v(a).partial_cmp(&v(b)).unwrap()
        })
        .unwrap()
}
