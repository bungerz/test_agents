//! map <from> <to> <km>: the country at a large scale, nature only: what a camp of five staying there brings in the leanest month (thousand kcal a day each, six hours), every ten kilometres. Only looks.
use earth::land; use folk::place::*;
use rayon::prelude::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let km = a[2]; let step = 10; let n = km / step; let mut all = vec![];
    for s in a[0]..=a[1] { let w = land::World::new(s as u64); let v: Vec<(f64, f64)> = (0..n * n).into_par_iter().map(|k| { let y = year_at(&w, (k % n * step) as f32 + 5.0, (k / n * step) as f32 + 5.0); (y.iter().cloned().fold(99.0, f64::min), y.iter().sum::<f64>() / 12.0) }).collect();
        let share = |t: f64| v.iter().filter(|x| x.0 >= t).count() as f64 / v.len() as f64; let best = v.iter().map(|x| x.0).fold(0.0, f64::max); all.push((best, share(3.0), share(1.5)));
        if s < a[0] + 3 { println!("land {s}: leanest month, best place {best:.1}; 3 and more in {:.2} of the country, 1.5 to 3 in {:.2}, less in {:.2}", share(3.0), share(1.5) - share(3.0), 1.0 - share(1.5)); for y in 0..n { println!("   {}", (0..n).map(|x| { let q = v[y * n + x].0; if q >= 4.0 { '#' } else if q >= 3.0 { '+' } else if q >= 1.5 { '-' } else { '.' } }).collect::<String>()); } } }
    let m = all.len() as f64; let mut b: Vec<f64> = all.iter().map(|x| x.0).collect(); b.sort_by(f64::total_cmp); println!("{} lands of {km} by {km} km: leanest month at the best place: lowest {:.1}, quarter {:.1}, middle {:.1}, three quarters {:.1}; good country (3 and more) on average {:.2}, middling {:.2}; lands with any good country {:.2}", all.len(), b[0], b[b.len() / 4], b[b.len() / 2], b[b.len() * 3 / 4], all.iter().map(|x| x.1).sum::<f64>() / m, all.iter().map(|x| x.2 - x.1).sum::<f64>() / m, all.iter().filter(|x| x.0 >= 3.0).count() as f64 / m);
}
