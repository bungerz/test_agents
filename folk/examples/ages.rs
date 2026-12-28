//! ages <years> <lands..>: who dies of what at what age, and how many mouths a grown one feeds.
use folk::world::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect();
    for land in &a[1..] { let mut w = World::new(*land, 1, Way { tells: true, takes: true }); let mut t = [[0; 4]; 5]; let mut alone = 0; let mut years = [0.0f32; 5]; let mut kidhunger = 0.0; let mut kid = 0.0;
        for _ in 0..a[0] * 12 { let was: Vec<(bool, bool, i32, f32)> = w.p.iter().enumerate().map(|(i, p)| (p.on, p.grown, w.age(i as u32), p.hungry)).collect(); w.get_ready(); w.think_now(); w.get_ready(); let m = (w.month % 12) as usize; w.live_month(m); w.month += 1; if w.month % 12 == 0 { w.year_ends(); }
            let b = |g: bool, age: i32| if !g { if age < 12 { 0 } else { 1 } } else if age < 25 * 12 { 2 } else if age < 45 * 12 { 3 } else { 4 };
            for (i, x) in was.iter().enumerate() { if !x.0 { continue; } years[b(x.1, x.2)] += 1.0 / 12.0; let par = (0..was.len()).find(|q| w.p[*q].kids.contains(&(i as u32))); if !x.1 { if let Some(q) = par { kid += 1.0; if w.p[q].hungry > 0.8 { kidhunger += 1.0; } } } if !w.p[i].on { let k = b(x.1, x.2); let parent_died = !x.1 && (0..was.len()).any(|q| was[q].0 && !w.p[q].on && was[q].1 && w.p[i].from == q as u32); if parent_died { alone += 1; } let c = if x.1 { if x.3 > 0.9 { 0 } else { 1 } } else if parent_died { 2 } else { 3 }; t[k][c] += 1; } } }
        println!("land {land}: people {} born {}", w.people(), w.count.born); for (k, n) in ["baby", "child", "14-25", "25-45", "older"].iter().enumerate() { println!("   {n:6} years lived {:6.0}  died {:?} (hungry, other, with the parent, child otherwise)  per year {:.3}", years[k], t[k], t[k].iter().sum::<i32>() as f32 / years[k]); } println!("   children whose parent is very hungry: {:.3} of months", kidhunger / kid); let _ = alone; }
}
