//! Checks on whoever writes this program: people's rules must not stand in it.

const FILES: [&str; 2] = ["src", "../nature/src"];
const NEVER: &[&str] = &[
    "owner", "owns", "property", "leader", "ruler", "king", "chief", "tax", "tribute", "law", "crime", "court", "state", "country", "empire", "army", "soldier", "city", "money", "price", "market", "wage", "rent", "slave",
    "heir", "inherit", "company", "science", "priest", "religion", "writing", "alphabet", "letter", "letters", "library",
];

fn sources() -> Vec<(String, String)> {
    let mut v = vec![];
    for d in FILES {
        for f in std::fs::read_dir(d).unwrap() {
            let p = f.unwrap().path();
            if p.extension().map_or(false, |x| x == "rs") { v.push((p.display().to_string(), std::fs::read_to_string(&p).unwrap())); }
        }
    }
    assert!(v.len() > 10);
    v
}

#[test]
fn no_rule_of_people_stands_in_the_program() {
    let mut found = vec![];
    for (f, s) in sources() {
        for (i, line) in s.lines().enumerate() {
            for w in line.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
                // "laws of nature" are nature's.
                if NEVER.contains(&w) && !line.contains("laws of nature") && !line.contains("law of nature") && !line.contains("each property") { found.push(format!("{f}:{}: {}", i + 1, line.trim())); }
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

/// Everything about every home, to the last digit.
fn print(w: &people::world::World) -> Vec<String> {
    w.homes().map(|h| format!("{h:?}")).chain(w.s.groups.values().map(|g| format!("{g:?}"))).collect()
}

/// The same seed gives the same history, on one core or on four.
#[test]
fn one_core_and_four_give_the_same_history() {
    let live = |cores: usize| {
        rayon::ThreadPoolBuilder::new().num_threads(cores).build().unwrap().install(|| {
            let mut w = people::world::World::new(3, 16, 8, Default::default());
            for _ in 0..80 * 4 { w.season(); }
            print(&w)
        })
    };
    let (a, b) = (live(1), live(4));
    assert!(a == b);
}

/// A world that was saved and read again goes on as if nothing had happened.
#[test]
fn saving_changes_nothing() {
    let mut w = people::world::World::new(4, 16, 8, Default::default());
    for _ in 0..60 * 4 { w.season(); }
    let mut v = people::world::World::from_bytes(&w.bytes());
    for _ in 0..40 * 4 { w.season(); v.season(); }
    assert_eq!(w.people(), v.people());
    assert!(print(&w) == print(&v));
}

/// The same holds with wants that do not end, whole fires and asking around: one core or four, saved or not.
#[test]
fn wanting_making_and_asking_keep_history_the_same() {
    let opts = || people::world::Opts { please: true, whole: true, seek: true, hands: true, regard: true, ..Default::default() };
    let live = |cores: usize, saved: bool| rayon::ThreadPoolBuilder::new().num_threads(cores).build().unwrap().install(|| {
        let mut w = people::world::World::new(3, 16, 8, opts());
        for _ in 0..50 * 4 { w.season(); }
        // The wish to count for something is not saved yet and has to be said again.
        if saved { w = people::world::World::from_bytes(&w.bytes()); w.s.opts = opts(); }
        for _ in 0..30 * 4 { w.season(); }
        (w.homes().map(|h| h.social.earned).sum::<f32>(), print(&w))
    });
    let a = live(1, false);
    assert!(a == live(4, false) && a == live(4, true));
}

/// What nature gives and what people do never makes food out of nothing: no numbers that are not numbers, nothing below zero.
#[test]
fn numbers_stay_numbers() {
    let mut w = people::world::World::new(5, 16, 8, Default::default());
    for _ in 0..100 * 4 {
        w.season();
        for h in w.homes() {
            assert!(h.food.iter().all(|x| x.is_finite() && *x >= -0.01), "{:?}", h.food);
            assert!(h.social.ties.iter().all(|t| t.owe.is_finite()));
            assert!(h.ideas.iter().all(|i| i.w.is_finite()));
        }
    }
}

#[test]
fn whoever_uses_a_thing_finds_out_how_good_it_is() {
    use nature::things::TASKS;
    use people::mind::Way;
    // Several small worlds, so that enough things are in use to tell.
    let mut off: Vec<f32> = vec![];
    for seed in 5..9 {
        let mut w = people::world::World::new(seed, 16, 12, people::world::Opts::default());
        for _ in 0..80 * 4 { w.season(); }
        // Somebody told them all that everything is three times as good as it is.
        for q in &mut w.sq { for h in &mut q.homes { for k in &mut h.know { if let Way::Use(..) = k.way { k.v[0] *= 3.0; } } } }
        for _ in 0..3 * 4 { w.season(); }
        for h in w.homes() {
            // No new home has the same thing on its list twice.
            assert!((1..h.items.len()).all(|i| h.items[..i].iter().all(|x| x.d != h.items[i].d)), "{:?}", h.items);
            for k in &h.know {
                let Way::Use(u, d) = k.way else { continue };
                let u = u as usize;
                if u < TASKS && h.best[u] == d && h.work[u] > 10.0 { off.push(k.v[0] / h.speed[u]); }
            }
        }
    }
    off.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(off.len() > 30, "only {} things in use", off.len());
    let half = off[off.len() / 2];
    assert!(half < 1.2, "after three years of using it they still take it for {half} times as good as it is");
}

// Agreements: what counts as kept has to have happened.

use people::together::{Act, Group, News, Now, Said, Say, Table, Tally, What, Who, NOBODY, THEM};

/// Ten homes at one place. The first five have agreed on one thing. Everybody has as much to eat as `store` says (in seasons).
fn ten(say: Say, store: f32) -> (people::world::World, usize) {
    use nature::luck::Luck;
    let mut w = people::world::World::new(7, 8, 1, Default::default());
    for q in &mut w.sq { q.homes.clear(); }
    let i = (0..w.sq.len()).find(|&i| w.s.land.sq[i].land && !w.sq[i].place.raws.is_empty()).unwrap();
    let mut l = Luck::new(7, 0, 0, 40);
    for _ in 0..10 { w.new_home(i, &mut l); }
    let (now, fat) = (w.s.now, w.s.fat);
    let said = Said { say, by: 0, since: now, kept: 0.7, used: 1, from: 0, why: Default::default() };
    w.s.groups.insert(1, Group { id: 1, says: vec![said], since: now, homes: 5, ..Default::default() });
    { let sq = &mut w.sq[i]; for h in &mut sq.homes { people::craft::refresh(&w.s, &sq.place, h); } }
    for (k, h) in w.sq[i].homes.iter_mut().enumerate() {
        if k < 5 { h.social.of = vec![1]; }
        h.margin = 1000.0;
        h.social.time = 200.0;
        h.food = [0.0; people::home::FOODS];
        h.food[fat] = people::together::need(h, now) * store / h.kcal[fat].max(1.0);
    }
    // Here everybody does what was agreed, whatever it costs them.
    w.s.opts.obey = true;
    (w, i)
}
/// Something happens there. How many times did somebody do as agreed, and what is told of it?
fn then(w: &mut people::world::World, i: usize, what: What, by: usize, to: usize) -> (u32, usize) {
    let mut t = Tally::default();
    let l = nature::luck::Luck::new(7, w.s.now as u32, 1, 20);
    let sq = &mut w.sq[i];
    let mut news = vec![];
    Table::new(&w.s, &mut sq.homes, &mut sq.heaps, &mut news, &mut t, l).happens(Now { what, by, to, n: 200_000.0, gain: 0.0, loss: 50.0, deep: 0 });
    (t.kept, news.iter().filter(|n| matches!(n, News::Kept(..))).count())
}
fn say(when: What, who: Who, act: Act, toward: Who) -> Say { Say { when, by: 0, to: 0, who, who_is: 0, act, toward, toward_is: 0, much: 2 } }

#[test]
fn whoever_has_nothing_cannot_give() {
    let x = say(What::Hungry, Who::All, Act::Give, Who::Other);
    let (mut w, i) = ten(x, 1.0);
    let (kept, told) = then(&mut w, i, What::Hungry, NOBODY, 0);
    assert!(kept >= 4 && told == 1, "with full stores they give: {kept} {told}");
    let (mut w, i) = ten(x, 0.0);
    assert_eq!(then(&mut w, i, What::Hungry, NOBODY, 0), (0, 0));
}
#[test]
fn an_empty_heap_gives_nothing() {
    let (mut w, i) = ten(say(What::Hungry, Who::Heap, Act::Give, Who::Other), 1.0);
    w.sq[i].heaps.push((1, vec![]));
    assert_eq!(then(&mut w, i, What::Hungry, NOBODY, 0), (0, 0));
    let fat = w.s.fat;
    w.sq[i].heaps[0].1.push((fat, 100.0, 8000.0));
    assert_eq!(then(&mut w, i, What::Hungry, NOBODY, 0).1, 1);
}
#[test]
fn turning_away_from_strangers_means_something_and_happens_once() {
    let mut x = say(What::Took, Who::All, Act::Away, Who::Doer);
    x.by = THEM;
    let (mut w, i) = ten(x, 1.0);
    let (kept, told) = then(&mut w, i, What::Took, 7, 0);
    assert!(kept == 5 && told == 1, "{kept} {told}");
    let (now, thief) = (w.s.now, w.sq[i].homes[7].id);
    assert!(w.sq[i].homes[..5].iter().all(|h| h.social.shuns(thief, now) && !h.social.shuns(thief, now + 4)));
    // They already have nothing to do with them: the second time there is nothing more to do.
    assert_eq!(then(&mut w, i, What::Took, 7, 0), (0, 0));
}
/// A second thing agreed on for the same case is not forgotten because of the first.
#[test]
fn turning_away_does_not_end_the_matter() {
    let mut x = say(What::Took, Who::All, Act::Away, Who::Doer);
    x.by = THEM;
    let (mut w, i) = ten(x, 1.0);
    let mut y = w.s.groups[&1].says[0].clone();
    y.say = say(What::Took, Who::All, Act::Give, Who::Other);
    w.s.groups.get_mut(&1).unwrap().says.push(y);
    assert_eq!(then(&mut w, i, What::Took, 7, 0).1, 2);
}
/// People who are in groups can agree on something with people of other groups.
#[test]
fn people_of_several_groups_can_agree_on_something() {
    let mut w = people::world::World::new(6, 16, 12, Default::default());
    let mut wide = 0;
    for _ in 0..150 * 4 {
        w.season();
        wide = wide.max(w.s.groups.values().filter(|g| g.parts >= 2).count());
    }
    assert!(wide > 0, "no group ever had two smaller ones in it");
}
/// Homes on two shores in sight of each other. Whoever has something that floats goes over, nobody else does, and the
/// history is the same on one core and on four.
#[test]
fn only_what_floats_crosses_the_sea() {
    use nature::things::{Form, Task};
    let grow = |cores: usize, boats: bool| rayon::ThreadPoolBuilder::new().num_threads(cores).build().unwrap().install(|| {
        let mut w = people::world::World::new(181, 32, 0, people::world::Opts { lands: 4, ..Default::default() });
        let n = &mut w.s.nature;
        let bark = n.m.id("bark");
        let boat = (6..14).find_map(|size| { let d = n.piece(bark, Form::Vessel, size, 0, 0, 0); (n.t.get(d).speed[Task::Float as usize] >= 400.0).then_some(d) }).expect("a large vessel of bark floats");
        let i = (0..w.s.land.sq.len()).find(|&i| !w.s.land.across[i].is_empty()).unwrap();
        let j = w.s.land.across[i][0] as usize;
        let mut l = nature::luck::Luck::new(1, 2, 3, 4);
        for _ in 0..8 { w.new_home(i, &mut l); w.new_home(j, &mut l); }
        if boats { for h in w.sq[i].homes.iter_mut() {
            h.know.push(people::mind::Known::new(people::mind::Way::Use(Task::Float as u8, boat), 400.0, 0));
            h.add_item(boat, 1.0);
        } }
        for _ in 0..12 { w.season(); }
        (w.log.crossed, print(&w))
    });
    let (one, four) = (grow(1, true), grow(4, true));
    assert!(one.0 > 0);
    assert!(one.1 == four.1);
    assert_eq!(grow(4, false).0, 0);
}
/// Taking things away takes the swaps away too, and no group grows above what was set.
#[test]
fn what_is_taken_away_is_gone() {
    use people::world::Cut;
    let live = |cut: Cut| {
        let mut w = people::world::World::new(6, 16, 12, people::world::Opts { cut, ..Default::default() });
        let mut largest = 0;
        for _ in 0..100 * 4 { w.season(); largest = largest.max(w.s.groups.values().map(|g| g.homes).max().unwrap_or(0)); }
        (w.log.deals.swaps + w.log.deals.things, largest)
    };
    let (plain, few) = (live(Cut::default()), live(Cut { things: true, most: 6, ..Default::default() }));
    assert!(plain.0 > 0 && plain.1 > 6, "{plain:?}");
    assert!(few.0 == 0 && few.1 > 1 && few.1 <= 6, "{few:?}");
}
