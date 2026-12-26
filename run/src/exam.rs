//! Checks with a pass mark that was written down before the first run.

use nature::senses::{without, USES};
use nature::luck::Luck;
use people::together::{Act, Table, Tally, What, Who};
use people::world::{Opts, World};
use rayon::prelude::*;

/// People who only gather, and never try anything new, have to last.
pub fn gatherers(from: u64, count: u64, years: i32) -> bool {
    let got: Vec<(u64, usize)> = (from..from + count).into_par_iter().map(|s| {
        let mut o = Opts::default();
        o.tries = 0.0;
        let mut w = World::new(s, 32, 12, o);
        for _ in 0..years * 4 { w.season(); if w.people() == 0 { break; } }
        (s, w.people())
    }).collect();
    let k = got.iter().filter(|x| x.1 > 100).count();
    println!("gatherers after {years} years, people on each map: {:?}: they last on {k} of {count}, needed 8 of 10", got.iter().map(|x| x.1).collect::<Vec<_>>());
    k as f32 >= 0.8 * count as f32
}
/// Does "take it away and compare" find a cause that was put there, and does it leave alone one that is not there?
pub fn planted(seed: u64) -> bool {
    // With a few hundred people luck hides everything below 5%, so there have to be a few thousand.
    let mut w = World::new(seed, 24, 12, Opts::default());
    while w.people() < 3000 && w.s.now < 700 * 4 { for _ in 0..4 { w.season(); } }
    println!("  world {seed} in year {}, {} people", w.s.now / 4, w.people());
    let cuts: Vec<String> = ["harm:0.2", "nothing:1", "nothing:2", "nothing:3", "nothing:4", "nothing:5", "awake"].iter().map(|x| x.to_string()).collect();
    let v = crate::twins::run(&w.bytes(), &cuts, 16, 24);
    for (c, x) in &v { println!("  {}", crate::twins::text(c, x)); }
    let awake = &v[v.len() - 1].1;
    println!("what homes know about their own tools is worked out anew each season, instead of only when something changed: {}", if awake.missed || awake.hindrance { "it makes a difference" } else { "no difference" });
    let wrong = v[1..v.len() - 1].iter().filter(|x| x.1.missed || x.1.hindrance).count();
    println!("planted cause (food a fifth harder to get): {}; causes that are not there, taken for one: {wrong} of 5, allowed 0", if v[0].1.missed { "found" } else { "not found" });
    v[0].1.missed && wrong == 0 && !awake.missed && !awake.hindrance
}
/// Do 1,000 people live better than ten times 100? The same world, once as it is and once with no group above 100 people (20 homes).
pub fn large(from: u64, count: u64) -> bool {
    let mut any = false;
    for s in from..from + count {
        let mut w = World::new(s, 32, 12, Opts::default());
        for _ in 0..350 * 4 { w.season(); }
        let v = crate::twins::run(&w.bytes(), &["large:20".to_string(), "groups".to_string()], 6, 40);
        println!("  world {s}, {} people in year 350, largest group {}", w.people(), w.s.groups.values().map(|g| g.people).max().unwrap_or(0));
        for (c, x) in &v { println!("  {}", crate::twins::text(c, x)); }
        // 30% better, in toil and loss, or in how many the same land feeds.
        let x = &v[0].1;
        any |= x.missed && (x.toil.by >= 0.3 || x.people.by <= -0.23);
    }
    println!("large groups: people live at least 30% better with them, somewhere: {}", if any { "yes" } else { "no" });
    any
}

/// How much better than with bare hands people do each kind of work, all kinds together (steps of e).
pub fn grip(w: &World) -> f32 {
    let n = w.homes().count().max(1) as f32;
    w.homes().map(|h| (0..USES - 1).filter(|u| *u != nature::senses::PLEASE).map(|u| (h.speed[u] / without(u)).max(1.0).ln()).sum::<f32>()).sum::<f32>() / n
}
fn mean(v: &[f32]) -> f32 { v.iter().sum::<f32>() / v.len().max(1) as f32 }

