//! Question 2: do ways grow by themselves? Pass marks: `results/ways/README.md`.
//! The long worlds are lived one at a time (WORLD, START, YEARS, TIMES, OUT) by the test `one_world`, ten years a line.
mod worlds;
use worlds::*;

/// The same luck gives the same history, however many worlds run at the same time.
#[test]
fn same_luck_same_history() {
    let tell = |seed: u64| { let mut w = begin(seed, Start::Camps, 1); live(&mut w, 12, |_, _| {});
        // every person, with what they feel and hold and know, to the last digit
        w.p.iter().map(|p| format!("{} {} {:?} {:?} {:?}", p.alive, p.camp, p.felt, p.hold, p.known)).collect::<String>() };
    let alone: Vec<String> = (1..=4).map(tell).collect();
    let together: Vec<String> = std::thread::scope(|s| { let v: Vec<_> = (1..=4).map(|x| s.spawn(move || tell(x))).collect(); v.into_iter().map(|h| h.join().unwrap()).collect() });
    assert_eq!(alone, together);
    assert_ne!(alone[0], alone[1]);
}

#[test]
#[ignore]
fn one_world() {
    use std::io::Write;
    let get = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    let start = match get("START", "camps").as_str() { "camps" => Start::Camps, "nowider" => Start::NoWider, "nojoin" => Start::NoJoin, "alone" => Start::Alone, "notake" => Start::NoTake, x => panic!("{x}?") };
    let mut w = begin(get("WORLD", "1").parse().unwrap(), start, get("TIMES", "1").parse().unwrap());
    let mut f = std::fs::File::create(get("OUT", "/dev/stdout")).unwrap();
    writeln!(f, "year,people,felt,starved,camp,kin,strangers,robbed,apart,rooted,new,on_others,loop,kinds,steps").unwrap();
    let mut y = 0;
    live(&mut w, get("YEARS", "400").parse().unwrap(), |_, x| {
        y += 10;
        writeln!(f, "{y},{},{:.3},{},{:.4},{:.4},{:.4},{:.4},{:.4},{},{},{},{},{},{:.2}", x.alive, x.felt, x.starved, x.from[0], x.from[1], x.from[2], x.from[3], x.apart, x.rooted, x.new, x.on_others, x.in_loop, x.kinds, x.steps).unwrap();
    });
}
