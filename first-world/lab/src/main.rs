mod kept;
mod many;
mod remove;
mod see;

use trials::plan::*;
use trials::stairs::*;
use world::acts::Nature;
use world::land::Land;
use world::life::{Kinds, Life};

fn arg(name: &str, default: f64) -> f64 {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn word(name: &str) -> Option<String> {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|x| x == name).and_then(|i| a.get(i + 1)).cloned()
}

/// The same seed must give the same history, twice in a row and after saving and loading.
fn same() {
    use world::world::{Knobs, World};
    let (seed, years) = (arg("--seed", 1.0) as u64, arg("--years", 100.0) as i32);
    let start = || {
        let mut w = World::new(seed, 24, 24, Knobs::default());
        w.settle(8);
        w
    };
    let go = |w: &mut World, y: i32| (0..y * 12).for_each(|_| w.step());
    let mut a = start();
    go(&mut a, years);
    let mut b = start();
    go(&mut b, years / 2);
    let f = std::env::temp_dir().join(format!("same-{seed}-{}", std::process::id()));
    b.save(f.to_str().unwrap()).unwrap();
    let mut b = World::load(f.to_str().unwrap()).unwrap();
    std::fs::remove_file(f).unwrap();
    go(&mut b, years - years / 2);
    println!("seed {seed}: {} people after {years} years, stamps {:x} and {:x}: {}", a.count(), a.stamp(), b.stamp(), if a.stamp() == b.stamp() { "the same" } else { "DIFFERENT" });
}

fn flag(name: &str) -> bool {
    std::env::args().any(|x| x == name)
}

