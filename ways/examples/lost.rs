//! How does a way that works get lost once people invent? Follows the hand-placed ways of one scene.
#[path = "../tests/scenes/mod.rs"]
mod scenes;
use ways::person::*;
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let scenes::Scene { mut w, .. } = scenes::scene(a[0] - 1, a[1] as u64, false);
    let years = a.get(3).copied().unwrap_or(40);
    let id = a[2] as u32;
    println!("{}", w.tell(&w.ways.all[id as usize], &[], &[]));
    for t in 0..years * 4 {
        let before: Vec<u32> = w.camps.iter().flatten().copied().filter(|&i| w.p[i as usize].knows(id).is_some()).collect();
        let n0 = w.p.len();
        w.season();
        let lost = before.iter().filter(|&&i| w.p[i as usize].alive && w.p[i as usize].knows(id).is_none()).count();
        let died = before.iter().filter(|&&i| !w.p[i as usize].alive).count();
        let kids: Vec<&Person> = w.p[n0..].iter().filter(|p| p.alive).collect();
        let took = kids.iter().filter(|p| p.knows(id).is_some()).count();
        if t % 8 == 7 {
            let v: Vec<&Known> = w.camps.iter().flatten().filter_map(|&i| w.p[i as usize].knows(id).map(|k| &w.p[i as usize].known[k])).collect();
            let m = |f: &dyn Fn(&Known) -> f32| v.iter().map(|k| f(k)).sum::<f32>() / v.len().max(1) as f32;
            let used = w.seen.by.get(&id).map_or(0, |x| x.1);
            let rank: f32 = w.camps.iter().flatten().filter_map(|&i| { let p = &w.p[i as usize]; p.knows(id).map(|k| p.known.iter().filter(|x| x.more > p.known[k].more).count() as f32) }).sum::<f32>() / v.len().max(1) as f32;
            println!("year {:3} of {:3} known {:3} | this season: forgot {lost} died {died} children {} of them know it {took} | used {used} | val {:.2} sum {:.2} (place {:.1} in the head) yes {:.2} res {:.2} last {:.1}", (t + 1) / 4, w.alive(), v.len(), kids.len(), m(&|k| k.val), m(&|k| k.more), rank + 1.0, m(&|k| k.yes), m(&|k| k.res[0]), m(&|k| (w.now - k.last) as f32));
            w.seen.by.clear();
        }
    }
}
