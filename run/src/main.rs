/// Gives out memory faster than the usual way.
#[global_allocator]
static MEMORY: mimalloc::MiMalloc = mimalloc::MiMalloc;

use people::world::{Opts, World};
mod born;
mod exam;
mod twins;
mod report;
mod stages;
use people::mind::Way;
use std::time::Instant;

fn arg(name: &str, or: f64) -> f64 {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|x| x == &format!("--{name}")).and_then(|i| a.get(i + 1)).and_then(|x| x.parse().ok()).unwrap_or(or)
}

const HELP: &str = "\
grow    --seed 1 --years 1000 [--size 48] [--bands 20] [--dir worlds] [--load FILE]   lets a world live; saves and reports every 100 years
report  --load FILE                                                                  writes the report of a saved world
twins   --load FILE --cut WHAT [--cut WHAT ...] [--pairs 12] [--years 24]             takes something away and compares
born    --seed N --from YEAR --places 3 --homes 5 --years 60 --lives 2 --ore 1     only a test: some homes see how copper is made (--ore 1: and ore is put there). Do their grandchildren still do it?
stages  --kind 0..7 --map 163 --load FILE [--years 100] [--blow 30] [--books 0] [--secs 600]     only a test: people placed by hand in one of eight states of civilisation. Does it live on?
exam    all | gatherers | mind | scenes | large | planted                            the checks with a known answer
WHAT is one of: nothing, works, work:NAME, uses, use:NAME, act:NAME, fields, herds, things, swaps, marks, groups, blame, large:HOMES, words, harm:0.1, say:PART-OF-A-SENTENCE";

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let text = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)).cloned();
    let load = || { let f = text("--load").expect("--load FILE"); World::load(&f).unwrap_or_else(|e| panic!("{f} cannot be read (was it made by another version of the program?): {e}")) };
    match a.get(1).map(|x| x.as_str()) {
        Some("grow") => return grow(if text("--load").is_some() { Some(load()) } else { None }, &text("--dir").unwrap_or("worlds".into())),
        Some("report") => { print!("{}", report::write(&load())); return; }
        Some("born") => { let w = if text("--load").is_some() { load() } else { let mut w = World::new(arg("seed", 1.0) as u64, arg("size", 32.0) as usize, arg("bands", 16.0) as usize, Default::default()); while w.s.now < arg("from", 300.0) as i32 * 4 { w.season(); } w }; born::run(&w, arg("places", 3.0) as usize, arg("homes", 5.0) as usize, arg("years", 60.0) as i32, arg("lives", 2.0) as u64, arg("ore", 0.0) > 0.0); return; }
        Some("twins") => {
            let w = load();
            if w.book.version != env!("WORLD_VERSION") { println!("Careful: this world was grown by version {}, this program is version {}.", w.book.version, env!("WORLD_VERSION")); }
            let cuts: Vec<String> = a.iter().enumerate().filter(|(i, _)| *i > 0 && a[i - 1] == "--cut").map(|x| x.1.clone()).collect();
            let (pairs, years) = (arg("pairs", 12.0) as u64, arg("years", 24.0) as i32);
            for c in &cuts { let mut x = World::from_bytes(&w.bytes()); if let Err(e) = twins::apply(&mut x, c) { println!("{e}"); return; } }
            println!("World {} in year {}, version {}: {pairs} pairs, {years} years each, judged by the last {}.", w.s.seed, w.s.now / 4, env!("WORLD_VERSION"), years - years / 2);
            for (c, v) in twins::run(&w.bytes(), &cuts, pairs, years) { println!("{}", twins::text(&c, &v)); }
            return;
        }
        Some("exam") => {
            let what = a.get(2).cloned().unwrap_or_default();
            let all = what == "all";
            let mut ok = vec![];
            println!("Version {}", env!("WORLD_VERSION"));
            if all || what == "scenes" { ok.push(("scenes", exam::scenes(arg("seed", 201.0) as u64, arg("count", 20.0) as u64, arg("years", 120.0) as i32, arg("show", 0.0) > 0.0))); }
            if all || what == "planted" { ok.push(("planted cause", exam::planted(arg("seed", 7.0) as u64))); }
            if all || what == "gatherers" { ok.push(("gatherers", exam::gatherers(arg("seed", 1.0) as u64, arg("count", 10.0) as u64, arg("years", 1000.0) as i32))); }
            if all || what == "mind" { ok.push(("mind", exam::mind(arg("seed", 101.0) as u64, arg("count", 8.0) as u64, arg("years", 250.0) as i32))); }
            if all || what == "large" { ok.push(("large groups", exam::large(arg("seed", 5.0) as u64, arg("count", 2.0) as u64))); }
            for (n, x) in ok { println!("== {n}: {}", if x { "passed" } else { "NOT passed" }); }
            return;
        }
        Some("look") | Some("stages") => {}
        _ => { println!("{HELP}"); return; }
    }
    let opts = Opts { tries: arg("tries", 2.0) as f32, mixed_up: arg("mixed", 0.0) as u64, words: arg("words", 1.0) > 0.0, ideas: arg("ideas", 1.0) > 0.0, lands: arg("lands", 1.0) as u8, please: arg("please", 0.0) > 0.0, whole: arg("whole", 0.0) > 0.0, seek: arg("seek", 0.0) > 0.0, hands: arg("hands", 0.0) > 0.0, regard: arg("regard", 0.0) > 0.0, ..Opts::default() };
    if a.get(1).map(|x| x.as_str()) == Some("stages") { return stages::run(arg("kind", 0.0) as usize, &text("--load").expect("--load FILE"), arg("map", 163.0) as u64, opts, arg("years", 100.0) as i32, arg("blow", 0.0) as i32, arg("books", 1.0) > 0.0, arg("every", 10.0) as i32, arg("secs", 600.0) as f32); }
    if arg("short", 0.0) > 0.0 { return short(&a, opts); }
    let mut w = if let Some(f) = text("--load") { let mut w = World::load(&f).unwrap(); w.s.opts = opts; w } else { World::new(arg("seed", 1.0) as u64, arg("size", 48.0) as usize, arg("bands", 20.0) as usize, opts) };
    let every = arg("every", 50.0) as i32;
    let t = Instant::now();
    for y in 0..arg("years", 200.0) as i32 {
        if y % every == 0 { look(&w, y, t.elapsed().as_secs_f32()); w.log = Default::default(); }
        for q in 0..4 {
            w.season();
            if y < arg("debug", 0.0) as i32 {
                let h = w.homes().next().unwrap();
                let n = w.homes().count() as f32;
                println!("  y{y} q{q} people {} fed {:.2} hungry {:.2} store/need {:.2} used {:.0} aim {:?} work {:?}", w.people(), w.homes().map(|h| h.now_fed).sum::<f32>() / n, w.homes().filter(|h| h.now_fed < 0.9).count() as f32 / n,
                    w.homes().map(|h| h.store() / (h.mouths(w.s.now) * 198000.0)).sum::<f32>() / n, w.homes().map(|h| h.used).sum::<f32>() / n, h.aim, (h.now_fed, h.sq, h.hands(w.s.now), h.food.iter().map(|x| *x as i32).collect::<Vec<_>>()));
                if h.now_fed < 0.8 { for k in &h.know { if let Way::Get(x) = k.way { print!("{} {:.0}/", match x { people::mind::Src::Part(p) => &w.s.kinds.parts[p as usize].name, people::mind::Src::Beast(p) => &w.s.kinds.beasts[p as usize].name }, k.v[q]); } } println!(); }
            }
        }
        if w.people() == 0 { println!("nobody left in year {y}"); return; }
    }
    look(&w, arg("years", 200.0) as i32, t.elapsed().as_secs_f32());
    if arg("uses", 0.0) > 0.0 {
        let n = w.homes().count() as f32;
        for u in 0..nature::senses::USES {
            let r = w.homes().map(|h| (h.speed[u] / nature::senses::without(u)).max(1.0).ln()).sum::<f32>() / n;
            let mut c: std::collections::HashMap<u32, usize> = Default::default();
            for h in w.homes() { if h.best[u] != u32::MAX { *c.entry(h.best[u]).or_default() += 1; } }
            let mut c: Vec<_> = c.into_iter().collect(); c.sort_by_key(|x| (std::cmp::Reverse(x.1), x.0));
            println!("  {:22} {r:5.2} work {:4.0} wish {:4.1} | {}", nature::senses::USE_NAMES[u], if u < 18 { w.homes().map(|h| h.work[u]).sum::<f32>() / n } else { 0.0 }, w.homes().map(|h| h.wish[u]).sum::<f32>() / n, c.iter().take(4).map(|x| format!("{} ({})", w.s.nature.name(x.0), x.1)).collect::<Vec<_>>().join("; "));
        }
        println!("  refused {:?}", w.s.nature.refused);
    }
    if arg("clock", 0.0) > 0.0 { println!("{:?}", ["bodies", "ground", "food", "eat", "make", "try", "end", "orphans", "visit", "move", "show"].len()); println!("ms: {:?}", people::live::CLOCK.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed) / 1_000_000).collect::<Vec<_>>()); }
    if let Some(f) = text("--save") { w.save(&f).unwrap(); }
    for h in w.homes().take(arg("heads", 0.0) as usize) { head(&w, h); }
}