fn main() {
    let what = std::env::args().nth(1).unwrap_or_default();
    match what.as_str() {
        "run" => run(),
        "many" => many::many(),
        "climb" => many::climb(),
        "remove" => remove::remove(),
        "without" => remove::without(),
        "see" => see::see(),
        "alike" => see::alike(),
        "bodies" => bodies(),
        "same" => same(),
        "reach" => reach(),
        "herds" => {
            for f in std::env::args().skip(2) {
                let w = world::world::World::load(&f).unwrap();
                println!("{f}");
                for (i, b) in w.k.beasts.iter().enumerate() {
                    let v: Vec<_> = w.alive().filter_map(|h| h.herd.iter().find(|x| x.kind as usize == i).map(|x| (x.n, x.tame))).collect();
                    let n: f32 = v.iter().map(|x| x.0).sum();
                    let wild: f32 = (0..w.land.sq.len()).map(|s| w.life.beasts[s * w.k.beasts.len() + i]).sum();
                    let first: f32 = (0..w.land.sq.len()).map(|s| w.life.beast_full[s * w.k.beasts.len() + i]).sum();
                    println!("  {:<14} {:>5.0} kg, pull {:.1}, calm {:.2} | kept by {:>4} homes, {:>7.0} animals, tameness {:.2} | wild now {:>9.0}, room for {:>9.0}", b.name, b.kg, b.pull, b.calm, v.len(), n, v.iter().map(|x| x.0 * x.1).sum::<f32>() / n.max(1.0), wild, first);
                }
            }
        }
        "why" => why(),
        "deep" => deep(),
        "pays" => pays(),
        "hungry" => hungry(),
        "wander" => wander(),
        "cattle" => cattle(),
        "falls" => falls(),
        "fare" => fare(),
        "noticed" => noticed(),
        "taking" => taking(),
        "lessons" => lessons(),
        "balance" => balance(),
        "spread" => spread(),
        "days" => days(),
        "stuck" => stuck(),
        "most" => most(),
        "lives" => lives(),
        "kept" => kept::kept(),
        "record" => many::record(),
        "lost" => lost(),
        "stamp" => {
            for f in std::env::args().skip(2) {
                let w = world::world::World::load(&f).unwrap();
                println!("{f}: year {}, {} people, stamp {:x}", w.month / 12, w.count(), w.stamp());
            }
        }
        "watch" => {
            // Reads one or more saved worlds.
            for f in std::env::args().skip(2) {
                let mut w = world::world::World::load(&f).unwrap();
                look(&mut w);
            }
        }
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
        "room" => {
            // Whether an occasion comes up depends on the scene, so there are several.
            let mut all: Vec<trials::room::Shown> = vec![];
            for seed in 0..arg("--scenes", 3.0) as u64 {
                let mut w = world::world::World::new(arg("--seed", 4.0) as u64 + seed, 12, 12, world::world::Knobs::default());
                w.settle(8);
                for _ in 0..12 * arg("--years", 160.0) as i32 {
                    w.step();
                }
                let r = trials::room::room(&w, flag("--each"));
                let n = |f: &dyn Fn(&trials::room::Shown) -> bool| r.iter().filter(|x| f(x)).count();
                println!("scene {}: {} people; {} of {} can be said, {} work when people are willing, {} had no occasion, {} are kept up by themselves", seed + 1, w.count(), n(&|x| x.said), r.len(), n(&|x| x.works), n(&|x| !x.works && x.never), n(&|x| x.own));
                if all.is_empty() {
                    all = r;
                } else {
                    for (a, b) in all.iter_mut().zip(r) {
                        a.works |= b.works;
                        a.own |= b.own;
                        a.never &= b.never;
                    }
                }
            }
            println!("in one scene or another: {} of {} work when people are willing, {} are kept up by themselves", all.iter().filter(|x| x.works).count(), all.len(), all.iter().filter(|x| x.own).count());
            for x in all.iter().filter(|x| !x.works) {
                println!("  {}: {}", if x.never { "no occasion came up" } else { "does not work" }, x.name);
            }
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
        _ => println!("lab run | many | same | room | watch FILE | stairs | earth | together"),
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

/// Where do the hours of hard work go, with which tools, and how much better are the best tools of Earth's own ladder here?
fn work(w: &mut world::world::World) {
    use world::things::*;
    let (_, _, deep) = watch::chain(w);
    let home = (0..w.mouths_at.len()).max_by(|&a, &b| w.mouths_at[a].partial_cmp(&w.mouths_at[b]).unwrap()).unwrap();
    let k = w.k.clone();
    let site = trials::plan::Site::from_map(&w.n, &k, &w.land, &w.life, home, 2).for_people(200.0, 5.0);
    let mark = w.n.mark();
    let (_, books) = trials::earth::climb(&mut w.n, &k, &site, 200.0, 5.0, false);
    let planner = trials::plan::Planner { k: &k, site: &site, people: 200.0, rich: 5.0 };
    let best = planner.live(&mut w.n, books.last().unwrap());
    let height = trials::plan::storeys(&mut w.n, books.last().unwrap(), 0);
    let n = w.alive().count() as f32;
    println!("      work: hours a month for each hearth | how much an hour does, by hand and now | the best tools could do | tools in use, with their storey");
    let mut rows: Vec<(f32, String)> = vec![];
    for t in 0..TASKS {
        let load: f32 = w.alive().map(|h| h.load[t]).sum::<f32>() / n;
        let done: f32 = w.alive().map(|h| h.load[t] * h.speed[t]).sum::<f32>() / n;
        let mut by: std::collections::HashMap<u32, f32> = Default::default();
        for h in w.alive() {
            let g = h.gear.iter().filter(|g| g.n >= 0.34).max_by(|a, b| w.n.t.get(a.d).speed[t].partial_cmp(&w.n.t.get(b.d).speed[t]).unwrap());
            *by.entry(g.filter(|g| w.n.t.get(g.d).speed[t] > HANDS[t] * 1.02).map_or(NONE, |g| g.d)).or_default() += 1.0 / n;
        }
        let mut v: Vec<(u32, f32)> = by.into_iter().collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let top: Vec<String> = v.iter().take(4).map(|x| if x.0 == NONE { format!("{:.0}% hands", 100.0 * x.1) } else { format!("{:.0}% {} ({}, {:.2})", 100.0 * x.1, w.n.name(x.0), deep.get(x.0 as usize).map_or(99, |d| *d as i32), w.n.t.get(x.0).speed[t]) }).collect();
        let b = best.tool[t];
        rows.push((load, format!("      {:<8} {:>6.1} h | {:>7.2} {:>7.2} | {:>7.2} {} ({}) | {}", format!("{:?}", ALL_TASKS[t]), load, HANDS[t], done / load.max(1e-6), 1.0 / best.each[t].max(1e-9), if b == NONE { "hands".into() } else { w.n.name(b) }, if b == NONE { 0 } else { height.get(b as usize).map_or(99, |d| *d as i32) }, top.join("; "))));
    }
    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for r in rows {
        println!("{}", r.1);
    }
    w.n.undo(mark);
}

/// Who lives from what others give for their work, and what do they give?
fn crafts(w: &world::world::World) {
    let share = |h: &world::people::Hearth| h.got_for / (792_000.0 * h.mouths.max(0.5));
    let all = w.alive().count().max(1) as f32;
    let over = |x: f32| 100.0 * w.alive().filter(|h| share(h) > x).count() as f32 / all;
    let kcal: f32 = w.alive().map(|h| h.got_for).sum::<f32>() / w.alive().map(|h| 792_000.0 * h.mouths).sum::<f32>();
    let mut top: Vec<&world::people::Hearth> = w.alive().collect();
    top.sort_by(|a, b| share(b).partial_cmp(&share(a)).unwrap());
    let say = |h: &world::people::Hearth| {
        let p = h.passed.iter().max_by(|a, b| (a.often * a.brings).partial_cmp(&(b.often * b.brings)).unwrap());
        format!("{:.0}% ({})", 100.0 * share(h), p.map_or("work".into(), |p| format!("{:.0} x {}", p.often, w.n.name(p.d))))
    };
    println!("      year {}: {:.1}% of all food is given for work or things; hearths that get more than a tenth of their food so {:.1}%, a quarter {:.1}%, half {:.1}%; most: {}", w.month / 12, 100.0 * kcal, over(0.1), over(0.25), over(0.5), top.iter().take(4).map(|h| say(h)).collect::<Vec<_>>().join(", "));
}

/// How much, how soon and how readily people do things, as factors: the middle one, and the middle half.
fn habits(w: &world::world::World) {
    let s: Vec<String> = world::habits::NAMES.iter().enumerate().map(|(x, name)| {
        let mut v: Vec<f32> = w.alive().map(|h| h.way_of(x)).collect();
        v.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
        let at = |p: f32| v.get((v.len() as f32 * p) as usize).copied().unwrap_or(0.0);
        format!("{name} {:.2} ({:.2}-{:.2})", at(0.5), at(0.25), at(0.75))
    }).collect();
    let n = w.alive().filter(|h| h.well > -9.0).count().max(1) as f32;
    println!("      habits in year {}: {} | how the year felt {:.3}", w.month / 12, s.join(", "), w.alive().filter(|h| h.well > -9.0).map(|h| h.well).sum::<f32>() / n);
}

/// Grows one world and prints what happens.
fn run() {
    use world::facts::FACT_TEXT;
    use world::log::Event;
    use world::world::{Knobs, World};
    let size = arg("--size", 48.0) as usize;
    let knobs = Knobs { still: flag("--still"), deals: !flag("--alone"), strife: !flag("--peace"), words: !flag("--silent"), notice: arg("--notice", 1.0) as f32, wonder: arg("--wonder", 1.0) as f32, learn: arg("--learn", 1.0) as f32, proud: flag("--proud"), rigid: flag("--rigid"), mute: false, hale: flag("--hale"), willing: false, homely: flag("--homely"), ..Default::default() };
    let mut w = match word("--load") {
        Some(f) => {
            let mut w = World::load(&f).unwrap();
            if flag("--knobs") {
                w.knobs = knobs;
            }
            w
        }
        None => {
            let mut w = World::new(arg("--seed", 1.0) as u64, size, size, knobs);
            w.settle(arg("--families", 8.0) as usize);
            w
        }
    };
    w.salt = arg("--future", w.salt as f64) as u64;
    // Worlds saved before the evening of 24 December counted this in hours, not in hours for each hour's worth taken.
    if flag("--old-fear") {
        w.hearths.iter_mut().for_each(|h| h.fear /= 30.0);
    }
    // Test only: everyone gets this habit, for example --habit sow=1
    if let Some(x) = word("--habit") {
        for y in x.split(',') {
            let (name, v) = y.split_once('=').expect("--habit name=number");
            let i = world::habits::NAMES.iter().position(|n| *n == name).expect("no such habit");
            for h in &mut w.hearths {
                h.habit[i] = v.parse::<f32>().unwrap().ln();
            }
        }
    }
    // For tests: everyone starts with an absurd habit.
    for (x, name) in world::habits::NAMES.iter().enumerate() {
        let by = arg(&format!("--odd-{name}"), 0.0) as f32;
        if by > 0.0 {
            w.hearths.iter_mut().for_each(|h| h.habit[x] = by.ln());
        }
    }
    let years = arg("--years", 100.0) as i32;
    let every = arg("--every", (years as f64 / 20.0).max(1.0)) as i32;
    let home = w.alive().next().unwrap().sq as usize;
    let s = w.land.sq[home];
    println!("seed {}: home {:.1} C ({:.0} to {:.0}), {:.0} mm, river {:.1}, soil {:.2}, open {:.2}", w.seed, s.warm, w.land.warmth(home, 0), w.land.warmth(home, 6), s.rain, s.river, s.soil, s.open);
    let t = std::time::Instant::now();
    let sow0 = w.log.sow;
    let mut need_fields = 0.0f64;
    let mut seen = w.log.events.len();
    let mut shots = vec![];
    let from = (w.month / 12).max(0);
    let taught = if arg("--teach", 0.0) > 0.0 { teach(&mut w, arg("--teach", 0.0) as u64) } else { vec![] };
    for y in 0..years {
        for _ in 0..12 {
            w.step();
            if flag("--sowing") && w.month % 12 == 9 {
                // Just before the main sowing: how much grain do their plans count on, and how many patches is that?
                need_fields += w.alive().map(|h| h.plan.food.iter().map(|f| if let world::people::From::Field(j) = f.0 { w.patches_wanted(h, j as usize, f.1) as f64 } else { 0.0 }).sum::<f64>()).sum::<f64>();
            }
            if (y as f64) < arg("--months", 0.0) {
                months(&w);
            }
        }
        if flag("--story") {
            for (m, _, e) in &w.log.events[seen..] {
                match e {
                    Event::Noticed { fact, .. } => println!("      year {:>4}: noticed that {}", m / 12, FACT_TEXT[*fact as usize]),
                    Event::Agreed { group, from, who, groups, rules, forced } => println!("      year {:>4}: {who} hearths or groups ({groups} groups) agree{}, group {group} after {from}: {}", m / 12, if *forced { " under threat" } else { "" }, rules.iter().map(|r| r.say()).collect::<Vec<_>>().join("; ")),
                    Event::Changed { group, rules } => println!("      year {:>4}: group {group} changes its words: {}", m / 12, rules.iter().map(|r| r.say()).collect::<Vec<_>>().join("; ")),
                    Event::Marks { hand, said } => println!("      year {:>4}: marks of hand {hand} can say {}", m / 12, ["", "how many", "who and what", "anything"][*said as usize]),
                    Event::Sickness { id, beast, parent, over, cases, dead } => println!("      year {:>4}: sickness {id} (from {}) {}: {cases} fell ill, {dead} died", m / 12, if *beast == u32::MAX { format!("sickness {parent}") } else { format!("kept {}", w.k.beasts[*beast as usize].name) }, if *over { "is over" } else { "spreads" }),
                    Event::Parted { group, most, years } => println!("      year {:>4}: group {group} is no more, after {years} years, at most {most} hearths", m / 12),
                    Event::Shared { group, d, cost, folk } => println!("      year {:>4}: group {group} makes something for all of its {folk} hearths there, in {cost:.0} hours: {}", m / 12, w.n.name(*d)),
                    Event::Found { idea, .. } => println!("      year {:>4}: {}", m / 12, w.ideas.say(&w.n, *idea)),
                }
            }
        }
        seen = w.log.events.len();
        if flag("--work") && (y + 1) % every == 0 {
            work(&mut w);
        }
        if flag("--crafts") && (y + 1) % every == 0 {
            crafts(&w);
        }
        if flag("--habits") && (y + 1) % every == 0 || flag("--habits") && y < 6 {
            habits(&w);
        }
        let keep = arg("--keep", 0.0) as i32;
        if keep > 0 && (w.month / 12) % keep == 0 {
            w.save(&format!("{}-{}.bin", word("--name").unwrap_or("world".into()), w.month / 12)).unwrap();
        }
        if let Some(f) = word("--record") {
            if (w.month / 12) % arg("--each", 10.0) as i32 == 0 {
                shots.push(watch::record::snapshot(&mut w));
            }
            // Written now and then, so that a run that is cut short is not lost.
            if (w.month / 12) % 100 == 0 {
                let r = watch::record::finish(&mut w, shots.clone());
                watch::record::write(&r, &f);
            }
        }
        use std::io::Write;
        std::io::stdout().flush().unwrap();
        let c = w.log.years.last().unwrap().clone();
        if y % every == every - 1 || c.people == 0 {
            println!("{:>5}: {:>5} people {:>4} hearths {:>3} squares (most {:>3}) | born {:>3} died {:>3} hungry {:>3} | fed {:.2} spare {:.2} moves {:.2} | sown {:.2} kept {:.2} stored {:.2} | {:>2} facts {:>3} ways | {:.0} s",
                c.year, c.people, c.hearths, c.squares, c.biggest, c.born, c.died, c.starved, c.fed, c.spare, c.moves, c.sown, c.kept, c.stored, c.facts, c.ways, t.elapsed().as_secs_f32());
        }
        if !taught.is_empty() && y % every == every - 1 {
            let know = |i: u32| w.people.iter().filter(|p| p.alive && p.ways.iter().any(|x| x.0 == i)).count();
            let grown = w.people.iter().filter(|p| p.alive && w.month - p.born > 180).count().max(1);
            let kept = taught.iter().filter(|&&i| know(i) * 10 > grown).count();
            let used = taught.iter().filter(|&&i| w.ideas.get(i).users * 50 > c.hearths).count();
            let h = watch::height(&mut w);
            println!("        of {} ways taught, {kept} are still known to one grown person in ten, {used} used by one hearth in fifty; storeys {} ({}), ways {}", taught.len(), h.storeys, h.top, h.ways);
        }
        if c.people == 0 {
            break;
        }
    }
    println!("{} designs, {} outcomes, {} ideas, {} tries, {} plans", w.n.t.list.len(), w.n.outcomes.len(), w.ideas.list.len(), w.log.tries, w.log.plans);
    println!("reached year {} (began at {from})", w.month / 12);
    if let Some(f) = word("--record") {
        let r = watch::record::finish(&mut w, shots);
        watch::record::write(&r, &f);
    }
    if let Some(f) = word("--save") {
        w.save(&f).unwrap();
    }
    if flag("--sowing") {
        let s: [f64; 8] = std::array::from_fn(|i| (w.log.sow[i] - sow0[i]) / years as f64);
        let n = w.alive().count() as f64;
        let need: f64 = w.alive().map(|h| h.mouths as f64).sum::<f64>() * 66.0 * 12.0 / 3.2;
        println!("a year, by hearth: patches the plans ask for {:.1}, sown {:.1}; kg ripe {:.0}, reaped {:.0}; a year's food is {:.0} kg of grain", need_fields / years as f64 / n, s[4] / n, s[6] / n, s[7] / n, need / n);
        println!("sowing a year: patches wanted (month by month) {:.0}, sown {:.0}; stopped for lack of seed {:.0}, of ground {:.0}, of time {:.0}; ripened {:.0} ha with {:.0} kg, of which reaped {:.0} kg", s[0], s[4], s[1], s[2], s[3], s[5], s[6], s[7]);
    }
    if flag("--time") {
        println!("seconds: {}", ["nature", "bodies", "meet", "plan", "feed", "make", "notice", "wonder", "roam", "(pass on)", "(parts)", "(other)"].iter().zip(&w.log.time).map(|(n, t)| format!("{n} {t:.1}")).collect::<Vec<_>>().join(", "));
    }
    if flag("--sources") {
        sources(&mut w);
    }
    if flag("--hours") {
        hours(&w);
    }
    if flag("--planned") {
        planned(&w);
        println!("  food asked for and got last year: {} times; {:.1}% of all food came from others", w.log.years.last().map_or(0, |y| y.asked), 100.0 * w.log.years.last().map_or(0.0, |y| y.from_others));
    }
    if flag("--numbers") {
        numbers(&w);
    }
    if flag("--look") {
        look(&mut w);
    }
    if flag("--groups") {
        groups(&w, every);
    }
    if flag("--ills") {
                let y = w.log.years.last().unwrap();
                println!("      sickness: {} fell ill this year, {} died of it, {} small children died of foul water; {} kinds go round now, {} since the start; know that it jumps {:.0}%, that water can be foul {:.0}%", y.ill, y.died_ill, y.died_dirt, w.ills.iter().filter(|x| x.alive).count(), w.next_ill,
                    100.0 * w.alive().filter(|h| world::facts::has(h.facts, world::facts::F::CrowdSick)).count() as f32 / w.alive().count().max(1) as f32, 100.0 * w.alive().filter(|h| world::facts::has(h.facts, world::facts::F::FoulWater)).count() as f32 / w.alive().count().max(1) as f32);
            }
            if flag("--ills") {
                let n = w.alive().count().max(1) as f32;
                let mut by: std::collections::BTreeMap<u32, u32> = Default::default();
                for h in w.alive() { if h.hand > 0 { *by.entry(h.hand).or_default() += 1 } }
                println!("      marks: {:.1}% of hearths use some, {:.1}% can say who and what, {:.1}% anything; {} sets of signs were made, {} in use, the widest by {} hearths; {} ways on marks at most", 100.0 * w.alive().filter(|h| h.signs >= 1.0).count() as f32 / n, 100.0 * w.alive().filter(|h| world::marks::can_say(h.signs, h.facts)[1] >= 0.9).count() as f32 / n, 100.0 * w.alive().filter(|h| world::marks::can_say(h.signs, h.facts)[2] >= 1.0).count() as f32 / n, w.hands.len(), by.len(), by.values().max().unwrap_or(&0), w.alive().map(|h| h.notes.len()).max().unwrap_or(0));
            }
            if flag("--strife") {
        use world::pact::{Do, When, Who};
        // How do hearths live by the words they agreed to?
        println!("hearths by the words they live by: share, robbed of (share of store a month), hours lost a year, store, spare, close by others in same group");
        let all = w.alive().count() as f32;
        let mut rows: std::collections::BTreeMap<&str, [f32; 6]> = Default::default();
        for h in w.alive() {
            let ps: Vec<&world::pact::Pact> = h.pacts.iter().map(|&p| &w.pacts[p as usize]).collect();
            let has = |f: &dyn Fn(&world::pact::Rule) -> bool| ps.iter().any(|p| p.rules.iter().any(|r| f(r)));
            let leave = has(&|r| r.act == Do::Leave && r.whom != Who::Stranger);
            let bite = has(&|r| matches!(r.when, When::Harmed | When::Broken) && matches!(r.act, Do::Take | Do::Hit | Do::DriveOut | Do::Shun));
            let watch = has(&|r| r.act == Do::Watch);
            let come = has(&|r| r.act == Do::Come);
            let near = { let n = w.here[h.sq as usize].len() as f32 - 1.0; if n < 1.0 { 1.0 } else { w.here[h.sq as usize].iter().filter(|&&x| x != h.slot && ps.iter().any(|p| p.folk.contains(&x))).count() as f32 / n } };
            for (n, y) in [("in no group", ps.is_empty()), ("in a group", !ps.is_empty()), ("leave alone, nothing follows", leave && !bite), ("leave alone, something follows", leave && bite), ("only something follows", !leave && bite), ("keep watch", watch), ("stand by each other", come), ("many near in same group", near > 0.5), ("few near in same group", near <= 0.5 && !ps.is_empty())] {
                if y {
                    let e = rows.entry(n).or_default();
                    for (i, v) in [1.0, h.robbed, h.hurt, h.usual, h.spare, near].into_iter().enumerate() { e[i] += v; }
                }
            }
        }
        for (n, e) in rows { println!("  {n:<32}{:>5.2} {:>6.3} {:>6.0} {:>6.0} {:>5.2} {:>5.2}", e[0] / all, e[1] / e[0], e[2] / e[0], e[3] / e[0], e[4] / e[0], e[5] / e[0]); }
        println!("year: taken, seen, got back, hours lost for each hearth | raids, hours lost for each hearth, fights, killed for 1,000 people");
        for c in w.log.years.iter().rev().step_by(every.max(1) as usize).take(12).collect::<Vec<_>>().into_iter().rev() {
            let n = c.hearths.max(1) as f32;
            println!("  {:>5}: {:>5} {:>5} {:>5} {:>6.1} | {:>4} {:>6.1} {:>4} {:>5.2}", c.year, c.taken, c.seen, c.back, c.taken_hours / n, c.raids, c.raid_hours / n, c.fights, c.killed as f32 * 1000.0 / c.people.max(1) as f32);
        }
        let n = w.alive().count() as f32;
        let mean = |f: &dyn Fn(&world::people::Hearth) -> f32| w.alive().map(|h| f(h)).sum::<f32>() / n;
        println!("  fear {:.1}, raid {:.2}, robbed {:.3}, safe {:.2}, might {:.1}, close ties {:.1}, foes {:.1}", mean(&|h| h.fear), mean(&|h| h.raid), mean(&|h| h.robbed), mean(&|h| h.safe), mean(&|h| h.might), mean(&|h| h.ties.iter().filter(|t| t.fond > 0.5).count() as f32), mean(&|h| h.ties.iter().filter(|t| t.fond < -0.3).count() as f32));
    }
    if flag("--deals") {
        deals(&w);
    }
    if flag("--hunger") {
        hunger(&mut w);
    }
    if flag("--facts") {
        // When was each fact first noticed by anyone, how, and how often was it noticed anew?
        let mut first: std::collections::BTreeMap<u8, (i32, bool, u32, u32)> = Default::default();
        for (m, _, e) in &w.log.events {
            if let Event::Noticed { fact, by_try, .. } = e {
                let x = first.entry(*fact).or_insert((*m, *by_try, 0, 0));
                if *by_try { x.3 += 1 } else { x.2 += 1 }
            }
        }
        let mut v: Vec<_> = first.into_iter().collect();
        v.sort_by_key(|x| x.1 .0);
        for (f, (m, t, a, b)) in v {
            println!("  year {:>4} {} {:<62} seen {a}, by trying {b}", m / 12, if t { "try " } else { "seen" }, FACT_TEXT[f as usize]);
        }
    }
    if flag("--gear") {
        gear(&w);
    }
}

/// What people use, and which ways lie behind it.
fn gear(w: &world::world::World) {
    let mut count: std::collections::HashMap<u32, u32> = Default::default();
    for h in w.alive() {
        for g in &h.gear {
            *count.entry(g.d).or_default() += 1;
        }
    }
    let mut v: Vec<(u32, u32)> = count.into_iter().map(|(d, c)| (c, d)).collect();
    v.sort_by(|a, b| b.cmp(a));
    for (c, d) in v.iter().take(arg("--top", 40.0) as usize) {
        println!("  {c:>4} hearths: {}", w.n.name(*d));
    }
}

/// One line for each hearth, for reading closely.
fn months(w: &world::world::World) {
    let m = (w.month - 1).rem_euclid(12);
    let only = arg("--hearth", -1.0) as i64;
    for h in w.alive() {
        if only >= 0 && h.id as i64 != only {
            continue;
        }
        let health: f32 = h.who.iter().map(|&p| w.people[p as usize].health).sum::<f32>() / h.who.len().max(1) as f32;
        let ages: Vec<String> = h.who.iter().map(|&p| format!("{}{}", if w.people[p as usize].woman { "w" } else { "m" }, (w.month - w.people[p as usize].born) / 12)).collect();
        let own: Vec<&world::life::Patch> = w.fields_at[h.sq as usize].iter().map(|&p| &w.patches[p as usize]).filter(|p| p.by == h.id).collect();
        let store: Vec<String> = (0..w.foods.len().min(h.ready.len())).filter(|&f| h.food[f] * h.ready[f].kcal > 0.05 * 66_000.0 * h.mouths).map(|f| format!("{} {:.1}", w.n.m.get(w.foods[f]).name, h.food[f] * h.ready[f].kcal / (66_000.0 * h.mouths.max(0.1)))).collect();
        println!("  y{} m{:>2} hearth {:>3} at {:>4} since {:>3}: store {:>4.1} mo [{}] sown {:.1} ha ripe {:.0} kg grown {:.2} safe {:.2} herd {:.0} robbed {:.2} moves {:.2} careful {:.2} | mouths {:.1} hands {:.1} fed {:.2} fat {:.2} spare {:.2} lean {:.2} health {:.2} plan food {:.0} h | {} | {}",
            (w.month - 1) / 12, m, h.id, h.sq, (w.month - h.since), h.months_of_food(), store.join(", "), own.iter().filter(|p| p.sown > 0.0).map(|p| p.ha).sum::<f32>(), own.iter().map(|p| p.ripe).sum::<f32>(), h.grown.iter().cloned().fold(0.0, f32::max), h.safe, h.herd.iter().map(|x| x.n).sum::<f32>(), h.robbed, h.moves, h.way_of(world::habits::STORE), h.mouths, h.hands, h.fed, h.fat, h.spare, h.lean[m as usize], health, h.plan.hours, ages.join(" "),
            h.plan.food.iter().map(|f| format!("{:?} {:.0}k", f.0, f.1 / 1000.0)).collect::<Vec<_>>().join(", "));
    }
}

/// Births, deaths and pairs over many years, against what is known of living gatherers.
fn bodies() {
    use world::world::{Knobs, World};
    let knobs = Knobs { still: flag("--still"), ..Default::default() };
    let mut w = World::new(arg("--seed", 1.0) as u64, 48, 48, knobs);
    w.settle(arg("--families", 8.0) as usize);
    let (mut women, mut paired, mut births, mut deaths, mut people, mut kids, mut kid_deaths) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let (mut health, mut fat, mut fed) = ([0.0f64; 12], [0.0f64; 12], [0.0f64; 12]);
    let mut n = 0.0;
    for _ in 0..(arg("--years", 100.0) as usize * 12) {
        let before: std::collections::HashMap<u32, i32> = w.people.iter().filter(|p| p.alive).map(|p| (p.id, p.born)).collect();
        w.step();
        let now: std::collections::HashSet<u32> = w.people.iter().filter(|p| p.alive).map(|p| p.id).collect();
        for (id, born) in &before {
            if !now.contains(id) {
                deaths += 1.0;
                if w.month - born < 15 * 12 { kid_deaths += 1.0; }
            }
        }
        births += now.iter().filter(|i| !before.contains_key(i)).count() as f64;
        let m = (w.month - 1).rem_euclid(12) as usize;
        for h in w.alive() {
            fat[m] += h.fat as f64 * h.who.len() as f64;
            fed[m] += h.fed as f64 * h.who.len() as f64;
        }
        for p in w.people.iter().filter(|p| p.alive) {
            let a = (w.month - p.born) as f32 / 12.0;
            people += 1.0;
            health[m] += p.health as f64;
            if a < 15.0 { kids += 1.0; }
            if p.woman && (16.0..45.0).contains(&a) {
                women += 1.0;
                if p.mate != u32::MAX { paired += 1.0; }
            }
        }
        n += 1.0;
        if w.count() == 0 { break; }
    }
    println!("mean people {:.0}; children per woman living from 16 to 45: {:.1}; paired {:.0}%; births {:.1}% a year, deaths {:.1}% a year; children under 15 dying {:.1}% a year",
        people / n, births / women * 12.0 * 29.0, 100.0 * paired / women, births / people * 1200.0, deaths / people * 1200.0, kid_deaths / kids * 1200.0);
    let per = people / 12.0;
    println!("month    {}", (0..12).map(|m| format!("{m:>5}")).collect::<String>());
    for (name, v) in [("health", health), ("reserve", fat), ("fed", fed)] {
        println!("{name:<9}{}", v.iter().map(|x| format!("{:>5.2}", x / per)).collect::<String>());
    }
}

/// How families see their ways of getting food.
fn sources(w: &mut world::world::World) {
    use world::people::From;
    let all: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive).collect();
    let mut sum: std::collections::BTreeMap<String, [f32; 5]> = Default::default();
    let mut n = 0.0;
    for &i in all.iter().step_by((all.len() / 300).max(1)) {
        n += 1.0;
        let need = 792_000.0 * w.hearths[i as usize].mouths.max(0.5);
        for s in w.sources(i) {
            let name = match s.from { From::Others => "others".to_string(), From::Part(i) => w.k.parts[i as usize].name.clone(), From::Beast(i) => format!("hunting {}", w.k.beasts[i as usize].name), From::Field(i) => format!("sowing {}", w.k.plants[i as usize].name), From::Kept(i) => format!("keeping {}", w.k.beasts[i as usize].name) };
            let e = sum.entry(name).or_default();
            e[0] += 1.0;
            e[1] += s.rate;
            e[2] += s.most / need;
            e[3] += s.start as f32;
            e[4] += s.months as f32;
        }
    }
    let mut v: Vec<_> = sum.into_iter().collect();
    v.sort_by(|a, b| (b.1[1] / b.1[0]).partial_cmp(&(a.1[1] / a.1[0])).unwrap());
    println!("source: share of families, kcal an hour, share of a year's need it could give, from month, for months");
    for (name, e) in v {
        println!("  {name:<28} {:.2} {:>6.0} {:>6.2} {:>5.1} {:>4.1}", e[0] / n, e[1] / e[0], e[2] / e[0], e[3] / e[0], e[4] / e[0]);
    }
    let h = w.alive().count() as f32;
    let mean = |f: &dyn Fn(&world::people::Hearth) -> f32| w.alive().map(|x| f(x)).sum::<f32>() / h;
    println!("speeds: dig {:.2}, cut soft {:.2}, grind {:.2}, haul {:.0}, chop {:.0}; harder than usual: breaking ground {:.2}, sowing {:.2}, reaping {:.2}", mean(&|h| h.speed[4]), mean(&|h| h.speed[0]), mean(&|h| h.speed[6]), mean(&|h| h.speed[10]), mean(&|h| h.speed[1]), mean(&|h| h.ease[30]), mean(&|h| h.ease[31]), mean(&|h| h.ease[32]));
    println!("expected kg from 1 ha: {}", w.k.plants.iter().enumerate().filter(|x| x.1.sow).map(|(j, p)| format!("{} {:.0}", p.name, mean(&|h| h.yields[j]))).collect::<Vec<_>>().join(", "));
}

/// Height and names, as the watcher sees them.
fn look(w: &mut world::world::World) {
    let h = watch::height(w);
    println!("year {}: {} people | tall {} | storeys {} ({}) | ways {} | layers {} | acting as one {} | energy {:.0} kcal a day", h.year, h.people, h.tall, h.storeys, h.top, h.ways, h.layers, h.as_one, h.energy);
    for n in watch::names(w) {
        println!("  {} {:<30} {}", if n.fits { "YES" } else { " no" }, n.name, n.how);
    }
    let mut common: std::collections::BTreeMap<u32, (u32, f32)> = Default::default();
    for p in w.pacts.iter().filter(|p| p.alive) {
        for g in &p.gear {
            let e = common.entry(g.d).or_default();
            e.0 += 1;
            e.1 += g.used;
        }
    }
    let mut v: Vec<_> = common.into_iter().collect();
    v.sort_by(|a, b| b.1 .1.partial_cmp(&a.1 .1).unwrap());
    println!("  kept in common (groups, hours of use last month; made since the start of the last year: {}): {}", w.log.years.last().map_or(0, |y| y.shared), v.iter().take(12).map(|x| format!("{} ({}, {:.0} h)", w.n.name(x.0), x.1 .0, x.1 .1)).collect::<Vec<_>>().join("; "));
    println!("  finery {:.2} a hearth, others' as they see it {:.2}", w.alive().map(|h| w.finery(h)).sum::<f32>() / w.alive().count().max(1) as f32, w.alive().map(|h| h.seen_fine).sum::<f32>() / w.alive().count().max(1) as f32);
    let v = watch::unnamed(w);
    println!("  sentences without a name that 5% of hearths live by: {}", if v.is_empty() { "none".into() } else { v.iter().take(12).map(|x| format!("{} ({} hearths)", x.0, x.1)).collect::<Vec<_>>().join("; ") });
}

/// Who is born and who dies: what holds the number of people down?
fn numbers(w: &world::world::World) {
    let (mut women, mut wed, mut nursing, mut carrying, mut ready, mut fat, mut fed, mut tired) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let (mut n, mut health, mut kids) = (0.0f32, 0.0f32, 0.0f32);
    let mut by = [[0.0f32; 3]; 4];
    for h in w.alive() {
        for &p in &h.who {
            let p = &w.people[p as usize];
            let age = (w.month - p.born) as f32 / 12.0;
            n += 1.0;
            health += p.health;
            kids += (age < 15.0) as i32 as f32;
            let g = if age < 5.0 { 0 } else if age < 15.0 { 1 } else if age < 45.0 { 2 } else { 3 };
            by[g][0] += 1.0;
            by[g][1] += p.health;
            by[g][2] += world::body::dying(age) * (if age < 15.0 { 4.5 } else { 3.5 } * (1.0 - p.health) - 0.45).exp();
            if p.woman && (15.5..46.0).contains(&age) {
                women += 1.0;
                if p.mate != u32::MAX && w.people[p.mate as usize].alive {
                    wed += 1.0;
                    if p.due >= 0 { carrying += 1.0 } else if w.month - p.gave_birth < 20 { nursing += 1.0 } else {
                        ready += 1.0;
                        fat += h.fat;
                        fed += h.fed;
                        tired += (h.spare < 0.05) as i32 as f32;
                    }
                }
            }
        }
    }
    println!("numbers: {n} people, {:.0}% under 15, health {:.2}; women of 15 to 45: {:.0} ({:.1} children each at last year's pace), {:.0}% with a man, of those {:.0}% carrying, {:.0}% nursing, the rest have fat {:.2}, fed {:.2}, worn out {:.0}%", 100.0 * kids / n, health / n, women, w.log.years.last().map_or(0.0, |y| y.born as f32 / women * 30.5), 100.0 * wed / women, 100.0 * carrying / wed, 100.0 * nursing / wed, fat / ready, fed / ready, 100.0 * tired / ready);
    let mut alone = [[0u32; 4]; 7];
    for h in w.alive() {
        for &i in &h.who {
            let p = &w.people[i as usize];
            let age = (w.month - p.born) as f32 / 12.0;
            if age >= 15.0 {
                let g = (((age - 15.0) / 5.0) as usize).min(6);
                let k = if p.woman { 0 } else { 2 };
                alone[g][k] += 1;
                alone[g][k + 1] += (p.mate == u32::MAX) as u32;
            }
        }
    }
    println!("  by age from 15, in steps of 5 years: women (alone), men (alone): {}", alone.iter().map(|x| format!("{} ({}) {} ({})", x[0], x[1], x[2], x[3])).collect::<Vec<_>>().join(" | "));
    let mut shared: std::collections::BTreeMap<u32, u32> = Default::default();
    for h in w.alive() {
        for p in h.who.iter().map(|&p| &w.people[p as usize]).filter(|p| p.woman && p.mate != u32::MAX) {
            *shared.entry(p.mate).or_default() += 1;
        }
    }
    let y = w.log.years.last().cloned().unwrap_or_default();
    println!("  men living with 1, 2, 3 or more women: {}, {}, {}; killed for 100,000 people last year: {:.0}", shared.values().filter(|x| **x == 1).count(), shared.values().filter(|x| **x == 2).count(), shared.values().filter(|x| **x > 2).count(), y.killed as f32 / n * 1e5);
    for (g, x) in by.iter().enumerate() {
        println!("  {:<9} {:>5} people, health {:.2}, dying {:.1} in 100 a year", ["under 5", "5 to 14", "15 to 44", "45 and up"][g], x[0], x[1] / x[0].max(1.0), 100.0 * x[2] / x[0].max(1.0));
    }
}

/// What hearths count on for a year, and what they brought home last year.
fn planned(w: &world::world::World) {
    use world::people::From;
    let mut plan = [[0.0f64; 4]; 48];
    let mut need = 0.0f64;
    let (mut short, mut n) = (0.0f64, 0.0f64);
    for h in w.alive() {
        let own = 66_000.0 * 12.0 * h.mouths as f64;
        need += own;
        let mut sum = 0.0;
        for &(f, kcal) in &h.plan.food {
            let (i, k) = match f { From::Others => continue, From::Part(i) => (i, 0), From::Beast(i) => (i, 1), From::Field(i) => (i, 2), From::Kept(i) => (i, 3) };
            plan[i as usize][k] += kcal as f64;
            sum += kcal as f64;
        }
        n += 1.0;
        short += (sum < 0.98 * own) as i32 as f64;
    }
    println!("food for a year, as a share of all need: counted on | brought home last year ({:.0}% of hearths count on less than they need)", 100.0 * short / n);
    let mut rows = vec![];
    for i in 0..48 {
        for k in 0..4 {
            let got = w.log.last_brought.get(i).map_or(0.0, |x| x[k]);
            if plan[i][k].max(got) > 0.005 * need {
                let name = match k {
                    0 => w.n.m.get(w.k.parts[i].stuff).name.clone(),
                    1 => format!("hunting {}", w.k.beasts[i].name),
                    2 => format!("sowing {}", w.k.plants[i].name),
                    _ => format!("keeping {}", w.k.beasts[i].name),
                };
                rows.push((plan[i][k] / need, got / need, name));
            }
        }
    }
    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    for r in &rows {
        println!("  {:<24} {:.3} | {:.3}", r.2, r.0, r.1);
    }
    println!("  {:<24} {:.3} | {:.3}", "all", rows.iter().map(|r| r.0).sum::<f64>(), rows.iter().map(|r| r.1).sum::<f64>());
}

/// Where the hours of a month go.
fn hours(w: &world::world::World) {
    let x = &w.log.hours;
    println!("hours a month by hearth, with this much food at home: wood and water, food, animals, fields, things, trying, free, all | share of hearths");
    let all: f64 = x.iter().map(|r| r[11]).sum();
    for (i, n) in ["under 1 month", "1 to 5 months", "5 and more"].iter().enumerate() {
        let r = &x[i];
        println!("  {n:<14} {} {:>5.0} | {:.2}", r[..7].iter().map(|v| format!("{:>5.0}", v / r[11].max(1.0))).collect::<Vec<_>>().join(" "), r[10] / r[11].max(1.0), r[11] / all);
    }
    println!("  food hours by hearth: making fresh food ready {:.0}, from the store {:.0}; gathering to eat {:.0}, reaping to eat {:.0}, hunting {:.0}; gathering for the store {:.0}, reaping for the store {:.0}", x[0][7] / all, x[0][8] / all, x[1][7] / all, x[1][8] / all, x[1][9] / all, x[2][7] / all, x[2][8] / all);
}

/// The lives of groups, from the record: do they decide, change what they are after, become part of larger ones, split, outlive those who began them?
fn lives() {
    use std::collections::{BTreeMap, BTreeSet};
    use world::log::Event;
    use world::pact::{Do, Rule};
    let w = world::world::World::load(&word("--load").expect("--load FILE")).unwrap();
    #[derive(Default)]
    struct Life { first: Vec<Rule>, changed: Vec<(i32, Vec<Rule>)>, of_groups: bool, forced: bool, end: Option<(i32, u32, u16)> }
    let mut all: BTreeMap<u32, Life> = Default::default();
    for (m, _, e) in &w.log.events {
        match e {
            Event::Agreed { group, groups, rules, forced, .. } => {
                all.insert(*group, Life { first: rules.clone(), of_groups: *groups > 0, forced: *forced, ..Default::default() });
            }
            Event::Changed { group, rules } => if let Some(x) = all.get_mut(group) { x.changed.push((*m, rules.clone())) },
            Event::Parted { group, most, years } => if let Some(x) = all.get_mut(group) { x.end = Some((*m, *most, *years)) },
            _ => {}
        }
    }
    let part = |n: usize| 100.0 * n as f32 / all.len().max(1) as f32;
    let what = |r: &[Rule]| -> BTreeSet<Do> { r.iter().map(|r| r.act).collect() };
    println!("year {}: {} groups have ever been agreed on, {} of them made of groups, {} under threat; {} live now", w.month / 12, all.len(), all.values().filter(|x| x.of_groups).count(), all.values().filter(|x| x.forced).count(), all.values().filter(|x| x.end.is_none()).count());
    println!("  {:.0}% changed their words at least once, {:.0}% five times or more", part(all.values().filter(|x| !x.changed.is_empty()).count()), part(all.values().filter(|x| x.changed.len() >= 5).count()));
    println!("  {:.0}% did something at the end that was not in their words at the start, {:.1}% nothing any more of what they began with", part(all.values().filter(|x| x.changed.last().map_or(false, |c| !what(&c.1).is_subset(&what(&x.first)))).count()), part(all.values().filter(|x| x.changed.last().map_or(false, |c| what(&c.1).is_disjoint(&what(&x.first)))).count()));
    let mut ages: Vec<u16> = all.values().filter_map(|x| x.end.map(|e| e.2)).collect();
    ages.sort_unstable();
    let at = |p: f32| ages.get((ages.len() as f32 * p) as usize).copied().unwrap_or(0);
    println!("  those that are no more lasted {} years (middle), one in ten longer than {}, the longest {}", at(0.5), at(0.9), ages.last().copied().unwrap_or(0));
    // Those who live now: who began before anyone in them was born?
    let live: Vec<_> = w.pacts.iter().filter(|p| p.alive && p.folk.len() >= 2).collect();
    let oldest = |p: &world::pact::Pact| p.folk.iter().flat_map(|&s| w.hearths[s as usize].who.iter()).map(|&i| w.people[i as usize].born).min().unwrap_or(i32::MAX);
    let outlived: Vec<_> = live.iter().filter(|p| oldest(p) > p.born).collect();
    println!("  of {} groups of two homes or more now, {} are part of a larger one; {} are older than anyone in them, the oldest {} years", live.len(), live.iter().filter(|p| !p.above.is_empty()).count(), outlived.len(), live.iter().map(|p| (w.month - p.born) / 12).max().unwrap_or(0));
    let mut long: Vec<_> = live.clone();
    long.sort_by_key(|p| p.born);
    let mut big = live.clone();
    big.sort_by_key(|p| std::cmp::Reverse(p.folk.len()));
    for (title, v) in [("the oldest", &long), ("the largest", &big)] {
        println!("  {title}:");
        for p in v.iter().take(arg("--show", 3.0) as usize) {
            let first = all.get(&p.id);
            println!("    group {}, {} years, {} homes ({} members, {} of them groups), part of {} larger ones", p.id, (w.month - p.born) / 12, p.folk.len(), p.who.len(), p.who.iter().filter(|m| m.group).count(), p.above.len());
            if let Some(x) = first {
                println!("      began with: {}", x.first.iter().map(|r| r.say()).collect::<Vec<_>>().join("; "));
                for c in x.changed.iter().take(4) {
                    println!("      year {}: {}", c.0 / 12, c.1.iter().map(|r| r.say()).collect::<Vec<_>>().join("; "));
                }
                if x.changed.len() > 4 {
                    println!("      ... {} changes in all", x.changed.len());
                }
            }
            println!("      now: {}", p.text());
            // What each home put into the common store and common work, over about the last year; and how each sentence is lived by.
            println!("      acts as one: {}, {:.0} hours a year for each home; each home put in {:.0} hours in a year; hours of common work waiting {:.0}; {:.0} kg of food in the common store", watch::acts(&w, p), p.did / p.folk.len().max(1) as f32, 0.48 * p.who.iter().map(|m| m.put).sum::<f32>() / p.folk.len().max(1) as f32, p.hours, p.food.iter().sum::<f32>());
            for (r, k) in p.rules.iter().zip(&p.kept) {
                println!("        kept {:>6.0} broken {:>6.0}  {}", k[0], k[1], r.say());
            }
        }
    }
}

/// Who lives by which words.
fn groups(w: &world::world::World, every: i32) {
    println!("year: groups agreed, joined, left, changed | hours as promised for each hearth, broken words, punished, hours built together");
    for c in w.log.years.iter().rev().step_by(every.max(1) as usize).take(12).collect::<Vec<_>>().into_iter().rev() {
        let n = c.hearths.max(1) as f32;
        println!("  {:>5}: {:>4} {:>4} {:>4} {:>4} | {:>6.1} {:>5} {:>4} {:>6.0}", c.year, c.founded, c.joined, c.left, c.changed, c.word_hours / n, c.word_broken, c.punished, c.built);
    }
    let n = w.alive().count() as f32;
    let live: Vec<_> = w.pacts.iter().filter(|p| p.alive).collect();
    let within = w.alive().filter(|h| !h.pacts.is_empty()).count() as f32;
    println!("{} groups, {:.0}% of hearths in one, {} made of groups, {} under threat", live.len(), 100.0 * within / n, live.iter().filter(|p| p.who.iter().any(|m| m.group)).count(), live.iter().filter(|p| p.forced).count());
    let mut by: std::collections::BTreeMap<world::pact::Rule, (u32, u32)> = Default::default();
    for p in &live {
        for r in &p.rules {
            let e = by.entry(*r).or_default();
            e.0 += 1;
            e.1 += p.folk.len() as u32;
        }
    }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1 .1));
    for (r, (a, b)) in v.iter().take(14) {
        println!("  {b:>5} hearths in {a:>4} groups: {}", r.say());
    }
    let mut big = live.clone();
    big.sort_by_key(|p| std::cmp::Reverse(p.folk.len()));
    for p in big.iter().take(3).chain(big.iter().filter(|p| p.forced).take(3)) {
        if p.forced {
            println!("  (under threat)");
        }
        println!("  group {} of {} hearths ({} members, {} of them groups), {} years old, from group {}: {}", p.id, p.folk.len(), p.who.len(), p.who.iter().filter(|m| m.group).count(), (w.month - p.born) / 12, p.from[0], p.text());
        println!("      kept: {}", p.kept.iter().map(|k| format!("{:.0}/{:.0}", k[0], k[1])).collect::<Vec<_>>().join(", "));
    }
}

