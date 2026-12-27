//! The best possible, from outside: somebody who knows how the situation works decides for all. Not part of any society.
use crate::luck::Luck;
use crate::nature::*;

const GRID: usize = 17;
/// what those with good luck do, and what those with bad luck do
type Plan = [[f32; DEEDS]; 2];

fn part(n: &Nature, q: &Plan) -> [f32; DEEDS] { let mut p = [0.0; DEEDS]; for k in 0..DEEDS { p[k] = (1.0 - n.bad) * q[0][k] + n.bad * q[1][k]; } p }
/// How people feel on average under a plan, and how the place looks next.
fn life(n: &Nature, s: &Spot, q: &Plan) -> (f32, f32) {
    let p = part(n, q);
    let luck = [1.0, n.left];
    let share = [1.0 - n.bad, n.bad];
    let mut has = [[0.0f32; DEEDS]; 2];
    for z in 0..2 { for k in 0..DEEDS { if q[z][k] > 0.0 { has[z][k] = n.brings(s, k, &p, luck[z]); } } }
    // from hand to hand: how often somebody gives to me or takes from me, and how much on average
    let mean: f32 = (0..2).map(|z| (0..DEEDS).map(|k| share[z] * q[z][k] * has[z][k]).sum::<f32>()).sum();
    let (mut give, mut gift, mut rob, mut robs) = (0.0, 0.0, 0.0, 0.0);
    for z in 0..2 { for k in 0..DEEDS { let (w, h) = (share[z] * q[z][k], n.hands[k]); if h > 0.0 { give += w; gift += w * h * has[z][k]; } else if h < 0.0 { rob += w; robs -= w * h; } } }
    let (gift, robs) = (if give > 0.0 { gift / give } else { 0.0 }, if rob > 0.0 { robs / rob } else { 0.0 });
    let mut f = 0.0;
    for z in 0..2 { for k in 0..DEEDS {
        let w = share[z] * q[z][k];
        if w == 0.0 { continue; }
        let h = n.hands[k];
        let g = if h > 0.0 { has[z][k] * (1.0 - h) } else { has[z][k] - h * mean };
        if give + rob == 0.0 { f += w * feels(g); continue; }
        let (a, b) = (give.min(1.0), rob.min(1.0));
        f += w * ((1.0 - a) * ((1.0 - b) * feels(g) + b * feels(g * (1.0 - robs))) + a * ((1.0 - b) * feels(g + gift) + b * feels((g + gift) * (1.0 - robs))));
    } }
    (f, if n.back > 0.0 { n.next(s.stock, &p) } else { s.stock })
}
const AHEAD: f32 = 0.98;
fn worth(v: &[f32; GRID], s: f32) -> f32 { let x = s.clamp(0.0, 1.0) * (GRID - 1) as f32; let i = (x as usize).min(GRID - 2); v[i] + (v[i + 1] - v[i]) * (x - i as f32) }
fn best(n: &Nature, s: &Spot, v: &[f32; GRID], from: Option<Plan>) -> (f32, Plan) {
    let val = |q: &Plan| { let (f, t) = life(n, s, q); f + AHEAD * worth(v, t) };
    let mut b = (f32::MIN, [[0.2; DEEDS]; 2]);
    if let Some(q) = from { b = (val(&q), q); }
    for x in 0..DEEDS { for y in 0..DEEDS { if n.bad == 0.0 && x != y { continue; } let mut q = [[0.0; DEEDS]; 2]; q[0][x] = 1.0; q[1][y] = 1.0; let f = val(&q); if f > b.0 { b = (f, q); } } }
    for step in [0.3, 0.1, 0.03] { for _ in 0..12 {
        let was = b.0;
        for z in 0..if n.bad > 0.0 { 2 } else { 1 } { for x in 0..DEEDS { for y in 0..DEEDS { if x != y && b.1[z][x] > 0.0 {
            let mut q = b.1; let d = q[z][x].min(step); q[z][x] -= d; q[z][y] += d; if n.bad == 0.0 { q[1] = q[0]; }
            let f = val(&q); if f > b.0 + 1e-6 { b = (f, q); }
        } } } }
        if b.0 <= was + 1e-6 { break; }
    } }
    b
}
/// How well people live if somebody who knows everything decides for all, in places of `size` people, from one season to another.
pub fn possible(n: &Nature, size: usize, places: usize, from: usize, to: usize, seed: u64) -> f32 {
    let mut v = [0.0f32; GRID];
    if n.back > 0.0 {
        let mut plan = [None; GRID];
        for _ in 0..150 { let mut w = v; for i in 0..GRID { let s = Spot { stock: i as f32 / (GRID - 1) as f32, now: [0.0; DEEDS], at: 0, time: 0 }; let (f, q) = best(n, &s, &v, plan[i]); w[i] = f; plan[i] = Some(q); } let m = w[GRID / 2]; for x in &mut w { *x -= m; } v = w; }
    }
    let mut l = Luck(seed);
    let (mut sum, mut count) = (0.0f64, 0.0f64);
    let mut got = vec![];
    for c in 0..places {
        let start = from.saturating_sub(80);
        let mut s = n.spot(c, start);
        let mut plan = None;
        for t in start..to {
            if n.back > 0.0 || n.wander > 0.0 || t == start { plan = Some(best(n, &s, &v, plan).1); }
            let q = plan.unwrap();
            let luck: Vec<f32> = (0..size).map(|_| if l.chance(n.bad) { n.left } else { 1.0 }).collect();
            // so many do each as the plan says, as closely as whole people allow
            let mut deed = vec![0u8; size];
            for z in 0..2 {
                let mut who: Vec<usize> = (0..size).filter(|&i| (luck[i] == 1.0) == (z == 0)).collect();
                l.mixup(&mut who);
                let (m, r) = (who.len() as f32, l.unit());
                for (x, &i) in who.iter().enumerate() { let u = (x as f32 + r) / m; let mut c = 0.0; let mut k = 0; while k < DEEDS - 1 { c += q[z][k]; if u < c { break; } k += 1; } deed[i] = k as u8; }
            }
            n.season(&mut s, &deed, &luck, &mut got, &mut l);
            if t >= from { for g in &got { sum += feels(*g) as f64; count += 1.0; } }
        }
    }
    (sum / count) as f32
}