/// One line every --every years: how people live, and who lives from making things. --load FILE goes on from there with other rules.
fn short(a: &[String], opts: Opts) {
    use nature::senses::{without, FUEL, PLEASE, USES};
    let text = |n: &str| a.iter().position(|x| x == n).and_then(|i| a.get(i + 1)).cloned();
    let mut w = if let Some(f) = text("--load") { let mut w = World::load(&f).unwrap(); w.s.opts = opts; w } else { World::new(arg("seed", 1.0) as u64, arg("size", 32.0) as usize, arg("bands", 16.0) as usize, opts) };
    let (t, every) = (Instant::now(), arg("every", 50.0) as i32);
    for y in 0..=arg("years", 200.0) as i32 {
        if y % every == 0 {
            let l = &w.log;
            let n = w.homes().count().max(1) as f32;
            let homes = n * (l.lives / (w.people().max(1) as f32)).max(1.0);
            let need = |h: &people::home::Home| h.mouths(w.s.now).max(0.3) * 198_000.0;
            let net = |x: f32| 100.0 * w.homes().filter(|h| (h.social.earned - h.social.paid) / need(h) >= x).count() as f32 / n;
            let ten = |x: f32| 100.0 * w.homes().filter(|h| (h.social.long[0] - h.social.long[1]) / need(h) >= x).count() as f32 / n;
            let gross = 100.0 * w.homes().filter(|h| h.social.earned / need(h) >= 0.5).count() as f32 / n;
            let mut c: std::collections::BTreeMap<(usize, u32), u32> = Default::default();
            let (mut looks, mut metal): (std::collections::BTreeMap<u32, u32>, u32) = Default::default();
            for h in w.homes() {
                for u in 0..USES { if u != FUEL && u != PLEASE && h.best[u] != u32::MAX && h.speed[u] > without(u) * 1.05 && (u >= 18 || h.work[u] > 1.0) { *c.entry((u, w.s.nature.t.look(h.best[u]))).or_default() += 1; } }
                let mut v: Vec<u32> = h.items.iter().map(|i| w.s.nature.t.look(i.d)).collect(); v.sort_unstable(); v.dedup();
                for x in v { *looks.entry(x).or_default() += 1; }
                metal += h.items.iter().any(|i| born::metal(&w.s.nature, i.d)) as u32;
            }
            let usual = w.homes().map(|h| (0..USES).filter(|u| *u != FUEL && *u != PLEASE).map(|u| (h.speed[u] / without(u)).max(1.0).ln()).sum::<f32>()).sum::<f32>() / n;
            println!("T {} people {} fed {:.3} kcalh {:.0} hours {:.0} own {:.1} others {:.1} swaps {:.2} half {:.2} gross {:.2} quarter {:.2} ten {:.2} usual {:.2} kinds {} looks {} charm {:.2} metal {} secs {:.0}", w.s.now / 4, w.people(), w.homes().map(|h| h.fed).sum::<f32>() / n, l.kcal / l.food_hours.max(1.0), 4.0 * l.used / l.lives.max(1.0),
                l.own / homes, l.others / homes, l.deals.swaps as f32 / homes, net(0.5), gross, net(0.25), ten(0.5), usual, c.values().filter(|x| **x >= 10).count(), looks.values().filter(|x| **x >= 10).count(), w.homes().map(|h| h.speed[PLEASE]).sum::<f32>() / n, metal, t.elapsed().as_secs_f32());
            if arg("regard", -1.0) >= 0.0 {
                // What counting for something changes: gifts, what rots, time nobody uses, how unevenly people are looked up to.
                let can: f32 = w.homes().map(|h| h.hands(w.s.now) * nature::body::HOURS * 3.0).sum::<f32>();
                let mut up: Vec<f32> = vec![];
                for q in w.sq.iter().filter(|q| q.homes.len() >= 10) { let mut v = q.homes.clone(); people::together::regards(&mut v); up.extend(v.iter().map(|h| h.up[0].max(0.0))); }
                up.sort_by(|a, b| b.total_cmp(a));
                let sum = up.iter().sum::<f32>().max(1e-9);
                let mut fed: Vec<f32> = w.homes().map(|h| h.fed).collect(); fed.sort_by(f32::total_cmp);
                println!("R {} gifts {:.3} things {:.3} given {:.3} rots {:.2} idle {:.2} worst20th {:.2} regard {:.0} top10th {:.0} robbed {:.3} hit {:.4} toil {:.1}", w.s.now / 4, l.deals.gave as f32 / homes, l.deals.things as f32 / homes,
                    l.deals.given / homes / 198_000.0 / (w.homes().map(|h| h.mouths(w.s.now)).sum::<f32>() / n), w.homes().map(|h| h.spoilt / need(h)).sum::<f32>() / n, 1.0 - w.homes().map(|h| h.used).sum::<f32>() / can.max(1.0),
                    fed.get(fed.len() / 20).copied().unwrap_or(0.0), sum / up.len().max(1) as f32, 100.0 * up[..up.len() / 10].iter().sum::<f32>() / sum, l.deals.took as f32 / homes, l.deals.hit as f32 / homes, l.deals.toil / homes);
            }
            if arg("minds", 0.0) > 0.0 {
                // What stands in the heads, and whether the homes of one place know different things.
                use people::mind::Way;
                let m = |f: &dyn Fn(&people::home::Home) -> usize| w.homes().map(|h| f(h)).sum::<usize>() as f32 / n;
                let way = |h: &people::home::Home, k: usize| h.know.iter().filter(|x| match x.way { Way::Use(..) => 0, Way::Make(_) => 1, _ => 2 } == k).count();
                let makes = |h: &people::home::Home| h.know.iter().filter(|x| matches!(x.way, Way::Make(_))).map(|x| x.gives).collect::<std::collections::HashSet<u32>>();
                let (mut one, mut all, mut k) = (0.0, 0.0, 0.0f32);
                for sq in w.sq.iter().filter(|q| q.homes.len() >= 20) {
                    let v: Vec<_> = sq.homes[..20].iter().map(|h| makes(h)).collect();
                    one += v.iter().map(|x| x.len()).sum::<usize>() as f32 / 20.0; k += 1.0;
                    all += v.iter().flatten().collect::<std::collections::HashSet<_>>().len() as f32;
                }
                println!("MINDS {} full {:.0} uses {:.1} makes {:.1} food {:.1} ideas {:.1} people {:.1} links {:.1} | places {k} makes of one home {:.1} of twenty homes together {:.1}", w.s.now / 4, m(&|h| h.full()), m(&|h| way(h, 0)), m(&|h| way(h, 1)), m(&|h| way(h, 2)), m(&|h| h.ideas.len()), m(&|h| h.social.size()), m(&|h| h.links.len() / 4), one / k.max(1.0), all / k.max(1.0));
            }
            if arg("uses", 0.0) > 0.0 {
                // For each use: homes with something for it, how many kinds that at least ten homes have, in how many of those homes the commonest is.
                for u in 0..USES {
                    let v: Vec<u32> = c.iter().filter(|x| x.0.0 == u).map(|x| *x.1).collect();
                    let sum: u32 = v.iter().sum();
                    if sum > 0 { println!("USE {} {} homes {:.1} kinds {} top {:.1}", w.s.now / 4, nature::senses::USE_NAMES[u].replace(' ', "_"), 100.0 * sum as f32 / n, v.iter().filter(|x| **x >= 10).count(), 100.0 * *v.iter().max().unwrap() as f32 / sum as f32); }
                }
            }
            w.log = Default::default();
        }
        if y == arg("years", 200.0) as i32 || w.people() == 0 { break; }
        for _ in 0..4 { w.season(); }
    }
    if let Some(f) = text("--save") { w.save(&f).unwrap(); }
}

