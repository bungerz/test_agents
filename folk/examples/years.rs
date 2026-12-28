//! years <from> <to> <lucks> [0: ideas built on ideas | 1: more people, more time | 2: only 10 and 160 ideas]: a head that remembers whole years and goes by likeness,
//! with nameless deeds in laws drawn by luck. No land, no food, no people one could know. Do people with more ideas live at least as well as people with fewer?
use earth::luck::*;
use folk::{lived::*, years::*};
use rayon::prelude::*;

const SPOTS: usize = 6;
#[derive(Clone, Copy, PartialEq, Debug)]
struct Deed { from: usize, to: usize, much: f32, month: usize }
/// What deeds do: each brings something and costs strength; some only bring something if another goes on with what they left; some help or harm those around; how a year turns out is partly luck.
struct Law { alone: [[f32; SPOTS]; SPOTS], then: Vec<(usize, usize, usize, f32)>, near: [[f32; SPOTS]; SPOTS], best: [f32; SPOTS], bad: f32, needs: [[Option<(usize, f32)>; SPOTS]; SPOTS] }
impl Law {
    fn new(seed: u64) -> Law { let mut l = Luck(mix(seed, 0x4EAD, 1));
        let alone = std::array::from_fn(|_| std::array::from_fn(|_| if l.chance(0.15) { 2.0 * l.unit() } else { -0.3 * l.unit() }));
        let then = (0..20).map(|_| (l.below(SPOTS), l.below(SPOTS), l.below(SPOTS), 1.0 + 4.0 * l.unit())).collect();
        let near = std::array::from_fn(|_| std::array::from_fn(|_| if l.chance(0.3) { l.bell() } else { 0.0 })); let best = std::array::from_fn(|_| 12.0 * l.unit()); let bad = 0.3 + 0.7 * l.unit(); let needs = std::array::from_fn(|_| std::array::from_fn(|_| if l.chance(0.5) { Some((l.below(3), if l.chance(0.5) { 1.0 } else { -1.0 })) } else { None })); Law { alone, then, near, best, bad, needs } }
    /// What it brings: less and less the more of it, and only in its months.
    fn fits(&self, d: &Deed, here: &[f32; 3]) -> f32 { let good = match self.needs[d.from][d.to] { Some((k, s)) if d.to != 0 => 0.1 + 0.9 / (1.0 + (-4.0 * s * here[k]).exp()), _ => 1.0 }; good * self.alike(d) }
    fn alike(&self, d: &Deed) -> f32 { let far = (d.month as f32 - self.best[d.to] + 6.0).rem_euclid(12.0) - 6.0; d.much / (1.0 + d.much) * 2.0 * (0.3 + 0.7 * (-far * far / 8.0).exp()) }
    fn feels(&self, life: &[Deed], here: &[f32; 3]) -> f32 {
        let mut s = 0.0; let mut tired = 0.0; for (k, d) in life.iter().enumerate() { tired += d.much; if life[..k].iter().any(|o| o.from == d.from && o.to == d.to) { continue; } s += self.alone[d.from][d.to] * self.fits(d, here);
            for t in &self.then { if t.0 == d.from && t.1 == d.to { if let Some(o) = life.iter().find(|o| o.from == t.1 && o.to == t.2) { s += t.3 * self.fits(d, here).min(self.fits(o, here)); } } } }
        // who does nothing for the body goes hungry
        let fed: f32 = life.iter().filter(|d| d.to == 0).map(|d| self.fits(d, here)).sum(); s - (tired / 4.0).powi(2) - 12.0 * (1.0 - fed).max(0.0).powi(2)
    }
    fn others(&self, life: &[Deed], here: &[f32; 3]) -> f32 { life.iter().map(|d| self.near[d.from][d.to] * self.fits(d, here)).sum() }
}
fn seen(d: &Deed) -> OneDeed { let mut u = [0.0; DEED]; u[0] = 1.0; u[1 + d.from] = 1.0; u[8 + d.to] = 1.0; let a = d.month as f32 / 12.0 * std::f32::consts::TAU; u[15] = a.sin(); u[16] = a.cos(); u[17] = (1.0 + d.much).ln(); u[18 + d.from] = u[17]; u[25 + d.to] = u[17]; u }
fn any(l: &mut Luck, from: Option<usize>) -> Deed { Deed { from: from.unwrap_or_else(|| l.below(SPOTS)), to: l.below(SPOTS), much: 0.2 * 25f32.powf(l.unit()), month: l.below(12) } }
struct One { head: Years, life: Vec<Deed>, was: Vec<Deed>, place: usize, brave: f32, burnt: f32 }
fn as_life(life: &[Deed]) -> Life { let mut v = [0.0; LIFE]; for d in life { into_life(&mut v, &seen(d), 1.0); } v }
fn idea(l: &mut Luck, me: usize, p: &[One], life: &[Deed]) -> Vec<Deed> {
    let mut v = life.to_vec(); let n = v.len(); let near: Vec<usize> = (0..p.len()).filter(|o| *o != me && p[*o].place == p[me].place).collect(); let o = &p[near[l.below(near.len())]].life;
    match l.below(6) { 0 if n > 0 => { v.remove(l.below(n)); } 1 if n > 0 => { let k = l.below(n); if l.chance(0.5) { v[k].much = (v[k].much * 2f32.powf(l.bell())).min(5.0); } else { v[k].month = l.below(12); } } 2 if !o.is_empty() => v.push(o[l.below(o.len())]), 3 => v = o.clone(), 4 => v = p[me].was.clone(),
        _ => { let mut from = None; for _ in 0..1 + l.below(3) { let d = any(l, from); from = Some(d.to); v.push(d); } } } v
}

