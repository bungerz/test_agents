//! Looks into one arrangement: `look <1-12> <luck> [without] [still] [short]`
#[path = "../tests/scenes/mod.rs"]
mod scenes;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (n, seed) = (a[1].parse::<usize>().unwrap() - 1, a[2].parse::<u64>().unwrap());
    let has = |x: &str| a.iter().any(|y| y == x);
    let scenes::Scene { mut w, measure } = scenes::scene(n, seed, has("without"));
    w.can.change = !has("still");
    if has("watch") { w.follow = Some(3); }
    let t0 = std::time::Instant::now();
    let (mut sum, mut m) = (0.0, 0);
    let end = if has("watch") { 12 } else if has("short") { 80 } else { 400 };
    for t in 0..end {
        w.season();
        if let Some(id) = a.iter().find_map(|x| x.strip_prefix("why")).and_then(|x| x.parse::<u32>().ok()) { if t % 3 == 2 && t < 40 { let v: Vec<u32> = w.camps[0].clone(); for i in v.into_iter().skip(5).step_by(9) { println!("{t} #{i}: {}", w.why(i, id)); } } }
        if let Some(x) = measure(&w) { sum += x; m += 1; }
        if t % 40 == 39 {
            let k = w.alive().max(1) as f32;
            let all: Vec<&ways::person::Person> = w.camps.iter().flatten().map(|&i| &w.p[i as usize]).collect();
            println!("year {:3} effect {:.2} people {:?} dead {} starved {} born {} broken {} refused {} pace {:.2} felt {:.2} hours left {:.1} heads {:.1} minds {:.2} ways {} [{:.1}s]", (t + 1) / 4, sum / m.max(1) as f64, w.camps.iter().map(|c| c.len()).collect::<Vec<_>>(), w.seen.deaths, w.seen.starved, w.seen.births, w.seen.broken, w.seen.refused,
                all.iter().map(|p| p.pace).sum::<f32>() / k, all.iter().map(|p| p.felt).sum::<f32>() / k, all.iter().map(|p| p.hours).sum::<f32>() / k, all.iter().map(|p| p.known.len() as f32).sum::<f32>() / k, all.iter().map(|p| p.minds).sum::<f32>() / k, w.ways.all.len(), t0.elapsed().as_secs_f32());
            (sum, m) = (0.0, 0);
            (w.seen.deaths, w.seen.starved, w.seen.births, w.seen.broken, w.seen.refused) = (0, 0, 0, 0, 0);
            if t + 40 < end { w.seen.by.clear(); }
        }
    }
    for b in w.book.iter().take(70) { println!("{b}"); }
    if has("all") { for id in 0..w.ways.all.len().min(12) as u32 { w.seen.by.entry(id).or_default(); } }
    let mut v: Vec<_> = w.seen.by.iter().collect();
    v.sort_by_key(|x| (std::cmp::Reverse(x.1.1), *x.0));
    for (id, (who, n)) in v.iter().take(9) {
        let k: Vec<&ways::person::Known> = w.camps.iter().flatten().filter_map(|&i| { let p = &w.p[i as usize]; p.knows(**id).map(|j| &p.known[j]) }).collect();
        let f = |g: &dyn Fn(&ways::person::Known) -> f32| k.iter().map(|x| g(x)).sum::<f32>() / k.len().max(1) as f32;
        println!("{n:6} times by {:3} known {:3} yes {:.2} val {:.2} res {:.2} {:.2} not {:.2} {:.2}  {}", who.len(), k.len(), f(&|x| x.yes), f(&|x| x.val), f(&|x| x.res[0]), f(&|x| x.res[1]), f(&|x| x.not[0]), f(&|x| x.not[1]), w.tell(&w.ways.all[**id as usize], &[], &[]));
    }
    if has("all") { let mut v: Vec<_> = w.seen.no.iter().collect(); v.sort(); for ((id, q, b), n) in v.iter().take(40) { if *id < 12 { println!("   way {id} place {q} {}: {n}", if *b { "says no" } else { "cannot" }); } } }
}
