//! Lives situations with everything, or with something taken away or changed; `best`: the best possible; `together`, `show`: what kind of
//! situation it is.
//! cargo run --release -p meet --example try -- <from> <to> <size> <seasons> [what is taken away or changed ...]
use meet::{given::*, nature::*, oracle, people::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let g = |i: usize| a[i].parse::<usize>().unwrap();
    let (from, to, size, t) = (g(0), g(1), g(2), g(3));
    let places = match size { 0..=50 => 12, 51..=200 => 8, _ => 6 };
    let kinds: Vec<String> = a[4..].to_vec();
    let jobs: Vec<(usize, String)> = (from..to + 1).flat_map(|s| kinds.iter().map(move |k| (s, k.clone()))).collect();
    let t0 = std::time::Instant::now();
    jobs.par_iter().with_max_len(1).map(|(seed, kind)| {
        let n = Nature::draw(*seed as u64);
        if kind == "show" { return format!("{seed} {:.2?}", n); }
        if kind == "together" { let (a, b) = n.together(size); return format!("{seed} {size} together {} {}", a as u8, b as u8); }
        if kind == "best" { return format!("{seed} {size} best {:.4}", oracle::possible(&n, size, places, t * 3 / 4, t, *seed as u64)); }
        let mut can = ALL;
        let mut s = Inborn { feels: FEELS, back: BACK, ahead: AHEAD, curious: CURIOUS };
        for k in kind.split('+') { match k { "all" => {} "nofaces" => can.faces = false, "nolook" => can.look = false, "wrong" => can.right = false, "still" => can.born = false, "nolean" => can.lean = false, "feel10" => s.feels *= 10.0, "feel01" => s.feels /= 10.0, "back10" => s.back *= 10.0, "back01" => s.back /= 10.0, "ahead10" => s.ahead *= 10.0, "ahead01" => s.ahead /= 10.0, "cur10" => s.curious *= 10.0, "cur01" => s.curious /= 10.0,
            "small" => { s.feels /= 10.0; s.back /= 10.0; s.ahead /= 10.0; s.curious /= 10.0; } "large" => { s.feels *= 10.0; s.back *= 10.0; s.ahead *= 10.0; s.curious *= 10.0; } x => panic!("{x}") } }
        let mut w = Society::new(n, places, size, s, can, *seed as u64);
        let mut sum = [0.0f64; 4]; let mut cnt = [0.0f64; 4];
        for x in 0..t { w.season(); let q = x * 4 / t; for c in &w.places { for &i in &c.who { sum[q] += feels(w.p[i as usize].got) as f64; cnt[q] += 1.0; } } }
        let who: Vec<&Person> = w.places.iter().flat_map(|c| c.who.iter().map(|&i| &w.p[i as usize])).collect();
        let m = |f: &dyn Fn(&Person) -> f32| (who.iter().map(|p| f(p).ln()).sum::<f32>() / who.len().max(1) as f32).exp();
        let top = w.places.iter().map(|c| c.who.iter().map(|&i| w.p[i as usize].seen_by).fold(0.0, f32::max)).sum::<f32>() / places as f32;
        format!("{seed} {size} {kind} {:.4} | {:.3} {:.3} {:.3} | people {} feels {:.2} back {:.0} ahead {:.1} curious {:.3} top {:.2}", sum[3] / cnt[3].max(1.0), sum[0] / cnt[0], sum[1] / cnt[1].max(1.0), sum[2] / cnt[2].max(1.0), who.len(),
            m(&|p| p.inborn.feels), m(&|p| p.inborn.back), m(&|p| p.inborn.ahead), m(&|p| p.inborn.curious), top)
    }).for_each(|l| println!("{l}"));
    eprintln!("{:.1} s", t0.elapsed().as_secs_f32());
}