/// Life on average in the last half, with so many ideas a year. `years`: how long; `people`; `hear`: of how many others' years one hears.
#[derive(Clone, Copy)]
struct How { far: bool, ideas: usize, hear: usize, people: usize, years: usize }
fn live(seed: u64, luck: u64, h: How) -> [f32; 4] {
    let law = Law::new(seed); let mut l = Luck(mix(seed, luck, 77)); let mut places: Vec<[f32; 3]> = (0..h.people / 10).map(|_| std::array::from_fn(|_| l.bell())).collect(); let start: Vec<Deed> = (0..200).map(|_| vec![any(&mut l, None), Deed { to: 0, ..any(&mut l, None) }]).max_by(|a, b| law.feels(a, &places[0]).min(-2.0).total_cmp(&law.feels(b, &places[0]).min(-2.0))).unwrap();
    let mut p: Vec<One> = (0..h.people).map(|i| One { head: Years::default(), life: start.clone(), was: start.clone(), place: i % (h.people / 10), brave: 0.5 * (0.7 * l.bell()).exp(), burnt: 0.0 }).collect(); let (mut sum, mut n) = (0.0f64, 0.0); let mut look = [0.0f64; 4]; let mut hope = vec![None; h.people];
    let sees = |g: &[f32; 3]| { let mut s = [0.0; SEES]; s[..3].copy_from_slice(g); s };
    for y in 0..h.years {
        for g in &mut places { for v in g { *v = 0.95 * *v + 0.3 * l.bell(); } }
        let who: Vec<Vec<usize>> = (0..places.len()).map(|c| (0..p.len()).filter(|i| p[*i].place == c).collect()).collect();
        let sums: Vec<Others> = who.iter().map(|w| { let mut o = [0.0; OTHERS]; for i in w { for d in &p[*i].life { into_others(&mut o, &seen(d), 1.0); } } o }).collect();
        let around = |me: &[Deed], c: usize| { let mut o = [0.0; OTHERS]; for d in me { into_others(&mut o, &seen(d), -1.0); } for k in 0..OTHERS { o[k] = (o[k] + sums[c][k]) / (who[c].len() as f32 - 1.0).max(1.0); } o };
        let os: Vec<Others> = p.iter().map(|q| around(&q.life, q.place)).collect();
        for i in 0..p.len() { if h.ideas == 0 { continue; } p[i].head.settle(); let see = sees(&places[p[i].place]); let q = |v: &[Deed]| year(&as_life(v), &see, &os[i]); let (mut best, mut at) = (p[i].head.say(&q(&p[i].life)), None);
            for _ in 0..h.ideas { let from = if h.far { at.as_ref().map_or(&p[i].life, |a: &Vec<Deed>| a) } else { &p[i].life }; let v = idea(&mut l, i, &p, from); if v.len() > 8 { continue; } let g = p[i].head.say(&q(&v)); if g > best { best = g; at = Some(v); } }
            if l.chance((p[i].brave * (-p[i].burnt).exp()).min(1.0)) { let from = p[i].life.clone(); at = Some(idea(&mut l, i, &p, &from)); }
            hope[i] = None; if let Some(v) = at { if v != p[i].life && v.len() <= 8 { if y >= h.years / 2 { hope[i] = Some(p[i].head.say(&q(&v))); } let q = &mut p[i]; q.was = std::mem::replace(&mut q.life, v); } } }
        let all = 0.7 * law.bad * l.bell(); let gives: Vec<f32> = p.iter().map(|q| law.others(&q.life, &places[q.place])).collect(); let place: Vec<f32> = who.iter().map(|w| w.iter().map(|i| gives[*i]).sum()).collect(); let felt: Vec<f32> = (0..p.len()).map(|i| law.feels(&p[i].life, &places[p[i].place]) + 0.1 * (place[p[i].place] - gives[i]) + all + 0.7 * law.bad * l.bell()).collect();
        let rows: Vec<Year> = p.iter().zip(&os).map(|(q, o)| year(&as_life(&q.life), &sees(&places[q.place]), o)).collect();
        for i in 0..p.len() { p[i].head.settle(); p[i].head.learn(&rows[i], felt[i], 1.0); let w = &who[p[i].place]; for _ in 0..h.hear { let o = if l.chance(0.2) { l.below(p.len()) } else { w[l.below(w.len())] }; if o != i { p[i].head.learn(&rows[o], felt[o], 1.0); } } if y >= h.years / 2 { sum += felt[i] as f64; n += 1.0; look[2] += w.iter().filter(|o| p[**o].life == p[i].life).count() as f64 / w.len() as f64; if let Some(x) = hope[i] { look[0] += (x - felt[i]) as f64; look[1] += 1.0; } } }
        for i in 0..p.len() { if l.chance(0.03) { let near: Vec<usize> = (0..p.len()).filter(|o| *o != i && p[*o].place == p[i].place).collect(); let o = near[l.below(near.len())]; let (head, life) = (p[o].head.clone(), p[o].life.clone()); p[i] = One { head, was: life.clone(), life, place: p[i].place, brave: 0.5 * (0.7 * l.bell()).exp(), burnt: 0.0 }; } }
    }
    [(sum / n) as f32, (look[0] / look[1].max(1.0)) as f32, (look[1] / n) as f32, (look[2] / n) as f32]
}
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|v| v.parse().ok()).collect(); let (from, to, lucks) = (a[0] as u64, a[1] as u64, a[2] as u64); let laws = to - from + 1; let usual = How { far: false, ideas: 40, hear: 12, people: 40, years: 60 };
    let mut ways = vec![("0 ideas", How { ideas: 0, ..usual }), ("10 ideas", How { ideas: 10, ..usual }), ("40 ideas", usual), ("160 ideas", How { ideas: 160, ..usual }), ("40 ideas, alone", How { hear: 0, ..usual })]; if a.len() > 3 && a[3] == 0.0 { for w in &mut ways { w.1.far = true; } } else if a.len() > 3 && a[3] == 2.0 { ways = vec![("10 ideas", How { ideas: 10, ..usual }), ("160 ideas", How { ideas: 160, ..usual })]; } else if a.len() > 3 { ways = vec![("160 people", How { people: 160, ..usual }), ("240 years", How { years: 240, ..usual })]; }
    let mut was: Option<Vec<f32>> = None; for (name, h) in ways { let r: Vec<[f32; 4]> = (0..laws * lucks).into_par_iter().map(|k| live(from + k / lucks, 1 + k % lucks, h)).collect(); let m = |k: usize| r.iter().map(|x| x[k]).sum::<f32>() / r.len() as f32; let v: Vec<f32> = r.chunks(lucks as usize).map(|c| c.iter().map(|x| x[0]).sum::<f32>() / lucks as f32).collect(); let up = was.as_ref().map_or(0, |w| v.iter().zip(w).filter(|(a, b)| a > b).count()); println!("{name}: {:.2} (better than the line before in {up} of {laws}); a change brings {:.2} less than hoped, {:.2} changes a year, {:.2} of those around live exactly alike", v.iter().sum::<f32>() / laws as f32, m(1), m(2), m(3)); println!("  each|{name}|{}", v.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(" ")); was = Some(v); }
    let top: Vec<f32> = (0..laws).into_par_iter().map(|k| best(&Law::new(from + k), k)).collect(); println!("whoever knows the law: {:.2}", top.iter().sum::<f32>() / laws as f32);
}
/// A search with the law itself in hand, in a place where nothing stands out.
fn best(law: &Law, k: u64) -> f32 { let mut l = Luck(mix(k, 5, 5)); let here = [0.0; 3]; let mut top = f32::MIN; for _ in 0..8 { let mut v = vec![any(&mut l, None)]; let mut now = law.feels(&v, &here); for _ in 0..6000 { let mut w = v.clone(); let n = w.len(); match l.below(4) { 0 if n > 1 => { w.remove(l.below(n)); } 1 => { let k = l.below(n); w[k].much = (w[k].much * 2f32.powf(l.bell())).min(5.0); } 2 => { let k = l.below(n); w[k].month = l.below(12); } _ => { let mut from = None; for _ in 0..1 + l.below(3) { let d = any(&mut l, from); from = Some(d.to); w.push(d); } } } if w.len() > 8 { continue; } let f = law.feels(&w, &here); if f > now { now = f; v = w; } } top = top.max(now); } top }
