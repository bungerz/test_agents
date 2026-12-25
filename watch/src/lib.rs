//! Reads a saved world and its record, and says how high it has climbed and which names fit what people do.
//! Only looks. The definitions are written down in docs/WHAT_COUNTS.md; change them there first.

pub mod record;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use trials::plan::{storeys, Book};
use world::acts::Try;
use world::ideas::ANY;
use world::pact::{Do, Much, Pact, Rule, When, Who};
use world::plan::BOUGHT;
use world::things::*;
use world::world::World;

/// How high a world stands, measured five ways.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Height {
    pub year: i32,
    pub people: u32,
    /// longest chain of things in use, and the thing on top
    pub storeys: u16,
    pub top: String,
    /// the highest storey on which at least 1 hearth in 100 has something, whatever it is
    #[serde(default)]
    pub tall: u16,
    pub ways: u32,
    pub layers: u32,
    /// people in the largest group that keeps its word
    pub as_one: u32,
    /// kcal a day for each person, beyond food
    pub energy: f32,
}

/// A name, whether it fits, and the numbers behind it.
#[derive(Clone, Debug, Serialize)]
pub struct Named {
    pub name: &'static str,
    pub fits: bool,
    pub how: String,
}

pub fn height(w: &mut World) -> Height {
    let mut h = Height { year: w.month / 12, ..Default::default() };
    let y = w.log.years.last().cloned().unwrap_or_default();
    h.people = w.alive().map(|x| x.who.len() as u32).sum();
    h.ways = y.ways;
    let (s, top, depth) = chain(w);
    h.storeys = s;
    let mut most: Vec<u16> = w.alive().map(|x| x.gear.iter().filter(|g| g.n >= 0.34).map(|g| g.d).chain(x.shared.iter().map(|y| y.1)).filter_map(|d| depth.get(d as usize).copied().filter(|d| *d < u16::MAX)).max().unwrap_or(0)).collect();
    most.sort_unstable_by(|a, b| b.cmp(a));
    h.tall = most.get((most.len() / 100).max(3) - 1).copied().unwrap_or(0);
    h.top = if top == NONE { String::new() } else { w.n.name(top) };
    for p in w.pacts.iter().filter(|p| p.alive) {
        h.layers = h.layers.max(if acts(w, p) { layers(w, p) } else { 0 });
        if acts(w, p) {
            h.as_one = h.as_one.max(folk(w, p));
        }
    }
    // Wood gives about 4,000 kcal a kg. An hour of a grown animal's work is about 400.
    h.energy = (y.burned * 4000.0 + y.pulled) / (y.people.max(1) as f32 * 365.0);
    h
}

/// Does this group act as one? What they agreed on is more often done than not, and it is more than talk: at least one hour in
/// a hundred of all their work went into it over the last year.
pub fn acts(w: &World, p: &Pact) -> bool {
    let sum = |i: usize| p.kept.iter().map(|k| k[i]).sum::<f32>();
    let hands: f32 = p.folk.iter().map(|&x| w.hearths[x as usize].hands).sum();
    p.alive && sum(0) > sum(1) && p.did >= 0.01 * hands * 270.0 * 12.0
}
pub fn folk(w: &World, p: &Pact) -> u32 {
    p.folk.iter().map(|&x| w.hearths[x as usize].who.len() as u32).sum()
}
pub fn layers(w: &World, p: &Pact) -> u32 {
    // A group over another one is only a layer if it brings clearly more people together: half as many again.
    p.who.iter().filter(|m| m.group).map(|m| { let q = &w.pacts[m.slot as usize]; layers(w, q) + (p.folk.len() * 2 >= q.folk.len() * 3) as u32 }).max().unwrap_or(1)
}

