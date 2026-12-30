//! What must hold before anybody is raised here.
use raised::{deeds::*, given::*, land::*, memory::*, plain::*, world::*};
use earth::luck::Luck;
fn food(w: &World) -> f64 { (0..w.things.len() as u32).filter(|x| w.things[*x as usize].at != At::Gone).map(|x| w.feeds(x) as f64).sum() }
/// Everybody does anything at all that comes to mind.
fn anyhow(w: &mut World, l: &mut Luck) { let mut all = vec![]; for i in 0..w.p.len() as u32 { if !w.p[i as usize].on || !w.acts(i) { continue; } let mut k = w.l.clone(); let v = w.comes_to_mind(&mut k, i); w.l = k; assert!(v.len() < COMES_TO_MIND); for x in &v { let d = w.deed_looks(i, i, x); assert!(d.iter().all(|x| x.is_finite() && x.abs() < 50.0), "{x:?} {d:?}"); } assert!(w.self_looks(i).iter().all(|x| x.is_finite() && x.abs() < 50.0)); if !v.is_empty() { all.push((i, v[l.below(v.len())].clone(), l.below(17) as u8)); } } w.acts_out(all); }

/// Food comes only from what grew, and goes only into bellies, into the ground, or bad.
#[test]
fn nothing_comes_from_nothing() {
    for seed in 1..=6u64 { let mut w = World::on(Country::new(seed, 5, Sort::Any), 1, How::default()); let mut l = Luck(seed); w.group(20); let mut had = food(&w);
        for _ in 0..192 { w.begins(); for k in 0..TURNS { let before = w.count.clone(); anyhow(&mut w, &mut l); let now = food(&w); let c = &w.count; let came = c.got - before.got + c.reaped - before.reaped; let went = c.ate - before.ate; assert!(now <= had + came - went + 1e-2 * (1.0 + had), "country {seed}: {had} + {came} - {went} became {now}"); let spoiled = w.count.spoiled; w.turn_ends(); let after = food(&w); if k == TURNS - 1 { assert!((now - after - (w.count.spoiled - spoiled)).abs() < 0.02 * (1.0 + now) + 1.0, "{now} {after}"); } had = after; } for p in w.p.iter().filter(|p| p.on) { assert!(p.hungry >= 0.0 && p.size > 0.0 && p.size <= 1.01); } } }
}
/// Every thing is in exactly one place, and nobody holds what isn't there.
#[test]
fn everything_is_somewhere() {
    let mut w = World::on(Country::new(3, 5, Sort::Usual), 2, How::default()); let mut l = Luck(9); w.group(20); for _ in 0..300 { w.begins(); for _ in 0..TURNS { anyhow(&mut w, &mut l); w.turn_ends(); let mut seen = vec![0; w.things.len()]; for p in &w.p { if !p.on { assert!(p.hands.is_empty()); } for x in &p.hands { seen[*x as usize] += 1; } } for c in &w.places { for x in &c.heaps { seen[*x as usize] += 1; } } for t in &w.things { if t.at != At::Gone { for x in &t.inside { seen[*x as usize] += 1; } } } for (k, t) in w.things.iter().enumerate() { assert_eq!(seen[k], (t.at != At::Gone) as i32, "thing {k} {:?}", t.at); } for (c, k) in w.places.iter().enumerate() { for q in &k.people { assert!(w.p[*q as usize].on && w.p[*q as usize].place as usize == c); } } } }
}
/// The same luck gives the same history.
#[test]
fn same_luck_same_history() { let run = || { let mut w = World::on(Country::new(5, 5, Sort::Any), 3, How::default()); w.group(18); for _ in 0..200 { w.plain_moment(Life::Feels); } (w.people(), format!("{:?}", w.count)) }; assert_eq!(run(), run()); }
/// How things look tells nothing about what they are good for: over many countries, looks and food have nothing to do with each other, and the same sort looks different in each.
#[test]
fn looks_tell_nothing() {
    let mut v: Vec<(f32, [f32; 8])> = vec![]; for seed in 200_000..200_060u64 { let c = Country::new(seed, 5, Sort::Usual); for k in 0..KINDS { v.push(((c.harms[k] > 0.0) as u8 as f32, c.looks(k as u16))); } } let n = v.len() as f32; for k in 0..8 { let (mx, my) = (v.iter().map(|x| x.0).sum::<f32>() / n, v.iter().map(|x| x.1[k]).sum::<f32>() / n); let c = v.iter().map(|x| (x.0 - mx) * (x.1[k] - my)).sum::<f32>() / (v.iter().map(|x| (x.0 - mx).powi(2)).sum::<f32>() * v.iter().map(|x| (x.1[k] - my).powi(2)).sum::<f32>()).sqrt(); assert!(c.abs() < 0.09, "{k}: {c}"); }
}
/// Another name for a person changes nothing of how a deed looks: no number of anybody is among what a brain gets.
#[test]
fn no_names_among_the_numbers() { let mut w = World::on(Country::new(7, 5, Sort::Usual), 1, How::default()); w.group(14); let q = w.p.iter().position(|p| p.size > 0.9).unwrap() as u32; let r = (0..w.p.len() as u32).rev().find(|r| *r != q && w.p[*r as usize].on).unwrap(); let x = Idea { verb: TAKE, to: To::Person(r), with: None, and: None, how: 0, hours: 0.1, seen: 0.0 }; let a = w.deed_looks(q, q, &x); let copy = w.p[r as usize].clone(); w.p.push(copy); let z = w.p.len() as u32 - 1; let mut k = w.p[q as usize].knows.iter().find(|k| k.who == r).unwrap().clone(); k.who = z; w.p[q as usize].knows.push(k); let y = Idea { to: To::Person(z), ..x }; assert_eq!(a, w.deed_looks(q, q, &y)); }
/// Whoever neither sees nor hears still remembers their own deeds and what was done to them, and nothing else.
#[test]
fn the_blind_know_only_themselves() { let mut w = World::on(Country::new(4, 5, Sort::Any), 1, How { sees: false, forgets: false }); let mut l = Luck(4); w.group(20); for _ in 0..60 { w.begins(); for _ in 0..TURNS { anyhow(&mut w, &mut l); w.turn_ends(); } } let mut n = 0; for p in w.p.iter().filter(|p| p.on) { for e in &p.mind.kept { n += 1; assert!(e.came[3] == 1.0 || e.came[4] == 1.0); assert!(e.came[3] == 1.0 || e.sound == 0); } } assert!(n > 0); }
/// From what was written down one can tell where everybody is, also those who were carried.
#[test]
fn what_is_told_is_where_they_went() { let mut w = World::on(Country::new(3, 5, Sort::Usual), 2, How::default()); w.told = Some(vec![]); let mut l = Luck(9); w.group(20); let mut at: std::collections::HashMap<i32, i32> = w.p.iter().enumerate().map(|(k, p)| (k as i32, p.place as i32)).collect(); let mut carried = 0; for _ in 0..100 { w.begins(); for _ in 0..TURNS { anyhow(&mut w, &mut l); w.turn_ends(); } for d in w.told.as_mut().unwrap().drain(..).collect::<Vec<_>>() { if d[1] == 0 { if let Some(c) = at.insert(d[2], d[4]) { assert_eq!(c, d[3]); } carried += !w.acts(d[2] as u32) as i32; } } for (k, p) in w.p.iter().enumerate() { assert_eq!(*at.entry(k as i32).or_insert(p.place as i32), p.place as i32, "person {k}"); } } assert!(carried > 0); }
/// Whoever has the same mother grew up together, at any age.
#[test]
fn brothers_and_sisters_grew_up_together() { let mut n = 0; for luck in 0..20 { let mut w = World::on(Country::new(3, 5, Sort::Usual), luck, How::default()); w.group(24); for i in 0..w.p.len() as u32 { for k in &w.p[i as usize].knows { let (a, b) = (w.p[i as usize].from, w.p[k.who as usize].from); if a != NONE && a == b { n += 1; assert!(k.grew); } } } } assert!(n > 0); }
/// Food in a vessel is missed as much as food in the hand.
#[test]
fn what_is_inside_is_missed() { let wrong = |held: bool| { let mut w = World::on(Country::new(3, 5, Sort::Usual), 1, How::default()); let c = w.land.start; let (a, b) = (w.grown_one(c, 300, true), w.grown_one(c, 300, false)); w.p[b as usize].hungry = 1.0; w.p[a as usize].skill[2] = 1e6; w.p[b as usize].ill = 9.0; let stick = w.stick; let pot = w.new_thing(stick, 1.0, 255, 0.0, if held { At::Hand(b) } else { At::Place(c) }, vec![b]); w.things[pot as usize].holds = 20.0; let food = w.n.kinds[12].food; w.new_thing(food, 5.0, 12, 0.0, At::In(pot), vec![b]); for _ in 0..200 { if w.holder(pot) != a { w.does(a, &Idea { verb: TAKE, to: To::Thing(pot), with: None, and: None, how: 0, hours: 0.1, seen: 0.0 }); } } assert_eq!(w.holder(pot), a); w.p[b as usize].wrong / w.p[b as usize].heart[8] }; assert!(wrong(true) > 10.0 * BARE && wrong(false) > 10.0 * BARE); }
/// Memory is empty after a month's end for those who forget, and never larger than a head.
#[test]
fn heads_are_small() { let mut w = World::on(Country::new(4, 5, Sort::Any), 1, How { sees: true, forgets: true }); let mut l = Luck(4); w.group(20); for t in 1..=48 { w.begins(); for _ in 0..TURNS { anyhow(&mut w, &mut l); w.turn_ends(); } for p in &w.p { assert!(p.mind.kept.len() <= KEPT); if t % MOMENTS == 0 { assert!(p.mind.kept.is_empty()); } } } let _ = DEED; }
/// No word for anything people make stands in the program.
#[test]
fn no_word_for_what_people_make() { let words = ["trade", "money", "price", "chief", "leader", "law", "vote", "state", "market", "tribe", "clan", "property", "owner", "king", "army", "tax", "debt", "marry", "marriage", "farmer", "merchant"]; for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() { let f = f.unwrap().path(); let s = std::fs::read_to_string(&f).unwrap().to_lowercase(); for w in s.split(|c: char| !c.is_alphabetic()) { assert!(!words.contains(&w), "{w} in {f:?}"); } } }
/// Whoever watches sees the deed with their own eyes: how close the one who does it feels to anybody isn't to be seen.
#[test]
fn nobody_reads_hearts() { let mut w = World::on(Country::new(6, 5, Sort::Usual), 1, How::default()); let c = w.land.start; let v: Vec<u32> = (0..3).map(|k| w.grown_one(c, 300, k == 0)).collect(); w.known(v[0], v[1]).dear = 0.77; let x = Idea { verb: PRESS, to: To::Person(v[1]), with: None, and: None, how: 0, hours: 0.1, seen: 0.0 }; w.begins(); w.feels_now(); w.acts_out(vec![(v[0], x, 0)]); let dear = |q: u32| w.p[q as usize].mind.kept.iter().map(|e| e.deed[42]).fold(0.0, f32::max); assert_eq!(dear(v[0]), 0.77); assert_eq!(dear(v[1]), 0.0); assert_eq!(dear(v[2]), 0.0); assert!(!w.p[v[2] as usize].mind.kept.is_empty()); }
/// Picking a small one up again and again brings nothing that holding it doesn't.
#[test]
fn holding_is_no_trick() { let mut w = World::on(Country::new(6, 5, Sort::Usual), 1, How::default()); let c = w.land.start; let a = w.grown_one(c, 300, true); let q = w.is_born(NONE, NONE, c); w.p[q as usize].carried = NONE; w.begins(); w.feels_now(); let x = Idea { verb: TAKE, to: To::Person(q), with: None, and: None, how: 0, hours: 0.1, seen: 0.0 }; assert_eq!(w.held(a), 0.0); let done = w.p[a as usize].heart[3]; w.acts_out(vec![(a, x, 0)]); assert!((w.p[a as usize].joy - done).abs() < 1e-6); let h = w.held(a); assert!(h > 0.0); w.turn_ends(); w.acts_out(vec![]); assert_eq!(w.held(a), h); }
/// Whoever stands there sees what somebody is at and can do the same, whatever it is. The blind can't.
#[test]
fn one_can_join_in() { for sees in [true, false] { let mut w = World::on(Country::new(6, 5, Sort::Usual), 1, How { sees, forgets: false }); let c = w.land.start; let v: Vec<u32> = (0..2).map(|k| w.grown_one(c, 300, k == 0)).collect(); w.known(v[1], v[0]).dear = 0.6; w.begins(); w.feels_now(); let to = w.next(c).find(|k| *k != c).unwrap();
    let mut l = Luck(3); for x in [Idea { verb: TAKE, to: To::Raw(0), with: None, and: None, how: 0, hours: LOOKS_FOR, seen: 0.0 }, Idea { verb: GO, to: To::Place(to, NONE), with: None, and: None, how: 0, hours: 0.5, seen: 0.0 }] { if x.verb == TAKE && w.places[c as usize].raw.is_empty() { continue; } let before = w.deed_looks(v[1], v[1], &x); assert_eq!(before[62], 0.0); w.acts_out(vec![(v[0], x.clone(), 0)]); w.turn_ends(); let u = w.comes_to_mind(&mut l, v[1]); let d = w.deed_looks(v[1], v[1], &x); if sees { assert!((d[62] - 1f32.ln_1p()).abs() < 1e-6 && d[63] > 0.5); assert!(u.iter().any(|y| y.verb == x.verb && if let (To::Place(a, _), To::Place(b, _)) = (y.to, x.to) { a == b } else { y.to == x.to })); } else { assert_eq!((d[62], d[63]), (0.0, 0.0)); } }
    w.turn_ends(); w.acts_out(vec![]); w.turn_ends(); assert!(w.doing.is_empty()); } }
