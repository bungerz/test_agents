//! How well does one head alone learn a nature? The laws of things (what a becomes of b) in practice worlds, by how many tries.
use society::{given::*, head::*, luck::*, nature::*};
use std::time::Instant;
fn main() {
    for w in 1..=6u64 {
        let n = Nature::new(w); let mut l = Luck(mix(w, 9, 9)); let mut h = Head::new(); let mut line = String::new(); let mut think = 0.0; let mut see = 0.0; let mut had = 0;
        let v = |l: &mut Luck| -> V { let k = l.below(KINDS); std::array::from_fn(|i| n.raw[k][i] + 0.6 * l.bell()) };
        let make = |l: &mut Luck| { let (a, b) = (v(l), v(l)); let mut x = [0.0; S]; x[0] = 1.0; for i in 1..9 { x[i] = 0.5 * l.bell(); } x[9..14].copy_from_slice(&a); x[14..19].copy_from_slice(&b); let c = n.use_on(&a, &b, 1.0).unwrap_or(b); let by: V = std::array::from_fn(|i| c[i] - b[i]); (x, by) };
        for t in 1..=1600u32 {
            let (x, by) = make(&mut l); let mut m = Moment { kind: WORK as u8, x, came: by, much: 0.0, life: 0.0, who: 0, when: t, strange: 0.0 };
            let s = Instant::now(); h.see(&m, Head::own()); h.lived(&mut m, 1.0, &mut l); see += s.elapsed().as_secs_f64();
            if t % 4 == 0 { let s = Instant::now(); had += h.think(t, &mut l) as u32; think += s.elapsed().as_secs_f64(); }
            if [100, 200, 400, 800, 1600].contains(&t) {
                let (mut e, mut s) = (0.0, 0.0); let mut mean = [0.0; K]; let many: Vec<_> = (0..400).map(|_| make(&mut l)).collect(); for m in &many { for k in 0..K { mean[k] += m.1[k] / 400.0; } }
                for (x, by) in &many { let p = h.becomes.say(&h.before(x)); for k in 0..K { e += (by[k] - p[k]).powi(2); s += (by[k] - mean[k]).powi(2); } }
                line += &format!(" {t}: {:.2}", 1.0 - e / s);
            }
        }
        println!("world {w}: foretold after{line}; ideas had {had}, deepest {}; a moment {:.1} µs, a sitting {:.0} µs", h.ideas.iter().flatten().map(|i| i.deep).max().unwrap_or(0), see * 1e6 / 1600.0, think * 1e6 / 400.0);
    }
    let _ = IDEAS;
}