/// What was given for what in the last year.
fn deals(w: &world::world::World) {
    use world::deal::Good;
    let say = |g: Good| match g {
        Good::Thing(d) => w.n.name(d),
        Good::Food(f) => w.n.m.get(w.foods[f as usize]).name.clone(),
        Good::Beast(b) => w.k.beasts[b as usize].name.clone(),
        Good::Work(t) => format!("work: {:?}", world::things::ALL_TASKS[t as usize]),
        Good::Hands => "helping hands".into(),
        Good::Word => "a word".into(),
    };
    let all: u32 = w.log.last_deals.values().map(|x| x.0).sum();
    let hours: f32 = w.log.last_deals.values().map(|x| x.1).sum();
    let hearths = w.alive().count() as f32;
    println!("{all} deals last year, {:.1} a hearth, {:.1} hours a hearth", all as f32 / hearths, hours / hearths);
    for side in 0..2 {
        let mut sum: std::collections::BTreeMap<Good, (u32, f32)> = Default::default();
        for ((a, b), x) in &w.log.last_deals {
            let e = sum.entry(if side == 0 { *a } else { *b }).or_default();
            e.0 += x.0;
            e.1 += x.1;
        }
        let mut v: Vec<_> = sum.into_iter().collect();
        v.sort_by(|a, b| b.1 .1.partial_cmp(&a.1 .1).unwrap());
        println!("  {}: {}", if side == 0 { "given" } else { "for" }, v.iter().take(10).map(|x| format!("{} ({}, {:.0} h)", say(x.0), x.1 .0, x.1 .1)).collect::<Vec<_>>().join("; "));
    }
    let mut p: std::collections::BTreeMap<u32, (u32, f32)> = Default::default();
    for h in w.alive() {
        for x in &h.passed {
            if x.often > 0.3 {
                let e = p.entry(x.d).or_default();
                e.0 += 1;
                e.1 += x.often;
            }
        }
    }
    let mut v: Vec<_> = p.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
    println!("  known to bring something: {}", v.iter().take(8).map(|x| format!("{} ({} hearths)", w.n.name(x.0), x.1 .0)).collect::<Vec<_>>().join("; "));
    // Who lives from what they make for others?
    let mut craft = vec![0u32; world::ideas::BROAD];
    for h in w.alive() {
        for (c, x) in h.craft.iter().enumerate() {
            if *x > 60.0 {
                craft[c] += 1;
            }
        }
    }
    println!("  hearths with 60 hours a month in one craft: {}", craft.iter().enumerate().filter(|x| *x.1 > 0).map(|(c, n)| format!("{} {n}", world::ideas::CRAFT_NAMES[c])).collect::<Vec<_>>().join(", "));
}