/// Many people who do anything at all, in many countries, for a year: nothing breaks.
#[test]
fn whatever_they_do_it_holds() { let v: Vec<_> = (0..4u64).map(|k| std::thread::spawn(move || for s in 0..12 { let mut w = World::on(Country::new(300 + k * 100 + s, 5, Sort::Any), s, How::default()); w.group(24); let mut l = Luck(s); for _ in 0..192 { w.begins(); for _ in 0..TURNS { anyhow(&mut w, &mut l); w.turn_ends(); } if w.people() == 0 { break; } } })).collect(); for t in v { t.join().unwrap(); } }

/// Whoever brings something for many isn't robbed when they eat of it, as long as there is plenty; the last food gone does hurt, and all of it never more than half of the hunger it kept away.
#[test]
fn plenty_is_no_loss() {
    let wrong = |heap: f32, bites: usize| { let mut w = World::on(Country::new(3, 5, Sort::Usual), 1, How::default()); let c = w.land.start; let (a, b) = (w.grown_one(c, 300, true), w.grown_one(c, 300, false)); w.p[b as usize].hungry = 0.0; w.begins(); let food = w.n.kinds[12].food; let heap = heap * 1000.0 / food.get(earth::stuff::FEEDS); w.new_thing(food, heap, 12, 0.0, At::Place(c), vec![b]);
        for _ in 0..bites { w.p[a as usize].hungry = 2.0; w.p[a as usize].ate = 0.0; let y = w.places[c as usize].heaps[0]; w.does(a, &Idea { verb: PUT, to: To::Mouth, with: Some(y), and: None, how: 0, hours: 0.1, seen: 0.0 }); } w.p[b as usize].wrong / w.p[b as usize].heart[8] };
    assert_eq!(wrong(1000.0, 3), 0.0); let last = wrong(20.0, 1); assert!(last > 0.0 && last < DYING, "{last}");
}
/// A month of hunger taken from somebody in misery counts as much as from somebody who is well.
#[test]
fn relief_counts_at_every_depth() {
    let mut w = World::on(Country::new(3, 5, Sort::Usual), 1, How::default()); let c = w.land.start; let a = w.grown_one(c, 300, true); let mut at = |bad: f32| { w.p[a as usize].bad = bad; w.p[a as usize].joy = 0.0; w.good(a) };
    let (well, wretched) = (at(1.0) - at(3.0), at(30.0) - at(32.0)); assert!((well - wretched).abs() < 1e-5 && well > 0.0); assert!(at(WORST) == 0.0 && at(0.0) == 1.0);
}
/// Nothing is ever flat: in any moment of any life, if anything of what somebody suffers gets better, for themselves or for anybody they are close to, they feel it, however bad everything else is. (Of small things beside somebody starving only that they never feel worse: the difference is finer than these numbers are.)
#[test]
fn all_relief_is_felt() {
    let mut looked = [0usize; 7]; for seed in 1..=12u64 { let mut w = World::on(Country::new(seed, 5, Sort::Any), seed, How::default()); let mut l = Luck(seed); w.group(20);
        for t in 0..80 { w.begins(); for _ in 0..TURNS { let mut all = vec![]; for i in 0..w.p.len() as u32 { if !w.p[i as usize].on || !w.acts(i) { continue; } let v = w.comes_to_mind(&mut l, i); if !v.is_empty() { let k = l.below(v.len()); all.push((i, v[k].clone(), 0)); } } w.acts_out(all); w.turn_ends(); } if t % 4 != 0 { continue; }
            for i in 0..w.p.len() as u32 { if !w.p[i as usize].on || !w.acts(i) { continue; } let was = w.bad(i); let near: Vec<u32> = w.p[i as usize].knows.iter().filter(|k| k.dear > 0.5 && w.p[k.who as usize].on && w.p[k.who as usize].place == w.p[i as usize].place && w.close(i, k.who) > 0.3).map(|k| k.who).collect();
                for q in std::iter::once(i).chain(near) { for what in 0..5 { let p = w.p[q as usize].clone(); { let p = &mut w.p[q as usize]; match what { 0 => { if p.hungry < 0.2 { continue; } p.hungry -= 0.125; } 1 => { if p.hurt < 0.1 { continue; } p.hurt *= 0.5; } 2 => { if p.ill <= 0.0 { continue; } p.ill = 0.0; } 3 => { if p.cold < 0.5 { continue; } p.cold *= 0.2; } _ => { if p.alone < 0.2 { continue; } p.alone *= 0.5; } } } let better = was - w.bad(i); let least = if what > 0 { if was > 25.0 { -1e-9 } else { 1e-6 } } else { 1e-4 }; assert!(better > least, "seed {seed}, {i} feels {better} of {q}, what {what}, bad {was}, hungry {}", p.hungry); looked[what] += 1; if q != i { looked[5] += 1; } if p.hungry > 1.2 { looked[6] += 1; } w.p[q as usize] = p; } } } } }
    assert!(looked.iter().all(|n| *n > 20), "{looked:?}");
}

