//! Snapshots of a world for the page: what it looked like in one year, in numbers and plain words.

use crate::*;
use serde::{Deserialize, Serialize};
use world::facts::FACT_TEXT;
use world::log::Event;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Group {
    pub id: u32,
    pub born: i32,
    pub people: u32,
    pub hearths: u32,
    pub sq: u16,
    /// groups it is made of, and groups it is part of
    pub inside: Vec<u32>,
    pub above: Vec<u32>,
    pub forced: bool,
    pub first: bool,
    /// each sentence, and how often it is kept (percent, or -1 if it never came up)
    pub words: Vec<(String, i32)>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub height: Height,
    pub hearths: u32,
    pub born: u32,
    pub died: u32,
    pub starved: u32,
    pub killed: u32,
    pub raids: u32,
    pub taken: u32,
    pub facts: u32,
    /// share of food in percent: wild plants, wild animals, sown, kept animals; stored; from others in return for something
    pub food: [f32; 6],
    /// for each square where people live: square, people, ha sown, animals kept, hours in walls, roads and ditches, largest group
    pub land: Vec<(u16, u32, f32, f32, f32, f32, f32, u32)>,
    pub names: Vec<(bool, String)>,
    /// things most hearths have: name, percent of hearths, storey
    pub things: Vec<(String, u32, u16)>,
    /// given in return: name, times, kinds of things got for it, percent had from others, percent taken without own use
    pub pays: Vec<(String, u32, u32, u32, u32)>,
    pub groups: Vec<Group>,
    pub group_count: [u32; 4],
    pub unnamed: Vec<(String, u32)>,
    /// habits, as factors: a quarter of the hearths do less, half do less, three quarters do less
    pub habits: Vec<[f32; 3]>,
    /// percent of hearths that get half their food from others for work or things
    pub fed_by_others: f32,
}

/// Names as someone today would say them.
pub fn plain(name: &str) -> String {
    let mut s = String::new();
    let mut skip = false;
    for w in name.split(' ') {
        // Kinds of baked clay carry a number that says nothing to a reader.
        let bare = w.trim_start_matches('(').trim_end_matches(')');
        skip = bare.starts_with('#') && bare[1..].chars().all(|c| c.is_ascii_digit());
        if skip {
            let close = w.chars().filter(|c| *c == ')').count();
            s.push_str(&")".repeat(close));
            continue;
        }
        if !s.is_empty() {
            s.push(' ');
        }
        s.push_str(w);
    }
    let _ = skip;
    for (a, b) in [
        ("quenched carbon iron", "hardened steel"), ("hammered carbon iron", "steel"), ("carbon iron", "steel"), ("stone-hard baked clay", "stoneware"), ("soft baked clay", "soft pottery"), ("baked clay", "pottery"),
        ("fools gold copper stone", "golden copper ore"), ("green stone", "green copper ore"), ("heavy black tin stone", "tin ore"), ("red iron stone", "iron ore"), ("bog iron", "bog ore"), ("lead stone", "lead ore"), ("zinc stone", "zinc ore"),
        ("hard wood", "hardwood"), ("soft wood", "softwood"), ("hammered native copper", "beaten copper"), ("native copper", "raw copper"), ("bast fibre", "bast"),
    ] {
        s = s.replace(a, b);
    }
    s
}

