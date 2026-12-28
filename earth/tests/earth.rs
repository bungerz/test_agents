//! Are these Earth's laws? Things that were measured on Earth, worked out by the laws with Earth's own stuffs. This is the only thing any number in here was fitted to.
//! Run with: cargo test --release -p earth -- --nocapture
use earth::{body::*, flow::*, land::earth, stuff::*};

fn like(base: usize, hard: f32, tough: f32, stands: f32) -> Stuff { let mut s = earth(base); s.x[HARD] = stretch(HARD, hard); s.x[TOUGH] = stretch(TOUGH, tough); s.x[STANDS] = stretch(STANDS, stands); s }

#[test]
fn what_was_measured_on_earth() {
    let (clay, wood, stalk, hide, seed) = (earth(0), earth(3), earth(4), earth(5), earth(9));
    let flint = like(1, 250.0, 0.05, 1500.0); let steel = like(2, 2000.0, 40.0, 1450.0); let brick = like(1, 25.0, 0.05, 1000.0);
    let mut coal = wood; coal.x[BURNS] = stretch(BURNS, 30.0);
    let hut = Hull { volume: 32.0, thick: 0.1, open: 0.0 }; let store = Hull { volume: 1.4, thick: 0.1, open: 0.0 }; let barn = Hull { volume: 90.0, thick: 0.1, open: 0.0 };
    let need = |h: &Hull, people: f32| (leaks_warmth(h, &wood) + 0.35 * h.volume) * 15.0 - people * WARM;
    // what, by these laws, lowest and highest measured, and how far off it may be
    let rows: Vec<(&str, f32, f32, f32, f32)> = vec![
        ("digging with a stick, m3 an hour", press(&wood, &clay, WATTS, 1.0), 0.4, 0.6, 2.0),
        ("digging with a steel spade, m3 an hour", press(&steel, &clay, WATTS, 1.0), 0.8, 1.5, 2.0),
        ("felling: steel against stone, times", press(&steel, &wood, WATTS, 1.0) / press(&flint, &wood, WATTS, 1.0), 3.0, 8.0, 2.0),
        ("felling a trunk of 30 cm with stone, hours", 0.0707 * 0.15 / press(&flint, &wood, WATTS, 1.0), 1.0, 4.0, 2.0),
        ("grinding seeds between stones, kg an hour", press(&flint, &seed, WATTS, 50.0) * 800.0, 0.5, 2.0, 2.0),
        ("open fire of half a metre, degrees", fire(&wood, 0.125, None, 0.0), 650.0, 900.0, 1.2),
        ("closed kiln of one metre, wood, degrees", fire(&wood, 1.0, Some((&brick, 0.3, 0.05)), 0.0), 900.0, 1300.0, 1.2),
        ("small shaft, charcoal, one bellows of 75 W, degrees", fire(&coal, 0.05, Some((&clay, 0.2, 0.05)), 75.0), 1150.0, 1500.0, 1.2),
        ("a farm's grain store, part lost in a year", lost_in_a_year(&store, &clay, &seed, 0.9, 18.0, 1.0), 0.08, 0.2, 2.0),
        ("a barn for 90 m3, part lost in a year", lost_in_a_year(&barn, &clay, &seed, 0.9, 18.0, 1.0), 0.02, 0.08, 2.0),
        ("warming a hut for four when it is 15 colder outside, kg of wood a day", need(&hut, 4.0) * 86400.0 / 1e6 / 16.0 / 0.3, 5.0, 20.0, 2.0),
        ("people to drag a stone of 30 t over logs (0.2 of its weight, 300 N each)", 30000.0 * 9.8 * 0.2 / 300.0, 130.0, 250.0, 2.0),
        ("a hide on the body, kg to feel well at 0 degrees", { let t = hide.get(WARMTH) * (1.7 * 31.0 / WARM - 0.17); t * 1.7 * 250.0 }, 3.0, 6.0, 2.0),
        ("a dugout of 6 m, kg it carries", floats(&Hull { volume: 1.5, thick: 0.05, open: 0.4 }, &wood), 300.0, 800.0, 2.0),
        ("a wheel of 2 m2 in water of 1.5 m a second, watts", takes_from(1000.0, 1.5, 2.0), 500.0, 1500.0, 2.0),
        ("a windmill with 200 m2 of sail in wind of 6 m, kW", takes_from(1.2, 6.0, 200.0) / 1000.0, 4.0, 15.0, 2.0),
        ("clay turns to pot at, degrees (a pot fired at 800 stands)", { let l = &mut earth::luck::Luck(5); let c = Change::new(l); c.become_(&clay, None, Done { heat: 800.0, air: true, wet: 0.0, press: 0.0 }).get(STANDS) }, 600.0, 1200.0, 1.3),
        ("reaping stalks for a hectare of grain with flint, hours (10 t of green stalks)", 0.35 / press(&flint, &stalk, WATTS, 1.0), 20.0, 80.0, 2.0),
        ("what turns with the strength of a mill, of wood, kg a watt", bears(&wood, 1.0), 2.0, 5.0, 3.0),
        ("the same of iron: engines of the 19th century, kg a watt", bears(&steel, 1.0), 0.05, 1.0, 1.0),
        ("wheat on ground that is never fed, tonnes a hectare", grows(1.7e6 * 5.0, 25.0, 7.0) / 3.4e6, 0.8, 1.3, 2.0),
        ("bred wheat on ground that is well fed, tonnes a hectare", grows(1.7e6 * 16.0, 25.0 + 200.0, 7.0) / 3.4e6, 5.0, 10.0, 1.5),
        ("a beginner against somebody practised, times as slow", 1.0 / practised(0.0, 1000.0, 2.5), 1.5, 4.0, 1.0),
    ];
    let mut bad = 0;
    for (what, got, lo, hi, off) in &rows { let ok = *got >= lo / off && *got <= hi * off; let inside = *got >= *lo && *got <= *hi; bad += !ok as usize; println!("{} {what}: {got:.2} (Earth {lo} to {hi})", if inside { "in " } else if ok { "ok " } else { "OFF" }); }
    assert_eq!(bad, 0);
}