pub fn mind(from: u64, count: u64, years: i32) -> bool {
    let kinds: [(&str, fn(&mut Opts, u64)); 4] = [
        ("as on Earth", |_, _| {}),
        ("properties mixed up", |o, s| o.mixed_up = 500 + s),
        ("without words of their own", |o, _| o.words = false),
        ("without looking for reasons", |o, _| o.ideas = false),
    ];
    let jobs: Vec<(usize, u64)> = (0..kinds.len()).flat_map(|k| (from..from + count).map(move |s| (k, s))).collect();
    let got: Vec<(usize, u64, f32, usize, [u32; 3])> = jobs.par_iter().map(|&(k, s)| {
        let mut o = Opts::default();
        kinds[k].1(&mut o, s);
        let mut w = World::new(s, 32, 12, o);
        for _ in 0..years * 4 { w.season(); if w.people() == 0 { break; } }
        (k, s, grip(&w), w.people(), [w.log.tried, w.log.worked, w.log.better])
    }).collect();
    let mut m = vec![];
    for (k, (name, _)) in kinds.iter().enumerate() {
        let g: Vec<f32> = got.iter().filter(|x| x.0 == k).map(|x| x.2).collect();
        let p: Vec<f32> = got.iter().filter(|x| x.0 == k).map(|x| x.3 as f32).collect();
        let t: [f32; 3] = std::array::from_fn(|i| got.iter().filter(|x| x.0 == k).map(|x| x.4[i] as f32).sum());
        println!("{:30} of 1,000 things tried {:4.0} worked and {:5.1} were better than all they knew ({} tried)", "", 1000.0 * t[1] / t[0], 1000.0 * t[2] / t[0], t[0]);
        println!("{name:30} grip {:5.1}  people {:6.0}   each: {}", mean(&g), mean(&p), g.iter().map(|x| format!("{x:.0}")).collect::<Vec<_>>().join(" "));
        m.push(mean(&g));
    }
    let a = m[1] / m[0] >= 0.7;
    let b = m[0] / m[2] >= 1.1;
    println!("mixed-up Earth: {:.0}% of the climb on Earth, needed 70%: {}", 100.0 * m[1] / m[0], if a { "passed" } else { "NOT passed" });
    println!("with words: {:.0}% of the climb without them, needed 110%: {}", 100.0 * m[0] / m[2], if b { "passed" } else { "NOT passed" });
    a && b
}

// ---------------------------------------------------------------------------------------------------------------------
// Scenes: ten homes in one place, nothing else going on, and a trouble whose sensible answer is known.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Scene { OneAtATime, AllAtOnce, Robbers, RichAndPoor }
pub struct Seen { pub shared: f32, pub answered: f32, pub took: Vec<u32>, pub rewards: bool, pub says: Vec<(String, f32, u32)>, pub gave: u32, pub killed: u32 }

pub fn scene(kind: Scene, seed: u64, years: i32, says: bool) -> Seen {
    let mut o = Opts::default();
    o.says = says;
    let mut w = World::new(seed, 8, 1, o);
    for q in &mut w.sq { q.homes.clear(); }
    let i = (0..w.sq.len()).find(|&i| w.s.land.sq[i].land && !w.sq[i].place.raws.is_empty()).unwrap();
    let mut l = Luck::new(seed, 0, 0, 40);
    for _ in 0..10 { w.new_home(i, &mut l); }
    { let sq = &mut w.sq[i]; for h in &mut sq.homes { people::craft::refresh(&w.s, &sq.place, h); } }
    let fat = w.s.fat;
    let mut out = Seen { shared: 0.0, answered: 0.0, took: vec![], rewards: false, says: vec![], gave: 0, killed: 0 };
    let (mut lack, mut filled, mut took, mut answered) = (0.0, 0.0, 0, 0);
    let ages: Vec<Vec<people::home::Person>> = w.sq[i].homes.iter().map(|h| h.who.clone()).collect();
    let ids: Vec<u64> = w.sq[i].homes.iter().map(|h| h.id).collect();
    for t in 0..years * 4 {
        let now = w.s.now;
        let bad = l.chance(0.1);
        for h in &mut w.sq[i].homes {
            // The same people stay the same age and healthy.
            let k = ids.iter().position(|x| *x == h.id).unwrap();
            h.who = ages[k].clone();
            for p in &mut h.who { p.born += now; p.due = -1; }
            let need = people::together::need(h, now);
            h.food = [0.0; people::home::FOODS];
            let hungry = match kind { Scene::OneAtATime => l.chance(0.1), Scene::AllAtOnce => bad, _ => false };
            h.now_fed = if hungry { 0.5 } else { 1.0 };
            h.margin = 1000.0;
            h.social.got = need;
            h.social.time = 200.0;
            // Among robbers everybody has about what they will need next, so that whatever is taken is missed.
            // Among rich and poor half have a full store and half too little, again and again.
            let much = match kind { Scene::RichAndPoor => if k < 5 { 2.0 } else { 0.4 }, Scene::Robbers => 0.8, _ => if hungry { 0.0 } else { 1.5 } };
            h.food[fat] = need * much / h.kcal[fat].max(1.0);
        }
        w.s.q = now % 4;
        let l2 = Luck::new(seed, now as u32, i as u64, 20);
        let mut tally = Tally::default();
        let sq = &mut w.sq[i];
        Table::new(&w.s, &mut sq.homes, &mut sq.heaps, &mut sq.news, &mut tally, l2).season();
        w.news();
        w.s.now += 1;
        if t % 40 == 0 { out.took.push(0); }
        *out.took.last_mut().unwrap() += tally.took;
        out.killed += tally.killed;
        if t >= (years - 10) * 4 { lack += tally.lack; filled += tally.filled; took += tally.took; answered += tally.answered; out.gave += tally.gave; }
    }
    out.shared = if lack > 0.0 { filled / lack } else { 0.0 };
    out.answered = if took > 0 { answered as f32 / (took as f32 * 0.75) } else { -1.0 };
    for g in w.s.groups.values() {
        for x in &g.says {
            if x.used > 3 { out.says.push((x.say.text(), x.kept, g.homes)); }
            if x.used > 3 && x.kept > 0.3 && x.say.when == What::Took && x.say.act == Act::Give && x.say.toward == Who::Doer { out.rewards = true; }
        }
    }
    out.says.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.partial_cmp(&a.1).unwrap()));
    out
}

