//! For measuring only: how soon does one see what a deed was good for? People have feelings only. Now and then a coin decides whether somebody does what they feel like most, or leaves that sort of deed for <holds> moments (16 are a month, 192 a year).
//! Then both are compared by how bad life feels up to so many moments later, less how bad it felt before. clock <years> <holds> <coin> <country>:<luck>...
use folk::world::Country; use lives::{deeds::named, world::*}; use rayon::prelude::*; use std::collections::BTreeMap;
const SPANS: [usize; 9] = [1, 2, 4, 8, 16, 32, 64, 128, 192];
type Sums = BTreeMap<u8, [[[f64; 3]; 2]; 9]>;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (years, holds, coin) = (a[0].parse::<usize>().unwrap(), a[1].parse::<i32>().unwrap(), a[2].parse::<f32>().unwrap());
    let out: Vec<(Sums, std::collections::HashMap<u8, f64>, f64)> = a[3..].par_iter().map(|x| { let (c, k) = x.split_once(':').unwrap(); let mut w = World::on(&Country::new(c.parse().unwrap()), k.parse().unwrap(), How { ways: false, coin, holds, ..How::default() });
        let mut felt: Vec<Vec<f32>> = vec![]; // for each moment, how bad life is for each person, added up from the start; the dead stay as bad as it was at the end
        let mut alone: Vec<f32> = vec![]; let mut last: Vec<f32> = vec![]; let mut sum: Vec<f32> = vec![];
        for t in 0..years * 192 { alone.resize(w.p.len(), 0.0); for i in 0..w.p.len() { if w.p[i].on && (t + i) % 4 == 0 { alone[i] = w.alone_at(i as u32, w.p[i].cell); } }
            w.moment(); alone.resize(w.p.len(), 0.0); last.resize(w.p.len(), 0.0); sum.resize(w.p.len(), 0.0); for i in 0..w.p.len() { let p = &w.p[i]; if p.on { last[i] = folk::given::hurts(p.hungry, p.size).min(20.0) + (p.hours / 30.0 / folk::given::TIRED_AT).powi(2) + alone[i] + p.hurt; } sum[i] += last[i]; } felt.push(sum.clone()); }
        let t0 = w.coins.first().map_or(0, |c| c.0) as usize; let mut s = Sums::new(); let at = |t: i64, i: u32| if t < 0 { 0.0 } else { felt[(t as usize).min(felt.len() - 1)].get(i as usize).copied().unwrap_or(0.0) }; let _ = t0;
        for (t, i, d, did) in &w.coins { let t = *t as i64; for (n, span) in SPANS.iter().enumerate() { if t < 5 || t as usize + span >= felt.len() { continue; } let before = (at(t - 1, *i) - at(t - 5, *i)) / 4.0; let r = ((at(t + *span as i64 - 1, *i) - at(t - 1, *i)) / *span as f32 - before).clamp(-5.0, 5.0) as f64; let e = &mut s.entry(*d).or_insert([[[0.0; 3]; 2]; 9])[n][*did as usize]; e[0] += 1.0; e[1] += r; e[2] += r * r; } }
        (s, w.tops.clone(), w.count.lived) }).collect();
    let mut all = Sums::new(); let mut tops: std::collections::HashMap<u8, f64> = Default::default(); let mut lived = 0.0; for (s, t, l) in out { lived += l; for (d, n) in t { *tops.entry(d).or_default() += n; } for (d, x) in s { let e = all.entry(d).or_insert([[[0.0; 3]; 2]; 9]); for n in 0..9 { for k in 0..2 { for j in 0..3 { e[n][k][j] += x[n][k][j]; } } } } }
    println!("{lived:.0} years lived. For each span in moments: how much better life is for whoever did it (in brackets: in units of luck) and how often one would have to compare to see that");
    for (d, x) in &all { print!("{:<16} {:>6.1} a year, {:>5.0} coins |", named(*d), tops[d] / lived, x[0][0][0] + x[0][1][0]); for (n, span) in SPANS.iter().enumerate() { let of = |e: [f64; 3]| (e[1] / e[0], (e[2] / e[0] - (e[1] / e[0]).powi(2)).max(1e-9)); let ((m0, v0), (m1, v1)) = (of(x[n][0]), of(x[n][1])); let good = m0 - m1; let se = (v0 / x[n][0][0] + v1 / x[n][1][0]).sqrt(); let v = (v0 + v1) / 2.0; print!(" {span}: {good:+.3} ({:+.1}) {:.0}", good / se, 4.0 * 2.84f64.powi(2) * v / (good * good)); } println!(); }
}