#[test]
fn nothing_leaves_its_range() {
    for seed in 0..5 { let mut l = earth::luck::Luck(seed); let c = Change::new(&mut l); let mut s = earth(1 + seed as usize % 3);
        for _ in 0..3000 { let b = earth(l.below(11)); s = c.become_(&s, Some((&b, l.unit() * 0.5)), Done { heat: 3000.0 * l.unit(), air: l.chance(0.5), wet: 100.0 * l.unit(), press: 100.0 * l.unit() });
            assert!(s.get(HARD) <= 5000.0 && s.get(STANDS) <= 3400.0 && s.get(BURNS) <= 45.0 && s.turns(HEAT, FORCE) <= 0.6 && s.x.iter().all(|v| v.is_finite() && v.abs() < 60.0)); } }
}
#[test]
fn the_same_land_every_time() { let (a, b) = (earth::land::World::new(3), earth::land::World::new(3)); assert_eq!(format!("{:?}", a.cell(12.0, -7.0)), format!("{:?}", b.cell(12.0, -7.0))); }

/// People will ask nature billions of times: each answer has to take less than a millionth of a second. Prints it.
#[test]
fn how_fast() {
    let w = earth::land::World::new(9); let (a, b) = (earth(1), earth(3)); let n = 400_000; let mut sum = 0.0f32;
    let mut time = |what: &str, f: &mut dyn FnMut(usize) -> f32| { let t = std::time::Instant::now(); for i in 0..n { sum += f(std::hint::black_box(i)); } println!("{what}: {:.3} millionths of a second", t.elapsed().as_secs_f64() * 1e6 / n as f64); };
    time("what comes of two stuffs in the fire", &mut |i| w.change.become_(&a, Some((&b, 0.2)), Done { heat: 700.0 + (i % 600) as f32, air: true, wet: 0.0, press: 0.0 }).x[1]);
    time("how the land is at some place", &mut |i| w.cell(i as f32 * 0.37, 5.0).warm);
    time("one hour of pressing", &mut |i| press(&a, &b, 50.0 + (i % 50) as f32, 1.0));
    time("a year in a store", &mut |i| lost_in_a_year(&Hull { volume: 1.0 + (i % 9) as f32, thick: 0.1, open: 0.0 }, &a, &b, 0.8, 15.0, 1.0));
    time("how hot a fire gets", &mut |i| fire(&b, 0.1 + (i % 9) as f32, Some((&a, 0.2, 0.05)), 0.0)); assert!(sum.is_finite());
}