/// The longest necessary chain among things in use: its length, the thing on top, and the storey of every design.
pub fn chain(w: &mut World) -> (u16, DesignId, Vec<u16>) {
    let mut ways: BTreeMap<(u8, u32, u32, u32, u32, u8, u8, u8, u8), Try> = BTreeMap::new();
    let mut count: BTreeMap<DesignId, u32> = BTreeMap::new();
    let hearths = w.alive().count() as u32;
    for h in w.alive() {
        let mut seen: HashSet<DesignId> = HashSet::new();
        for g in h.gear.iter().filter(|g| g.n >= 0.34).map(|g| g.d).chain(h.shared.iter().map(|x| x.1)) {
            *count.entry(g).or_default() += 1;
            let mut todo = vec![g];
            while let Some(d) = todo.pop() {
                if d >= ANY || !seen.insert(d) {
                    continue;
                }
                let Ok(i) = h.plan.cost.binary_search_by_key(&d, |m| m.d) else { continue };
                let x = &h.plan.cost[i];
                if x.idea == BOUGHT {
                    continue;
                }
                let mut t = x.way;
                todo.extend([t.on, t.also, t.with, t.fuel]);
                if w.ideas.get(x.idea).work != 255 {
                    t.with = NONE;
                }
                ways.insert((t.act as u8, t.on, t.also, t.with, t.fuel, t.form as u8, t.size, t.joint as u8, t.air), t);
            }
        }
    }
    let mut book = Book::default();
    book.ways = ways.into_values().collect();
    // Going through the chain makes things in thought. None of them may stay behind in the world.
    let mark = w.n.mark();
    let mut depth = storeys(&mut w.n, &book, 0);
    w.n.undo(mark);
    depth.truncate(w.n.t.list.len());
    as_good(w, &mut depth);
    let need = (hearths / 100).max(3);
    let best = count.iter().filter(|x| *x.1 >= need).filter_map(|x| depth.get(*x.0 as usize).filter(|d| **d < u16::MAX).map(|d| (*d, *x.0))).max();
    let (s, d) = best.unwrap_or((0, NONE));
    (s, d, depth)
}

/// How fast each kind of work goes with it, and how good it is otherwise.
type Worth = ([f32; TASKS], [f32; 7]);
fn worth(w: &World, power: &Power, d: DesignId) -> Worth {
    let c = &w.n.t.get(d).can;
    let good = |g: usize| world::plan::good_for(c, g, world::facts::ALL_FACTS);
    (speeds(c, world::facts::ALL_FACTS, power, true), [good(0), good(1), good(2), good(3), c.shine.max(c.clear), c.life, w.n.t.months(d)])
}
fn does_as_well(simple: &Worth, other: &Worth) -> bool {
    (0..TASKS).all(|t| other.0[t] <= HANDS[t] * 1.02 || simple.0[t] >= 0.95 * other.0[t]) && (0..7).all(|k| simple.1[k] >= 0.9 * other.1[k])
}

/// A thing stands no higher than a simpler one of the same kind that does everything as well.
/// Whoever cuts a mat with a very exact machine has an exact mat, but would live no worse with a rough one.
fn as_good(w: &World, depth: &mut [u16]) {
    let mut kinds: BTreeMap<DesignId, Vec<DesignId>> = BTreeMap::new();
    for d in 0..depth.len() {
        if depth[d] < u16::MAX && !w.n.t.is_bulk(d as DesignId) {
            kinds.entry(w.n.t.kin(d as DesignId)).or_default().push(d as DesignId);
        }
    }
    let all = Power { beasts: 1.0, water: 100.0, wind: 5.0, fire: 0.03 };
    // Something put onto a thing that makes it no better is no storey more.
    for d in 0..depth.len() {
        if depth[d] == u16::MAX {
            continue;
        }
        let parts = match w.n.t.get(d as DesignId).shape {
            world::things::Shape::Joined { a, b, .. } => [a, b],
            _ => continue,
        };
        let me = worth(w, &all, d as DesignId);
        for p in parts {
            if depth[p as usize] < depth[d] && does_as_well(&worth(w, &all, p), &me) {
                depth[d] = depth[p as usize];
            }
        }
    }
    for v in kinds.values_mut().filter(|v| v.len() > 1) {
        v.sort_by_key(|&d| depth[d as usize]);
        let can: Vec<Worth> = v.iter().map(|&d| worth(w, &all, d)).collect();
        for i in (1..v.len()).rev() {
            if let Some(j) = (0..i).find(|&j| does_as_well(&can[j], &can[i])) {
                depth[v[i] as usize] = depth[v[j] as usize];
            }
        }
    }
}

