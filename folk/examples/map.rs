//! map <from> <to> <km>: the country at a large scale, nature only: what a camp of five staying there brings in the leanest month (thousand kcal a day each, six hours), every ten kilometres. Only looks.
use earth::land; use folk::place::*;
use rayon::prelude::*;
/// The same small things as in `World::new`, for a camp of five grown ones that roams the 7 by 7 km around, sharing out its hours as well as it can.
pub fn year_at(n: &land::World, x: f32, y: f32) -> [f64; 12] {
    let mut there: Vec<(f32, f32, f32, [bool; 12])> = vec![]; // had, hand, far, open
    for dy in [-3.0f32, 0.0, 3.0] { for dx in [-3.0f32, 0.0, 3.0] { let far = (1.0 - 2.0 * (dx * dx + dy * dy + 1.5).sqrt() / earth::body::WALKS / 8.0).max(0.0);
        for (i, k) in n.kinds.iter().enumerate() { if k.kg > 0.0 { continue; } let lives: f32 = (0..9).map(|d| { let (a, b) = (x + dx + (d % 3) as f32 - 1.0, y + dy + (d / 3) as f32 - 1.0); n.lives(i, &n.cell(a, b), a, b) }).sum(); if lives < 0.1 { continue; }
            let open: [bool; 12] = std::array::from_fn(|m| ((m as f32 + 0.5) / 12.0 - k.ripe).rem_euclid(1.0) < k.lasts.max(1.0 / 12.0)); let months = open.iter().filter(|o| **o).count().max(1) as f32; let f = (1.0 - 0.5 * k.food.get(earth::stuff::HARMS) / k.food.get(earth::stuff::FEEDS)).max(0.0);
            there.push((k.wild * lives * f / 1000.0 / months, k.hand * f / 1000.0 / (1.0 + grinds(n, i) * k.hand / 1000.0), far, open)); } } }
    std::array::from_fn(|m| { let of: Vec<_> = there.iter().filter(|t| t.3[m] && t.0 > 0.0 && t.1 > 0.0).collect(); let mut left = 5.0f32 * 6.0 * 30.4; let step = left / 40.0; let mut spent = vec![0.0f32; of.len()]; let mut got = 0.0; let gives = |t: &(f32, f32, f32, [bool; 12]), h: f32| t.0 * (1.0 - (-t.1 * h / t.0).exp()) * t.2;
        while left > 1e-3 && !of.is_empty() { let (j, g) = of.iter().enumerate().map(|(j, t)| (j, gives(t, spent[j] + step) - gives(t, spent[j]))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap(); if g <= 0.0 { break; } got += g; spent[j] += step; left -= step; } got as f64 / 5.0 / 30.4 })
}
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let km = a[2]; let step = 10; let n = km / step; let mut all = vec![];
    for s in a[0]..=a[1] { let w = land::World::new(s as u64); let v: Vec<(f64, f64)> = (0..n * n).into_par_iter().map(|k| { let y = year_at(&w, (k % n * step) as f32 + 5.0, (k / n * step) as f32 + 5.0); (y.iter().cloned().fold(99.0, f64::min), y.iter().sum::<f64>() / 12.0) }).collect();
        let share = |t: f64| v.iter().filter(|x| x.0 >= t).count() as f64 / v.len() as f64; let best = v.iter().map(|x| x.0).fold(0.0, f64::max); all.push((best, share(3.0), share(1.5)));
        if s < a[0] + 3 { println!("land {s}: leanest month, best place {best:.1}; 3 and more in {:.2} of the country, 1.5 to 3 in {:.2}, less in {:.2}", share(3.0), share(1.5) - share(3.0), 1.0 - share(1.5)); for y in 0..n { println!("   {}", (0..n).map(|x| { let q = v[y * n + x].0; if q >= 4.0 { '#' } else if q >= 3.0 { '+' } else if q >= 1.5 { '-' } else { '.' } }).collect::<String>()); } } }
    let m = all.len() as f64; let mut b: Vec<f64> = all.iter().map(|x| x.0).collect(); b.sort_by(f64::total_cmp); println!("{} lands of {km} by {km} km: leanest month at the best place: lowest {:.1}, quarter {:.1}, middle {:.1}, three quarters {:.1}; good country (3 and more) on average {:.2}, middling {:.2}; lands with any good country {:.2}", all.len(), b[0], b[b.len() / 4], b[b.len() / 2], b[b.len() * 3 / 4], all.iter().map(|x| x.1).sum::<f64>() / m, all.iter().map(|x| x.2 - x.1).sum::<f64>() / m, all.iter().filter(|x| x.0 >= 3.0).count() as f64 / m);
}
