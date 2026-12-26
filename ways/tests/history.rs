//! Question 1: can this form carry what people really built? Pass marks: `results/ways/README.md`.
mod scenes;
use scenes::*;

fn one(which: usize) {
    let change = std::env::var("CHANGE").map_or(true, |x| x != "0");
    let mut good = 0;
    let mut t = String::new();
    // luck 1 to 5 was used while building; LUCK=10 judges on 11 to 15
    let from: u64 = std::env::var("LUCK").ok().and_then(|x| x.parse().ok()).unwrap_or(0);
    for seed in from + 1..=from + 5 {
        let (a, b, w) = run(which, seed, false, change);
        let (c, d, v) = run(which, seed, true, change);
        let ok = b >= 0.6 * a && b >= 1.5 * d && a > 0.0 && b > 0.0;
        good += ok as u32;
        let old = w.camps.iter().flatten().filter(|&&i| w.p[i as usize].born <= 0).count();
        t += &format!("   luck {seed}: years 10-20 {a:.2}, years 80-100 {b:.2} | twin {c:.2}, {d:.2} | alive {} and {}, of the first {old} {}\n", w.alive(), v.alive(), if ok { "holds" } else { "-" });
    }
    println!("{} {}: {good} of 5\n{t}", which + 1, NAMES[which]);
    assert!(good >= 4, "{} does not hold", NAMES[which]);
}
macro_rules! t { ($($n:ident $i:expr),*) => { $(#[test] fn $n() { one($i) })* } }
t!(a01_shared_hunt 0, a02_sowing 1, a03_barter 2, a04_money 3, a05_tribute 4, a06_temple 5, a07_workshop 6, a08_law 7, a09_school 8, a10_library 9, a11_company 10, a12_supermarket 11);
