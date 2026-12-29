//! What must hold before anybody is raised here.
use raised::{deeds::*, given::*, land::*, memory::*, plain::*, world::*};
use earth::luck::Luck;
fn food(w: &World) -> f64 { (0..w.things.len() as u32).filter(|x| w.things[*x as usize].at != At::Gone).map(|x| w.feeds(x) as f64).sum() }
/// Everybody does anything at all that comes to mind.
fn anyhow(w: &mut World, l: &mut Luck) { let mut all = vec![]; for i in 0..w.p.len() as u32 { if !w.p[i as usize].on || !w.acts(i) { continue; } let mut k = w.l.clone(); let v = w.comes_to_mind(&mut k, i); w.l = k; assert!(v.len() < COMES_TO_MIND); for x in &v { let d = w.deed_looks(i, x); assert!(d.iter().all(|x| x.is_finite() && x.abs() < 50.0), "{x:?} {d:?}"); } assert!(w.self_looks(i).iter().all(|x| x.is_finite() && x.abs() < 50.0)); if !v.is_empty() { all.push((i, v[l.below(v.len())].clone(), l.below(17) as u8)); } } w.acts_out(all); }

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
fn no_names_among_the_numbers() { let mut w = World::on(Country::new(7, 5, Sort::Usual), 1, How::default()); w.group(14); let q = w.p.iter().position(|p| p.size > 0.9).unwrap() as u32; let r = (0..w.p.len() as u32).rev().find(|r| *r != q && w.p[*r as usize].on).unwrap(); let x = Idea { verb: TAKE, to: To::Person(r), with: None, and: None, how: 0, hours: 0.1, seen: 0.0 }; let a = w.deed_looks(q, &x); let copy = w.p[r as usize].clone(); w.p.push(copy); let z = w.p.len() as u32 - 1; let mut k = w.p[q as usize].knows.iter().find(|k| k.who == r).unwrap().clone(); k.who = z; w.p[q as usize].knows.push(k); let y = Idea { to: To::Person(z), ..x }; assert_eq!(a, w.deed_looks(q, &y)); }
/// Whoever neither sees nor hears still remembers their own deeds and what was done to them, and nothing else.
#[test]
fn the_blind_know_only_themselves() { let mut w = World::on(Country::new(4, 5, Sort::Any), 1, How { sees: false, forgets: false }); let mut l = Luck(4); w.group(20); for _ in 0..60 { w.begins(); for _ in 0..TURNS { anyhow(&mut w, &mut l); w.turn_ends(); } } let mut n = 0; for p in w.p.iter().filter(|p| p.on) { for e in &p.mind.kept { n += 1; assert!(e.came[3] == 1.0 || e.came[4] == 1.0); assert!(e.came[3] == 1.0 || e.sound == 0); } } assert!(n > 0); }
/// Memory is empty after a month's end for those who forget, and never larger than a head.
#[test]
fn heads_are_small() { let mut w = World::on(Country::new(4, 5, Sort::Any), 1, How { sees: true, forgets: true }); let mut l = Luck(4); w.group(20); for t in 1..=48 { w.begins(); for _ in 0..TURNS { anyhow(&mut w, &mut l); w.turn_ends(); } for p in &w.p { assert!(p.mind.kept.len() <= KEPT); if t % MOMENTS == 0 { assert!(p.mind.kept.is_empty()); } } } let _ = DEED; }
/// No word for anything people make stands in the program.
#[test]
fn no_word_for_what_people_make() { let words = ["trade", "money", "price", "chief", "leader", "law", "vote", "state", "market", "tribe", "clan", "property", "owner", "king", "army", "tax", "debt", "marry", "marriage", "farmer", "merchant"]; for f in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() { let f = f.unwrap().path(); let s = std::fs::read_to_string(&f).unwrap().to_lowercase(); for w in s.split(|c: char| !c.is_alphabetic()) { assert!(!words.contains(&w), "{w} in {f:?}"); } } }
