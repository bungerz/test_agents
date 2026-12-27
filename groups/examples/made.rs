//! made <first world> <how many> [hear|sign|hit|mixed]: does deciding together bring people anything?
//! For the four seasons of every 20th year: world place year people | what the group made of the best one work could bring; the same if all had done
//! what most wanted; if each had done what they wanted; if all had done what the one most listened to wanted (-1: nobody is) |
//! did most do what most wanted; part who did what they wanted; part who wanted the most wanted | how much heads hold for others, and against
use groups::{given::*, land::*, signs::*, start::*, world::*};
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (first, n): (u64, u64) = (a[0].parse().unwrap(), a[1].parse().unwrap());
    let mut can = Can::default();
    match a.get(2).map(|s| s.as_str()) { None => {} Some("hear") => can.hear = false, Some("sign") => can.by_sign = false, Some("hit") => can.hit = false, Some("mixed") => can.mixed = true, _ => panic!("what?") }
    (first..first + n).collect::<Vec<u64>>().into_par_iter().with_max_len(1).for_each(|s| {
        let mut w = begin(s, CHANGES[0], can.clone());
        for y in 1..=500 {
            for _ in 0..4 {
                w.season();
                if y % 20 != 0 { continue; }
                for c in 0..PLACES {
                    let who = &w.places[c].who;
                    let (mut want, mut did, mut own, mut big, mut neg, mut m, mut lead) = ([0.0f32; 4], [0.0f32; 4], 0.0, 0.0f32, 0.0f32, 0.0, (1u16, 9usize));
                    for &i in who { let p = &w.p[i as usize]; if p.born >= w.now - 1 { continue; } m += 1.0; let (x, z) = (p.wish as usize, p.act.min(TOGETHER as u8) as usize); want[x] += 1.0; did[z] += 1.0; if x == z { own += 1.0; } if p.named > lead.0 { lead = (p.named, x); }
                        let h = &p.head.words; for x in 0..h.n { if h.sign[x] & ALONG != 0 { if h.w[x] > 0.0 { big += h.w[x] } else { neg -= h.w[x] } } } }
                    if m < 10.0 { continue; }
                    let g = w.places[c].good;
                    let made = |v: &[f32; 4]| (0..3).map(|o| g[o] * w.land.many(o, v[o]) * v[o]).sum::<f32>() + v[3] * REST;
                    let top = |v: &[f32; 4]| (0..4).fold(0, |b, o| if v[o] > v[b] { o } else { b });
                    let one = |o: usize| { let mut v = [0.0; 4]; v[o] = m; made(&v) };
                    let best = (0..3).map(one).fold(0.0, f32::max);
                    let t = top(&want);
                    println!("{s} {c} {y} {m} {:.3} {:.3} {:.3} {:.3} {} {:.3} {:.3} {:.2} {:.2}", made(&did) / best, one(t) / best, made(&want) / best, if lead.1 < 9 { one(lead.1) / best } else { -1.0 }, (top(&did) == t) as u8, own / m, want[t] / m, big / m, neg / m);
                }
            }
        }
    });
}
