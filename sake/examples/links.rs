//! links <from> <to> <years> <plays>...: only for measuring. If nobody knows anything and people now and then just try something: how often could they see what comes of it? One line a country.
//! What the numbers mean: results/sake/README.md, "Was that written by hand?".
use folk::{given::NEED, place::apart, world::Country}; use rayon::prelude::*; use sake::world::*; use std::collections::HashMap;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let n = |k: usize| a[k].parse::<u64>().unwrap(); let years = n(2) as usize; let jobs: Vec<(u64, f32)> = (n(0)..=n(1)).flat_map(|s| a[3..].iter().map(move |p| (s, p.parse().unwrap()))).collect();
    jobs.into_par_iter().with_max_len(1).for_each(|(s, plays)| { let mut w = World::on(&Country::new(s), 1, How { facts: false, plays, ..How::default() });
        // put into the ground; stood there ripe later; with whoever put it there near enough to see it; with anybody near
        let mut put: HashMap<(u32, i32), (Vec<u32>, bool, bool, bool)> = HashMap::new(); let mut back: Vec<f32> = vec![]; let mut sown_at: HashMap<u32, i32> = HashMap::new(); let mut spilt = 0;
        for _ in 0..years * 192 { w.moment(); let now = w.month();
            for f in 0..w.fields.len() as u32 { let y = &w.fields[f as usize]; if !y.on { sown_at.remove(&f); continue; }
                if y.sown > 0.0 && y.stands <= 0.0 && !y.hands.is_empty() { let at = *sown_at.entry(f).or_insert(now); put.entry((f, at)).or_insert((y.hands.clone(), false, false, false)); }
                if y.stands > 0.0 { let near = |q: &u32| w.p[*q as usize].on && apart(w.p[*q as usize].cell, y.cell) < 1.5; let any = !w.cells[y.cell as usize].people.is_empty(); if let Some(at) = sown_at.get(&f) { let e = put.get_mut(&(f, *at)).unwrap(); if !e.1 { e.1 = true; back.push(y.stands / NEED); } e.2 |= e.0.iter().any(near); e.3 |= any; } else if any && w.t % 192 == 0 { spilt += 1; } } else if y.sown <= 0.0 { sown_at.remove(&f); } } }
        let c = &w.count; let v = c.lived.max(1e-9); let y = years as f64; let many = |g: &dyn Fn(&(Vec<u32>, bool, bool, bool)) -> bool| put.values().filter(|e| g(e)).count() as f64 / y; back.sort_by(f32::total_cmp);
        println!("country {s} plays {plays} people {} | in the whole country a year: put into the ground {:.1}, came up {:.1}, seen by whoever did it {:.1}, by anybody {:.1}, grew by itself where people are {:.1}; usual size, months of food for one {:.3} | edges {:.2} hollows {:.2} burnt {:.2} | taken {:.0} blows {:.0} gave {:.0} | small {:.1} middle {:.1} grown {:.1} starve", w.people(), put.len() as f64 / y, many(&|e| e.1), many(&|e| e.2), many(&|e| e.3), spilt as f64 / y, back.get(back.len() / 2).copied().unwrap_or(0.0), c.made[0] / y, c.made[1] / y, c.made[2] / y, c.taken / y, c.blows / y, c.gave / y, c.hunger[0] / c.ages[0].max(1e-9) * 100.0, c.hunger[1] / c.ages[1].max(1e-9) * 100.0, c.hunger[2] / c.ages[2].max(1e-9) * 100.0); let _ = v; });
}
