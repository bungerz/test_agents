//! What could somebody reach who knows nature by heart? (No person, only a calculation from outside.) In every place of a world: with the wild things
//! of that place, making things step by step. With `lasting` as third word: what feeds doesn't count as a tool, because it rots or gets eaten.
//! `greedy` takes the step that helps most at once, `ahead` looks for the best way of several steps.
use society::{luck::*, nature::*};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (from, to): (u64, u64) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    println!("world | gathering against bare hands after 1 2 5 10 20 40 steps, best at once | the same, looking ahead (60 ways kept) | most pleasing thing after 5 10 20 40 steps, looking ahead");
    let lasting = a.get(2).map_or(false, |x| x == "lasting"); let steps = [1usize, 2, 5, 10, 20, 40]; let mut sum = [[0.0f32; 6]; 3]; let mut n = 0.0;
    for seed in from..=to {
        let nat = Nature::new(seed); let places = nat.places(); let mut l = Luck(mix(seed, 1, 2)); let mut m = [[0.0f32; 6]; 3]; let mut k = 0.0;
        for _ in 0..6 { let p = &places[l.below(PLACES)];
            let raw: Vec<V> = p.wild.iter().map(|w| nat.raw[w.kind]).collect();
            let rate = |v: &V| if lasting && nat.does(v)[FEEDS] > 0.05 { 0.0 } else { p.wild.iter().map(|w| nat.does(&nat.raw[w.kind])[FEEDS].max(0.0) * nat.hands(w.kind, 1.0) * nat.takes(Some(v), w, 0)).fold(0.0, f32::max) }; let bare = p.wild.iter().map(|w| nat.does(&nat.raw[w.kind])[FEEDS].max(0.0) * nat.hands(w.kind, 1.0) * nat.takes(None, w, 0)).fold(0.0, f32::max);
            // one step after the other, each time what helps most at once; what doesn't help any more ends it
            let mut have = raw.clone(); let mut best = have.iter().map(|v| rate(v)).fold(bare, f32::max); let mut g = [0.0; 6]; let mut at = 0;
            for s in 1..=40 { let mut top = (best, None); let hands = [0.0; K]; for a in have.iter().chain([&hands]) { for b in &have { if let Some(v) = nat.use_on(a, b, 1.0) { let r = rate(&v); if r > top.0 + 1e-3 { top = (r, Some(v)); } } } } if let Some(v) = top.1 { best = top.0; have.push(v); if have.len() > HOLD { have.remove(raw.len()); } } if steps[at] == s { g[at] = best / bare; at += 1; } }
            for i in 0..6 { m[0][i] += g[i]; }
            // several steps ahead: a thing worked on with raw things, hands, and itself; the 60 most promising and different ones are kept
            for (which, good) in [(1usize, 0usize), (2, 1)] { let score = |v: &V| if good == 0 { rate(v) / bare } else { nat.does(v)[PLEASES] };
                let mut front: Vec<V> = raw.clone(); let mut best = front.iter().map(|v| score(v)).fold(if good == 0 { 1.0 } else { 0.0 }, f32::max); let mut at = 0;
                for s in 1..=40 { let mut next: Vec<(f32, V)> = vec![]; for b in &front { for a in raw.iter().chain([&[0.0; K], b]) { if let Some(v) = nat.use_on(a, b, 1.0) { next.push((score(&v), v)); } } }
                    if !next.is_empty() { next.sort_by(|x, y| y.0.total_cmp(&x.0)); best = best.max(next[0].0); let cut = 30.min(next.len()); let mut f: Vec<V> = next[..cut].iter().map(|x| x.1).collect(); for _ in 0..30 { f.push(next[l.below(next.len())].1); } front = f; }
                    if steps[at] == s { m[which][at] += best; at += 1; } } }
            k += 1.0; }
        for r in &mut m { for v in r { *v /= k; } } for i in 0..3 { for j in 0..6 { sum[i][j] += m[i][j]; } } n += 1.0;
        println!("{seed:3} | {} | {} | {}", m[0].map(|v| format!("{v:.2}")).join(" "), m[1].map(|v| format!("{v:.2}")).join(" "), m[2][2..].iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(" "));
    }
    println!("mean | {} | {} | {}", sum[0].map(|v| format!("{:.2}", v / n)).join(" "), sum[1].map(|v| format!("{:.2}", v / n)).join(" "), sum[2][2..].iter().map(|v| format!("{:.2}", v / n)).collect::<Vec<_>>().join(" "));
}