/// Test only: a tireless searcher looks for the best life at the most crowded place, and everyone in the world is taught what it found.
/// Whether they keep it shows whether such things pay in a world like theirs.
fn teach(w: &mut world::world::World, tries: u64) -> Vec<u32> {
    use trials::{plan::Site, stairs::Search};
    let home = (0..w.mouths_at.len()).max_by(|&a, &b| w.mouths_at[a].partial_cmp(&w.mouths_at[b]).unwrap()).unwrap();
    let people = arg("--people", 200.0) as f32;
    let site = Site::from_map(&w.n, &w.k, &w.land, &w.life, home, 2).for_people(people, arg("--per-km2", 3.0) as f32);
    let k = w.k.clone();
    let mut s = Search::new(&mut w.n, &k, &site, people, 1.0, 77);
    s.book.facts = !0;
    let (log, now) = s.run(&mut w.n, tries, false);
    let last = log.last().unwrap();
    println!("the searcher at square {home}: {:.1} hours a month at first, {:.1} at the end, {}", log[0].hours, last.hours, last.what.split(';').next().unwrap());
    // Everything that the best life is made with.
    let mut todo: Vec<u32> = now.tool.iter().copied().chain(now.goods.iter().map(|g| g.0)).chain(now.uses.iter().map(|u| u.0)).collect();
    let mut seen = std::collections::HashSet::new();
    let mut ways = vec![];
    while let Some(d) = todo.pop() {
        if d == u32::MAX || !seen.insert(d) {
            continue;
        }
        let Some(&i) = now.way.get(d as usize) else { continue };
        let Some(t) = s.book.ways.get(i as usize) else { continue };
        todo.extend([t.on, t.also, t.with, t.fuel]);
        ways.push((*t, d));
    }
    ways.reverse();
    let ids: Vec<u32> = ways.iter().map(|(t, d)| { let g = world::heads::general(&w.n, t); w.ideas.add(&w.n, g, *d, [u32::MAX; 2], 0, w.month, home as u16, world::ideas::Origin::Tried) }).collect();
    for &i in &ids {
        println!("   taught: {}", w.ideas.say(&w.n, i));
    }
    let everyone: Vec<u32> = w.alive().flat_map(|h| h.who.clone()).collect();
    for p in everyone {
        if w.month - w.people[p as usize].born > 144 {
            for &i in &ids {
                world::heads::learn_way(&mut w.people[p as usize], i);
            }
            w.people[p as usize].facts = !0;
        }
    }
    for h in &mut w.hearths {
        h.news = true;
        h.stale = true;
    }
    ids
}


/// One more year, watching who goes hungry, when, and what they had.
fn hunger(w: &mut world::world::World) {
    let mut by = [[0.0f32; 6]; 12];
    let mut groups = [[0.0f32; 12]; 2];
    let mut bins: std::collections::BTreeMap<(&str, String), [f32; 3]> = Default::default();
    for _ in 0..12 {
        let m = w.month.rem_euclid(12) as usize;
        w.step();
        for h in w.alive() {
            let kcal: f32 = (0..w.foods.len().min(h.ready.len())).map(|f| h.food[f] * h.ready[f].kcal).sum::<f32>() / (66_000.0 * h.mouths.max(0.5));
            let b = &mut by[m];
            b[0] += 1.0;
            b[1] += h.fed;
            b[2] += (h.fed < 0.9) as i32 as f32;
            b[3] += kcal;
            b[4] += h.lean[m];
            b[5] += h.fat;
            if m < 4 {
                let cut = |x: f32, at: &[f32]| { let i = at.iter().filter(|a| x >= **a).count(); if i == 0 { format!("under {}", at[0]) } else { format!("{} and more", at[i - 1]) } };
                let own = w.fields_at[h.sq as usize].iter().filter(|&&p| w.patches[p as usize].by == h.id && w.patches[p as usize].idle < 24).count() as f32;
                let hungry = (h.fed < 0.9) as i32 as f32;
                for (n, v) in [("years here", cut((w.month - h.since) as f32 / 12.0, &[1.0, 3.0, 10.0])), ("patches", cut(own, &[1.0, 4.0, 8.0, 16.0])), ("age of hearth", cut((w.month - h.born) as f32 / 12.0, &[2.0, 5.0, 15.0, 40.0])), ("robbed", cut(h.robbed, &[0.02, 0.1, 0.3])), ("animals", cut(h.herd.iter().map(|x| x.n).sum(), &[1.0, 5.0, 15.0])), ("mouths for a pair of hands", cut(h.mouths / h.hands.max(0.1), &[1.0, 1.5, 2.0, 3.0])), ("groups", cut(h.pacts.len() as f32, &[1.0, 2.0])), ("months of store", cut(kcal, &[0.1, 0.5, 1.0, 3.0]))] {
                    let e = bins.entry((n, v)).or_default();
                    e[0] += 1.0;
                    e[1] += hungry;
                    e[2] += h.way_of(world::habits::STORE);
                }
            }
            let g = &mut groups[if h.fed < 0.9 { 1 } else { 0 }];
            let grown = h.who.iter().filter(|&&p| w.month - w.people[p as usize].born > 180).count() as f32;
            for (i, v) in [1.0, h.mouths, h.hands, grown, h.spare, kcal, h.moves, w.mouths_at[h.sq as usize], (w.month - h.born) as f32 / 12.0, (w.month - h.since) as f32 / 12.0, h.herd.iter().map(|x| x.n).sum::<f32>(), h.gear.len() as f32].into_iter().enumerate() {
                g[i] += v;
            }
        }
    }
    println!("month: why they stopped laying by: nothing worth it, enough, no room, no time");
    for (m, s) in w.log.stop.iter().enumerate() {
        let all: f64 = s.iter().sum::<f64>().max(1.0);
        println!("  {m:>2}: {:.2} {:.2} {:.2} {:.2}", s[0] / all, s[1] / all, s[2] / all, s[3] / all);
    }
    println!("month: hearths, fed, share hungry, months of food in store, hours for 1,000 kcal, reserve in the body");
    for (m, b) in by.iter().enumerate() {
        println!("  {m:>2}: {:>5} {:.3} {:.3} {:.2} {:.2} {:.2}", b[0], b[1] / b[0], b[2] / b[0], b[3] / b[0], b[4] / b[0], b[5] / b[0]);
    }
    println!("              months  mouths hands grown spare store moves crowd  age  here animals things");
    for (n, g) in ["fed", "hungry"].iter().zip(&groups) {
        println!("  {n:<8} {:>9} {}", g[0], g[1..].iter().map(|x| format!("{:>6.2}", x / g[0].max(1.0))).collect::<String>());
    }
    println!("January to April: share of all hearth months, share of them hungry, food reckoned with beyond need");
    let all: f32 = bins.iter().filter(|x| x.0 .0 == "groups").map(|x| x.1[0]).sum();
    for ((n, v), e) in &bins {
        println!("  {n:<28}{v:<16}{:>5.2} {:>5.2} {:>5.2}", e[0] / all, e[1] / e[0], e[2] / e[0]);
    }
    let has = |f: world::facts::F| w.alive().filter(|h| world::facts::has(h.facts, f)).count();
    use world::facts::F;
    println!("know: seeds grow {}, dry keeps {}, seasons return {}, bare ground {}, fed animals stay {}, of {}", has(F::SeedsGrow), has(F::DryKeeps), has(F::SeasonsReturn), has(F::BareGrows), has(F::FedStay), w.alive().count());
    let mut food: std::collections::BTreeMap<String, f32> = Default::default();
    for h in w.alive() {
        for f in &h.plan.food {
            let n = match f.0 { world::people::From::Others => "others".to_string(), world::people::From::Part(i) => w.k.parts[i as usize].name.clone(), world::people::From::Beast(i) => format!("hunting {}", w.k.beasts[i as usize].name), world::people::From::Field(i) => format!("sowing {}", w.k.plants[i as usize].name), world::people::From::Kept(i) => format!("keeping {}", w.k.beasts[i as usize].name) };
            *food.entry(n).or_default() += f.1;
        }
    }
    let total: f32 = food.values().sum();
    let mut v: Vec<_> = food.into_iter().collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    let mut b: Vec<(String, f64)> = vec![];
    for (i, x) in w.log.last_brought.iter().enumerate() {
        for (j, &q) in x.iter().enumerate() {
            if q > 0.0 {
                b.push((match j { 0 => w.k.parts[i].name.clone(), 1 => format!("hunting {}", w.k.beasts[i].name), 2 => format!("sowing {}", w.k.plants[i].name), _ => format!("keeping {}", w.k.beasts[i].name) }, q));
            }
        }
    }
    b.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    println!("they brought home: {}", b.iter().take(14).map(|x| format!("{} {:.0}%", x.0, 100.0 * x.1 / total as f64)).collect::<Vec<_>>().join(", "));
    println!("they plan to eat: {}", v.iter().take(14).map(|x| format!("{} {:.0}%", x.0, 100.0 * x.1 / total)).collect::<Vec<_>>().join(", "));
}

