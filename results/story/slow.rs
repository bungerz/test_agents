// slow.rs: can somebody who only learns from good and bad find out what pays much later? A small calculation, no world. rustc -O slow.rs && ./slow
// There are 30 things of 5 kinds. Each moment one sees 8 of them by luck and does one of 8 deeds to one of them. Most deeds feel a little good or bad at once.
// One kind, by luck, can be brought along: the right deed, then a wait, the next right deed, ... and the last one feels very good. While it waits it looks different, as a sprout does.
// All learners are the same but for one thing: to what they hold what they feel. `now`: only to the deed itself. `time`: to what they did shortly before, whatever it was (the usual way, SARSA(lambda), with the best of 12 settings chosen for it
// afterwards, in its favour). `thing`: when one does something to a thing again, how it draws one then is what came of what one did to it last. All learners hold a feeling against how a moment usually feels, because a moment spent here isn't spent elsewhere. `jump`: the same, but in a world where the good comes at another thing than the one one worked on.
struct Luck(u64);
impl Luck { fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB); z ^ (z >> 31) } fn unit(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 } fn below(&mut self, n: usize) -> usize { (self.unit() * n as f64) as usize } fn bell(&mut self) -> f64 { (-2.0 * (1.0 - self.unit()).ln()).sqrt() * (6.283185 * self.unit()).cos() } }
const N: usize = 30; const KINDS: usize = 5; const DEEDS: usize = 8; const SEES: usize = 8; const GOOD: f64 = 30.0; const TIRES: f64 = 0.2;
#[derive(Clone, Copy, PartialEq)] enum How { Now, Time(f64, f64), Thing(f64), Jump(f64), Knows }
fn looks(steps: usize) -> usize { KINDS + 2 * steps }
fn live(seed: u64, how: How, steps: usize, wait: usize, moments: usize) -> f64 {
    let mut w = Luck(seed * 7919 + 1); let special = w.below(KINDS); let right: Vec<usize> = (0..steps + 1).map(|_| w.below(DEEDS)).collect(); let n = looks(steps); let feels: Vec<f64> = (0..n * DEEDS).map(|_| if w.unit() < 0.5 { 0.0 } else { 0.5 * w.bell() }).collect();
    let mut l = Luck(seed * 104729 + 5); let kind: Vec<usize> = (0..N).map(|i| i % KINDS).collect(); let mut done = [0usize; N]; let mut ready = [0usize; N]; let mut last = [(usize::MAX, 0usize, 0.0f64); N];
    let mut q = vec![0.0f64; n * DEEDS]; let mut trace = vec![0.0f64; n * DEEDS]; let mut before: Option<(usize, f64)> = None; let mut sum = 0.0; let mut usual = 0.0;
    // how a thing looks: its kind; or how far it is, and whether it still waits
    let look = |i: usize, t: usize, done: &[usize; N], ready: &[usize; N]| if done[i] == 0 { kind[i] } else { KINDS + 2 * (done[i] - 1) + (t >= ready[i]) as usize };
    for t in 0..moments {
        let seen: Vec<usize> = (0..SEES).map(|_| l.below(N)).collect(); let mut best = (f64::NEG_INFINITY, seen[0], 0);
        if l.unit() < 0.1 { best = (0.0, seen[l.below(SEES)], l.below(DEEDS)); } else { for &i in &seen { let v = look(i, t, &done, &ready); for d in 0..DEEDS { let x = if how == How::Knows { let mine = kind[i] == special && t >= ready[i] && d == right[done[i]]; feels[v * DEEDS + d] + if mine { GOOD * (done[i] + 1) as f64 } else { 0.0 } } else { q[v * DEEDS + d] + 1e-6 * l.unit() }; if x > best.0 { best = (x, i, d); } } } }
        let (_, i, d) = best; let v = look(i, t, &done, &ready) * DEEDS; let k = v + d; if let How::Thing(g) | How::Jump(g) = how { let (b, at, r) = last[i]; if b != usize::MAX { let pull = (0..DEEDS).map(|d| q[v + d]).fold(0.0, f64::max); q[b] += 0.1 * (r + g.powf((t - at) as f64) * pull - q[b]); } } let mut felt = feels[k] + 0.5 * l.bell() - TIRES;
        if kind[i] == special && t >= ready[i] && d == right[done[i]] { if done[i] == steps { felt += GOOD; done[i] = 0; } else { done[i] += 1; ready[i] = t + wait; if let How::Jump(_) = how { let j = (0..N).filter(|j| kind[*j] == special && *j != i).nth(l.below(N / KINDS - 1)).unwrap(); done.swap(i, j); ready.swap(i, j); } } }
        sum += if t >= moments * 3 / 4 { felt } else { 0.0 };
        usual += 0.002 * (felt - usual); let felt = felt - usual;
        match how { How::Now => q[k] += 0.1 * (felt - q[k]), How::Time(g, lam) => { if let Some((b, r)) = before { let e = r + g * q[k] - q[b]; for x in 0..q.len() { if trace[x] > 1e-4 { q[x] += 0.1 * e * trace[x]; trace[x] *= g * lam; } else { trace[x] = 0.0; } } } trace[k] = 1.0; before = Some((k, felt)); } How::Thing(_) | How::Jump(_) => last[i] = (k, t, felt), How::Knows => {} }
    } sum / (moments - moments * 3 / 4) as f64
}
fn main() {
    let worlds = 60u64; println!("{worlds} worlds each, one life of 20,000 moments. Part of the way from what only learning `now` brings (0) to what knowing everything brings (1), in the last quarter of that life.\nsteps wait |   time  thing   jump | worlds in which `thing` beats `time`");
    let rows = [(1, 3), (1, 30), (1, 180), (1, 700), (2, 180), (3, 180), (5, 180)]; let out: Vec<_> = rows.iter().map(|&(s, w)| std::thread::spawn(move || { let mean = |how: How| (1..=worlds).map(|x| live(x, how, s, w, 20_000)).collect::<Vec<f64>>(); let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let now = mean(How::Now); let all = mean(How::Knows); let thing = mean(How::Thing(0.999)); let jump = mean(How::Jump(0.999)); let mut time = vec![f64::NEG_INFINITY]; for g in [0.9, 0.99, 0.999] { for lam in [0.0, 0.9, 0.99, 0.999] { let v = mean(How::Time(g, lam)); if avg(&v) > avg(&time) { time = v; } } }
        let r = |v: &[f64]| (avg(v) - avg(&now)) / (avg(&all) - avg(&now)); format!("{s:5} {w:4} | {:6.2} {:6.2} {:6.2} | {} of {worlds}", r(&time), r(&thing), r(&jump), thing.iter().zip(&time).filter(|(a, b)| a > b).count()) })).collect(); for o in out { println!("{}", o.join().unwrap()); }
}