pub fn snapshot(w: &mut World) -> Snapshot {
    let height = height(w);
    let (_, _, depth) = chain(w);
    let y = w.log.years.last().cloned().unwrap_or_default();
    let mut s = Snapshot { hearths: y.hearths, born: y.born, died: y.died, starved: y.starved, killed: y.killed, raids: y.raids, taken: y.taken, facts: y.facts, height, ..Default::default() };
    let b = &w.log.last_brought;
    let sum = |i: usize| b.iter().map(|x| x[i]).sum::<f64>();
    let all = (0..4).map(sum).sum::<f64>().max(1.0);
    let p = |x: f64| (x / all * 1000.0).round() as f32 / 10.0;
    s.food = [p(sum(0)), p(sum(1)), p(sum(2)), p(sum(3)), (y.stored * 1000.0).round() / 10.0, (y.from_others * 1000.0).round() / 10.0];
    let mut at: BTreeMap<u16, (u32, f32)> = BTreeMap::new();
    for h in w.alive() {
        let e = at.entry(h.sq).or_default();
        e.0 += h.who.len() as u32;
        e.1 += h.herd.iter().map(|x| x.n).sum::<f32>();
    }
    let mut ha: BTreeMap<u16, f32> = BTreeMap::new();
    for q in &w.patches {
        if q.ha > 0.0 && q.idle < 24 {
            *ha.entry(q.sq).or_default() += q.ha;
        }
    }
    let mut live: Vec<&Pact> = w.pacts.iter().filter(|p| p.alive).collect();
    live.sort_by_key(|p| (std::cmp::Reverse(folk(w, p)), p.id));
    for (&q, &(n, beasts)) in &at {
        let mut inside: BTreeMap<u32, u32> = BTreeMap::new();
        for p in live.iter().take(40) {
            for &x in &p.folk {
                if w.hearths[x as usize].sq == q {
                    *inside.entry(p.id).or_default() += w.hearths[x as usize].who.len() as u32;
                }
            }
        }
        let top = inside.iter().filter(|x| *x.1 * 4 >= n).max_by_key(|x| folk(w, live.iter().find(|p| p.id == *x.0).unwrap())).map_or(0, |x| *x.0);
        let k = w.works[q as usize];
        s.land.push((q, n, ha.get(&q).copied().unwrap_or(0.0).round(), beasts.round(), k[0].round(), k[1].round(), k[2].round(), top));
    }
    s.names = names(w).into_iter().map(|n| (n.fits, n.how)).collect();
    let mut count: BTreeMap<DesignId, u32> = BTreeMap::new();
    for h in w.alive() {
        for g in h.gear.iter().filter(|g| g.n >= 0.34) {
            *count.entry(g.d).or_default() += 1;
        }
    }
    let hearths = s.hearths.max(1);
    let mut v: Vec<(u32, DesignId)> = count.into_iter().filter(|x| !w.n.t.is_bulk(x.0)).map(|(d, c)| (c, d)).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    s.things = v.iter().take(12).map(|&(c, d)| (plain(&w.n.name(d)), c * 100 / hearths, depth.get(d as usize).copied().filter(|x| *x < u16::MAX).unwrap_or(0))).collect();
    let mut v: Vec<(&u32, &[u32; 3])> = w.log.last_pays.iter().collect();
    v.sort_by(|a, b| b.1[0].cmp(&a.1[0]).then(a.0.cmp(b.0)));
    s.pays = v.iter().take(5).map(|(&d, p)| {
        let kinds = w.log.last_deals.keys().filter(|k| k.1 == world::deal::Good::Thing(d)).count() as u32;
        (plain(&w.n.name(d)), p[0], kinds, 100 * p[1] / p[0].max(1), 100 * p[2] / p[0].max(1))
    }).collect();
    let live: Vec<&Pact> = {
        let mut v: Vec<&Pact> = w.pacts.iter().filter(|p| p.alive).collect();
        v.sort_by_key(|p| (std::cmp::Reverse(folk(w, p)), p.id));
        v
    };
    s.groups = live.iter().take(12).map(|p| Group {
        id: p.id, born: p.born / 12, people: folk(w, p), hearths: p.folk.len() as u32, sq: p.sq, forced: p.forced, first: p.first.is_some(),
        inside: p.who.iter().filter(|m| m.group).map(|m| m.id).collect(),
        above: p.above.iter().map(|&a| w.pacts[a as usize].id).collect(),
        words: p.rules.iter().zip(&p.kept).map(|(r, k)| (r.say(), if k[0] + k[1] < 0.1 { -1 } else { (100.0 * k[0] / (k[0] + k[1])).round() as i32 })).collect(),
    }).collect();
    let mut sworn: HashSet<u32> = HashSet::new();
    for p in &live {
        sworn.extend(&p.folk);
    }
    s.group_count = [live.len() as u32, live.iter().filter(|p| p.who.iter().any(|m| m.group)).count() as u32, live.iter().filter(|p| p.forced).count() as u32, 100 * sworn.len() as u32 / hearths];
    s.unnamed = unnamed(w).into_iter().take(8).collect();
    s.habits = (0..world::habits::HABITS).map(|x| {
        let mut v: Vec<f32> = w.alive().map(|h| h.way_of(x)).collect();
        v.sort_unstable_by(|a, b| a.partial_cmp(b).unwrap());
        [0.25, 0.5, 0.75].map(|p: f32| (v.get((v.len() as f32 * p) as usize).copied().unwrap_or(1.0) * 100.0).round() / 100.0)
    }).collect();
    s.fed_by_others = (1000.0 * w.alive().filter(|h| h.got_food > 0.5 * 792_000.0 * h.mouths).count() as f32 / hearths as f32).round() / 10.0;
    s
}