/// Lets a world live. Every 100 years it is saved, with its report beside it, so nothing is lost if the machine stops.
/// Versions with the very same rules, checked to the last byte (`results/round-05/speed.md`): their worlds may live on here.
/// To be emptied as soon as nature or people change.
const SAME: [&str; 0] = [];

fn grow(old: Option<World>, dir: &str) {
    let seed = arg("seed", 1.0) as u64;
    let mut w = old.unwrap_or_else(|| { let mut w = World::new(seed, arg("size", 48.0) as usize, arg("bands", 20.0) as usize, Opts { lands: arg("lands", 1.0) as u8, ..Opts::default() }); w.book.version = env!("WORLD_VERSION").into(); w });
    if w.book.version != env!("WORLD_VERSION") && !SAME.contains(&w.book.version.as_str()) { println!("This world was grown by version {}, this program is version {}: histories of two versions must not be mixed. Stopped.", w.book.version, env!("WORLD_VERSION")); return; }
    std::fs::create_dir_all(dir).unwrap();
    let file = format!("{dir}/world-{}", w.s.seed);
    let end = w.s.now / 4 + arg("years", 1000.0) as i32;
    let t = Instant::now();
    while w.s.now / 4 < end && w.people() > 0 {
        for _ in 0..4 { w.season(); }
        let y = w.s.now / 4;
        if y % 50 == 0 { if let Some(p) = w.book.pages.last() { println!("year {y:5}: {:7} people, {:4.0} kcal an hour, {:2.0}% from fields, largest group {:6}, works {:?}   ({:.0} s)", p.people, p.kcal_hour, 100.0 * p.field, p.largest, p.works, t.elapsed().as_secs_f32()); } }
        if y % 100 == 0 || y == end || w.people() == 0 {
            // First beside it, then in its place: a half-written file never replaces a good one.
            w.save(&format!("{file}.new")).unwrap();
            std::fs::rename(format!("{file}.new"), format!("{file}.bin")).unwrap();
            std::fs::write(format!("{file}.md"), report::write(&w)).unwrap();
        }
    }
    if w.people() == 0 { println!("Nobody is left in year {}.", w.s.now / 4); }
    println!("Saved: {file}.bin, report: {file}.md");
}