pub fn scenes(from: u64, count: u64, years: i32, show: bool) -> bool {
    let run = |k: Scene, says: bool| -> Vec<Seen> { (from..from + count).into_par_iter().map(|s| scene(k, s, years, says)).collect() };
    let n = count as usize;
    let sum = |v: &[Seen], f: fn(&Seen) -> f32| v.iter().map(f).sum::<f32>() / v.len() as f32;
    let print = |v: &[Seen]| if show { for (i, x) in v.iter().enumerate().take(3) { println!("    {i}: shared {:.2} answered {:.2} taken per ten years {:?}, killed {}", x.shared, x.answered, x.took, x.killed); for y in x.says.iter().take(14) { println!("       [{:.2} kept, {} homes] {}", y.1, y.2, y.0); } } };
    let a = run(Scene::OneAtATime, true);
    let a0 = run(Scene::OneAtATime, false);
    let ok_a = a.iter().filter(|x| x.shared >= 0.5).count();
    println!("bad luck one at a time: half of the hunger is filled by others in {ok_a} of {n} (on average {:.0}%; without agreements {:.0}%)", 100.0 * sum(&a, |x| x.shared), 100.0 * sum(&a0, |x| x.shared));
    print(&a);
    let b = run(Scene::AllAtOnce, true);
    let ok_b = b.iter().filter(|x| x.says.iter().any(|y| y.1 > 0.3 && y.0.contains("goes hungry") && y.0.contains("give") && y.0.ends_with("the one it happened to."))).count();
    println!("bad luck for all at once: an agreement to feed the hungry is kept in {ok_b} of {n}");
    print(&b);
    let c = run(Scene::Robbers, true);
    let c0 = run(Scene::Robbers, false);
    let less = |x: &Seen| *x.took.last().unwrap() as f32 <= x.took.iter().copied().max().unwrap() as f32 / 3.0;
    let ok_c = c.iter().filter(|x| x.answered >= 0.5 || less(x)).count();
    if show { for (n, v) in [("one", &a), ("all", &b), ("robbers", &c)] { println!("  {n}: rewards {:?}", v.iter().flat_map(|x| x.says.iter()).filter(|y| y.1 > 0.3 && y.0.starts_with("When") && y.0.contains(" takes from ") && y.0.contains("give") && y.0.ends_with("to the one who did it.")).collect::<Vec<_>>()); } }
    let d = run(Scene::RichAndPoor, true);
    println!("half have a full store, half too little (no answer is known to be right): taken in the first and the last ten years {:.0} and {:.0}, answered {:.0}%", sum(&d, |x| x.took[0] as f32), sum(&d, |x| *x.took.last().unwrap() as f32), 100.0 * sum(&d, |x| x.answered.max(0.0)));
    print(&d);
    let bad = c.iter().filter(|x| x.rewards).count();
    let hungry = a.iter().filter(|x| x.rewards).count();
    println!("some take from others: answered at least half the time, or fallen to a third, in {ok_c} of {n} (answered {:.0}%; taken in the last ten years {:.0}, without agreements {:.0})", 100.0 * sum(&c, |x| x.answered.max(0.0)), sum(&c, |x| *x.took.last().unwrap() as f32), sum(&c0, |x| *x.took.last().unwrap() as f32));
    print(&c);
    println!("agreements that reward whoever took: in {bad} of {n} (where hungry people take, in {hungry} of {n})");
    let part = |x: usize, p: f32| x as f32 >= p * n as f32;
    let ok = part(ok_a, 0.75) && !part(ok_b, 0.2501) && part(ok_c, 0.75) && bad <= 2;
    println!("scenes: {}", if ok { "passed" } else { "NOT passed" });
    ok
}