/// Can they think of the next step? Real homes of a saved world have many ideas each, with short and with long thoughts.
fn reach() {
    let mut w = world::world::World::load(&word("--load").expect("--load FILE")).unwrap();
    let (homes, times) = (arg("--homes", 40.0) as usize, arg("--times", 1000.0) as u32);
    let all: Vec<u32> = w.alive().filter(|h| h.hands > 1.0).map(|h| h.slot).collect();
    let pick: Vec<u32> = (0..homes).map(|i| all[i * all.len() / homes]).collect();
    let pull = w.alive().filter(|h| world::plan::pulling(&w.k, h) >= 1.0).count();
    let knows = w.alive().filter(|h| world::facts::has(h.facts, world::facts::F::BeastsPull)).count();
    println!("{} homes, {times} ideas each; {pull} of {} homes have animals that can pull, {knows} know that animals can", pick.len(), all.len());
    for long in [false, true] {
        let t = std::time::Instant::now();
        let mut good = vec![];
        for &s in &pick {
            good.extend(w.ideas_at(s, times, long));
        }
        let n = pick.len() as f32 * times as f32 / 1000.0;
        println!("{} thoughts ({:.1} s): of 1,000 ideas {:.1} would be of use, {:.2} would save 5 hours a month, {:.2} 15 hours, {:.2} 30 hours", if long { "long" } else { "short" }, t.elapsed().as_secs_f32(), good.len() as f32 / n, good.iter().filter(|g| g.1 >= 5.0).count() as f32 / n, good.iter().filter(|g| g.1 >= 15.0).count() as f32 / n, good.iter().filter(|g| g.1 >= 30.0).count() as f32 / n);
        good.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let mut seen: Vec<Option<usize>> = vec![];
        for g in &good {
            if seen.iter().filter(|x| **x == g.0).count() < 2 && seen.len() < 12 {
                seen.push(g.0);
                println!("   {:>9} saves {:>5.1} h a month, takes {:>6.0} h: {}", g.0.map_or("-".into(), |t| format!("{:?}", world::things::ALL_TASKS[t])), g.1, g.2, g.3.chars().take(170).collect::<String>());
            }
        }
    }
}

/// Why do people not use the better tool that others around them have?
fn why() {
    use world::things::Task;
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    let homes: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive).collect();
    let beasts = homes.iter().filter(|&&i| world::plan::pulling(&w.k, &w.hearths[i as usize]) >= 1.0).count();
    println!("year {}, {} homes, {} with a beast that can pull", w.month / 12, homes.len(), beasts);
    for t in [Task::Haul, Task::Dig, Task::Grind, Task::Far, Task::Near, Task::Snare] {
        let mut by: std::collections::BTreeMap<&str, (usize, f32, f32, std::collections::HashMap<u32, usize>)> = Default::default();
        let mut hours = 0.0;
        for &i in &homes {
            let load = w.hearths[i as usize].load[t as usize];
            let (now, best, d, reason) = w.why_not(i, t as usize);
            let x = by.entry(reason).or_default();
            x.0 += 1;
            x.1 += load;
            x.2 += load * (1.0 - now / best);
            *x.3.entry(d).or_default() += 1;
            hours += load;
        }
        println!("{t:?}: {:.1} h a month for each home", hours / homes.len() as f32);
        // A few of them from near.
        let mut shown = 0;
        if t == Task::Haul {
            let mut long: Vec<_> = w.alive().filter_map(|h| h.doing.map(|x| (x.1, x.0, h.plan.wish.iter().find(|w| w.d == x.0).map(|w| (w.n, w.gain, w.cost)), h.hands))).collect();
            long.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("  {} homes work on something long; the longest:", long.len());
            for x in long.iter().take(arg("--look", 0.0) as usize) {
                println!("    {:.0} h so far, wants {:?} (how many, saves a month, costs), {:.1} hands: {}", x.0, x.2, x.3, w.n.name(x.1).chars().take(120).collect::<String>());
            }
        }
        for &i in homes.iter().skip(homes.len() / 7).step_by(5) {
            if shown >= arg("--look", 0.0) as usize || !matches!(t, Task::Haul | Task::Dig | Task::Grind | Task::Far) {
                break;
            }
            let (now, best, d, reason) = w.why_not(i, t as usize);
            if !reason.contains("does not plan it") && !reason.contains("wants one") || w.hearths[i as usize].load[t as usize] < 20.0 {
                continue;
            }
            shown += 1;
            let h = &w.hearths[i as usize];
            let m = h.plan.tool[t as usize];
            let cost = h.cost_of(m);
            let wish = h.plan.wish.iter().find(|x| x.d == m);
            println!("    home {i}: {reason}: {:.0} h at {now:.2}, theirs {best:.2} ({}); plans {} ({:.2}, {:.0} h, {:.0} h of use, {:.0} months), hope {:.1}, wish {:?} place {:?} of {}, doing {:?}, plan {} months old, moves {:.2}", h.load[t as usize], w.n.name(d).chars().take(60).collect::<String>(), if m == u32::MAX { "nothing".into() } else { w.n.name(m).chars().take(60).collect::<String>() }, if m == u32::MAX { 0.0 } else { w.n.t.get(m).speed[t as usize] }, cost, if m == u32::MAX { 0.0 } else { w.n.t.get(m).can.life }, if m == u32::MAX { 0.0 } else { w.n.t.months(m) }, h.plan.hope[t as usize], wish.map(|x| (x.gain, x.cost)), h.plan.wish.iter().position(|x| x.d == m), h.plan.wish.len(), h.doing.map(|x| x.1), w.month - h.plan.month, h.moves);
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by(|a, b| b.1.2.total_cmp(&a.1.2));
        for (r, (n, h, lost, things)) in v {
            let top = things.iter().max_by_key(|x| (*x.1, *x.0)).unwrap();
            println!("  {:>3.0}% of homes, {:>5.1} h each, {:>5.1} h too many: {r}{}", 100.0 * n as f32 / homes.len() as f32, h / n as f32, lost / n as f32, if *top.0 == u32::MAX { String::new() } else { format!(" | mostly {}", w.n.name(*top.0)) });
        }
    }
}

/// The best things anyone ever made for each kind of work: does anyone still know how, does anyone use them?
fn lost() {
    use world::facts::ALL_FACTS;
    use world::things::*;
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let w = world::world::World::load(&file).unwrap();
    let mut know = vec![0u32; w.ideas.list.len()];
    let mut uses: std::collections::HashMap<u32, u32> = Default::default();
    for h in w.alive() {
        for &i in &h.ways {
            know[i as usize] += 1;
        }
        for g in h.gear.iter().filter(|g| g.n >= 0.34) {
            *uses.entry(g.d).or_default() += 1;
        }
    }
    println!("year {}, {} homes", w.month / 12, w.alive().count());
    for (what, power) in [("by hand", Power::default()), ("with two oxen", Power { beasts: 2.0, ..Power::default() }), ("with a stream", Power { water: 150.0, ..Power::default() })] {
        for t in [Task::Haul, Task::Dig, Task::Grind, Task::Far, Task::Snare, Task::Near, Task::Weave, Task::Carve] {
            let mut v: Vec<(f32, usize)> = w.ideas.list.iter().enumerate().filter(|(_, x)| (x.made as usize) < w.n.t.list.len()).map(|(i, x)| (speeds(&w.n.t.get(x.made).can, ALL_FACTS, &power, true)[t as usize], i)).collect();
            v.sort_by(|a, b| b.0.total_cmp(&a.0));
            let used = w.alive().flat_map(|h| h.gear.iter()).filter(|g| g.n >= 0.34).map(|g| speeds(&w.n.t.get(g.d).can, ALL_FACTS, &power, true)[t as usize]).fold(0.0, f32::max);
            let typical = { let mut u: Vec<f32> = w.alive().map(|h| h.gear.iter().filter(|g| g.n >= 0.34).map(|g| speeds(&w.n.t.get(g.d).can, ALL_FACTS, &power, true)[t as usize]).fold(world::things::HANDS[t as usize], f32::max)).collect(); u.sort_by(f32::total_cmp); u[u.len() / 2] };
            println!("{t:?} {what}: the usual home {typical:.2}, the best in use {used:.2}, ever made:");
            let mut last = f32::MAX;
            let mut n = 0;
            for (s, i) in v {
                if s > last * 0.93 {
                    continue;
                }
                last = s;
                n += 1;
                if n > arg("--top", 4.0) as usize || s <= typical * 1.1 {
                    break;
                }
                let x = &w.ideas.list[i];
                println!("   {s:>8.2}  found in year {:>4}, at most {:>4} homes ever, last seen in {:>4}, {:>4} know the last step now, {:>4} have it | {}", x.month / 12, x.peak, x.last, know[i], uses.get(&x.made).copied().unwrap_or(0), w.n.name(x.made).chars().take(150).collect::<String>());
            }
        }
    }
}

/// Storey by storey: how many different things of that height people have, how many homes have the most common one,
/// and what the most useful ones would save other homes.
fn deep() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    let (_, _, depth) = watch::chain(&mut w);
    let homes: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive).collect();
    // design: homes that have it, homes that know how to make it now, least hours to make one
    let mut m: std::collections::BTreeMap<u32, (u32, u32, f32)> = Default::default();
    for &i in &homes {
        let h = &w.hearths[i as usize];
        for g in h.gear.iter().filter(|g| g.n >= 0.34) {
            m.entry(g.d).or_insert((0, 0, 1e9)).0 += 1;
        }
        for x in h.plan.cost.iter().filter(|x| x.hours < 5000.0 && x.idea != world::plan::BOUGHT) {
            let e = m.entry(x.d).or_insert((0, 0, 1e9));
            e.1 += 1;
            e.2 = e.2.min(x.hours);
        }
    }
    // Things in some home that the count finds no way to from bare hands.
    let none: Vec<(u32, u32)> = m.iter().filter(|x| x.1 .0 > 0 && x.1 .1 > 0 && depth.get(*x.0 as usize).map_or(true, |d| *d > 900)).map(|x| (x.1 .0, *x.0)).collect();
    println!("no way from bare hands found for {} things that homes have and can make; the most common:", none.len());
    let mut v = none.clone();
    v.sort_by(|a, b| b.cmp(a));
    for x in v.iter().take(6) {
        println!("        {:>4} homes | {}", x.0, w.n.name(x.1).chars().take(130).collect::<String>());
    }
    let ask: Vec<u32> = homes.iter().step_by((homes.len() / 30).max(1)).copied().collect();
    println!("year {}, {} homes; counted as in use from {} homes", w.month / 12, homes.len(), (homes.len() / 100).max(3));
    for s in 1..40u16 {
        let v: Vec<(u32, (u32, u32, f32))> = m.iter().filter(|x| depth.get(*x.0 as usize) == Some(&s)).map(|x| (*x.0, *x.1)).collect();
        if v.is_empty() {
            continue;
        }
        let had = v.iter().filter(|x| x.1 .0 > 0).count();
        let most = v.iter().max_by_key(|x| (x.1 .0, x.0)).unwrap();
        println!("storey {s:>2}: {:>5} things, {had:>5} of them in some home; most common: {:>5} homes have it, {:>5} can make it | {}", v.len(), most.1 .0, most.1 .1, w.n.name(most.0).chars().take(110).collect::<String>());
        if s < arg("--from-storey", 6.0) as u16 {
            continue;
        }
        let mut worth: Vec<(f32, f32, u32, (u32, u32, f32))> = v.iter().filter(|x| x.1 .2 < 1e8).map(|x| {
            let all: Vec<f32> = ask.iter().map(|&i| w.worth_to(i, x.0, x.1 .2 * 1.2).max(0.0)).collect();
            (all.iter().sum::<f32>() / ask.len() as f32, all.iter().filter(|x| **x > 1.0).count() as f32 / ask.len() as f32, x.0, x.1)
        }).collect();
        worth.sort_by(|a, b| b.0.total_cmp(&a.0));
        for x in worth.iter().take(arg("--top", 2.0) as usize) {
            let f = w.ideas.list.iter().filter(|y| y.made == x.2).min_by_key(|y| y.month);
            print!("     year {:>4} peak {:>4}", f.map_or(-1, |y| y.month / 12), f.map_or(0, |y| y.peak));
            println!("  saves {:>5.1} h a month on average ({:>3.0}% of homes would gain), {:>4} have it, {:>4} can make it, {:>5.0} h of work | {}", x.0, 100.0 * x.1, x.3 .0, x.3 .1, x.3 .2, w.n.name(x.2).chars().take(120).collect::<String>());
        }
    }
}

/// Where does the spreading of useful things get stuck? Takes those that would save most, and looks at the places where someone has one:
/// how many homes there have it or something as good, how many know a part of how it is made, how many would gain.
fn spread() {
    use std::collections::{BTreeMap, HashSet};
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    let homes: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive).collect();
    let mut have: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &i in &homes {
        for g in w.hearths[i as usize].gear.iter().filter(|g| g.n >= 0.34) {
            have.entry(g.d).or_default().push(i);
        }
    }
    let ask: Vec<u32> = homes.iter().step_by((homes.len() / 30).max(1)).copied().collect();
    let mut v: Vec<(f32, u32, f32)> = vec![];
    for (&d, who) in have.iter().filter(|x| x.1.len() >= arg("--least", 5.0) as usize && x.1.len() * 10 < homes.len()) {
        let Some((cost, _)) = makes(&w, &homes, d) else { continue };
        let _ = who;
        if cost < 1000.0 {
            v.push((ask.iter().map(|&i| w.worth_to(i, d, cost * 1.2).max(0.0)).sum::<f32>() / ask.len() as f32, d, cost));
        }
    }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("year {}, {} homes", w.month / 12, homes.len());
    for (save, d, cost) in v.into_iter().take(arg("--top", 8.0) as usize) {
        let who = have[&d].clone();
        let places: HashSet<u16> = who.iter().map(|&i| w.hearths[i as usize].sq).collect();
        let maker = makes(&w, &homes, d).unwrap().1;
        let mut steps: HashSet<u32> = HashSet::new();
        let mut todo = vec![d];
        let mut seen = HashSet::new();
        while let Some(x) = todo.pop() {
            if !seen.insert(x) {
                continue;
            }
            if let Some(m) = w.hearths[maker as usize].plan.cost.iter().find(|m| m.d == x) {
                if (m.idea as usize) < w.ideas.list.len() {
                    steps.insert(m.idea);
                    let y = w.ideas.get(m.idea).way;
                    todo.extend([y.on, y.also, y.with, y.fuel]);
                }
            }
        }
        let (mut near, mut gain, mut hours, mut all, mut part) = (0, 0, 0.0, 0, 0);
        let mut lack = vec![0; steps.len() + 1];
        for &i in &homes {
            if !places.contains(&w.hearths[i as usize].sq) || who.contains(&i) {
                continue;
            }
            near += 1;
            let g = w.worth_to(i, d, cost * 1.2);
            let k = steps.iter().filter(|x| w.hearths[i as usize].ways.binary_search(x).is_ok()).count();
            if g > 1.0 {
                gain += 1;
                hours += g;
                all += (k == steps.len()) as u32;
                part += (k > 0 && k < steps.len()) as u32;
                lack[steps.len() - k] += 1;
            }
        }
        let mut why: BTreeMap<String, u32> = BTreeMap::new();
        for &i in &homes {
            if places.contains(&w.hearths[i as usize].sq) && !who.contains(&i) && w.worth_to(i, d, cost * 1.2) > 5.0 {
                let mut b = blocked(&mut w, i, d, 0);
                if b == "could make it" {
                    let c = w.hearths[i as usize].cost_of(d);
                    let g = w.worth_to(i, d, c);
                    b = format!("could make it for {}, {}", if c < 1.5 * cost { "as little" } else if c < 5.0 * cost { "up to 5 times as much" } else { "far more" }, if g <= 0.5 { "and that does not pay" } else if w.hearths[i as usize].plan.wish.iter().any(|x| x.d == d) { "and wants to" } else { "it would pay, but it is not on their list" });
                }
                *why.entry(b).or_default() += 1;
            }
        }
        let mut why: Vec<(u32, String)> = why.into_iter().map(|x| (x.1, x.0)).collect();
        why.sort_by(|a, b| b.cmp(a));
        for x in why.iter().take(arg("--why", 6.0) as usize) {
            println!("        {:>4} {}", x.0, x.1);
        }
        let year = w.ideas.list.iter().filter(|y| y.made == d).map(|y| y.month / 12).min().unwrap_or(-1);
        println!("since year {year}, saves {save:.0} h a month, costs {cost:.0} h, {} steps: {} homes in {} places have it. {near} others live there, {gain} of them would gain {:.0} h; of these {all} know every step, {part} some; steps missing 0,1,2..: {lack:?} | {}", steps.len(), who.len(), places.len(), hours / gain.max(1) as f32, w.n.name(d).chars().take(70).collect::<String>());
    }
}