/// Hunting is as on Earth: somebody practised with a good edge brings something home on some 3 to 40 of 100 days alone, a beginner with bare hands hardly ever, and going together changes what each of them gets only a little. Whoever goes after the same animals at the same time is one party, whoever goes again later isn't two.
#[test]
fn hunting_is_as_on_earth() {
    let mut v = vec![]; for s in 1..=60 { let mut w = World::on(Country::new(s, 5, Sort::Any), 0, How::default()); w.group(12); w.begins(); let c = w.land.start; let m = w.month_of_year(); let all: Vec<(u16, usize)> = w.near(c).flat_map(|s| (0..w.places[s as usize].wild.len()).map(move |k| (s, k))).collect(); let day = |arm: f32, many: f32| all.iter().filter(|(s, k)| { let x = &w.places[*s as usize].wild[*k]; x.large && x.open[m] }).map(|(s, k)| w.brings(*s, *k, 8.0 * w.far(*s, c), many * arm, many)).fold(0.0, f32::max); v.push((day(4.0, 1.0), day(4.0, 8.0), day(0.4, 1.0))); }
    let mid = |k: usize| { let mut x: Vec<f32> = v.iter().map(|x| [x.0, x.1, x.2][k]).collect(); x.sort_by(f32::total_cmp); x[30] }; let (one, eight, new) = (mid(0), mid(1), mid(2)); assert!((0.03..0.4).contains(&one), "{one}"); assert!(eight > 0.4 * one && eight < 2.0 * one, "{eight} {one}"); assert!(new < 0.3 * one, "{new}");
    let mut w = World::on(Country::new(6, 5, Sort::Usual), 1, How::default()); let c = w.land.start; let who: Vec<u32> = (0..3).map(|k| w.grown_one(c, 300, k == 0)).collect(); let (s, k) = w.near(c).find_map(|s| w.places[s as usize].wild.iter().position(|x| x.large).map(|k| (s, k as u8))).unwrap(); let x = Idea { verb: TAKE, to: To::Wild(s, k), with: None, and: None, how: 0, hours: 1.0, seen: 1.0 }; w.begins();
    for n in [1, 1, 3] { w.acts_out(who[..n].iter().map(|i| (*i, x.clone(), 0)).collect()); assert_eq!(w.party.len(), 1); assert_eq!(w.party[0].2, n as f32); w.turn_ends(); }
}

