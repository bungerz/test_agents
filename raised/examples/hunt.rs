//! hunt <from> <to>: how a hunting day goes in these countries, for so many hunters and so strong an arm (1: bare hands and years of practice; 0.4: never done; 4: a very good edge and practice). To hold against what was measured on Earth.
use raised::{land::*, world::*};
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect(); println!("{:>28} {:>5} | of 100 days of eight hours each brings one down: median (quarter, three quarters) | kg meat a day each: mean, median | against gathering an hour: median", "arm", "many");
    for (name, arm) in [("never done, bare hands", 0.4f32), ("never done, good edge", 1.6), ("years of it, bare hands", 1.0), ("years of it, good edge", 4.0)] { for many in [1f32, 2.0, 4.0, 8.0] {
        let mut v: Vec<(f32, f32, f32)> = (a[0]..=a[1]).map(|s| { let mut w = World::on(Country::new(s, 5, Sort::Any), 0, How::default()); w.group(12); w.begins(); let c = w.land.start; let (mut best, mut day, mut g) = (0f32, 0f32, 0f32); let m = w.month_of_year();
            for s in w.near(c) { for k in 0..w.places[s as usize].wild.len() { let x = &w.places[s as usize].wild[k]; if !x.open[m] { continue; } let kind = &w.n.kinds[x.kind as usize]; if x.large { let one = w.brings(s, k, 8.0 * w.far(s, c), many * arm, many); let kg = one * kind.kg * 0.5; if kg > best { best = kg; day = 1.0 - (-one).exp(); } } else { g = g.max(w.brings(s, k, w.far(s, c), 1.0, 1.0)); } } } (day * 100.0, best, best * 1.5 / 8.0 / g.max(1e-3)) }).collect();
        let n = v.len(); let mean = v.iter().map(|x| x.1).sum::<f32>() / n as f32; let mut q = |k: usize, p: usize| { v.sort_by(|a, b| [a.0, a.1, a.2][k].total_cmp(&[b.0, b.1, b.2][k])); let x = v[(n - 1) * p / 100]; [x.0, x.1, x.2][k] };
        println!("{name:>28} {many:>5} | {:.1} ({:.1}, {:.1}) | {mean:.1}, {:.1} | {:.2}", q(0, 50), q(0, 25), q(0, 75), q(1, 50), q(2, 50)); } }
}
