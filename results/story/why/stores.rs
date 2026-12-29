//! stores <from> <to> <months>: food at hand, hunger when gathering, for `fixed` and `all`. Only looks.
use folk::world::Country; use story::{world::*}; use rayon::prelude::*;
fn main() { let a: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let jobs: Vec<(usize, bool)> = (a[0]..=a[1]).flat_map(|c| [(c, false), (c, true)]).collect();
    let out: Vec<String> = jobs.into_par_iter().map(|(c, learns)| { let mut w = World::on(&Country::new(c as u64), 1, Way { learns, ..Way::default() }); let need = folk::given::DAY.max(1.0); let _ = need; let mut s = String::new();
        let (mut store, mut n, mut h1, mut h2) = (0.0f64, 0.0f64, 0.0f64, 0.0f64); let mut hist = [0.0f64; 6]; let mut acts: std::collections::BTreeMap<String, (f64, f64, f64, f64)> = Default::default(); let mut turns = 0.0;
        for m in 0..a[2] * MOM { if m == a[2] * MOM / 4 { w.chosen = Some(vec![]); }
            w.moment(); if m < a[2] * MOM / 4 { continue; }
            let on: Vec<u32> = (0..w.p.len() as u32).filter(|i| w.p[*i as usize].on && w.acts(*i)).collect(); turns += on.len() as f64; let hungry: Vec<f32> = w.p.iter().map(|p| p.hungry).collect();
            for (k, l, more, r, i) in w.chosen.as_mut().unwrap().drain(..) { let e = acts.entry(k).or_default(); e.0 += 1.0; e.1 += l as f64; e.2 += more as f64; e.3 += hungry[i as usize] as f64; let _ = r; }
            for i in on { let c = w.p[i as usize].cell; let all = w.cells[c as usize].people.len() as f32; let f: f32 = w.in_reach(i, true, true).iter().map(|x| w.feeds(*x)).sum::<f32>(); let _ = all; let own: f32 = w.in_reach(i, true, false).iter().map(|x| w.feeds(*x)).sum(); store += (own / 2.2) as f64; let g = w.p[i as usize].hungry; h1 += g as f64; h2 += (f / all / 2.2) as f64; n += 1.0; hist[((g * 4.0) as usize).min(5)] += 1.0; } }
        s += &format!("country {c} learns {learns} people {} | own food days {:.1}, camp food days each {:.1}, hunger {:.3}, hunger 0,.25,.5,.75,1,1.25+: {:?}\n", w.people(), store / n, h2 / n, h1 / n, hist.map(|x| (1000.0 * x / n).round() / 10.0));
        for (k, e) in &acts { if e.0 / turns > 0.005 { s += &format!("   {k:16} {:.3} a moment, looked {:.3}, learned {:.3}, hunger {:.3}\n", e.0 / turns, e.1 / e.0, e.2 / e.0, e.3 / e.0); } } s }).collect(); for s in out { print!("{s}"); } }
const MOM: usize = story::given::MOMENTS as usize;