/// Everything one home has in mind.
fn head(w: &World, h: &people::home::Home) {
    let n = &w.s.nature;
    println!("  home {:x} people {} fed {:.2} spare {:.2} cold {:.2} margin {:.0} wish {:?}", h.id, h.who.len(), h.fed, h.spare, h.cold, h.margin, h.wish.iter().map(|x| *x as i32).collect::<Vec<_>>());
    println!("  work {:?}", (0..18).map(|t| format!("{} {:.0}h at {:.2}", nature::senses::USE_NAMES[t], h.work[t], h.speed[t])).collect::<Vec<_>>().join(", "));
    println!("  things: {}", h.items.iter().map(|i| format!("{} x{:.0}", n.name(i.d), i.n)).collect::<Vec<_>>().join("; "));
    for k in &h.know {
        match k.way {
            Way::Use(u, d) => println!("    {} is good for {} ({:.2}) good {:.2}", n.name(d), nature::senses::USE_NAMES[u as usize], k.v[0], k.good),
            Way::Make(t) => println!("    {:?} {} also {} with {} fuel {} {:?} size {} -> {} in {:.1} h good {:.2}", t.act, n.name(t.on), name(w, t.also), name(w, t.with), name(w, t.fuel), t.form, t.size, n.name(k.gives), k.v[0], k.good),
            Way::Prep(f, b) => println!("    food {} treated {b} gives {:.0}", n.m.get(w.s.foods[f as usize]).name, k.v[0]),
            Way::Field(p) => println!("    sowing {} gives {:.0} kcal/h", w.s.kinds.plants[p as usize].name, k.v[0]),
            _ => {}
        }
    }
    let mut v: Vec<&people::mind::Idea> = h.ideas.iter().filter(|i| (i.of as usize) < nature::senses::USES).collect();
    v.sort_by(|a, b| b.w.abs().partial_cmp(&a.w.abs()).unwrap());
    for i in v.iter().take(12) { println!("    for {}: {} {:+.2} (seen {}, depth {})", nature::senses::USE_NAMES[i.of as usize], nature::things::bits(i.sign as u32).chain(nature::things::bits((i.sign >> 32) as u32).map(|x| x + 32)).map(nature::senses::name).collect::<Vec<_>>().join("+"), i.w, i.n, i.deep); }
}
fn name(w: &World, d: u32) -> String { if d == u32::MAX { "-".into() } else { w.s.nature.name(d) } }

