//! Is there room for it? Ways of living together that people on Earth have had, each set up by hand among real
//! families of a small world. A way passes if its sentences can be said and are then really lived by.
//! None of this counts as a result: it only shows that nothing in the code forbids it.

use world::pact::{Do, Much, Rule, What, When, Who};
use world::things::DesignId;
use world::world::World;

type Check = fn(&World, usize, &World) -> (bool, String);
pub struct Way {
    pub name: &'static str,
    pub rules: Vec<Rule>,
    pub forced: bool,
    /// something that must be seen in the world besides the sentences being kept
    pub also: Option<Check>,
}

fn r(when: When, who: Who, act: Do, much: Much, whom: Who) -> Rule {
    Rule { when, who, act, much, whom, what: What::Any }
}

pub fn ways(thing: DesignId) -> Vec<Way> {
    use Do::*;
    use Much::*;
    use When::*;
    use Who::*;
    let n = Tens(1);
    let w = |name, rules: Vec<Rule>| Way { name, rules, forced: false, also: None };
    let a = |name, rules: Vec<Rule>, also: Check| Way { name, rules, forced: false, also: Some(also) };
    let leave = r(Always, Who::Each, Leave, n, Who::Each);
    let hold = |what| Rule { what, ..r(Always, Who::Each, Keep, n, Stranger) };
    vec![
        w("sharing with whoever is hungry", vec![r(Lacking, Who::Each, Give, Lack, Sufferer)]),
        w("a common store", vec![r(When::Each(12), Who::Each, Give, Part(10), Heap), r(Lacking, Heap, Give, Lack, Sufferer)]),
        w("respect for what others have", vec![leave]),
        w("paying back double", vec![leave, r(Broken, Who::Each, Take, Same(4), Sufferer)]),
        w("a fine for the common store", vec![leave, r(Broken, Who::Each, Take, Tens(5), Heap)]),
        w("beating thieves", vec![leave, r(Broken, Who::Each, Hit, n, Doer)]),
        w("driving thieves out", vec![leave, r(Broken, Who::Each, DriveOut, n, Doer)]),
        w("shunning thieves", vec![leave, r(Broken, Who::Each, Shun, n, Doer)]),
        a("standing by each other", vec![r(Always, Who::Each, Come, n, Who::Each)], |w, g, _| { let p = &w.pacts[g]; let x = p.folk[0]; let s = w.sworn_to(x); (s > 0, format!("{s} would come")) }),
        a("keeping watch together", vec![r(When::Each(1), Who::Each, Watch, n, Who::Each)], |w, g, _| (w.pacts[g].watch > 0.0, format!("{:.0} hours of watch", w.pacts[g].watch))),
        w("a paid guard", vec![r(When::Each(1), First, Watch, Tens(6), Who::Each), r(When::Each(12), Rest, Give, Tens(2), First)]),
        w("the strongest is first", vec![r(When::Each(12), Who::Each, Name, Strongest, Who::Each), r(When::Each(12), Rest, Give, Part(20), First)]),
        w("the most trusted is first", vec![r(When::Each(12), Who::Each, Name, Trusted, Who::Each), r(When::Each(12), Rest, Give, Part(20), First)]),
        w("taking turns at being first", vec![r(When::Each(12), Who::Each, Name, Turns, Who::Each)]),
        w("the richest is first", vec![r(When::Each(12), Who::Each, Name, Richest, Who::Each)]),
        w("a council: everyone is asked", vec![r(When::Each(12), Who::Each, Work, n, Heap)]),
        a("one word for all", vec![r(Always, Rest, Obey, n, First), r(When::Each(1), Rest, Work, n, Heap)], |w, g, _| (w.pacts[g].first.is_some(), "there is a first one".into())),
        Way { name: "tribute under threat", rules: vec![r(When::Each(12), Rest, Give, Part(10), First)], forced: true, also: None },
        w("work owed to the first one", vec![r(When::Each(1), Rest, Work, Tens(2), First)]),
        a("building together", vec![r(When::Each(1), Who::Each, Work, Tens(2), Heap)], |w, _, b| { let x = |w: &World| w.log.years.iter().map(|y| y.built).sum::<f32>() + w.log.now.built; let d = x(w) - x(b); (d > 0.0, format!("{d:.0} hours built")) }),
        w("tax and sharing out", vec![r(When::Each(1), Who::Each, Give, Part(20), Heap), r(When::Each(3), Heap, Give, Part(5), Who::Each)]),
        w("tax in one kind of thing", vec![Rule { what: What::Thing(thing), ..r(When::Each(12), Who::Each, Give, Tens(1), Heap) }]),
        w("more from those who have more", vec![r(When::Each(12), More, Give, Part(5), Less)]),
        w("schooling", vec![r(When::Each(1), Who::Each, Teach, n, Who::Each)]),
        w("apprentices", vec![r(Comes, Who::Each, Teach, n, Sufferer), r(Comes, Sufferer, Give, Tens(2), First)]),
        w("a fee to come in", vec![r(Comes, Sufferer, Give, Tens(2), Heap)]),
        w("a gift for whoever comes", vec![r(Comes, Who::Each, Give, Tens(1), Sufferer)]),
        w("a fee to leave", vec![r(Goes, Who::Each, Take, Part(3), Heap)]),
        w("a part of what the dead leave, for all", vec![r(Dies, Sufferer, Give, Part(2), Heap)]),
        w("a part of what the dead leave, for the first one", vec![r(Dies, Sufferer, Give, Part(2), First)]),
        w("cover against robbery", vec![r(When::Each(12), Who::Each, Give, Part(10), Heap), r(Harmed, Heap, Give, Same(2), Sufferer)]),
        a("hunting ground of our own", vec![hold(What::Wild), r(Harmed, Who::Each, Hit, n, Doer)], claimed),
        a("ground of our own", vec![hold(What::Ground), r(Harmed, Who::Each, Take, Tens(5), Heap)], claimed),
        a("a workshop", vec![r(When::Each(1), Who::Each, Make, Tens(2), Heap)], sold),
        a("a company with shares", vec![r(When::Each(1), Who::Each, Make, Tens(3), Heap), r(When::Each(3), Heap, Give, Fair, Who::Each)], sold),
        a("a company with pay", vec![r(When::Each(1), Rest, Make, Tens(3), Heap), r(When::Each(1), Heap, Give, Tens(2), Rest), r(When::Each(12), Heap, Give, Part(2), First)], sold),
        a("secrets of the craft", vec![r(Always, Who::Each, Hush, n, Stranger), r(When::Each(1), Who::Each, Make, Tens(1), Heap)], |w, g, _| { let p = &w.pacts[g]; let x = p.folk[0]; let out = w.alive().find(|h| !p.folk.contains(&h.slot)).map(|h| h.slot); let y = out.map_or(false, |o| w.keeps_quiet(x, o)); (y, "strangers are not shown".into()) }),
        a("a meeting day", vec![r(When::Each(3), Who::Each, Meet, n, Who::Each)], |w, _, b| came(w, b)),
        a("a market day for all", vec![r(When::Each(3), Who::Each, Meet, n, Stranger)], |w, _, b| came(w, b)),
        a("following the first one to war", vec![r(Always, Rest, Come, n, First)], |w, g, _| { let p = &w.pacts[g]; let f = p.first.map_or(p.folk[0], |f| p.who[f as usize].slot); let s = w.sworn_to(f); (s > 0, format!("{s} would come")) }),
        w("a rule about who breaks rules", vec![r(When::Each(1), Who::Each, Work, Tens(1), Heap), r(Broken, First, Take, Tens(3), Heap)]),
    ]
}
fn claimed(w: &World, g: usize, _: &World) -> (bool, String) {
    let n = w.claim.iter().flatten().flatten().filter(|&&c| c == g as u32).count();
    (n > 0, format!("{n} squares kept, {} times others were seen there", w.log.years.iter().map(|y| y.crossed).sum::<u32>() + w.log.now.crossed))
}
fn sold(w: &World, _: usize, b: &World) -> (bool, String) {
    let x = |w: &World| w.log.years.iter().map(|y| y.sold_together).sum::<f32>() + w.log.now.sold_together;
    let d = x(w) - x(b);
    (d > 0.0, format!("{d:.0} hours' worth given out to others"))
}
fn came(w: &World, b: &World) -> (bool, String) {
    let x = |w: &World| w.log.years.iter().map(|y| y.came).sum::<u32>() + w.log.now.came;
    (x(w) > x(b), format!("{} came", x(w) - x(b)))
}