/// Is there something that follows when the word is broken, done by someone other than the one who suffered?
fn follows(r: &Rule) -> bool {
    matches!(r.when, When::Broken | When::Harmed) && matches!(r.act, Do::Take | Do::Hit | Do::DriveOut | Do::Shun)
}
fn kept(p: &Pact, i: usize) -> bool {
    p.kept[i][0] > 4.0 * p.kept[i][1] && p.kept[i][0] > 0.2
}
/// Revenge on strangers who rob one of us is not law: something of what they promised each other has to be broken.
fn has_law(w: &World, p: &Pact) -> bool {
    folk(w, p) >= 50 && w.month - p.born > 25 * 12 && p.rules.iter().enumerate().any(|(i, r)| r.when == When::Broken && follows(r) && r.who != Who::Sufferer && kept(p, i)) && p.rules.iter().any(|r| !follows(r))
}

/// They work together on things for others, others really gave something for them, and it is shared out.
fn works_for_others(p: &Pact) -> bool {
    !p.forced && p.folk.len() >= 5 && p.came_in >= 100.0
        && p.rules.iter().enumerate().any(|(i, r)| r.act == Do::Make && kept(p, i))
        && p.rules.iter().enumerate().any(|(i, r)| r.act == Do::Give && r.who == Who::Heap && r.whom != Who::Stranger && kept(p, i))
}
/// Do at least half of the hearths have a parent, child, brother or sister at another hearth of the group?
fn mostly_kin(w: &World, p: &Pact) -> bool {
    let mut of: BTreeMap<u32, HashSet<u32>> = BTreeMap::new();
    for &x in &p.folk {
        for &i in &w.hearths[x as usize].who {
            let q = &w.people[i as usize];
            for id in [q.id, q.mother, q.father] {
                if id != world::people::NOBODY {
                    of.entry(id).or_default().insert(x);
                }
            }
        }
    }
    let near: HashSet<u32> = of.values().filter(|s| s.len() > 1).flatten().copied().collect();
    2 * near.len() >= p.folk.len()
}

