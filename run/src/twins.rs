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
}
/// Reads "use:cutting soft stuff", "work:3", "act:Heat", "fields", "herds", "things", "groups", "large:20", "words", "nothing", "harm:0.1", "say:goes hungry".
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
        "marks" => c.marks = true,
        "blame" => w.s.opts.blame = false,
        "groups" => { w.s.opts.says = false; w.s.groups.clear(); for h in w.sq.iter_mut().flat_map(|q| &mut q.homes) { h.social.of.clear(); h.social.says.clear(); } }
        "large" => { c.most = b.parse().map_err(|_| "large:NUMBER")?; let m = c.most; w.s.groups.retain(|_, g| g.homes <= m); }
        // Every sentence with this in it is forgotten once, by everybody. They can think of it again.
        "say" => {
            let mut n = 0;
            for g in w.s.groups.values_mut() { let k = g.says.len(); g.says.retain(|x| !x.say.text().contains(b)); n += k - g.says.len(); }
            for h in w.sq.iter_mut().flat_map(|q| &mut q.homes) { h.social.says.retain(|x| !x.0.text().contains(b)); }
            if n == 0 { return Err(format!("no group has agreed on a sentence with '{b}' in it")); }
        }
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
    Life { people: w.people() as f32, toil: (l.used + LIFE * l.died as f32) / lives }
}
/// Mean difference as a share, how many times larger it is than luck makes it, and how often luck alone would do that.
#[derive(Clone, Copy)]
pub struct Diff { pub by: f32, pub t: f32, pub luck: f32, pub least: f32 }
pub struct Verdict { pub people: Diff, pub toil: Diff, pub missed: bool, pub hindrance: bool }
/// How often luck alone gives a value of t this large or larger, on either side, with so many pairs.
fn by_luck(t: f32, pairs: usize) -> f32 {
    let n = pairs.max(2) as f64 - 1.0;
    let f = |x: f64| (1.0 + x * x / n).powf(-(n + 1.0) / 2.0);
    // The area under the curve, with x = tan(a).
    let area = |from: f64| { let (a, b, k) = (from.atan(), std::f64::consts::FRAC_PI_2, 2000); (0..k).map(|i| { let y = a + (b - a) * (i as f64 + 0.5) / k as f64; f(y.tan()) / y.cos().powi(2) }).sum::<f64>() * (b - a) / k as f64 };
    (area(t.abs() as f64) / area(0.0)).min(1.0) as f32
}
/// Luck alone must do it less often than once in a hundred times.
const SELDOM: f32 = 0.01;
fn compare(a: &[f32], b: &[f32]) -> Diff {
    let d: Vec<f32> = a.iter().zip(b).map(|(a, b)| (b.max(1e-6) / a.max(1e-6)).ln()).collect();
    let n = d.len() as f32;
    let m = d.iter().sum::<f32>() / n;
    let v = d.iter().map(|x| (x - m).powi(2)).sum::<f32>() / (n - 1.0).max(1.0);
    let e = (v / n).sqrt().max(1e-6);
    // The smallest difference that would have counted.
    let mut need = 1.0;
    while by_luck(need, d.len()) > SELDOM && need < 100.0 { need += 0.05; }
    Diff { by: m.exp() - 1.0, t: m / e, luck: by_luck(m / e, d.len()), least: (need * e).max(0.02) }
}
/// A difference counts if it is at least 2% and luck alone would make it less often than once in a hundred times.
pub fn judge(a: &[Life], b: &[Life]) -> Verdict {
    let col = |v: &[Life], f: fn(&Life) -> f32| v.iter().map(f).collect::<Vec<_>>();
    let people = compare(&col(a, |x| x.people), &col(b, |x| x.people));
    let toil = compare(&col(a, |x| x.toil), &col(b, |x| x.toil));
    let counts = |x: Diff, sign: f32| x.by * sign > 0.02 && x.luck < SELDOM && x.t * sign > 0.0;
    Verdict { people, toil, missed: counts(people, -1.0) || counts(toil, 1.0), hindrance: counts(people, 1.0) || counts(toil, -1.0) }
}
pub fn run(b: &[u8], cuts: &[String], pairs: u64, years: i32) -> Vec<(String, Verdict)> {
    // Pair by pair, so that whoever waits sees how far it is. Every comparison has lives of its own to compare with:
    // if all shared the same ones, one unlucky set would make all of them look alike.
    // The two lives of a pair have the same luck, as long as nothing makes them differ. Only where nothing at all is taken away
    // they need luck of their own: otherwise they would be one and the same.
    let t = std::time::Instant::now();
    let mut got: Vec<(usize, Life, Life)> = vec![];
    for p in 0..pairs {
        let lives: Vec<Life> = (0..2 * cuts.len()).into_par_iter().map(|x| { live(b, p + 1000 * (x as u64 / 2 + 1) + if x % 2 == 1 && cuts[x / 2].starts_with("nothing") { 500_000 } else { 0 }, if x % 2 == 0 { None } else { Some(&cuts[x / 2]) }, years) }).collect();
        for c in 0..cuts.len() { got.push((c, lives[2 * c], lives[2 * c + 1])); }
        eprintln!("  pair {} of {pairs} lived ({:.0} s)", p + 1, t.elapsed().as_secs_f32());
    }
    let of = |c: usize, with: bool| got.iter().filter(|x| x.0 == c).map(|x| if with { x.2 } else { x.1 }).collect::<Vec<_>>();
    cuts.iter().enumerate().map(|(i, c)| (c.clone(), judge(&of(i, false), &of(i, true)))).collect()
}
pub fn text(c: &str, v: &Verdict) -> String {
    let one = |x: Diff| format!("{:+5.1}% (luck alone: {})", 100.0 * x.by, if x.luck < 0.001 { "less than once in 1,000".to_string() } else if x.luck < 0.1 { format!("{:.1} times in 100", 100.0 * x.luck) } else { format!("{:.0} times in 100", 100.0 * x.luck) });
    format!("without {c:24} people {:42} toil and loss {:42} {}", one(v.people), one(v.toil),
        match (v.missed, v.hindrance) { (true, false) => "MISSED", (false, true) => "BETTER OFF WITHOUT", (true, true) => "MIXED: one better, one worse", _ => "no difference shown" })
        + &if v.missed || v.hindrance { String::new() } else { format!(" (one of {:.0}% in people or {:.0}% in toil would have been)", 100.0 * v.people.least, 100.0 * v.toil.least) }
}