/// One way of living together in one scene: can it be said, does it work when people are willing, do they keep it up by themselves?
#[derive(Clone)]
pub struct Shown {
    pub name: String,
    pub said: bool,
    pub works: bool,
    pub own: bool,
    /// the occasion for it never came up
    pub never: bool,
}
struct Lived {
    ok: bool,
    /// some sentence never had an occasion
    never: bool,
    /// a sentence about wrongs, and nobody did wrong
    calm: bool,
    how: String,
}

/// Sets each of them up in the fullest square and lets five years pass, twice: once with people who do what was said
/// whenever they can (does it work at all?), once with people as they are (do they keep it up?).
pub fn room(start: &World, talk: bool) -> Vec<Shown> {
    let mut start = start.clone();
    let thing = start.alive().flat_map(|h| h.passed.iter().map(|p| p.d)).fold(std::collections::BTreeMap::new(), |mut m: std::collections::BTreeMap<u32, u32>, d| { *m.entry(d).or_default() += 1; m }).into_iter().max_by_key(|x| x.1).map_or(0, |x| x.0);
    // No other groups, and nobody speaks up: only the staged one is there.
    start.disband();
    start.knobs.mute = true;
    let all = ways(thing);
    let mut sum = vec![];
    let done: Vec<(bool, Lived, Lived)> = std::thread::scope(|s| {
        let start = &start;
        let all = &all;
        let jobs: Vec<_> = (0..4usize).map(|k| s.spawn(move || all.iter().enumerate().filter(|(i, _)| i % 4 == k).map(|(i, w)| (i, (w.rules.iter().all(|r| r.fits()), stage(start, w, true), stage(start, w, false)))).collect::<Vec<_>>())).collect();
        let mut v: Vec<_> = jobs.into_iter().flat_map(|j| j.join().unwrap()).collect();
        v.sort_by_key(|x| x.0);
        v.into_iter().map(|x| x.1).collect()
    });
    for (way, (said, a, b)) in all.iter().zip(done) {
        sum.push(Shown { name: way.name.to_string(), said, works: said && a.ok, own: said && b.ok, never: a.never });
        if talk {
            let word = |l: &Lived| if l.ok { if l.calm { "calm" } else { "yes " } } else if l.never { "none" } else { "NO  " };
            println!("{:<48} said {}  willing {} by themselves {} | {} | {}", way.name, if said { "yes" } else { "NO " }, word(&a), word(&b), a.how, b.how);
        }
    }
    sum
}