fn look(w: &World, y: i32, sec: f32) {
    let n = w.homes().count().max(1) as f32;
    let p = w.people();
    let f = |g: &dyn Fn(&people::home::Home) -> f32| w.homes().map(|h| g(h)).sum::<f32>() / n;
    let count = |g: &dyn Fn(&Way) -> bool| w.homes().map(|h| h.know.iter().filter(|k| g(&k.way)).count() as f32).sum::<f32>() / n;
    if arg("fields", 0.0) > 0.0 {
        let k = &w.s.kinds;
        for (p, x) in k.plants.iter().enumerate() {
            if x.sow { let f = w.s.seed_food[p]; println!("   {}: homes that gather it {}, that hold 5 kg {}, squares where it lay {}, know to sow {}, plots {} ha {:.1} kcal/h {:.0} acts {:?}", x.name, w.homes().filter(|h| h.know.iter().any(|k| matches!(k.way, Way::Get(people::mind::Src::Part(j)) if j as usize == w.s.seed_part[p]) && w.s.now - k.last < 8 && k.good > 0.05)).count(), w.homes().filter(|h| h.food[f] > 5.0).count(), w.sq.iter().filter(|s| w.s.now - s.spilt[p] < 8).count(), w.homes().filter(|h| h.know.iter().any(|k| k.way == Way::Field(p as u8))).count(),
                { let v: Vec<&people::home::Plot> = w.homes().flat_map(|h| &h.plots).filter(|x| x.plant == p as u8).collect(); v.len() }, w.homes().flat_map(|h| &h.plots).filter(|x| x.plant == p as u8).map(|x| x.ha).sum::<f32>(),
                { let v: Vec<f32> = w.homes().flat_map(|h| &h.plots).filter(|x| x.plant == p as u8 && x.n > 0).map(|x| x.rate).collect(); v.iter().sum::<f32>() / v.len().max(1) as f32 },
                (0..5).map(|b| w.homes().flat_map(|h| &h.plots).filter(|x| x.plant == p as u8 && x.acts >> b & 1 == 1).count()).collect::<Vec<_>>()); }
        }
    }
    if arg("fields", 0.0) > 0.0 {
        // What each way of working a field really brought, and how many do it.
        let mut c: std::collections::BTreeMap<u8, (u32, f32, f32, f32, f32)> = Default::default();
        for h in w.homes() { for x in &h.plots { if x.n > 1 {
            let g = &w.sq[h.sq as usize].patches[x.at as usize];
            let e = c.entry(x.acts).or_default();
            e.0 += 1; e.1 += x.rate; e.2 += x.ha; e.3 += g.stood; e.4 += h.speed[nature::things::Task::Dig as usize];
        } } }
        for (a, (n, r, ha, kg, dig)) in c { if n >= 5 { println!("       {n:5} fields ({ha:6.1} ha, {:4.0} kg on each ha, digging {:.2}), {:5.0} kcal an hour: {}", kg / ha, dig / n as f32, r / n as f32, (0..5).filter(|b| a >> b & 1 == 1).map(|b| people::ground::GROUND[b]).collect::<Vec<_>>().join(", ")); } }
    }
    println!("year {y:5} {sec:6.1}s people {p:6} homes {n:5} squares {:4} | born {:5} died {:5} moved {:5} | fed {:.2} spare {:.2} cold {:.2} kcal/h {:5.0} field {:.2} | get {:.1} use {:.1} make {:.1} prep {:.1} field {:.1} keep {:.1} ideas {:.1} words {:.1} | designs {} stuffs {}",
        w.sq.iter().filter(|s| !s.homes.is_empty()).count(), w.log.born, w.log.died, w.log.moved, f(&|h| h.fed), f(&|h| h.spare), f(&|h| h.cold), w.log.kcal / w.log.food_hours.max(1.0), w.log.field / w.log.kcal.max(1.0),
        count(&|k| matches!(k, Way::Get(_))), count(&|k| matches!(k, Way::Use(..))), count(&|k| matches!(k, Way::Make(_))), count(&|k| matches!(k, Way::Prep(..))), count(&|k| matches!(k, Way::Field(_))), count(&|k| matches!(k, Way::Keep(_))),
        f(&|h| h.ideas.len() as f32), f(&|h| h.ideas.iter().filter(|i| i.deep > 0).count() as f32), w.s.nature.t.list.len(), w.s.nature.m.stuffs.len());
    let d = &w.log.deals;
    let g = &w.s.groups;
    println!("       hunger filled by others {:.2} | took {} answered {} hit {} killed {} gave {} | agreements kept {} broken {} said {} agreed {} | groups {} largest {:?} (homes, squares, sentences, parts, height {})", d.filled / d.lack.max(1.0), d.took, d.answered, d.hit, d.killed, d.gave, d.kept, d.broke, d.said, d.agreed, g.len(),
        g.values().map(|g| (g.homes, g.squares, g.says.len(), g.parts)).max().unwrap_or_default(), g.keys().map(|k| height(w, *k, 0)).max().unwrap_or(0));
    let good = |k: usize, x: f32| w.sq.iter().filter(|s| s.done[k] > x).count();
    println!("       swaps {} things given {} | works: hours {:.0}, squares where some of it stands / half of it: {}", d.swaps, d.things, d.toil, (0..5).map(|k| format!("{} {}/{}", ["water", "bank", "paths", "fence", "pit"][k], good(k, 0.1), good(k, 0.5))).collect::<Vec<_>>().join(", "));
    if arg("says", 0.0) > 0.0 {
        let mut c: std::collections::BTreeMap<String, (u32, f32, u32)> = Default::default();
        for g in g.values() { for x in &g.says { if x.used > 0 { let e = c.entry(x.say.text()).or_default(); e.0 += g.homes; e.1 += x.kept; e.2 += 1; } } }
        let mut c: Vec<_> = c.into_iter().collect(); c.sort_by_key(|x| std::cmp::Reverse(x.1.0));
        for (t, (h, k, n)) in c.iter().take(arg("says", 0.0) as usize) { println!("       {h:5} homes in {n:4} groups, kept {:.2}: {t}", k / *n as f32); }
    }
}
/// How many groups lie above this one, at most.
fn height(w: &World, g: u64, n: u32) -> u32 {
    if n > 12 { return n; }
    w.s.groups.get(&g).map_or(n, |x| x.of.iter().map(|y| height(w, *y, n + 1)).max().unwrap_or(n + 1))
}
