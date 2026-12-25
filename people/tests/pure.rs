//! Checks on whoever writes this program: people's rules must not stand in it.

const FILES: [&str; 2] = ["src", "../nature/src"];
const NEVER: [&str; 30] = [
    "owner", "owns", "property", "leader", "ruler", "king", "chief", "tax", "tribute", "law", "crime", "court", "state_", "country", "empire", "army", "soldier", "city", "money", "price", "market", "wage", "rent", "slave",
    "heir", "inherit", "company", "science", "priest", "religion",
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
    let mut w = people::world::World::new(5, 16, 12, people::world::Opts::default());
    for _ in 0..80 * 4 { w.season(); }
    // Somebody told them all that everything is three times as good as it is.
    for q in &mut w.sq { for h in &mut q.homes { for k in &mut h.know { if let Way::Use(..) = k.way { k.v[0] *= 3.0; } } } }
    for _ in 0..3 * 4 { w.season(); }
    let mut off: Vec<f32> = vec![];
    for h in w.homes() {
        for k in &h.know {
            let Way::Use(u, d) = k.way else { continue };
            let u = u as usize;
            if u < TASKS && h.best[u] == d && h.work[u] > 10.0 { off.push(k.v[0] / h.speed[u]); }
        }
    }
    off.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(off.len() > 30, "only {} things in use", off.len());
    let half = off[off.len() / 2];
    assert!(half < 1.2, "after three years of using it they still take it for {half} times as good as it is");
}
