//! What do people think? cargo run --release -p meet --example inside -- <situation> <size> <seasons>
use meet::{given::*, nature::*, people::*};
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let n = Nature::draw(a[0] as u64);
    let f = a.get(3).map_or(1.0, |x| *x as f32);
    let mut w = Society::new(n.clone(), if a[1] > 50 { 8 } else { 12 }, a[1], Inborn { feels: FEELS * f, back: BACK, ahead: AHEAD, curious: CURIOUS }, ALL, a[0] as u64);
    for _ in 0..a[2] { w.season(); }
    for c in 0..4 {
        let part = w.part[c];
        let s = &w.places[c].spot;
        let truth: [f32; DEEDS] = std::array::from_fn(|k| { let mut p = [0.0; DEEDS]; p[k] = 1.0; (1.0 - n.bad) * feels(n.brings(s, k, &p, 1.0)) + n.bad * feels(n.brings(s, k, &p, n.left)) });
        let mut think = [0.0f32; DEEDS];
        for &i in &w.places[c].who { let f = w.p[i as usize].if_all(n.looks(s), 1.0, false); for k in 0..DEEDS { think[k] += f[k] / w.places[c].who.len() as f32; } }
        let (mut felt, mut lack) = ([0.0f32; DEEDS], 0.0);
        for &i in &w.places[c].who { let q = &w.p[i as usize]; let v = q.expects(part, n.looks(s)); for k in 0..DEEDS { felt[k] += v[k] / w.places[c].who.len() as f32; } lack += q.lack / w.places[c].who.len() as f32; }
        println!("   each deed seems worth, with faces {:.2?}  lack {lack:.1}", felt);
        let u: f32 = (0..DEEDS).map(|k| part[k] * think[k]).sum();
        println!("{} place {c}: do {:.2?}\n   if all did it, really {:.2?}\n   they think            {:.2?}  (now {u:.2})", a[0], part, truth, think);
    }
}
