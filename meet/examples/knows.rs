//! Gate 2: is there something to gain in this nature? A maker who knows every law, seen from outside. Nobody in a world ever knows this.
//! knows <from> <to>: what one go of gathering brings in food with the best tool and the best way of preparing it, against bare hands,
//! after 0, 1, .. 6 rounds of making. A round: use everything one has on everything one has. Making the tool is paid for with goes.
use meet::land::*;

const WIDE: usize = 160; // so many different things the maker keeps after each round
const USES: f32 = 30.0; // so many goes a tool is good for

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (mut three, mut five, mut both, mut all) = (0, 0, 0, vec![]);
    for w in a[0]..=a[1] {
        let n = Nature::new(w); let mut r = vec![0.0f32; 7]; let mut best_ground = [0.0f32; 7]; let mut places = 0.0;
        for p in n.places() {
            let foods: Vec<&Wild> = p.wild.iter().filter(|x| n.does(&n.raw[x.kind])[FEEDS] > 0.0).collect();
            if foods.is_empty() { continue; }
            places += 1.0;
            let feeds = |v: &V| n.does(v)[FEEDS].max(0.0);
            let bare = foods.iter().map(|x| feeds(&n.raw[x.kind])).fold(0.0, f32::max);
            // what one can find here, in the hand or lying in the ground, with the number of goes it took
            let mut have: Vec<(V, f32)> = p.wild.iter().map(|x| (n.raw[x.kind], 1.0)).chain([(p.ground, 1.0)]).collect();
            for round in 0..7 {
                if round > 0 {
                    let old = have.clone();
                    for x in &old { for y in &old { if let Some(v) = n.use_on(&x.0, &y.0, 1.0) { have.push((v, x.1 / USES + y.1 + 1.0)); } } }
                    // keep what is best for something, a few for every purpose
                    let mut keep: Vec<usize> = vec![]; let goals: Vec<Box<dyn Fn(&V) -> f32>> = {
                        let mut g: Vec<Box<dyn Fn(&V) -> f32>> = vec![];
                        for x in &foods { let x = **x; let m = n.clone(); g.push(Box::new(move |v| m.takes(Some(v), &x, 0))); }
                        for d in 0..DOES - 1 { let m = n.clone(); g.push(Box::new(move |v| m.does(v)[d])); }
                        for k in 0..K { g.push(Box::new(move |v| v[k])); g.push(Box::new(move |v| -v[k])); }
                        let m = n.clone(); g.push(Box::new(move |v| m.good_ground(v))); g };
                    for g in &goals { let mut o: Vec<usize> = (0..have.len()).collect(); let f: Vec<f32> = have.iter().map(|h| g(&h.0) - 0.02 * h.1).collect(); o.sort_by(|&i, &j| f[j].total_cmp(&f[i])); keep.extend(&o[..(WIDE / goals.len()).min(o.len())]); }
                    keep.sort(); keep.dedup(); have = keep.into_iter().map(|i| have[i]).collect();
                }
                // the best way to use a hundred goes: a tool for taking, and one to prepare with, or neither
                let mut top = bare;
                for x in &foods {
                    let raw = n.raw[x.kind]; let hand = n.takes(None, x, 0).max(1e-6);
                    let (take, cost) = have.iter().map(|h| { let c = h.1 / USES; (n.takes(Some(&h.0), x, 0) / hand / (1.0 + c), h.1) }).fold((1.0, 0.0), |a, b| if b.0 > a.0 { b } else { a }); let _ = cost;
                    let mut food = feeds(&raw);
                    if round > 0 { for h in &have { if let Some(v) = n.use_on(&h.0, &raw, 1.0) { food = food.max(feeds(&v) / (1.0 + h.1 / USES)); } } }
                    top = top.max(take * food);
                }
                r[round] += top / bare;
                // the ground: how many times more grows after 60 goes of work on it with one thing
                let g = have.iter().map(|h| { let mut v = p.ground; for _ in 0..60 { if let Some(c) = n.use_on(&h.0, &v, GROUND) { v = c; } } n.rich(&v) / n.rich(&p.ground) }).fold(1.0, f32::max);
                best_ground[round] += g;
            }
        }
        for x in r.iter_mut().chain(best_ground.iter_mut()) { *x /= places; }
        if r[5] >= 3.0 { three += 1; } if r[5] > r[4] * 1.02 { five += 1; if r[5] >= 3.0 { both += 1; } }
        if a.len() > 2 { println!("{w}: food {} ground {}", r.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" "), best_ground.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>().join(" ")); }
        all.push(r);
    }
    let m = |k: usize| { let mut v: Vec<f32> = all.iter().map(|r| r[k]).collect(); v.sort_by(f32::total_cmp); v[v.len() / 2] };
    println!("worlds {}: at least 3 times bare hands after five rounds: {three}; five rounds more than four: {five}; both: {both}; usual gain by rounds: {}", all.len(), (0..7).map(|k| format!("{:.1}", m(k))).collect::<Vec<_>>().join(" "));
}
