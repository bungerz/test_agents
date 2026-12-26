//! The report writes itself, in plain words, from the book the world kept. It says what happened, what people did with
//! what, and what never came. It does not say what was needed for what: only `twins` can tell that.

use people::mind::Way;
use people::record::{name, steps, Event};
use people::together::{Act, Who};
use people::world::World;
use nature::senses::{without, USES, USE_NAMES};
use nature::things::{DesignId, NONE, TASKS};
use std::fmt::Write;

fn times(x: f32) -> String { if x >= 10.0 { format!("{x:.0} times") } else { format!("{x:.1} times") } }
/// "1 square", "2 squares"
fn many(n: u32, of: &str) -> String { if n == 1 { format!("1 {of}") } else { format!("{n} {of}s") } }
fn big(x: String) -> String { let mut c = x.chars(); c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str()) }
fn pct(x: f32) -> String { if x > 0.0 && x < 0.005 { "less than 1%".into() } else { format!("{:.0}%", 100.0 * x) } }

pub fn write(w: &World) -> String {
    let mut s = String::new();
    let b = &w.book;
    let n = &w.s.nature;
    let Some(p) = b.pages.last() else { return "Nothing was written down yet: let the world live at least ten years.".into() };
    let thing = |d: DesignId| if d == NONE { "bare hands".to_string() } else { n.name(d) };
    let _ = writeln!(s, "# World {} after {} years\n", w.s.seed, p.year);
    let _ = writeln!(s, "Program version {}. Land: {} x {} squares of 10 x 10 km. Written by the program itself; nobody checked the wording. What was needed for what is not in here: that takes a comparison (`twins`).\n", b.version, w.s.land.w, w.s.land.h);
    let hungry = 1.0 - p.fed;
    let _ = writeln!(s, "## In short\n");
    let _ = writeln!(s, "- **{} people** in {} homes, spread over {} squares.", p.people, p.homes, p.squares);
    let _ = writeln!(s, "- They work about {:.0} hours a year for each person, small children counted too. Of 1,000 people {:.0} die in a year. They miss {} of the food they need.", p.work, 1000.0 * p.died, pct(hungry));
    let _ = writeln!(s, "- An hour spent on getting food brings {:.0} kcal. {} of the food comes from fields.", p.kcal_hour, big(pct(p.field)));
    let _ = writeln!(s, "- {} groups live by an agreement that was needed more than three times and is kept. The largest of them has {} people.", p.groups, p.largest);
    let k: Vec<String> = (0..people::works::WORKS).filter(|&k| p.works[k] > 0).map(|k| format!("{} in {}", people::works::DOING[k], many(p.works[k], "square"))).collect();
    let _ = writeln!(s, "- Works that stay: {}.\n", if k.is_empty() { "none that is good for much".into() } else { k.join(", ") });

    let _ = writeln!(s, "## How it went\n\n| Year | People | Work, hours a year | Deaths of 1,000 | kcal an hour | From fields | Largest group | Hunger that others filled |\n|---|---|---|---|---|---|---|---|");
    let every = (b.pages.len() / 14).max(1);
    for (i, x) in b.pages.iter().enumerate() {
        if i % every != 0 && i + 1 != b.pages.len() { continue; }
        let _ = writeln!(s, "| {} | {} | {:.0} | {:.0} | {:.0} | {} | {} | {} |", x.year, x.people, x.work, 1000.0 * x.died, x.kcal_hour, pct(x.field), x.largest, pct(x.filled));
    }
    let _ = writeln!(s, "\n## What they found, in the order in which it spread\n");
    for (y, e) in &b.events {
        let _ = match e {
            Event::Thing { of, d, homes, instead } => writeln!(s, "- **Year {y}**, {}: {} ({homes} homes){}.", USE_NAMES[*of as usize], thing(*d), if *instead == NONE { String::new() } else if thing(*instead) == thing(*d) { ", a better one than before".into() } else { format!(", in place of {}", thing(*instead)) }),
            Event::Work { k, .. } => writeln!(s, "- **Year {y}**, for the first time good enough to help: {}.", people::works::DOING[*k as usize]),
            Event::Field { plant, homes } => writeln!(s, "- **Year {y}**: {homes} homes have sown {} and harvested it.", w.s.kinds.plants[*plant as usize].name),
            Event::Herd { kind, homes } => writeln!(s, "- **Year {y}**: {homes} homes keep {}.", w.s.kinds.beasts[*kind as usize].name),
            Event::Group { id, people, squares, parts } => writeln!(s, "- **Year {y}**: the {} are {people} people in {}{}.", name(*id), many(*squares, "square"), if *parts > 0 { format!(", with {} in them", many(*parts, "smaller group")) } else { String::new() }),
            Event::First { .. } => Ok(()),
            Event::Say { say, homes, by } => writeln!(s, "- **Year {y}**, {homes} homes keep to this, first said by {}: \"{}\"", name(*by), say.text()),
        };
    }
    let _ = writeln!(s, "\n## Whether new things keep coming\n\nCounted is every look of a thing, for one use, that at least ten homes had for the first time anywhere. Other stuff in the same form counts as new here.\n\n| Years | New | In use at the end of it |\n|---|---|---|");
    let first: Vec<(i32, usize, DesignId, u8)> = b.events.iter().filter_map(|(y, e)| if let Event::First { of, d, land } = e { Some((*y, *of as usize, *d, *land)) } else { None }).collect();
    for c in 0..(p.year + 99) / 100 { let _ = writeln!(s, "| {} to {} | {} | {} |", c * 100 + 1, (c * 100 + 100).min(p.year), first.iter().filter(|x| (x.0 - 1) / 100 == c).count(), b.pages.iter().filter(|x| (x.year - 1) / 100 == c).last().map_or(0, |x| x.kinds)); }
    if first.iter().any(|x| x.0 > 600) { let _ = writeln!(s, "\nAfter the year 600:\n"); for (y, u, d, land) in first.iter().filter(|x| x.0 > 600) { let _ = writeln!(s, "- new in {y}, {}: {}{}", USE_NAMES[*u], thing(*d), if p.lands.len() > 1 { format!(" (land {})", land + 1) } else { String::new() }); } }

    if p.lands.len() > 1 || p.crossed > 0.0 {
        let _ = writeln!(s, "\n## The lands and the sea\n\n| Year | People by land | Homes that can cross | Trips a year | Drowned a year |\n|---|---|---|---|---|");
        for (i, x) in b.pages.iter().enumerate() { if i % every == 0 || i + 1 == b.pages.len() { let _ = writeln!(s, "| {} | {} | {} | {:.1} | {:.2} |", x.year, x.lands.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(", "), pct(x.boats), x.crossed * x.people as f32, x.drowned * x.people as f32); } }
    }
    let _ = writeln!(s, "\n## How they do things now\n\n| What for | What most of them use | Better than bare hands |\n|---|---|---|");
    let homes: Vec<_> = w.homes().collect();
    let mut never = vec![];
    for u in 0..USES - 1 {
        let mut c: std::collections::BTreeMap<DesignId, u32> = Default::default();
        for h in &homes { if h.best[u] != NONE && h.speed[u] > without(u) * 1.05 { *c.entry(h.best[u]).or_default() += 1; } }
        let all: u32 = c.values().sum();
        if all == 0 || (all as f32) < homes.len() as f32 * 0.02 { never.push(USE_NAMES[u]); continue; }
        let (d, k) = c.iter().max_by_key(|x| (*x.1, std::cmp::Reverse(*x.0))).map(|x| (*x.0, *x.1)).unwrap();
        let _ = writeln!(s, "| {} | {} ({} of the homes that have something for it) | {} |", USE_NAMES[u], thing(d), pct(k as f32 / all as f32), times(p.better[u]));
    }
    // The longest way to a thing that is in daily use by many.
    let mut best: Option<(usize, DesignId, Vec<DesignId>, usize)> = None;
    for u in 0..TASKS {
        for h in homes.iter().filter(|h| h.best[u] != NONE && h.work[u] > 5.0).take(40) {
            let mut out = vec![];
            let k = steps(w, h, h.best[u], &mut out);
            if best.as_ref().map_or(true, |b| k > b.0) { best = Some((k, h.best[u], out, u)); }
        }
    }
    if let Some((k, d, out, u)) = best {
        let _ = writeln!(s, "\nThe longest way to a thing that somebody uses every day ({}): {} steps to {}. On the way: {}. A long way is not a good way: whether it is worth it shows only when it is taken away.", USE_NAMES[u], k, thing(d), out.iter().skip(1).take(10).map(|x| thing(*x)).collect::<Vec<_>>().join("; "));
    }

    let _ = writeln!(s, "\n## What they agreed on\n");
    let mut c: std::collections::BTreeMap<String, (u32, f32, u32, i32, u64)> = Default::default();
    for g in w.s.groups.values() { for x in &g.says { if x.used > 3 { let e = c.entry(x.say.text()).or_insert((0, 0.0, 0, x.since, x.by)); e.1 += x.kept; e.2 += 1; if x.since < e.3 { e.3 = x.since; e.4 = x.by; } } } }
    for h in w.homes() {
        let mut v: Vec<String> = h.social.of.iter().filter_map(|g| w.s.groups.get(g)).flat_map(|g| &g.says).filter(|x| x.used > 3).map(|x| x.say.text()).collect();
        v.sort(); v.dedup();
        for t in v { if let Some(e) = c.get_mut(&t) { e.0 += 1; } }
    }
    let mut c: Vec<_> = c.into_iter().collect();
    c.sort_by_key(|x| std::cmp::Reverse(x.1.0));
    if c.is_empty() { let _ = writeln!(s, "Nothing."); }
    let (all, idle) = w.s.groups.values().flat_map(|g| &g.says).fold((0, 0), |a, x| (a.0 + 1, a.1 + (x.used == 0) as u32));
    if idle > 0 { let _ = writeln!(s, "Of {all} sentences that groups have agreed on, {idle} were never needed so far. They are not counted here.\n"); }
    for (t, (h, k, g, since, by)) in c.iter().take(12) { let _ = writeln!(s, "- {h} homes in {}, kept {} of the time, said since year {} (first by {}): \"{t}\"", many(*g, "group"), pct(k / *g as f32), since / 4, name(*by)); }
    let _ = writeln!(s, "\nOf the times that food was taken without asking, {} were followed by something that was agreed for such a case (one can be followed by several). For each person and year {:.2} takings and {:.4} killings.", pct(p.answered), p.took, p.killed);

    let _ = writeln!(s, "\n## What changes hands\n");
    let _ = writeln!(s, "For each 100 people and year: {:.1} swaps, {:.1} things given.", 100.0 * p.swaps, 100.0 * p.things);
    let top = b.pages.iter().max_by(|a, b| a.quarter.partial_cmp(&b.quarter).unwrap()).unwrap();
    let _ = writeln!(s, "\nFor things they gave away {} of the homes get at least a quarter of what they eat, and {} at least half. Most ever: {} in the year {}.\n", pct(p.quarter), pct(p.half), pct(top.quarter), top.year);
    let mut c: std::collections::BTreeMap<DesignId, (u32, u32, f32)> = Default::default();
    for h in &homes { for &(d, hours) in &h.social.passes {
        let e = c.entry(d).or_default();
        e.0 += 1; e.2 += hours;
        if !h.know.iter().any(|k| matches!(k.way, Way::Use(_, x) if x == d)) { e.1 += 1; }
    } }
    let mut c: Vec<_> = c.into_iter().collect();
    c.sort_by_key(|x| (std::cmp::Reverse(x.1.0), x.0));
    for (d, (k, idle, hours)) in c.into_iter().take(5) { let _ = writeln!(s, "- {}: {k} homes swapped one lately, for about {:.0} hours of work; {idle} of them know no use for it themselves", thing(d), hours / k as f32); }

    let _ = writeln!(s, "\n## Marks\n");
    let _ = writeln!(s, "{} of the homes have something with marks on it. For each 100 people and year they scratch {:.1} rows of marks, and {:.1} times a mark brings something to mind that whoever looks at it did not know.", big(pct(p.with_marks)), 100.0 * p.marked, 100.0 * p.read);
    // Two homes of one square that both have a mark for the same thing: is it the same mark?
    let mut parts: std::collections::BTreeMap<(u32, String), Vec<u16>> = Default::default();
    let mut spread: std::collections::BTreeMap<(u16, String), u32> = Default::default();
    for h in &homes { for x in &h.links { parts.entry((h.sq, format!("{:?}", x.part))).or_default().push(x.mark); *spread.entry((x.mark, format!("{:?}", x.part))).or_default() += 1; } }
    let (mut pairs, mut same) = (0u64, 0u64);
    for v in parts.values() { for i in 0..v.len() { for j in 0..i { pairs += 1; same += (v[i] == v[j]) as u64; } } }
    if pairs > 0 { let _ = writeln!(s, "\nWhen two homes of one square both have a mark for the same thing, it is the same mark in {} of the cases.", pct(same as f32 / pairs as f32)); }
    if let Some(((_, _), k)) = spread.iter().max_by_key(|x| *x.1) { let _ = writeln!(s, "\nThe mark that most agree on means the same to {}.", many(*k, "home")); }

    let _ = writeln!(s, "\n## The largest group\n");
    if let Some(g) = w.s.groups.get(&p.largest_id) {
        let _ = writeln!(s, "The {}, together since year {}: {} people in {} and {}, {} in it.{}", name(g.id), g.since / 4, g.people, many(g.homes, "home"), many(g.squares, "square"), many(g.parts, "smaller group"), if g.of.is_empty() { String::new() } else { format!(" It belongs to {} itself.", g.of.iter().map(|x| format!("the {}", name(*x))).collect::<Vec<_>>().join(" and ")) });
        for x in &g.says { let _ = writeln!(s, "- \"{}\" ({})", x.say.text(), if x.used == 0 { "never needed so far".into() } else { format!("needed {} times, kept {} of the time lately", x.used, pct(x.kept)) }); }
    } else { let _ = writeln!(s, "There is none, or it has just fallen apart."); }

    let _ = writeln!(s, "\n## One person\n");
    let mut owed: std::collections::BTreeMap<u64, (u32, f32)> = Default::default();
    for h in &homes { for t in &h.social.ties { if t.owe > 10.0 { let e = owed.entry(t.face).or_default(); e.0 += 1; e.1 += t.owe; } } }
    let said = |id: u64| w.s.groups.values().flat_map(|g| g.says.iter().map(move |x| (g.homes, x))).filter(|x| x.1.by == id && x.1.kept > 0.3).max_by_key(|x| x.0);
    if let Some((h, q)) = homes.iter().flat_map(|h| h.who.iter().map(move |q| (h, q))).max_by_key(|(h, q)| (owed.get(&q.id).map_or(0, |x| x.0), h.id, q.id)) {
        let (k, hours) = owed.get(&q.id).copied().unwrap_or_default();
        let _ = writeln!(s, "{} is {:.0} years old, a {}, and lives {}. {k} homes feel that they owe {} something, about {hours:.0} hours of work in all: more than anybody else alive.{}", name(q.id), q.age(w.s.now), if q.woman { "woman" } else { "man" }, if h.who.len() == 1 { "alone".to_string() } else { format!("with {}", many(h.who.len() as u32 - 1, "other")) }, if q.woman { "her" } else { "him" },
            said(q.id).map_or(String::new(), |x| format!(" {} homes live by a sentence {} said first: \"{}\"", x.0, if q.woman { "she" } else { "he" }, x.1.say.text())));
    }

    let _ = writeln!(s, "\n## What did not come\n");
    if !never.is_empty() { let _ = writeln!(s, "- Hardly anybody has anything of use for: {}.", never.join(", ")); }
    if p.field < 0.1 { let _ = writeln!(s, "- They do not live from fields: {} of the food.", pct(p.field)); }
    if !homes.iter().any(|h| h.know.iter().any(|k| matches!(k.way, Way::Keep(_)))) { let _ = writeln!(s, "- Nobody keeps animals."); }
    for k in 0..people::works::WORKS { if p.works[k] == 0 {
        let was = w.book.pages.iter().filter(|x| x.works[k] > 0).map(|x| x.year).collect::<Vec<_>>();
        let _ = match (was.first(), was.last()) { (Some(a), Some(b)) => writeln!(s, "- Nowhere any more: {} (it was good enough somewhere between the years {a} and {b}, then it fell apart).", people::works::DOING[k]), _ => writeln!(s, "- Nowhere: {}.", people::works::DOING[k]) };
    } }
    let kept: Vec<_> = w.s.groups.values().flat_map(|g| g.says.iter().filter(|x| x.kept > 0.5 && x.used > 10).map(move |x| (g, x))).collect();
    if !kept.iter().any(|x| x.1.say.toward == Who::Heap && x.1.say.act == Act::Give) { let _ = writeln!(s, "- No group really gives into a common heap."); }
    if !kept.iter().any(|x| x.1.say.act == Act::Toil) { let _ = writeln!(s, "- No group really keeps an agreement to work at something together."); }
    if p.largest < 1000 { let _ = writeln!(s, "- No group of 1,000 people."); }
    s
}