/// One large catch in twenty tries counts for what it is, against a little each time; and it is still known after fifty tries.
#[test]
fn a_rare_catch_is_remembered() { use raised::memory::*; let mut m = Memory::default(); let e = |key: u64, kg: f32| Entry { key, deed: [0.0; DEED], came: { let mut c = [0.0; CAME]; c[1] = shown(1, kg); c }, sound: 0, turn: 0, n: 0.0 }; for k in 0..60 { m.keeps(e(1, if k == 5 || k == 25 || k == 45 { 40.0 } else { 0.0 })); m.keeps(e(2, 1.0)); } let of = |key: u64| m.kept.iter().find(|x| x.key == key).unwrap().came[1]; assert!((of(1) - shown(1, 2.0)).abs() < 0.02, "{}", of(1)); assert!(of(1) > of(2)); }
/// Strangers come only where somebody still lives and there is room, and never where nobody is asked to come.
#[test]
fn strangers_come_where_there_is_room() { for room in [0usize, 12] { let mut w = World::on(Country::new(5, 5, Sort::Any), 3, How::default()); w.group(4); w.room = room; for _ in 0..MOMENTS * 12 { w.plain_moment(raised::plain::Life::Together { knows: true }); } if room == 0 { assert_eq!(w.came, 0.0); } else { assert!(w.came >= 5.0, "{}", w.came); } } }
/// Whoever is too small to do anything has eyes all the same: when their hands can do something at last, they remember how those lived among whom they grew up. Not where nobody can see what others do.
#[test]
fn small_ones_watch() {
    for sees in [true, false] { let mut w = World::on(Country::new(3, 5, Sort::Usual), 1, How { sees, forgets: false }); let c = w.land.start; let m = w.grown_one(c, 300, true); let q = w.is_born(m, NONE, c); let mut l = Luck(1); assert!(!w.acts(q));
        for _ in 0..8 { w.begins(); for _ in 0..TURNS { let v = w.comes_to_mind(&mut l, m); let k = l.below(v.len().max(1)); let all = v.get(k).map(|x| (m, x.clone(), 0)).into_iter().collect(); w.acts_out(all); w.turn_ends(); } }
        let seen = w.p[q as usize].mind.kept.iter().filter(|e| e.came[3] == 0.0 && e.came[4] == 0.0).count(); assert_eq!(seen > 0, sees, "{seen}"); }
}