/// A way of making something and the ways it came from.
#[derive(Clone, Debug, Serialize)]
pub struct Node {
    pub id: u32,
    pub text: String,
    pub year: i32,
    pub sq: u16,
    pub by: &'static str,
    pub peak: u32,
    pub from: Vec<u32>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Land {
    pub w: usize,
    pub h: usize,
    pub side_km: f32,
    /// by square: is land, height in m, warmth in C, rain in mm, river in m3/s, open ground 0 to 1, soil 0 to 1.2
    pub squares: Vec<(u8, i32, i32, i32, f32, f32, f32)>,
    /// rare stones: name and squares
    pub stones: Vec<(String, Vec<u16>)>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Record {
    pub seed: u64,
    pub names: Vec<&'static str>,
    pub land: Land,
    pub years: Vec<Snapshot>,
    /// facts of nature: text, year first noticed, by trying or by seeing
    pub facts: Vec<(String, i32, bool)>,
    pub ideas: Vec<Node>,
    /// ideas to begin reading from: name of the thing, idea
    pub tops: Vec<(String, u32)>,
    /// every year: people, born, died, died hungry
    pub people: Vec<(i32, u32, u32, u32, u32)>,
    /// sicknesses that killed most: animal it came from, first and last year, how many had it, how many died
    pub ills: Vec<(String, i32, i32, u32, u32)>,
    /// first year in which signs could say how many, who and what, anything (-1: never)
    pub marks: [i32; 3],
}

pub fn finish(w: &mut World, years: Vec<Snapshot>) -> Record {
    let mut first: BTreeMap<u8, (i32, bool)> = BTreeMap::new();
    for (m, _, e) in &w.log.events {
        if let Event::Noticed { fact, by_try, .. } = e {
            first.entry(*fact).or_insert((*m, *by_try));
        }
    }
    let mut facts: Vec<(String, i32, bool)> = first.into_iter().map(|(f, (m, t))| (FACT_TEXT[f as usize].to_string(), m / 12, t)).collect();
    facts.sort_by_key(|x| x.1);
    // Family trees of what is in use now.
    let mut count: BTreeMap<DesignId, (u32, u32)> = BTreeMap::new();
    for h in w.alive() {
        for g in h.gear.iter().filter(|g| g.n >= 0.34 && !w.n.t.is_bulk(g.d)) {
            if let Ok(i) = h.plan.cost.binary_search_by_key(&g.d, |m| m.d) {
                let idea = h.plan.cost[i].idea;
                if idea != BOUGHT {
                    let e = count.entry(g.d).or_insert((0, idea));
                    e.0 += 1;
                }
            }
        }
    }
    let mut v: Vec<(u32, DesignId, u32)> = count.into_iter().map(|(d, (c, i))| (c, d, i)).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let tops: Vec<(String, u32)> = v.iter().take(40).map(|x| (plain(&w.n.name(x.1)), x.2)).collect();
    let mut want: BTreeMap<u32, u8> = BTreeMap::new();
    let mut todo: Vec<(u32, u8)> = tops.iter().map(|x| (x.1, 0)).collect();
    while let Some((i, deep)) = todo.pop() {
        if (i as usize) < w.ideas.list.len() && want.get(&i).map_or(true, |d| *d > deep) && deep < 30 {
            want.insert(i, deep);
            todo.extend(w.ideas.get(i).from.iter().map(|&f| (f, deep + 1)));
        }
    }
    let ideas = want.keys().map(|&i| {
        let x = *w.ideas.get(i);
        Node { id: i, text: plain(&w.ideas.say(&w.n, i)), year: x.month / 12, sq: x.sq, by: match x.origin { world::ideas::Origin::Tried => "tried", _ => "copied wrongly" }, peak: x.peak, from: x.from.iter().copied().filter(|f| (*f as usize) < w.ideas.list.len()).collect() }
    }).collect();
    let l = &w.land;
    let rare = ["native copper", "green stone", "fools gold copper stone", "heavy black tin stone", "red iron stone", "bog iron", "gold grains", "lead stone", "rock salt", "flint", "obsidian", "coal"];
    let stones = rare.iter().filter_map(|n| {
        let r = w.n.m.raw.iter().position(|r| w.n.m.get(r.stuff).name == *n)? as u16;
        Some((plain(n), (0..l.sq.len()).filter(|&i| l.stones[i].iter().any(|d| d.raw == r)).map(|i| i as u16).collect::<Vec<_>>()))
    }).filter(|x| !x.1.is_empty()).collect();
    let land = Land { w: l.w, h: l.h, side_km: 5.0, stones, squares: l.sq.iter().map(|s| (s.land as u8, s.height as i32, s.warm.round() as i32, s.rain.round() as i32, (s.river * 10.0).round() / 10.0, (s.open * 100.0).round() / 100.0, (s.soil * 100.0).round() / 100.0)).collect() };
    let names = names(w).iter().map(|n| n.name).collect();
    let mut ill: BTreeMap<u32, (u32, i32, i32, u32, u32)> = BTreeMap::new();
    let mut marks = [-1; 3];
    for (m, _, e) in &w.log.events {
        match e {
            Event::Sickness { id, beast, cases, dead, .. } => {
                let x = ill.entry(*id).or_insert((*beast, m / 12, m / 12, 0, 0));
                (x.2, x.3, x.4) = (m / 12, *cases, *dead);
            }
            Event::Marks { said, .. } if (1..=3).contains(said) => {
                for s in &mut marks[..*said as usize] {
                    if *s < 0 { *s = m / 12; }
                }
            }
            _ => {}
        }
    }
    let mut ills: Vec<_> = ill.into_values().map(|x| (w.k.beasts.get(x.0 as usize).map_or(String::new(), |b| b.name.to_string()), x.1, x.2, x.3, x.4)).collect();
    ills.sort_by(|a, b| b.4.cmp(&a.4).then(a.1.cmp(&b.1)));
    ills.truncate(8);
    let people = w.log.years.iter().map(|y| (y.year, y.people, y.born, y.died, y.starved)).collect();
    Record { seed: w.seed, names, land, years, facts, ideas, tops, people, ills, marks }
}

pub fn write(r: &Record, path: &str) {
    std::fs::write(path, serde_json::to_string(r).unwrap()).unwrap();
}