/// Why can this home not make this thing? Goes down the steps to the first one that fails.
fn blocked(w: &mut world::world::World, i: u32, d: u32, deep: usize) -> String {
    use world::things::NONE;
    let h = &w.hearths[i as usize];
    if h.has(d) >= 0.34 {
        return "has it".into();
    }
    if let Some(m) = h.plan.cost.iter().find(|m| m.d == d && m.hours < 5000.0) {
        return if m.idea == world::plan::BOUGHT { "could buy it".into() } else { "could make it".into() };
    }
    if h.plan.raw.iter().any(|r| r.0 == d && r.1 < 5000.0) {
        return "lies about".into();
    }
    let name = w.n.name(d).chars().take(90).collect::<String>();
    let ways: Vec<u32> = h.ways.iter().copied().filter(|&x| w.ideas.get(x).made == d).collect();
    if ways.is_empty() || deep > 12 {
        return if w.n.t.is_bulk(d) { format!("no such stuff here: {name}") } else { format!("does not know how: {name}") };
    }
    let tools = h.plan.tool;
    let mut why = String::new();
    for x in ways {
        let idea = *w.ideas.get(x);
        let mut t = idea.way;
        let mut all = true;
        for part in [t.on, t.also, if idea.work == 255 { t.with } else { NONE }] {
            if part != NONE && part != world::ideas::ANY {
                let b = blocked(w, i, part, deep + 1);
                if !["has it", "could make it", "could buy it", "lies about"].contains(&b.as_str()) {
                    why = b;
                    all = false;
                    break;
                }
            }
        }
        if all {
            if idea.work != 255 && t.with == NONE {
                t.with = tools[idea.work as usize];
            }
            why = match w.n.look(&t) {
                Ok(o) => {
                    let o = w.n.outcome(o).clone();
                    let h = &w.hearths[i as usize];
                    format!("nothing in the way?: {name} {:?} on {} with {}: hours {:.1} uses {:?} makes {:?} wears {:?}; home's idea {x}", t.act, w.n.name(t.on), if t.with == NONE { "bare hands".into() } else { w.n.name(t.with) }, o.hours, o.uses.iter().map(|u| (w.n.name(u.0), u.1, h.plan.cost.iter().find(|m| m.d == u.0).map(|m| m.hours), h.plan.raw.iter().find(|m| m.0 == u.0).map(|m| m.1), h.has(u.0))).collect::<Vec<_>>(), o.made.iter().map(|u| (w.n.name(u.0), u.1, u.0 == d)).collect::<Vec<_>>(), o.wears.iter().map(|u| (w.n.name(u.0), u.1, h.plan.cost.iter().find(|m| m.d == u.0).map(|m| m.hours), h.has(u.0))).collect::<Vec<_>>())
                }
                Err(e) => format!("{e:?} with {}: {name}", if t.with == NONE { "bare hands".into() } else { w.n.name(t.with) }),
            };
            break;
        }
    }
    why
}

/// Who makes this themselves with the least work: hours and home.
fn makes(w: &world::world::World, homes: &[u32], d: u32) -> Option<(f32, u32)> {
    homes.iter().filter_map(|&i| w.hearths[i as usize].plan.cost.iter().find(|m| m.d == d && m.idea != world::plan::BOUGHT && m.hours < 5000.0).map(|m| (m.hours, i))).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// What keeps people few? Births and deaths for each 1,000 people a year, by cause, and how full the land is.
fn balance() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let w = world::world::World::load(&file).unwrap();
    let step = arg("--step", 50.0) as usize;
    println!("for each 1,000 people a year    born | died:  sickness that goes round  foul water  hunger  killed  the rest | food each year: wild, sown, kept, stored | hours free");
    for y in w.log.years.chunks(step) {
        let n = y.iter().map(|x| x.people as f64).sum::<f64>() / 1000.0;
        if n < 1.0 {
            continue;
        }
        let f = |g: &dyn Fn(&world::log::Year) -> f64| y.iter().map(|x| g(x)).sum::<f64>();
        let (ill, dirt, hunger, killed, died) = (f(&|x| x.died_ill as f64) / n, f(&|x| x.died_dirt as f64) / n, f(&|x| x.starved as f64) / n, f(&|x| x.killed as f64) / n, f(&|x| x.died as f64) / n);
        let k = y.len() as f64;
        println!("years {:>4} to {:>4}: {:>6.0} people  {:>5.1} | {died:>5.1}: {ill:>5.1} {dirt:>5.1} {hunger:>5.1} {killed:>5.1} {:>5.1} | sown {:>3.0}% kept {:>3.0}% stored {:>3.0}% | {:.2}", y[0].year, y[y.len() - 1].year, n * 1000.0 / k, f(&|x| x.born as f64) / n, died - ill - dirt - hunger - killed,
            100.0 * f(&|x| x.sown as f64) / k, 100.0 * f(&|x| x.kept as f64) / k, 100.0 * f(&|x| x.stored as f64) / k, f(&|x| x.spare as f64) / k);
    }
    let lived: Vec<usize> = (0..w.mouths_at.len()).filter(|&i| w.mouths_at[i] > 0.5).collect();
    let land = w.land.sq.iter().filter(|s| s.land).count();
    println!("people live on {} of {} squares of land ({:.0} km2 each); {:.1} people for each km2 of land, {:.1} where they live", lived.len(), land, 25.0, w.count() as f32 / land as f32 / 25.0, w.count() as f32 / lived.len().max(1) as f32 / 25.0);
    // Who is badly fed, and how many women could have a child but cannot now?
    let hs: Vec<_> = w.alive().collect();
    let m = hs.len() as f32;
    println!("homes that eat less than they need: {:.0}% (below three quarters: {:.0}%); fat reserve {:.2} on average; homes with no hour to spare: {:.0}%",
        100.0 * hs.iter().filter(|h| h.fed < 0.95).count() as f32 / m, 100.0 * hs.iter().filter(|h| h.fed < 0.75).count() as f32 / m, hs.iter().map(|h| h.fat).sum::<f32>() / m, 100.0 * hs.iter().filter(|h| h.spare < 0.05).count() as f32 / m);
    let ages: Vec<f32> = hs.iter().flat_map(|h| h.who.iter()).map(|&p| (w.month - w.people[p as usize].born) as f32 / 12.0).collect();
    let health = hs.iter().flat_map(|h| h.who.iter()).map(|&p| w.people[p as usize].health).sum::<f32>() / ages.len() as f32;
    println!("under 15: {:.0}%, over 50: {:.0}%; health {health:.2}", 100.0 * ages.iter().filter(|a| **a < 15.0).count() as f32 / ages.len() as f32, 100.0 * ages.iter().filter(|a| **a > 50.0).count() as f32 / ages.len() as f32);
}

/// What homes spend their days on, what they still go without, and what they mean to make.
fn days() {
    use world::things::{ALL_TASKS, TASKS};
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    w.log.hours = Default::default();
    w.log.wishes = Default::default();
    for _ in 0..12 {
        w.step();
    }
    let sum = |i: usize| w.log.hours.iter().map(|c| c[i]).sum::<f64>();
    let all = sum(10);
    println!("year {}: {} people in {} homes, {:.0} hours a month for each home", w.month / 12, w.count(), w.alive().count(), all / sum(11));
    for (i, name) in ["water, wood, carrying", "food", "animals", "fields", "making things", "thinking, trying, writing", "free"].iter().enumerate() {
        println!("  {name:<28}{:>5.1}%", 100.0 * sum(i) / all);
    }
    println!("wishes for each home each month (how many, hours they take): {}", ["there already", "not worth it", "parts not to be had", "too long for this month", "made"].iter().enumerate().map(|(i, n)| format!("{n} {:.2} ({:.0} h)", w.log.wishes[i][0] / sum(11), w.log.wishes[i][1] / sum(11))).collect::<Vec<_>>().join(", "));
    println!("talks for each home each month: {}", ["nobody offered it", "who offered is gone", "cannot be moved", "they have it no more", "they have no time", "they lack the stuff", "nothing to give for it", "too far", "agreed"].iter().enumerate().map(|(i, n)| format!("{n} {:.2}", w.log.talks[i] / sum(11))).collect::<Vec<_>>().join(", "));
    let hs: Vec<_> = w.alive().collect();
    let m = hs.len() as f32;
    let mean = |f: &dyn Fn(&world::people::Hearth) -> f32| hs.iter().map(|h| f(h)).sum::<f32>() / m;
    println!("hours a month for each kind of work: {}", (0..TASKS).map(|t| (mean(&|h| h.load[t]), t)).filter(|x| x.0 > 0.1).map(|x| format!("{:?} {:.1}", ALL_TASKS[x.1], x.0)).collect::<Vec<_>>().join(", "));
    println!("what a better tool would save:       {}", (0..TASKS).map(|t| (mean(&|h| h.plan.hope[t]), t)).filter(|x| x.0 > 0.15).map(|x| format!("{:?} {:.1}", ALL_TASKS[x.1], x.0)).collect::<Vec<_>>().join(", "));
    for g in 0..world::plan::WANTS {
        let full = |h: &world::people::Hearth| w.places[h.sq as usize].as_ref().map_or(0.0, |p| {
            let have: f32 = h.gear.iter().map(|i| world::plan::good_for(&w.n.t.get(i.d).can, g, world::facts::ALL_FACTS) * i.n.min(1e6)).sum();
            have / world::plan::wants(h, p)[g].0
        });
        let mut x: Vec<f32> = hs.iter().map(|h| full(h)).collect();
        x.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!("  {:<12} trouble or cost of it now {:>6.1} hours a month; they have {:.2} {:.2} {:.2} of what they have use for (a tenth, half, nine tenths of homes have less)", world::plan::WANT_NAMES[g], mean(&|h| h.plan.want[g]), x[x.len() / 10], x[x.len() / 2], x[x.len() * 9 / 10]);
    }
    for h in hs.iter().step_by(hs.len() / arg("--homes", 3.0) as usize + 1) {
        println!("one home: {:.1} mouths, {:.0} hours free last month", h.mouths, h.free);
        for x in &h.plan.wish {
            println!("    has {:>6.1} of {:>6.1}, gain {:>6.1} hours a month, cost {:>6.1} hours: {}", h.has(x.d), x.n, x.gain, x.cost, w.n.name(x.d).chars().take(130).collect::<String>());
        }
    }
    // How full are heads, and with what?
    let mut fill = [0usize; 6];
    let (mut ways, mut strong, mut grown, mut home) = (0, 0, 0, 0);
    for h in w.alive() {
        home += h.ways.len();
        for &p in &h.who {
            let p = &w.people[p as usize];
            if (w.month - p.born) / 12 >= 18 {
                grown += 1;
                ways += p.ways.len();
                strong += p.ways.iter().filter(|x| x.1 == 255).count();
                fill[(p.ways.len() * 5 / world::people::HEAD).min(5)] += 1;
            }
        }
    }
    println!("a grown head holds {:.0} ways on average, {:.0} of them in use (room for {}); fullness by fifths, last one full: {:?} of {grown}; a home knows {:.0}", ways as f32 / grown as f32, strong as f32 / grown as f32, world::people::HEAD, fill, home as f32 / w.alive().count() as f32);
    println!("finery {:.2} on average, seen around them {:.2}; wishes for each home {:.1}, gain {:.1} hours a month, cost {:.0} hours, already there {:.0}%", hs.iter().map(|h| w.finery(h)).sum::<f32>() / m, mean(&|h| h.seen_fine), mean(&|h| h.plan.wish.len() as f32),
        mean(&|h| h.plan.wish.iter().map(|x| x.gain).sum::<f32>()), mean(&|h| h.plan.wish.iter().map(|x| x.cost).sum::<f32>()), 100.0 * mean(&|h| h.plan.wish.iter().filter(|x| h.has(x.d) >= x.n * 0.9).count() as f32 / h.plan.wish.len().max(1) as f32));
    let mut n: std::collections::HashMap<u32, (u32, f32, f32)> = Default::default();
    for h in &hs {
        for x in &h.plan.wish {
            if h.has(x.d) < x.n * 0.9 {
                let e = n.entry(x.d).or_default();
                *e = (e.0 + 1, e.1 + x.gain, e.2 + x.cost);
            }
        }
    }
    let mut n: Vec<_> = n.into_iter().collect();
    n.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.0.cmp(&b.0)));
    println!("most wished for and not there yet:");
    for (d, (k, gain, cost)) in n.into_iter().take(12) {
        println!("  {k:>5} homes, gain {:>5.1} hours a month, cost {:>5.0} hours: {}", gain / k as f32, cost / k as f32, w.n.name(d).chars().take(150).collect::<String>());
    }
}

/// What a year teaches each home about sowing and storing.
fn lessons() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    let mut all: Vec<[f32; 7]> = vec![];
    for _ in 0..12 {
        w.step();
        for h in w.alive().filter(|h| h.seen.months >= 10.5 && h.seen.months < 11.5) {
            let s = h.seen;
            all.push([if s.ripe > 20.0 { s.cut / s.ripe } else { -1.0 }, s.short, s.empty, s.least, s.most, h.way_of(world::habits::SOW), h.way_of(world::habits::STORE)]);
        }
    }
    let q = |v: &mut Vec<f32>| { v.sort_by(f32::total_cmp); let n = v.len().max(1); [0.1, 0.25, 0.5, 0.75, 0.9].map(|p| v.get((p * n as f32) as usize).copied().unwrap_or(-1.0)) };
    println!("{} homes looked at their year; {:.0}% had a crop. A tenth below, a quarter below, middle, a quarter above, a tenth above:", all.len(), 100.0 * all.iter().filter(|x| x[0] >= 0.0).count() as f32 / all.len().max(1) as f32);
    let f = w.log.flow;
    println!("for each kcal eaten: gathered {:.2}, hunted {:.2}, reaped {:.2}, out of the store {:.2}; rotted {:.2}, put aside for seed {:.2}; given to others who asked {:.2}, given as pay {:.2}", f[4] / f[0], f[5] / f[0], f[6] / f[0], f[7] / f[0], f[1] / f[0], f[2] / f[0], f[3] / f[0], f[8] / f[0]);
    for (i, n) in ["share of the crop brought in", "months short", "months with an empty store", "least months of food in store", "most months of food in store", "habit of sowing", "habit of storing"].iter().enumerate() {
        let mut v: Vec<f32> = all.iter().map(|x| x[i]).filter(|x| *x >= 0.0).collect();
        println!("  {n:<32} {}", q(&mut v).map(|x| format!("{x:>6.2}")).join(" "));
    }
}