/// Which names fit this year. `far`: stuffs in use that nobody can fetch from where they live.
pub fn names(w: &mut World) -> Vec<Named> {
    // Looking round a square makes people's picture of it new. Watching must not do that, so it is put back below.
    let before = w.places.clone();
    let mut out = vec![];
    let y = w.log.years.last().cloned().unwrap_or_default();
    let all = w.alive().count().max(1) as f32;
    let people: u32 = w.alive().map(|h| h.who.len() as u32).sum();
    let mut say = |name: &'static str, fits: bool, how: String| out.push(Named { name, fits, how });
    say("storing", y.stored >= 0.10, format!("{:.0}% of food was stored", 100.0 * y.stored));
    say("farming", y.sown >= 0.05, format!("{:.0}% of food from sown ground", 100.0 * y.sown));
    say("herding", y.kept >= 0.05, format!("{:.0}% of food from kept animals", 100.0 * y.kept));
    // Where many live, and what they live from.
    let mut at: BTreeMap<u16, (u32, f32)> = BTreeMap::new();
    for h in w.alive() {
        let e = at.entry(h.sq).or_default();
        e.0 += h.who.len() as u32;
        if h.got_food > 0.5 * 792_000.0 * h.mouths {
            e.1 += h.who.len() as f32;
        }
    }
    let big = at.values().copied().max_by_key(|x| x.0).unwrap_or((0, 0.0));
    say("village", big.0 >= 100, format!("most people in one square: {}", big.0));
    say("town", at.values().any(|x| x.0 >= 1000 && x.1 >= 0.25 * x.0 as f32), format!("{} people, {:.0}% of them fed mostly by others", big.0, 100.0 * big.1 / big.0.max(1) as f32));
    say("city", at.values().any(|x| x.0 >= 10_000 && x.1 >= 0.25 * x.0 as f32), String::new());
    let fed = w.alive().filter(|h| h.got_food > 0.5 * 792_000.0 * h.mouths).count() as f32;
    say("crafts for others", fed >= 0.02 * all, format!("{:.1}% of hearths get half their food from others for work or things; {:.1}% of all food", 100.0 * fed / all, 100.0 * y.from_others));
    // Stone and metal from far away.
    let far = {
        let ids: Vec<(u16, Vec<DesignId>)> = w.alive().map(|h| (h.sq, h.gear.iter().filter(|g| g.n >= 0.34).map(|g| g.d).collect())).collect();
        let mut near: BTreeMap<u16, HashSet<u32>> = BTreeMap::new();
        let mut n = 0;
        for (sq, gear) in ids {
            let known = near.entry(sq).or_insert_with(|| w.place(sq).stuffs.iter().map(|s| *s as u32).collect());
            let stones: HashSet<u32> = w.n.m.raw.iter().map(|r| r.stuff as u32).collect();
            if gear.iter().any(|&d| pieces(w, d).iter().any(|s| stones.contains(s) && !known.contains(s))) {
                n += 1;
            }
        }
        n as f32
    };
    say("trade over distance", far >= 0.05 * all, format!("{:.1}% of hearths use a stone or metal that does not occur within 26 km", 100.0 * far / all));
    // One thing that everyone takes.
    let mut best = (0u32, NONE, 0usize, 0.0f32, 0.0f32);
    for (&d, p) in &w.log.last_pays {
        let kinds = w.log.last_deals.keys().filter(|k| k.1 == world::deal::Good::Thing(d)).count();
        let other = p[1] as f32 / p[0].max(1) as f32;
        // Money is taken by people who have no use for it, only to pass it on.
        let score = if kinds >= 5 && other >= 0.5 && 2 * p[2] >= p[0] { p[0] + 1_000_000 } else { p[0] };
        if score > best.0 {
            best = (score, d, kinds, other, p[2] as f32 / p[0].max(1) as f32);
        }
    }
    let times = best.0 % 1_000_000;
    say("money", best.0 > 1_000_000 && times >= 50, if best.1 == NONE { "nothing is given in return".into() } else { format!("most often given in return: {} ({times} times, for {} kinds of things, {:.0}% by people who had it from others, {:.0}% to people who had no use for it themselves)", w.n.name(best.1), best.2, 100.0 * best.3, 100.0 * best.4) });
    // Words people live by.
    let live: Vec<Pact> = w.pacts.iter().filter(|p| p.alive).cloned().collect();
    let within = |f: &dyn Fn(&Pact) -> bool| -> f32 {
        let mut s: HashSet<u32> = HashSet::new();
        for p in &live {
            if f(p) {
                s.extend(&p.folk);
            }
        }
        s.len() as f32
    };
    let leave = within(&|p| p.rules.iter().enumerate().any(|(i, r)| r.act == Do::Leave && r.whom != Who::Stranger && kept(p, i)) && p.rules.iter().any(|r| follows(r) || r.who == Who::Doer));
    let said = within(&|p| p.rules.iter().any(|r| r.act == Do::Leave && r.whom != Who::Stranger));
    say("respect for what others have", leave >= 0.25 * all, format!("{:.0}% of hearths agreed to leave others' things alone; {:.0}% where it is kept and breaking it has a cost", 100.0 * said / all, 100.0 * leave / all));
    let law = live.iter().filter(|p| has_law(w, p)).count();
    say("law", law > 0, format!("{law} groups of 50 people or more, {:.0}% of hearths", 100.0 * within(&|p| has_law(w, p)) / all));
    let trib: Vec<&Pact> = live.iter().filter(|p| p.forced && w.month - p.born > 120 && p.first.and_then(|f| p.who.get(f as usize)).map_or(false, |m| m.tally > 100.0)).collect();
    say("tribute", !trib.is_empty(), format!("{} groups that began under threat and are 10 years old, in {} of them the first one gains 100 hours a year", live.iter().filter(|p| p.forced && w.month - p.born > 120).count(), trib.len()));
    let works = w.works.iter().map(|x| x.iter().cloned().fold(0.0, f32::max)).fold(0.0, f32::max);
    say("common work", y.built >= 1000.0, format!("{:.0} hours last year; the biggest work holds {works:.0} hours", y.built));
    let come: Vec<u32> = live.iter().filter(|p| p.first.is_some() && p.rules.iter().any(|r| r.act == Do::Obey) && p.rules.iter().enumerate().any(|(i, r)| r.act == Do::Come && kept(p, i))).map(|p| grown(w, p)).collect();
    say("army", come.iter().any(|x| *x >= 100), format!("{} groups who have stood by each other of late under a first one, the largest with {} grown people", come.len(), come.iter().max().unwrap_or(&0)));
    let state = live.iter().filter(|p| folk(w, p) >= 1000 && acts(w, p) && layers(w, p) >= 3 && p.first.is_some() && has_law(w, p) && p.rules.iter().enumerate().any(|(i, r)| matches!(r.when, When::Each(_)) && matches!(r.act, Do::Give | Do::Work) && matches!(r.whom, Who::First | Who::Heap) && kept(p, i))).count();
    let largest = live.iter().map(|p| folk(w, p)).max().unwrap_or(0);
    say("state", state > 0, format!("largest group: {largest} of {people} people; most layers: {}", live.iter().map(|p| layers(w, p)).max().unwrap_or(0)));
    // Marks: the largest crowd that uses the same signs, first those that can count with them, then those that can say anything.
    let mut hands: BTreeMap<u32, [u32; 3]> = BTreeMap::new();
    for h in w.alive().filter(|h| h.hand != 0) {
        let can = world::marks::can_say(h.signs, h.facts);
        let e = hands.entry(h.hand).or_default();
        e[0] += (can[0] >= 1.0) as u32;
        if can[2] >= 1.0 {
            e[1] += 1;
            // Something they know how to do only because it stands there: it is in nobody's head at home.
            e[2] += h.notes.iter().any(|n| !h.who.iter().any(|&p| w.people[p as usize].ways.iter().any(|x| x.0 == *n))) as u32;
        }
    }
    let most = |i: usize| hands.values().map(|x| x[i]).max().unwrap_or(0);
    say("counting with marks", most(0) >= 20, format!("{} hearths use the same signs to count, of {} sets of signs", most(0), hands.len()));
    say("writing", hands.values().any(|x| x[1] >= 20 && x[2] >= 5), format!("{} hearths can put any thought into the same signs; at {} of them stands something that nobody there has in the head", most(1), most(2)));
    let firms: Vec<&Pact> = live.iter().filter(|p| works_for_others(p)).collect();
    let free: Vec<u32> = firms.iter().filter(|p| !mostly_kin(w, p)).map(|p| p.folk.len() as u32).collect();
    say("company", !free.is_empty(), format!("{} groups make things together for others and share what comes in; in {} most are not kin, the largest with {} hearths", firms.len(), free.len(), free.iter().max().unwrap_or(&0)));
    w.places = before;
    // Records of the last year outlive the people. Names do not.
    if people == 0 {
        out.iter_mut().for_each(|n| n.fits = false);
    }
    out
}

