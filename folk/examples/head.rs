//! head <laws> <lucks>: the head alone, with nameless deeds in laws drawn by luck. No land, no food, no people one could know.
//! Do people with more ideas live at least as well as people with fewer? Three ways to weigh doubt side by side.
use earth::luck::*;
use folk::lived::*;
use rayon::prelude::*;

const SPOTS: usize = 6;
#[derive(Clone, Copy, PartialEq, Debug)]
struct Deed { from: usize, to: usize, much: f32, month: usize }
/// What deeds do: each brings something and costs strength; some only bring something if another goes on with what they left; some help or harm those around; how a year turns out is partly luck.
struct Law { alone: [[f32; SPOTS]; SPOTS], then: Vec<(usize, usize, usize, f32)>, near: [[f32; SPOTS]; SPOTS], best: [f32; SPOTS], bad: f32 }
impl Law {
    fn new(seed: u64) -> Law { let mut l = Luck(mix(seed, 0x4EAD, 1));
        let alone = std::array::from_fn(|_| std::array::from_fn(|_| if l.chance(0.15) { 2.0 * l.unit() } else { -0.3 * l.unit() }));
        let then = (0..20).map(|_| (l.below(SPOTS), l.below(SPOTS), l.below(SPOTS), 1.0 + 4.0 * l.unit())).collect();
        let near = std::array::from_fn(|_| std::array::from_fn(|_| if l.chance(0.3) { l.bell() } else { 0.0 })); let best = std::array::from_fn(|_| 12.0 * l.unit()); Law { alone, then, near, best, bad: 0.3 + 0.7 * l.unit() } }
    /// What it brings: less and less the more of it, and only in its months.
    fn fits(&self, d: &Deed) -> f32 { let far = (d.month as f32 - self.best[d.to] + 6.0).rem_euclid(12.0) - 6.0; d.much / (1.0 + d.much) * 2.0 * (0.3 + 0.7 * (-far * far / 8.0).exp()) }
    fn feels(&self, life: &[Deed]) -> f32 {
        let mut s = 0.0; let mut tired = 0.0; for (k, d) in life.iter().enumerate() { tired += d.much; if life[..k].iter().any(|o| o.from == d.from && o.to == d.to) { continue; } s += self.alone[d.from][d.to] * self.fits(d);
            for t in &self.then { if t.0 == d.from && t.1 == d.to { if let Some(o) = life.iter().find(|o| o.from == t.1 && o.to == t.2) { s += t.3 * self.fits(d).min(self.fits(o)); } } } }
        // who does nothing for the body goes hungry
        let fed: f32 = life.iter().filter(|d| d.to == 0).map(|d| self.fits(d)).sum(); s - (tired / 4.0).powi(2) - 12.0 * (1.0 - fed).max(0.0).powi(2)
    }
    fn others(&self, life: &[Deed]) -> f32 { life.iter().map(|d| self.near[d.from][d.to] * self.fits(d)).sum() }
}
fn seen(d: &Deed) -> OneDeed { let mut u = [0.0; DEED]; u[0] = 1.0; u[1 + d.from] = 1.0; u[8 + d.to] = 1.0; let a = d.month as f32 / 12.0 * std::f32::consts::TAU; u[15] = a.sin(); u[16] = a.cos(); u[17] = (1.0 + d.much).ln(); u[18 + d.from] = u[17]; u[25 + d.to] = u[17]; u }
fn any(l: &mut Luck, from: Option<usize>) -> Deed { Deed { from: from.unwrap_or_else(|| l.below(SPOTS)), to: l.below(SPOTS), much: 0.2 * 25f32.powf(l.unit()), month: l.below(12) } }
struct One { head: Head, life: Vec<Deed>, was: Vec<Deed>, place: usize, brave: f32, burnt: f32, hoped: Option<(f32, f32, f32)> }
fn as_row(life: &[Deed], around: &Others) -> Row { let mut v = [0.0; LIFE]; for d in life { into_life(&mut v, &seen(d), 1.0); } row(&[0.0; SEES], &v, around) }
fn idea(l: &mut Luck, me: usize, p: &[One], life: &[Deed]) -> Vec<Deed> {
    let mut v = life.to_vec(); let n = v.len(); let near: Vec<usize> = (0..p.len()).filter(|o| *o != me && p[*o].place == p[me].place).collect(); let o = &p[near[l.below(near.len())]].life;
    match l.below(6) { 0 if n > 0 => { v.remove(l.below(n)); } 1 if n > 0 => { let k = l.below(n); if l.chance(0.5) { v[k].much = (v[k].much * 2f32.powf(l.bell())).min(5.0); } else { v[k].month = l.below(12); } } 2 if !o.is_empty() => v.push(o[l.below(o.len())]), 3 => v = o.clone(), 4 => v = p[me].was.clone(),
        _ => { let mut from = None; for _ in 0..1 + l.below(3) { let d = any(l, from); from = Some(d.to); v.push(d); } } } v
}
/// How life feels on average in the last half, with so many ideas a year; and how far hopes went beyond what came.
fn live(seed: u64, luck: u64, ideas: usize, by: Doubt, seen_others: bool) -> (f32, f32, [f32; 2]) {
    let law = Law::new(seed); let mut l = Luck(mix(seed, luck, 77)); let start: Vec<Deed> = (0..200).map(|_| vec![any(&mut l, None), Deed { to: 0, ..any(&mut l, None) }]).max_by(|a, b| law.feels(a).min(-2.0).total_cmp(&law.feels(b).min(-2.0))).unwrap();
    let mut p: Vec<One> = (0..40).map(|i| One { head: Head::new(by), life: start.clone(), was: start.clone(), place: i % 4, brave: 0.5 * (0.7 * l.bell()).exp(), burnt: 0.0, hoped: None }).collect(); let (mut sum, mut over, mut n, mut m) = (0.0f64, 0.0f64, 0.0, 0.0);
    for y in 0..60 {
        let around = |p: &[One], c: usize, me: usize| { let mut o = [0.0; OTHERS]; for (i, q) in p.iter().enumerate() { if q.place == c && i != me { for d in &q.life { into_others(&mut o, &seen(d), 0.1); } } } o };
        for i in 0..p.len() { p[i].hoped = None; if ideas == 0 { continue; } let o = around(&p, p[i].place, i); let now = as_row(&p[i].life, &o); let (mut best, mut at, mut last) = (0.0f32, None, vec![]);
            for _ in 0..ideas { let v = idea(&mut l, i, &p, &p[i].life); if v.len() > 8 { continue; } let h = p[i].head.hopes(&as_row(&v, &o), &now); if h > best { best = h; at = Some(v.clone()); } last = v; }
            if l.chance((p[i].brave * (-p[i].burnt).exp()).min(1.0)) && !last.is_empty() { at = Some(idea(&mut l, i, &p, &p[i].life.clone())); }
            if let Some(v) = at { let r = as_row(&v, &o); let q = &mut p[i]; if v != q.life { q.hoped = Some((q.head.say(&r) - q.head.say(&now), q.head.unsure(&r, &now), q.head.say(&now))); q.was = std::mem::replace(&mut q.life, v); } } }
        let all = 0.7 * law.bad * l.bell(); let felt: Vec<f32> = (0..p.len()).map(|i| law.feels(&p[i].life) + 0.1 * (0..p.len()).filter(|o| *o != i && p[*o].place == p[i].place).map(|o| law.others(&p[o].life)).sum::<f32>() + all + 0.7 * law.bad * l.bell()).collect();
        let rows: Vec<Row> = (0..p.len()).map(|i| as_row(&p[i].life, &around(&p, p[i].place, i))).collect();
        for i in 0..p.len() { p[i].head.learn(&rows[i], felt[i], 1.0, true); if let Some((h, u, stay)) = p[i].hoped { let came = felt[i] - stay; p[i].head.trusts(h, u, came); let w = p[i].head.differs(); p[i].burnt += (-came / w).clamp(0.0, 3.0) * 0.1; if y >= 30 { over += (h - came) as f64; m += 1.0; } } if seen_others { for _ in 0..12 { let o = l.below(p.len()); if o != i && p[o].place == p[i].place { p[i].head.learn(&rows[o], felt[o], 1.0, false); } } } if y >= 30 { sum += felt[i] as f64; n += 1.0; } }
        for i in 0..p.len() { if l.chance(0.03) { let near: Vec<usize> = (0..p.len()).filter(|o| *o != i && p[*o].place == p[i].place).collect(); let o = near[l.below(near.len())]; let (head, life) = (p[o].head.handed_on(), p[o].life.clone()); p[i] = One { head, was: life.clone(), life, place: p[i].place, brave: 0.5 * (0.7 * l.bell()).exp(), burnt: 0.0, hoped: None }; } }
    }
    ((sum / n) as f32, (over / f64::max(m, 1.0)) as f32, std::array::from_fn(|k| p.iter().map(|q| q.head.trusted()[k]).sum::<f32>() / p.len() as f32))
}
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let (laws, lucks) = (a[0], a[1]);
    for by in [Doubt::Plain, Doubt::OwnNoise, Doubt::Trust] { let mut line = format!("{by:?}:"); let mut was: Option<Vec<f32>> = None;
        for (ideas, others) in [(0, true), (10, true), (40, true), (160, true), (40, false)] { let r: Vec<(f32, f32, [f32; 2])> = (0..laws * lucks).into_par_iter().map(|k| live(1 + k / lucks, 1 + k % lucks, ideas, by, others)).collect(); let v: Vec<f32> = r.iter().map(|x| x.0).collect(); let n = v.len() as f32; let up = was.as_ref().map_or(0, |w| v.iter().zip(w).filter(|(a, b)| a > b).count());
            line += &format!("  {ideas}{}: {:.2} (hoped too much by {:.2}, better than the one before in {up})", if others { "" } else { " alone" }, v.iter().sum::<f32>() / n, r.iter().map(|x| x.1).sum::<f32>() / n); was = Some(v); }
        println!("{line}"); if by == Doubt::Trust { let r: Vec<_> = (0..laws).map(|k| live(1 + k, 1, 10, by, true)).collect(); println!("trust {:.2?}", r.iter().map(|x| x.2).collect::<Vec<_>>()); } }
    let top: Vec<f32> = (0..laws).into_par_iter().map(|k| best(&Law::new(1 + k), k)).collect(); println!("whoever knows the law: {:.2}", top.iter().sum::<f32>() / laws as f32);
}
/// A search with the law itself in hand.
fn best(law: &Law, k: u64) -> f32 { let mut l = Luck(mix(k, 5, 5)); let mut top = f32::MIN; for _ in 0..8 { let mut v = vec![any(&mut l, None)]; let mut now = law.feels(&v); for _ in 0..6000 { let mut w = v.clone(); let n = w.len(); match l.below(4) { 0 if n > 1 => { w.remove(l.below(n)); } 1 => { let k = l.below(n); w[k].much = (w[k].much * 2f32.powf(l.bell())).min(5.0); } 2 => { let k = l.below(n); w[k].month = l.below(12); } _ => { let mut from = None; for _ in 0..1 + l.below(3) { let d = any(&mut l, from); from = Some(d.to); w.push(d); } } } if w.len() > 8 { continue; } let f = law.feels(&w); if f > now { now = f; v = w; } } top = top.max(now); } top }