/// What do people give for what they get, and does anyone take a thing only to pass it on?
fn pays() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let w = world::world::World::load(&file).unwrap();
    let mut by: std::collections::BTreeMap<String, u32> = Default::default();
    for (k, n) in &w.log.last_deals {
        let kind = |g: &world::deal::Good| format!("{g:?}").split('(').next().unwrap().to_string();
        *by.entry(format!("{} for {}", kind(&k.1), kind(&k.0))).or_default() += n.0;
    }
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    println!("deals last year: {}", v.iter().take(14).map(|x| format!("{} {}", x.0, x.1)).collect::<Vec<_>>().join(", "));
    let mut p: Vec<(u32, [u32; 3])> = w.log.last_pays.iter().map(|x| (*x.0, *x.1)).collect();
    let all: u32 = p.iter().map(|x| x.1[0]).sum();
    println!("things given in return: {} kinds, {all} times; {} times to someone who had no use for it", p.len(), p.iter().map(|x| x.1[2]).sum::<u32>());
    for (i, name) in [(0, "given most often"), (2, "taken most often without any use for it")] {
        p.sort_by_key(|x| std::cmp::Reverse((x.1[i], x.0)));
        println!("{name}:");
        for x in p.iter().take(6) {
            let kinds = w.log.last_deals.keys().filter(|k| k.1 == world::deal::Good::Thing(x.0)).count();
            println!("   {:>5} times for {kinds:>3} kinds of things, {:>3.0}% had it from others, {:>3.0}% had no use for it, {:>6.1} kg | {}", x.1[0], 100.0 * x.1[1] as f32 / x.1[0].max(1) as f32, 100.0 * x.1[2] as f32 / x.1[0].max(1) as f32, w.n.t.get(x.0).can.kg, w.n.name(x.0).chars().take(100).collect::<String>());
        }
    }
}

/// Who goes hungry? One year, homes that had too little for three months or more beside homes that never had.
fn hungry() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    use std::collections::BTreeMap;
    let names = ["age of the home (years)", "years in this place", "mouths", "grown people for each mouth", "patches sown last spring", "share of the crop brought in", "crop that stood ripe, months of food", "months of food in store at the start", "most in store during the year", "kept animals", "robbed or lost to others (hours a year)", "food given away (months)", "food got from others (months)", "hours free at the start", "hours a month for one kg of its best food", "people in the same square", "rain compared with other years", "speed of digging", "speed of cutting stalks", "habit of sowing", "habit of storing", "knows that seeds grow"];
    let look = |w: &world::world::World, h: &world::people::Hearth| -> Vec<f32> {
        let grown = h.who.iter().filter(|&&i| (180..720).contains(&(w.month - w.people[i as usize].born))).count() as f32;
        vec![
            (w.month - h.born) as f32 / 12.0, (w.month - h.since) as f32 / 12.0, h.mouths, grown / h.mouths.max(0.1),
            w.patches.iter().filter(|p| p.by == h.id && p.sown > 0.0).count() as f32, -1.0, 0.0, h.months_of_food(), 0.0,
            h.herd.iter().map(|x| x.n).sum(), h.hurt, h.sold_food / (66_000.0 * h.mouths.max(0.5)), h.got_food / (66_000.0 * h.mouths.max(0.5)),
            h.spare, h.lean.iter().sum::<f32>() / 12.0, w.mouths_at[h.sq as usize], w.wet[h.sq as usize],
            h.speed[world::things::Task::Dig as usize], h.speed[world::things::Task::CutSoft as usize], h.way_of(world::habits::SOW), h.way_of(world::habits::STORE),
            world::facts::has(h.facts, world::facts::F::SeedsGrow) as i32 as f32,
        ]
    };
    let mut start: BTreeMap<u32, (Vec<f32>, f32, f32, f32)> = w.alive().map(|h| (h.id, (look(&w, h), 0.0, 0.0, 0.0))).collect();
    let mut by_month = [0u32; 12];
    for _ in 0..12 {
        let before: BTreeMap<u32, f32> = w.alive().map(|h| (h.id, h.seen.ripe)).collect();
        w.step();
        let m = w.month.rem_euclid(12) as usize;
        for h in w.alive() {
            let Some(x) = start.get_mut(&h.id) else { continue };
            if h.fed < 0.9 {
                x.1 += 1.0;
                by_month[m] += 1;
            }
            x.0[8] = x.0[8].max(h.months_of_food());
            let more = h.seen.ripe - before.get(&h.id).copied().unwrap_or(0.0);
            if h.seen.ripe > 1.0 {
                x.2 = x.2.max(h.seen.ripe);
                x.3 = x.3.max(h.seen.cut);
            }
            let _ = more;
        }
    }
    let mut groups: [Vec<Vec<f32>>; 2] = [vec![], vec![]];
    for (_, (mut v, short, ripe, cut)) in start {
        if ripe > 20.0 {
            v[5] = cut / ripe;
        }
        v[6] = ripe * 3300.0 / (66_000.0 * v[2].max(0.5));
        if short >= 3.0 {
            groups[1].push(v);
        } else if short == 0.0 {
            groups[0].push(v);
        }
    }
    println!("year {}: {} homes never short, {} homes short for three months or more; hungry homes by month: {by_month:?}", w.month / 12, groups[0].len(), groups[1].len());
    println!("{:<44} {:>24}   {:>24}", "", "never short", "short 3 months or more");
    for (i, n) in names.iter().enumerate() {
        let q = |g: &Vec<Vec<f32>>| {
            let mut v: Vec<f32> = g.iter().map(|x| x[i]).filter(|x| *x >= 0.0).collect();
            v.sort_by(f32::total_cmp);
            let at = |p: f32| v.get((p * v.len() as f32) as usize).copied().unwrap_or(-1.0);
            format!("{:>7.2} {:>7.2} {:>7.2}", at(0.25), at(0.5), at(0.75))
        };
        println!("{n:<44} {:>24}   {:>24}", q(&groups[0]), q(&groups[1]));
    }
}

/// Follow homes that have nothing and have just come to a new place.
fn wander() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    let poor: Vec<(u32, u32)> = w.hearths.iter().enumerate().filter(|(_, h)| h.alive && h.fed < 0.9 && w.month - h.since <= 2 && h.months_of_food() < 0.2).map(|(i, h)| (i as u32, h.id)).collect();
    println!("{} of {} homes are hungry, new and without a store", poor.len(), w.alive().count());
    let step = (poor.len() / 4).max(1);
    let few: Vec<(u32, u32)> = poor.iter().step_by(step).take(4).copied().collect();
    let mut lines: Vec<Vec<String>> = vec![vec![]; few.len()];
    let mut fate = [0u32; 4];
    let mut moved = 0u32;
    let mut at: Vec<u16> = poor.iter().map(|p| w.hearths[p.0 as usize].sq).collect();
    for _ in 0..24 {
        w.step();
        for (j, p) in poor.iter().enumerate() {
            let h = &w.hearths[p.0 as usize];
            if h.alive && h.id == p.1 && h.sq != at[j] {
                moved += 1;
                at[j] = h.sq;
            }
        }
        for (j, p) in few.iter().enumerate() {
            let h = &w.hearths[p.0 as usize];
            if !h.alive || h.id != p.1 {
                lines[j].push(format!("{:>2}: gone", w.month.rem_euclid(12)));
                continue;
            }
            let food: Vec<_> = h.offers.iter().filter(|o| matches!(o.what, world::deal::Good::Food(_))).collect();
            let all: f32 = h.plan.food.iter().map(|f| f.1).sum::<f32>().max(1.0);
            let part = |f: &dyn Fn(&world::people::From) -> bool| 100.0 * h.plan.food.iter().filter(|x| f(&x.0)).map(|x| x.1).sum::<f32>() / all;
            use world::people::From;
            let wild = format!("{:.0}% wild {:.0}% sown {:.0}% kept {:.0}% others", part(&|x| matches!(x, From::Part(_) | From::Beast(_))), part(&|x| matches!(x, From::Field(_))), part(&|x| matches!(x, From::Kept(_))), part(&|x| matches!(x, From::Others)));
            let mine = w.patches.iter().filter(|p| p.by == h.id && p.sown > 0.0).count();
            let wild = format!("{wild} | {mine} patches sown | moves {:.2} | well fed for {:.0}", h.moves, h.belly);
            lines[j].push(format!("{:>2}: sq {:>3} with {:>4.0} people | ate {:.2} fat {:.2} store {:.1} seed {:.0} | free {:.2} dear {:.1} | food others offered: {} | herd {:.0} | got from others {:.1} | plans {wild}", w.month.rem_euclid(12), h.sq, w.mouths_at[h.sq as usize], h.fed, h.fat, h.months_of_food(), h.seed.iter().sum::<f32>(), h.spare, h.lean[w.month.rem_euclid(12) as usize], food.len(), h.herd.iter().map(|x| x.n).sum::<f32>(), h.got_food / (66_000.0 * h.mouths.max(0.5))));
        }
    }
    for p in &poor {
        let h = &w.hearths[p.0 as usize];
        fate[if !h.alive || h.id != p.1 { 0 } else if h.months_of_food() > 3.0 { 3 } else if w.month - h.since > 11 { 2 } else { 1 }] += 1;
    }
    println!("two years later: {} gone, {} still moving, {} settled but poor, {} have more than three months of food; {:.1} moves each a year", fate[0], fate[1], fate[2], fate[3], moved as f32 / 2.0 / poor.len().max(1) as f32);
    for l in lines {
        println!("---");
        l.iter().for_each(|x| println!("{x}"));
    }
}

/// What becomes of the animals that live with people, over some years.
fn cattle() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    // Worlds saved before 24 December, evening, counted this in hours and not in hours for each hour taken.
    w.hearths.iter_mut().filter(|h| h.fear > 10.0).for_each(|h| h.fear /= 30.0);
    let years = arg("--years", 10.0) as i32;
    println!("of 100 animals in a year: born | died, neglected, ran off | eaten in hunger, as too many, as young | caught wild | taken alive, taken and eaten; of these in passing, to get even; lost by counting whole ones | how well fed, part of the care they need || animals for each 100 people, share of homes with any; share of those that plan to have more than three; share of food; people per km2");
    for y in 0..years {
        w.log.beasts = Default::default();
        for _ in 0..12 {
            w.step();
        }
        for (i, name) in ["pull", "small"].iter().enumerate() {
            let c = w.log.beasts[i];
            let n = (c[10] / 12.0).max(1.0);
            let p = |x: f64| format!("{:>4.0}", 100.0 * x / n);
            let mine = |h: &world::people::Hearth| -> f32 { h.herd.iter().filter(|s| (w.k.beasts[s.kind as usize].pull < 1.0) as usize == i).map(|s| s.n).sum() };
            let homes = w.alive().count() as f32;
            let with: Vec<_> = w.alive().filter(|h| mine(h) >= 1.0).collect();
            let more = with.iter().filter(|h| h.herd.iter().any(|s| (w.k.beasts[s.kind as usize].pull < 1.0) as usize == i && h.plan.food.iter().find(|f| f.0 == world::people::From::Kept(s.kind)).map_or(0.0, |f| f.1) / world::plan::kept(&w.k.beasts[s.kind as usize], s.tame, h).0 > 3.0)).count() as f32;
            let last = w.log.years.last().unwrap();
            println!("{:>4} {name:<5} {} | {} {} {} | {} {} {} | {} | {} {}; {} {}; {} | {:.2} {:.2} || {:>5.1} {:>3.0}% {:>3.0}% | {:.2} {:.2}", w.month / 12 + 0 * y, p(c[0]), p(c[1]), p(c[2]), p(c[3]), p(c[4]), p(c[5]), p(c[6]), p(c[7]), p(c[8]), p(c[9]), p(c[14]), p(c[15]), p(c[16]), c[11] / c[10].max(1.0), c[12] / c[10].max(1.0), 100.0 * n / w.count() as f64, 100.0 * with.len() as f32 / homes, 100.0 * more / with.len().max(1) as f32, last.kept, w.count() as f32 / (w.land.sq.iter().filter(|s| s.land).count() as f32 * 25.0));
        }
    }
}

/// How homes that had enough come to have nothing: what happened first, over the two years before.
fn falls() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    if flag("--old-fear") {
        w.hearths.iter_mut().for_each(|h| h.fear /= 30.0);
    }
    use std::collections::BTreeMap;
    #[derive(Clone, Copy, Default)]
    struct M { food: f32, sq: u16, hurt: f32, mouths: f32, scare: f32, fed: f32, sown: u32, stay: f32, herd: f32, worth: f32, crop: f32 }
    let mut past: BTreeMap<u32, Vec<M>> = Default::default();
    let mut done: std::collections::BTreeSet<u32> = Default::default();
    let mut first: BTreeMap<String, (u32, f32, Vec<f32>, f32)> = Default::default();
    let mut shown = 0;
    let months = 12 * arg("--years", 5.0) as usize;
    for t in 0..months {
        w.step();
        let mut sown: BTreeMap<u32, (u32, f32)> = Default::default();
        for p in w.patches.iter().filter(|p| p.sown > 0.0 || p.ripe > 0.0) {
            let e = sown.entry(p.by).or_default();
            e.0 += 1;
            e.1 += p.ripe;
        }
        for h in w.alive() {
            let x = sown.get(&h.id).copied().unwrap_or_default();
            past.entry(h.id).or_default().push(M { food: h.months_of_food(), sq: h.sq, hurt: h.hurt, mouths: h.mouths, scare: h.scare, fed: h.fed, sown: x.0, crop: x.1, stay: h.way_of(world::habits::STAY), herd: h.herd.iter().map(|s| s.n).sum(), worth: h.food.iter().zip(&h.dear).map(|(f, d)| f * d).sum::<f32>() / (66.0 * h.mouths.max(0.5)) });
        }
        if t < 24 {
            continue;
        }
        for h in w.alive() {
            let v = &past[&h.id];
            if v.len() < 24 || done.contains(&h.id) || h.months_of_food() > 0.2 || h.fed > 0.9 {
                continue;
            }
            let v = &v[v.len() - 24..];
            let Some(last) = v.iter().rposition(|m| m.food >= 3.0) else { continue };
            done.insert(h.id);
            // From the last month with plenty on: the first thing that took more than what they eat.
            let mut why = "ate it up, nothing new came in".to_string();
            for j in last + 1..v.len() {
                let (a, b) = (v[j - 1], v[j]);
                let gone = a.food * a.mouths / b.mouths.max(0.1) - b.food;
                if a.sq != b.sq {
                    why = if a.scare > 0.4 || b.scare > 0.4 { "left in fright".into() } else if a.fed < 0.9 { "left hungry".into() } else { format!("moved on of their own will, {} behind", if a.food > 1.5 { "food left" } else { "little left" }) };
                    break;
                }
                if gone > 1.6 {
                    why = if b.hurt > a.hurt + 15.0 { "robbed openly or in passing".into() } else if b.mouths > 1.3 * a.mouths { "more mouths".into() } else { "went out in another way (gifts, seed, deals, rot)".into() };
                    break;
                }
            }
            let e = first.entry(why.clone()).or_default();
            e.0 += 1;
            e.1 += v[last].food;
            e.2.push(v[last].stay);
            e.3 += v[last].worth / v[last].food;
            if shown < arg("--show", 6.0) as i32 {
                shown += 1;
                println!("home {} ({why}); month by month: food in months, crop standing or sown patches, animals, fright, place", h.id);
                println!("   {}", v[last.saturating_sub(1)..].iter().map(|m| format!("{:.1}/{}{}/{:.0}{}{}@{}", m.food, m.sown, if m.crop > 0.0 { "r" } else { "" }, m.herd, if m.scare > 0.4 { "!" } else { "" }, if m.fed < 0.9 { "h" } else { "" }, m.sq)).collect::<Vec<_>>().join(" "));
            }
        }
    }
    let n: u32 = first.values().map(|x| x.0).sum();
    println!("{n} homes fell from three months of food or more to nothing within two years, in {} years ({} homes now). What came first after the last month with plenty:", months / 12 - 2, w.alive().count());
    let mut v: Vec<_> = first.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1 .0));
    let mut all: Vec<f32> = w.alive().map(|h| h.way_of(world::habits::STAY)).collect();
    all.sort_by(f32::total_cmp);
    println!("  habit of staying, all homes: a tenth below {:.2}, middle {:.2}, a tenth above {:.2}", all[all.len() / 10], all[all.len() / 2], all[all.len() * 9 / 10]);
    for (k, (c, f, mut stay, worth)) in v {
        stay.sort_by(f32::total_cmp);
        println!("  {:>5.1}% {k} (had food for {:.1} months; the middle one's habit of staying {:.2}; a month of store seems worth {:.2} hours for 1,000 kcal)", 100.0 * c as f32 / n as f32, f / c as f32, stay[stay.len() / 2], worth / c as f32);
    }
}