fn grown(w: &World, p: &Pact) -> u32 {
    p.folk.iter().map(|&x| w.hearths[x as usize].who.iter().filter(|&&i| (180..720).contains(&(w.month - w.people[i as usize].born))).count() as u32).sum()
}
/// All stuffs in a thing.
fn pieces(w: &World, d: DesignId) -> Vec<u32> {
    let mut out = vec![];
    let mut todo = vec![d];
    while let Some(d) = todo.pop() {
        match w.n.t.get(d).shape {
            Shape::Piece { stuff, .. } | Shape::Hollow { stuff, .. } => out.push(stuff as u32),
            Shape::Many { of, .. } => todo.push(of),
            Shape::Joined { a, b, .. } => todo.extend([a, b]),
            Shape::Shell { skin, frame, .. } => todo.extend([skin, frame].into_iter().filter(|x| *x < ANY)),
        }
    }
    out
}

/// Sentences that many live by and that fit none of the names.
pub fn unnamed(w: &World) -> Vec<(String, u32)> {
    let mut by: BTreeMap<Rule, HashSet<u32>> = BTreeMap::new();
    for p in w.pacts.iter().filter(|p| p.alive) {
        for (i, r) in p.rules.iter().enumerate() {
            let named = r.act == Do::Leave || follows(r) || matches!(r.much, Much::Same(_)) || r.act == Do::Come;
            if !named && kept(p, i) {
                by.entry(*r).or_default().extend(&p.folk);
            }
        }
    }
    let all = w.alive().count();
    let mut v: Vec<(String, u32)> = by.into_iter().filter(|x| x.1.len() * 20 >= all).map(|(r, s)| (r.say(), s.len() as u32)).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    v
}
