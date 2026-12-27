//! Only looks. Whose word counts in a place, and by what sign?
use crate::signs::*;
use crate::world::World;

pub const BY: [(u64, &str); 13] = [(TOP, "most listen to them"), (SOME, "some listen to them"), (STRONG, "strong"), (OLDER, "old"), (NEW, "young"), (RIGHT, "often right"), (BIG, "holds the big thing"), (RICH, "rich"), (POOR, "poor"), (MASTER, "master"), (BAND, "band 1"), (BAND << 1, "band 2"), (BAND << 2, "band 3")];
#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub people: usize,
    /// how many heads decide what is done together (1: one, `people`: all alike)
    pub deciders: f32,
    /// how much people go by their own word
    pub own: f32,
    /// share of all weight that goes to people with this sign, and share of people who bear it
    pub by: [(f32, f32); 13],
    /// how much what stands in their heads speaks for each sign: tells apart two signs that one person bears
    pub because: [f32; 13],
    /// part of all weight that goes to people because one knows them
    pub known: f32,
    /// whose word counts most, and how much of all it is
    pub first: (u32, f32),
}
/// How much each one's word counts for `i`; together 1.
pub fn weights(w: &World, i: u32, who: &[u32]) -> Vec<f32> {
    let p = &w.p[i as usize];
    let me = w.role(i);
    let mut v = vec![0.0f32; who.len()];
    let h = &p.head.words;
    for x in 0..h.n {
        let s = h.sign[x];
        if s & ALONG == 0 || s & (ROLE << ME) & !me != 0 { continue; }
        let s = s & !(ROLE << ME) & !ALONG;
        if s & SELF != 0 { if let Some(y) = who.iter().position(|&j| j == i) { v[y] += h.w[x]; } continue; }
        let k = who.iter().filter(|&&j| s & !w.p[j as usize].signs == 0).count() as f32;
        for (y, &j) in who.iter().enumerate() { if s & !w.p[j as usize].signs == 0 { v[y] += h.w[x] / k; } }
    }
    for t in &p.ties { if t.known { if let Some(y) = who.iter().position(|&j| j == t.who) { v[y] += t.word; } } }
    for x in &mut v { *x = x.max(0.0); }
    let s: f32 = v.iter().sum();
    if s <= 0.0 { for (y, &j) in who.iter().enumerate() { v[y] = (j == i) as u8 as f32; } } else { for x in &mut v { *x /= s; } }
    v
}
pub fn shape(w: &World, c: usize) -> Shape {
    let who = &w.places[c].who;
    let n = who.len();
    if n < 2 { return Shape { people: n, ..Default::default() }; }
    let mut sum = vec![0.0f32; n];
    let mut own = 0.0;
    // in a large place every so-manieth is asked
    let step = (n / 100).max(1);
    let asked = n.div_ceil(step) as f32;
    for (y, &i) in who.iter().enumerate().step_by(step) {
        let v = weights(w, i, who);
        for x in 0..n { sum[x] += v[x] / asked; }
        own += v[y] / asked;
    }
    let mut by = [(0.0, 0.0); 13];
    for (x, &j) in who.iter().enumerate() { for (y, b) in BY.iter().enumerate() { if w.p[j as usize].signs & b.0 != 0 { by[y].0 += sum[x]; by[y].1 += 1.0 / n as f32; } } }
    let mut because = [0.0f32; 13];
    let mut known = 0.0;
    for &i in who.iter().step_by(step) {
        let p = &w.p[i as usize];
        let (me, h) = (w.role(i), &p.head.words);
        let mut all = 0.0;
        for x in 0..h.n { let s = h.sign[x]; if s & ALONG == 0 || s & (ROLE << ME) & !me != 0 || h.w[x] <= 0.0 { continue; } all += h.w[x]; for (y, b) in BY.iter().enumerate() { if s & b.0 != 0 { because[y] += h.w[x] / asked; } } }
        let t: f32 = p.ties.iter().filter(|t| t.known && t.word > 0.0 && who.contains(&t.who)).map(|t| t.word).sum();
        if all + t > 0.0 { known += t / (all + t) / asked; }
    }
    let f = (0..n).max_by(|&a, &b| sum[a].total_cmp(&sum[b])).unwrap();
    Shape { people: n, deciders: 1.0 / sum.iter().map(|x| x * x).sum::<f32>(), own, by, because, known, first: (who[f], sum[f]) }
}
/// The facts most heads in a place agree on.
pub fn common(w: &World, c: usize) -> Vec<(u64, f32, f32)> {
    let who = &w.places[c].who;
    let mut v: Vec<(u64, f32, f32)> = vec![];
    for &i in who { for h in w.p[i as usize].head.shelves() { for x in 0..h.n { match v.iter_mut().find(|y| y.0 == h.sign[x]) { Some(y) => { y.1 += h.w[x]; y.2 += 1.0; } None => v.push((h.sign[x], h.w[x], 1.0)) } } } }
    for y in &mut v { y.1 /= y.2; y.2 /= who.len() as f32; }
    v.sort_by(|a, b| (b.2 * b.1.abs()).total_cmp(&(a.2 * a.1.abs())));
    v
}