/// What people noticed about nature: how often someone came to see it by themselves, when first and last, and how many homes know it now.
fn noticed() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let w = world::world::World::load(&file).unwrap();
    let homes = w.alive().count() as f32;
    println!("year {}, {homes} homes: times noticed, first and last year, homes that know it now", w.month / 12);
    for (f, name) in world::facts::FACT_TEXT.iter().enumerate() {
        let when: Vec<i32> = w.log.events.iter().filter_map(|e| match e.2 { world::log::Event::Noticed { fact, .. } if fact as usize == f => Some(e.0 as i32 / 12), _ => None }).collect();
        let know = w.alive().filter(|h| h.facts >> f & 1 == 1).count() as f32;
        println!("  {:>6} {:>5} {:>5} {:>5.0}%  {name}", when.len(), when.first().copied().unwrap_or(-1), when.last().copied().unwrap_or(-1), 100.0 * know / homes);
    }
}

/// Where homes think their food comes from best, and what holds back what they sow.
fn fare() {
    use world::plan::Src;
    use world::people::From;
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    let homes: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive && w.hearths[i as usize].mouths > 2.0).step_by(7).collect();
    let kind = |f: From| match f { From::Part(_) => 0, From::Beast(_) => 1, From::Field(_) => 2, From::Kept(_) => 3, From::Others => 4 };
    let names = ["gathering", "hunting", "fields", "kept animals", "others"];
    let mut sum = [[0.0f64; 4]; 5];
    let (mut need, mut lim) = (0.0f64, vec![]);
    let mut shown = 0;
    for &i in &homes {
        let src: Vec<Src> = w.sources(i);
        let h = &w.hearths[i as usize];
        let n = 66_000.0 * h.mouths.max(0.5);
        need += n as f64 * 12.0;
        let mut open = [n; 12];
        let mut first: Option<f32> = None;
        for s in &src {
            let (mut left, mut got) = (s.most, 0.0);
            for m in 0..s.months {
                let m = ((s.start + m) % 12) as usize;
                let g = open[m].min(left);
                open[m] -= g;
                left -= g;
                got += g;
            }
            let x = &mut sum[kind(s.from)];
            x[0] += got as f64;
            x[1] += (got / s.rate) as f64;
            x[2] += s.most.min(n * 12.0) as f64;
            if kind(s.from) == 2 && first.is_none() {
                first = Some(s.rate);
                lim.push([s.rate, s.most / (n * 12.0), got / (n * 12.0), h.safe, h.way_of(world::habits::SOW), h.speed[world::things::Task::Dig as usize], s.months as f32]);
            }
        }
        if shown < arg("--show", 4.0) as i32 {
            shown += 1;
            println!("home of {:.1} mouths, {:.1} hands, food for {:.1} months, sows {:.2} of its plan, safe {:.2}", h.mouths, h.hands, h.months_of_food(), h.way_of(world::habits::SOW), h.safe);
            for s in src.iter().take(14) {
                println!("    {:?}: {:.0} kcal an hour, at most {:.0}% of a year's food, from month {} for {}", s.from, s.rate, 100.0 * s.most / (n * 12.0), s.start, s.months);
            }
        }
    }
    println!("year {}, {} homes looked at. Their own plan for a year:", w.month / 12, homes.len());
    for (x, n) in sum.iter().zip(names) {
        println!("  {n:>13}: {:>5.1}% of the food, {:>6.0} kcal an hour on average, could be up to {:>5.0}%", 100.0 * x[0] / need, x[0] / x[1].max(1.0), 100.0 * x[2] / need);
    }
    // Does the land suit any crop, and what do they know about sowing?
    {
        use world::facts::{has, F};
        let (mut fit, mut know, mut n) = (vec![], [0.0f32; 3], 0.0f32);
        for &i in &homes {
            let (sq, facts) = (w.hearths[i as usize].sq, w.hearths[i as usize].facts);
            let p = w.place(sq);
            fit.push((0..w.k.plants.len()).map(|j| p.fields[j]).fold(0.0, f32::max) * p.soil.min(1.2));
            n += 1.0;
            know[0] += has(facts, F::SeedsGrow) as i32 as f32;
            know[1] += has(facts, F::BareGrows) as i32 as f32;
            know[2] += (has(facts, F::SeedsGrow) && has(facts, F::BareGrows)) as i32 as f32;
        }
        fit.sort_by(f32::total_cmp);
        println!("homes that know that seeds grow: {:.0}%, that loosened ground grows more: {:.0}%, both: {:.0}%", 100.0 * know[0] / n, 100.0 * know[1] / n, 100.0 * know[2] / n);
        println!("how well the best crop suits their land (1 = as well as anywhere): a tenth below {:.2}, middle {:.2}, a tenth above {:.2}", fit[fit.len() / 10], fit[fit.len() / 2], fit[fit.len() * 9 / 10]);
    }
    println!("the best thing to sow, for homes that know of any ({} of {}); a tenth below, middle, a tenth above:", lim.len(), homes.len());
    for (k, n) in ["kcal an hour", "at most, share of a year's food", "planned, share of a year's food", "share of a crop they expect to keep", "habit of sowing", "speed of digging", "months it keeps"].iter().enumerate() {
        let mut v: Vec<f32> = lim.iter().map(|x| x[k]).collect();
        v.sort_by(f32::total_cmp);
        if !v.is_empty() {
            println!("  {n:>36}: {:>8.2} {:>8.2} {:>8.2}", v[v.len() / 10], v[v.len() / 2], v[v.len() * 9 / 10]);
        }
    }
}

/// Who takes from whom, and what it costs those who lose.
fn taking() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    println!("for each 1,000 people a year: raids, homes taken from, fights, killed | the furthest (km), the most homes together | someone else's ground dug, couples parted, far walks to see others");
    for y in w.log.years.chunks(25) {
        let n = |f: &dyn Fn(&world::log::Year) -> f32| y.iter().map(f).sum::<f32>();
        let k = 1000.0 / n(&|y| y.people as f32).max(1.0);
        let top = |f: &dyn Fn(&world::log::Year) -> f32| y.iter().map(f).fold(0.0, f32::max);
        println!("  from {:>4}: {:>6} people | {:>5.1} {:>5.1} {:>5.1} {:>5.1} | {:>4.0} {:>4.0} | {:>5.1} {:>5.1} {:>6.1}", y[0].year, y.last().unwrap().people, k * n(&|y| y.raids as f32), k * n(&|y| y.raid_homes as f32), k * n(&|y| y.fights as f32), k * n(&|y| y.killed as f32), top(&|y| y.raid_far), top(&|y| y.raid_most as f32), k * n(&|y| y.dug as f32), k * n(&|y| y.parted as f32), k * n(&|y| y.trips as f32));
    }
    let years = arg("--years", 2.0) as i32;
    w.log.takes = Default::default();
    let (mut homes, mut work) = (0.0f64, 0.0f64);
    for _ in 0..12 * years {
        w.step();
        for h in w.alive() {
            homes += 1.0 / 12.0;
            work += (h.hands * 270.0 * (1.0 - h.spare)) as f64;
        }
    }
    let all: f64 = w.log.takes.iter().flatten().map(|x| x[1]).sum();
    println!("year {}, {:.0} homes. In a year each home loses {:.0} hours' worth to others, {:.1}% of all its work", w.month / 12, homes / years.max(1) as f64, all / homes.max(1e-9), 100.0 * all / work.max(1e-9));
    if w.alive().count() == 0 {
        return;
    }
    let who = ["the same group, which agreed to leave each other's things alone", "the same group, without such words", "neighbours", "people from further off"];
    for (how, x) in w.log.takes.iter().enumerate() {
        println!("{}", ["in passing", "openly, by a band"][how]);
        for (n, y) in x.iter().enumerate() {
            println!("  {:>5.2} times a year for each home, {:>4.0} hours each time, {:>5.1}% of all losses: by {}", y[0] / homes, y[1] / y[0].max(1.0), 100.0 * y[1] / all.max(1e-9), who[n]);
        }
    }
    let (mut g, mut n) = ([0.0f32; 4], [0.0f32; 2]);
    for h in w.alive() {
        let safe = w.all_pacts(h).iter().any(|&p| w.pacts[p as usize].rules.iter().any(|r| r.act == world::pact::Do::Leave)) as usize;
        n[safe] += 1.0;
        g[safe] += h.robbed;
        g[2 + safe] += h.months_of_food();
    }
    println!("homes in a group that agreed to leave things alone: {:.0}%. Share of the store lost each month: {:.3} for them, {:.3} for the others; food in store: {:.1} and {:.1} months", 100.0 * n[1] / (n[0] + n[1]), g[1] / n[1].max(1.0), g[0] / n[0].max(1.0), g[3] / n[1].max(1.0), g[2] / n[0].max(1.0));
    let fear: Vec<f32> = { let mut v: Vec<f32> = w.alive().map(|h| h.fear).collect(); v.sort_by(f32::total_cmp); v };
    println!("hours of trouble they expect for each hour's worth they are seen taking: a tenth below {:.2}, middle {:.2}, a tenth above {:.2}", fear[fear.len() / 10], fear[fear.len() / 2], fear[fear.len() * 9 / 10]);
}

/// One useful thing (the n-th most useful, --top N): follows for some years those who live next to one and would gain by it.
fn stuck() {
    use std::collections::{BTreeMap, HashSet};
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    let homes: Vec<u32> = (0..w.hearths.len() as u32).filter(|&i| w.hearths[i as usize].alive).collect();
    let mut have: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &i in &homes {
        for g in w.hearths[i as usize].gear.iter().filter(|g| g.n >= 0.34) {
            have.entry(g.d).or_default().push(i);
        }
    }
    let ask: Vec<u32> = homes.iter().step_by((homes.len() / 60).max(1)).copied().collect();
    let mut v: Vec<(f32, u32, f32)> = vec![];
    for (&d, who) in have.iter().filter(|x| x.1.len() >= 3 && x.1.len() < homes.len() / 20) {
        let _ = who;
        let Some((cost, _)) = makes(&w, &homes, d) else { continue };
        if cost < 1000.0 {
            v.push((ask.iter().map(|&i| w.worth_to(i, d, cost * 1.2).max(0.0)).sum::<f32>() / ask.len() as f32, d, cost));
        }
    }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    for n in 0..arg("--top", 3.0) as usize {
        let (_, d, cost) = v[n];
        println!("{}", w.n.name(d).chars().take(200).collect::<String>());
        let c = w.n.t.get(d).can;
        println!("  {:.0} kg, life {:.0}, lasts {:.0} months; costs the best maker {cost:.0} h", c.kg, c.life, w.n.t.months(d));
        let sp = world::things::speeds(&c, world::facts::ALL_FACTS, &world::things::Power { beasts: 1.0, water: 1.0, wind: 1.0, fire: 0.03 }, true);
        let use_: Vec<usize> = (0..world::things::TASKS).filter(|&t| sp[t] > world::things::HANDS[t] * 1.5).collect();
        for &t in &use_ { println!("  {:?}: {:.2} an hour, hands {:.2}", world::things::ALL_TASKS[t], sp[t], world::things::HANDS[t]); }
        let who = have[&d].clone();
        let places: HashSet<u16> = who.iter().map(|&i| w.hearths[i as usize].sq).collect();
        let mut shown = 0;
        for &i in &homes {
            let h = &w.hearths[i as usize];
            if !places.contains(&h.sq) || who.contains(&i) { continue; }
            let g = w.worth_to(i, d, cost * 1.2);
            let h = &w.hearths[i as usize];
            if g < 10.0 { continue; }
            let owners = who.iter().filter(|&&o| w.hearths[o as usize].sq == h.sq).count();
            let makers = homes.iter().filter(|&&o| w.hearths[o as usize].sq == h.sq && w.hearths[o as usize].makes(d)).count();
            let wish = h.plan.wish.iter().find(|x| x.d == d).map(|x| (x.gain, x.cost));
            let t = use_.first().copied().unwrap_or(0);
            println!("    home {i} at {}: gains {g:.0} h; {owners} owners and {makers} makers here of {}; makes {} cost {:.0} bought-able {}; wish {:?}; doing {:?}; load {:.0} speed {:.2} own tool gives {:.2}, food {:.1} months, free {:.2}, after {:?}", h.sq, w.here[h.sq as usize].len(), h.makes(d), h.cost_of(d).min(99999.0), h.plan.cost.iter().any(|m| m.d == d && m.idea == world::plan::BOUGHT), wish, h.doing.map(|x| (x.0 == d, x.1)), h.load[t], h.speed[t], 1.0 / h.plan.each[t].max(1e-9), h.months_of_food(), h.spare, h.after.map(|a| a.d == d));
            shown += 1;
            if shown >= arg("--show", 12.0) as usize { break; }
        }
    }
}

/// Who has absurdly much of something? A look for mistakes in the bookkeeping.
fn most() {
    let file = std::env::args().skip_while(|a| a != "--load").nth(1).expect("--load FILE");
    let mut w = world::world::World::load(&file).unwrap();
    for _ in 0..arg("--months", 1.0) as i32 { w.step(); }
    let top = |mut v: Vec<(f32, String)>, n: &str| { v.sort_by(|a, b| b.0.total_cmp(&a.0)); println!("{n}: {}", v.iter().take(5).map(|x| format!("{:.1} ({})", x.0, x.1)).collect::<Vec<_>>().join(", ")); };
    top(w.alive().map(|h| (h.months_of_food(), format!("home {}", h.id))).collect(), "months of food");
    top(w.alive().map(|h| (h.dear.iter().copied().fold(0.0, f32::max), format!("home {}", h.id))).collect(), "hours for 1 kg of food");
    top(w.alive().flat_map(|h| h.gear.iter().map(|g| (g.n, format!("home {} {}", h.id, w.n.name(g.d).chars().take(60).collect::<String>()))).collect::<Vec<_>>()).collect(), "things of one kind");
    top(w.alive().flat_map(|h| h.herd.iter().map(|g| (g.n, format!("home {} {}", h.id, g.kind))).collect::<Vec<_>>()).collect(), "animals of one kind");
    top(w.alive().flat_map(|h| h.passed.iter().map(|g| (g.brings, format!("home {} {}", h.id, w.n.name(g.d).chars().take(60).collect::<String>()))).collect::<Vec<_>>()).collect(), "what things bring, 1,000 kcal");
    top(w.alive().flat_map(|h| h.plan.wish.iter().map(|g| (g.gain, format!("home {} cost {:.0} {}", h.id, g.cost, w.n.name(g.d).chars().take(60).collect::<String>()))).collect::<Vec<_>>()).collect(), "gain hoped from a wish, hours a month");
    top(w.alive().map(|h| (h.sold_food / 66_000.0 / h.mouths.max(0.5), format!("home {} got {:.0}", h.id, h.got_food / 66_000.0 / h.mouths.max(0.5)))).collect(), "months of food given away in a year");
    println!("used up without being there: {:.0} kg", w.log.nothing);
    top(w.alive().map(|h| (h.seed.iter().sum::<f32>(), format!("home {}", h.id))).collect(), "kg of seed");
}