fn stage(start: &World, way: &Way, willing: bool) -> Lived {
    let mut w = start.clone();
    w.knobs.willing = willing;
    let sq = (0..w.here.len()).max_by_key(|&s| w.here[s].len()).unwrap();
    let who: Vec<u32> = w.here[sq].iter().copied().filter(|&x| w.hearths[x as usize].alive).collect();
    let inside = (who.len() * 4 / 5).max(3).min(who.len());
    let first = way.rules.iter().any(|r| r.who == Who::First || r.whom == Who::First || r.who == Who::Rest || r.act == Do::Obey);
    let g = w.found(who[..inside].iter().map(|&x| (false, x)).collect(), way.rules.clone(), if first { Some(0) } else { None }, [u32::MAX; 2], way.forced);
    let before = w.clone();
    let mut lived = vec![[0.0f32; 2]; way.rules.len()];
    let mut also = (false, String::new());
    let mut end = 60;
    for m in 0..60 {
        w.step();
        let p = &w.pacts[g as usize];
        if !p.alive {
            end = m;
            break;
        }
        for (i, r) in way.rules.iter().enumerate() {
            if let Some(j) = p.rules.iter().position(|x| x == r) {
                lived[i][0] = lived[i][0].max(p.kept[j][0]);
                lived[i][1] = lived[i][1].max(p.kept[j][1]);
            }
        }
        if let Some(f) = way.also {
            let now = f(&w, g as usize, &before);
            if now.0 || !also.0 {
                also = now;
            }
        }
        // Now and then someone comes and someone goes.
        if m % 6 == 3 {
            if let Some(&x) = who[inside..].iter().find(|&&x| w.hearths[x as usize].alive && !w.pacts[g as usize].folk.contains(&x)) {
                w.join(g, x);
            }
        }
        if m % 12 == 8 && w.pacts[g as usize].folk.len() > 4 {
            let x = *w.pacts[g as usize].folk.last().unwrap();
            w.go_out(g, x);
        }
    }
    let quiet = |r: &Rule| matches!(r.act, Do::Come | Do::Obey | Do::Keep | Do::Hush);
    // Sentences about wrongs wait for someone to do wrong.
    let rare = |r: &Rule| matches!(r.when, When::Broken | When::Harmed);
    let ok = way.rules.iter().zip(&lived).all(|(r, v)| quiet(r) || v[0] > 0.0 && v[0] > 0.2 * v[1] || rare(r) && v[1] == 0.0) && (way.also.is_none() || also.0);
    let calm = way.rules.iter().zip(&lived).any(|(r, v)| rare(r) && v[0] == 0.0);
    let kept: Vec<String> = way.rules.iter().zip(&lived).filter(|(r, _)| !quiet(r)).map(|(_, v)| format!("{:.1}/{:.1}", v[0], v[1])).collect();
    let never = way.rules.iter().zip(&lived).any(|(r, v)| !quiet(r) && v[0] == 0.0 && v[1] == 0.0);
    Lived { ok, never, calm, how: format!("{}{}{}", kept.join(" "), if also.1.is_empty() { String::new() } else { format!(", {}", also.1) }, if end < 60 { format!(", over after {end} months") } else { String::new() }) }
}
