//! "Take it away and compare." The same world is lived through again several times with other luck, once as it is and
//! once with something taken away from everybody. What makes no difference here was not needed, whatever it looks like.

use people::world::{Cut, World};
use rayon::prelude::*;

/// Hours of life that a death counts for when toil and loss are put into one number (the same as in people's own minds).
const LIFE: f32 = 20_000.0;

#[derive(Clone, Copy, Debug)]
pub struct Life {
    pub people: f32,
    /// hours of toil and loss for each person in a year: work, and deaths counted as hours
    pub toil: f32,
    pub died: f32,
    pub work: f32,
}
/// Reads "use:cutting soft stuff", "work:3", "act:Heat", "fields", "herds", "things", "groups", "large:20", "words", "nothing", "harm:0.1".
pub fn apply(w: &mut World, what: &str) -> Result<(), String> {
    let (a, b) = what.split_once(':').unwrap_or((what, ""));
    let mut c = Cut::default();
    match a {
        "nothing" => {}
        "use" => { let u = nature::senses::USE_NAMES.iter().position(|x| *x == b).ok_or_else(|| format!("no such use; there are: {}", nature::senses::USE_NAMES.join(", ")))?; c.uses = 1 << u; }
        "uses" => c.uses = u32::MAX,
        "act" => { let u = nature::acts::ACTS.iter().position(|x| format!("{x:?}") == b).ok_or_else(|| format!("no such act; there are: {:?}", nature::acts::ACTS))?; c.acts = 1 << nature::acts::ACTS[u] as u32; }
        "work" => { let k = people::works::DOING.iter().position(|x| *x == b).or(b.parse().ok()).ok_or_else(|| format!("no such work; there are: {}", people::works::DOING.join(", ")))?; c.works = 1 << k; }
        "works" => c.works = u32::MAX,
        "fields" => c.fields = true,
        "herds" => c.herds = true,
        "things" => c.things = true,
        "swaps" => c.swaps = true,
        "blame" => w.s.opts.blame = false,
        "groups" => { w.s.opts.says = false; w.s.groups.clear(); for h in w.sq.iter_mut().flat_map(|q| &mut q.homes) { h.social.of.clear(); h.social.says.clear(); } }
        "large" => { c.most = b.parse().map_err(|_| "large:NUMBER")?; let m = c.most; w.s.groups.retain(|_, g| g.homes <= m); }
        "words" => { w.s.opts.words = false; for h in w.sq.iter_mut().flat_map(|q| &mut q.homes) { h.ideas.retain(|i| i.deep == 0); } }
        "awake" => w.s.opts.awake = true,
        "harm" => c.harm = b.parse().map_err(|_| "harm:0.1")?,
        _ => return Err(format!("cannot take away '{what}'")),
    }
    w.s.opts.cut = c;
    for h in w.sq.iter_mut().flat_map(|q| &mut q.homes) { h.stale = true; }
    Ok(())
}
fn live(b: &[u8], luck: u64, cut: Option<&str>, years: i32) -> Life {
    let mut w = World::from_bytes(b);
    w.s.luck = nature::luck::stir(w.s.seed ^ (luck + 1) << 20);
    if let Some(c) = cut { apply(&mut w, c).unwrap(); }
    let half = years / 2;
    for _ in 0..half * 4 { w.season(); }
    w.log = Default::default();
    for _ in 0..(years - half) * 4 { w.season(); }
    let l = &w.log;
    let lives = (l.lives / 4.0).max(1.0);
    Life { people: w.people() as f32, toil: (l.used + LIFE * l.died as f32) / lives, died: l.died as f32 / lives, work: l.used / lives }
}
pub struct Verdict { pub people: (f32, f32), pub toil: (f32, f32), pub missed: bool, pub hindrance: bool }
/// Mean difference as a share, and how many times larger it is than what luck alone makes (t of the pairs).
fn compare(a: &[f32], b: &[f32]) -> (f32, f32) {
    let d: Vec<f32> = a.iter().zip(b).map(|(a, b)| (b.max(1e-6) / a.max(1e-6)).ln()).collect();
    let n = d.len() as f32;
    let m = d.iter().sum::<f32>() / n;
    let v = d.iter().map(|x| (x - m).powi(2)).sum::<f32>() / (n - 1.0).max(1.0);
    (m.exp() - 1.0, m / (v / n).sqrt().max(1e-6))
}
/// Set before the first comparison: a difference counts if it is at least 2% and 3.5 times what luck makes.
pub fn judge(a: &[Life], b: &[Life]) -> Verdict {
    let col = |v: &[Life], f: fn(&Life) -> f32| v.iter().map(f).collect::<Vec<_>>();
    let people = compare(&col(a, |x| x.people), &col(b, |x| x.people));
    let toil = compare(&col(a, |x| x.toil), &col(b, |x| x.toil));
    let counts = |x: (f32, f32), sign: f32| x.0 * sign > 0.02 && x.1 * sign > 3.5;
    Verdict { people, toil, missed: counts(people, -1.0) || counts(toil, 1.0), hindrance: counts(people, 1.0) || counts(toil, -1.0) }
}
pub fn run(b: &[u8], cuts: &[String], pairs: u64, years: i32) -> Vec<(String, Verdict)> {
    // Pair by pair, so that whoever waits sees how far it is.
    let t = std::time::Instant::now();
    let mut got: Vec<(usize, Life)> = vec![];
    for p in 0..pairs {
        // "Nothing" is lived with yet other luck, or it would be the very same history.
        got.extend((0..=cuts.len()).into_par_iter().map(|c| (c, live(b, if c > 0 && cuts[c - 1].starts_with("nothing") { p + 1000 * c as u64 } else { p }, if c == 0 { None } else { Some(&cuts[c - 1]) }, years))).collect::<Vec<_>>());
        eprintln!("  pair {} of {pairs} lived ({:.0} s)", p + 1, t.elapsed().as_secs_f32());
    }
    let of = |c: usize| got.iter().filter(|x| x.0 == c).map(|x| x.1).collect::<Vec<_>>();
    let base = of(0);
    cuts.iter().enumerate().map(|(i, c)| (c.clone(), judge(&base, &of(i + 1)))).collect()
}
pub fn text(c: &str, v: &Verdict) -> String {
    format!("without {c:44} people {:+5.0}% (x{:4.1} luck), toil and loss {:+5.0}% (x{:4.1} luck): {}", 100.0 * v.people.0, v.people.1.abs(), 100.0 * v.toil.0, v.toil.1.abs(),
        match (v.missed, v.hindrance) { (true, false) => "MISSED", (false, true) => "better off without", (true, true) => "mixed: one better, one worse", _ => "no difference that luck could not make" })
        + &if v.missed || v.hindrance { String::new() } else { let least = |x: (f32, f32)| 100.0 * (3.5 * (1.0 + x.0).ln().abs() / x.1.abs().max(0.01)).max(0.02); format!(" (only differences above {:.0}% in people or {:.0}% in toil would have shown)", least(v.people), least(v.toil)) }
}
