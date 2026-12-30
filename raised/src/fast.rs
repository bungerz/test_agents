//! The same brain as raised/brain.py, number for number, only quicker: living (what somebody does next) and learning (how each number of the brain would have to change). Written out by hand because these few steps take nine tenths of all computing. raised/same.py holds every number against brain.py.
//! Nothing here knows anything about nature, as in brain.py.
use std::slice::{from_raw_parts as of, from_raw_parts_mut as of_mut};

pub const FELT: usize = crate::sense::SELF;
const DEED: usize = crate::memory::DEED;
const WHAT: usize = DEED + crate::memory::CAME;
const KEPT: usize = crate::given::KEPT;
const SAID: usize = crate::given::SOUNDS + 1;
const D: usize = 64;
const S: usize = 96;
const E: usize = 8;
const HEADS: usize = 4;
const H: usize = D / HEADS;
const IN: usize = DEED + E;
const NEAR0: f32 = 1e-3;

// ---------------------------------------------------------------- numbers, sixteen at a time
#[cfg(target_feature = "avx512f")]
mod v { use std::arch::x86_64::*; #[derive(Clone, Copy)] pub struct V(__m512);
    impl V { #[inline(always)] pub unsafe fn get(p: *const f32, n: usize) -> V { unsafe { V(if n >= 16 { _mm512_loadu_ps(p) } else { _mm512_maskz_loadu_ps((1u16 << n) - 1, p) }) } } #[inline(always)] pub unsafe fn put(self, p: *mut f32, n: usize) { unsafe { if n >= 16 { _mm512_storeu_ps(p, self.0) } else { _mm512_mask_storeu_ps(p, (1u16 << n) - 1, self.0) } } } #[inline(always)] pub fn all(x: f32) -> V { unsafe { V(_mm512_set1_ps(x)) } } #[inline(always)] pub fn more(self, a: V, b: V) -> V { unsafe { V(_mm512_fmadd_ps(a.0, b.0, self.0)) } } } }
#[cfg(not(target_feature = "avx512f"))]
mod v { #[derive(Clone, Copy)] pub struct V([f32; 16]);
    impl V { #[inline(always)] pub unsafe fn get(p: *const f32, n: usize) -> V { let mut a = [0.0; 16]; if n >= 16 { a = unsafe { *(p as *const [f32; 16]) }; } else { for k in 0..n { a[k] = unsafe { *p.add(k) }; } } V(a) } #[inline(always)] pub unsafe fn put(self, p: *mut f32, n: usize) { if n >= 16 { unsafe { *(p as *mut [f32; 16]) = self.0 } } else { for k in 0..n { unsafe { *p.add(k) = self.0[k] } } } } #[inline(always)] pub fn all(x: f32) -> V { V([x; 16]) } #[inline(always)] pub fn more(self, a: V, b: V) -> V { let mut o = self.0; for k in 0..16 { o[k] = a.0[k].mul_add(b.0[k], o[k]); } V(o) } } }
use v::V;

#[inline(always)]
unsafe fn block<const M: usize, const W: usize>(k: usize, last: usize, a: *const f32, (ar, ac): (usize, usize), b: *const f32, br: usize, c: *mut f32, cr: usize) {
    unsafe { let n = |w: usize| if w + 1 == W { last } else { 16 }; let mut s = [[V::all(0.0); W]; M]; for i in 0..M { for w in 0..W { s[i][w] = V::get(c.add(i * cr + 16 * w), n(w)); } }
        for j in 0..k { let mut r = [V::all(0.0); W]; for w in 0..W { r[w] = V::get(b.add(j * br + 16 * w), n(w)); } for i in 0..M { let x = V::all(*a.add(i * ar + j * ac)); for w in 0..W { s[i][w] = s[i][w].more(x, r[w]); } } }
        for i in 0..M { for w in 0..W { s[i][w].put(c.add(i * cr + 16 * w), n(w)); } } }
}
/// c[m, o] += a[m, k] b[k, o]. a is read with steps of its own, so it may lie on its side.
fn adds(m: usize, k: usize, o: usize, a: &[f32], step: (usize, usize), b: &[f32], br: usize, c: &mut [f32], cr: usize) {
    if m == 0 || k == 0 || o == 0 { return; } assert!(a.len() > (m - 1) * step.0 + (k - 1) * step.1 && b.len() >= (k - 1) * br + o && c.len() >= (m - 1) * cr + o);
    let mut k0 = 0; while k0 < k { let ks = (k - k0).min(192); let mut o0 = 0; while o0 < o { let os = (o - o0).min(48); let w = os.div_ceil(16); let last = os - 16 * (w - 1); let mut i = 0;
        while i < m { let ms = if m - i >= 8 { 8 } else if m - i >= 4 { 4 } else { 1 }; unsafe { let (a, b, c) = (a.as_ptr().add(i * step.0 + k0 * step.1), b.as_ptr().add(k0 * br + o0), c.as_mut_ptr().add(i * cr + o0));
            match (ms, w) { (8, 3) => block::<8, 3>(ks, last, a, step, b, br, c, cr), (8, 2) => block::<8, 2>(ks, last, a, step, b, br, c, cr), (8, _) => block::<8, 1>(ks, last, a, step, b, br, c, cr), (4, 3) => block::<4, 3>(ks, last, a, step, b, br, c, cr), (4, 2) => block::<4, 2>(ks, last, a, step, b, br, c, cr), (4, _) => block::<4, 1>(ks, last, a, step, b, br, c, cr), (_, 3) => block::<1, 3>(ks, last, a, step, b, br, c, cr), (_, 2) => block::<1, 2>(ks, last, a, step, b, br, c, cr), _ => block::<1, 1>(ks, last, a, step, b, br, c, cr) } }
            i += ms; } o0 += os; } k0 += ks; }
}
/// The same for a that is mostly noughts: c[m, o] += a[m, k] b[k, o], or on its side c[k, o] += a[m, k] b[m, o].
fn adds_few(m: usize, k: usize, o: usize, a: &[f32], b: &[f32], c: &mut [f32], side: bool) {
    assert!(o == 96 && a.len() >= m * k && b.len() >= if side { m } else { k } * o && c.len() >= if side { k } else { m } * o);
    for i in 0..m { let r = &a[i * k..][..k]; unsafe { if side { let g: [V; 6] = std::array::from_fn(|w| V::get(b.as_ptr().add(i * o + 16 * w), 16)); for (j, x) in r.iter().enumerate() { if *x != 0.0 { let p = c.as_mut_ptr().add(j * o); let x = V::all(*x); for (w, g) in g.iter().enumerate() { V::get(p.add(16 * w), 16).more(x, *g).put(p.add(16 * w), 16); } } } } else { let p = c.as_mut_ptr().add(i * o); let mut s: [V; 6] = std::array::from_fn(|w| V::get(p.add(16 * w), 16)); for (j, x) in r.iter().enumerate() { if *x != 0.0 { let x = V::all(*x); let q = b.as_ptr().add(j * o); for (w, s) in s.iter_mut().enumerate() { *s = s.more(x, V::get(q.add(16 * w), 16)); } } } for (w, s) in s.iter().enumerate() { s.put(p.add(16 * w), 16); } } } }
}
#[inline(always)]
fn e_to(x: f32) -> f32 { let x = x.clamp(-87.0, 88.0); let n = (x * std::f32::consts::LOG2_E).round_ties_even(); let r = (-n).mul_add(-2.121_944_4e-4, (-n).mul_add(0.693_359_375, x)); let p = 1.388_888_9e-3f32.mul_add(r, 8.333_333_3e-3).mul_add(r, 4.166_666_6e-2).mul_add(r, 0.166_666_67).mul_add(r, 0.5).mul_add(r, 1.0).mul_add(r, 1.0); p * f32::from_bits(((unsafe { n.to_int_unchecked::<i32>() } + 127) << 23) as u32) }
#[inline(always)]
fn bends(x: f32) -> f32 { let e = e_to(2.0 * x.clamp(-9.5, 9.5)); (e - 1.0) / (e + 1.0) }
fn dot(a: &[f32], b: &[f32]) -> f32 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
/// a += x b
fn add(a: &mut [f32], x: f32, b: &[f32]) { for (a, b) in a.iter_mut().zip(b) { *a += x * b; } }
/// Scores -> logarithms of how likely each is.
fn likely(s: &mut [f32]) { let top = s.iter().copied().fold(f32::MIN, f32::max); let all: f32 = s.iter().map(|x| (x - top).exp()).sum::<f32>().ln() + top; for x in s { *x -= all; } }

// ---------------------------------------------------------------- the brain
/// One layer: how much each number that comes in counts for each that goes out, lying both ways, and what is always added.
#[derive(Clone)]
struct Layer { i: usize, o: usize, w: Vec<f32>, t: Vec<f32>, b: Vec<f32> }
/// How it would have to change.
struct Change { t: Vec<f32>, b: Vec<f32> }
impl Layer {
    fn new(p: &[f32], i: usize, o: usize, b: Option<&[f32]>) -> Layer { let w = p[..i * o].to_vec(); let mut t = vec![0.0; i * o]; for r in 0..o { for c in 0..i { t[c * o + r] = w[r * i + c]; } } Layer { i, o, w, t, b: b.map_or(vec![], |b| b[..o].to_vec()) } }
    fn goes(&self, n: usize, x: &[f32], y: &mut [f32]) { let o = self.o; for r in y[..n * o].chunks_exact_mut(o) { if self.b.is_empty() { r.fill(0.0) } else { r.copy_from_slice(&self.b) } } adds(n, self.i, o, x, (self.i, 1), &self.t, o, y, o); }
    fn change(&self) -> Change { Change { t: vec![0.0; self.i * self.o], b: vec![0.0; self.b.len()] } }
    /// What went in, and how what came out should change: how the layer should, and (added) how what went in should.
    fn back(&self, n: usize, x: &[f32], y: &[f32], c: &mut Change, gx: Option<&mut [f32]>) { adds(self.i, n, self.o, x, (1, self.i), y, self.o, &mut c.t, self.o); if !self.b.is_empty() { for r in y[..n * self.o].chunks_exact(self.o) { add(&mut c.b, 1.0, r); } } if let Some(g) = gx { adds(n, self.o, self.i, y, (self.o, 1), &self.w, self.i, g, self.i); } }
}
const LAYERS: usize = 16;
/// Where each layer stands among all numbers of the brain (raised/brain.py says it): in, out, whether something is always added.
const FORM: [(usize, usize, bool); LAYERS] = [(IN, 96, true), (96, D, true), (FELT, 96, true), (96, D, true), (D, D, false), (D, D, false), (S, D, true), (WHAT - DEED + D, D, true), (D, D, true), (D, D, false), (S + D, 2 * D, true), (D, 1, true), (S + 2 * D, SAID, true), (S + 2 * D, 64, true), (64, 1, true), (D, 2, true)];
const DEED1: usize = 0;
const DEED2: usize = 1;
const BODY1: usize = 2;
const BODY2: usize = 3;
const KEY: usize = 4;
const ASK: usize = 5;
const ASKS: usize = 6;
const WORTH: usize = 7;
const A: usize = 8;
const B: usize = 9;
const C: usize = 10;
const LAST: usize = 11;
const SAYS: usize = 12;
const HOPE1: usize = 13;
const HOPE2: usize = 14;
const EXPECTS: usize = 15;
/// After the layers: sounds, the running state (two layers with what is always added), sharp, pales.
pub const PLACES: usize = 2 * LAYERS + 7;
#[derive(Clone)]
struct Brain { l: Vec<Layer>, sound: Vec<f32>, x: Layer, h: Layer, sharp: [f32; HEADS], pales: [f32; HEADS] }
struct Changes { l: Vec<Change>, sound: Vec<f32>, x: Change, h: Change, sharp: [f32; HEADS], pales: [f32; HEADS] }
impl Brain {
    fn new(p: &[f32], at: &[u64]) -> Brain { let a = |k: usize| &p[at[k] as usize..]; let k = 2 * LAYERS; Brain { l: FORM.iter().enumerate().map(|(j, (i, o, b))| Layer::new(a(2 * j), *i, *o, b.then(|| a(2 * j + 1)))).collect(), sound: a(k)[..SAID * E].to_vec(), x: Layer::new(a(k + 1), D, 3 * S, Some(a(k + 3))), h: Layer::new(a(k + 2), S, 3 * S, Some(a(k + 4))), sharp: std::array::from_fn(|h| a(k + 5)[h]), pales: std::array::from_fn(|h| a(k + 6)[h]) } }
    fn changes(&self) -> Changes { Changes { l: self.l.iter().map(Layer::change).collect(), sound: vec![0.0; SAID * E], x: self.x.change(), h: self.h.change(), sharp: [0.0; HEADS], pales: [0.0; HEADS] } }
    /// How things look, n of them. `mid` keeps what came between.
    fn looks(&self, n: usize, x: &[f32], mid: &mut [f32], y: &mut [f32]) { let l = &self.l[DEED1]; for r in mid[..n * 96].chunks_exact_mut(96) { r.copy_from_slice(&l.b); } adds_few(n, IN, 96, x, &l.t, mid, false); for v in &mut mid[..n * 96] { *v = v.max(0.0); } self.l[DEED2].goes(n, mid, y); }
    fn looks_back(&self, n: usize, x: &[f32], sounds: &dyn Fn(usize) -> usize, mid: &[f32], y: &[f32], c: &mut Changes) { let mut g = vec![0.0; n * 96]; self.l[DEED2].back(n, mid, y, &mut c.l[DEED2], Some(&mut g)); for (g, m) in g.iter_mut().zip(mid) { if *m <= 0.0 { *g = 0.0; } } let mut e = vec![0.0; n * E]; let l = &mut c.l[DEED1]; adds_few(n, IN, 96, x, &g, &mut l.t, true); for r in g.chunks_exact(96) { add(&mut l.b, 1.0, r); } adds(n, 96, E, &g, (96, 1), &self.l[DEED1].w[DEED..], IN, &mut e, E); for k in 0..n { let s = sounds(k); add(&mut c.sound[s * E..(s + 1) * E], 1.0, &e[k * E..(k + 1) * E]); } }
    fn line(&self, deed: &[f32], sound: usize, x: &mut [f32]) { x[..DEED].copy_from_slice(&deed[..DEED]); x[DEED..IN].copy_from_slice(&self.sound[sound * E..(sound + 1) * E]); }
    /// Things kept in mind: how to find them again (each part made as long as one), and what they say.
    fn minds(&self, n: usize, d: &[f32], came: &dyn Fn(usize, &mut [f32]), k: &mut [f32], v: &mut [f32]) -> (Vec<f32>, Vec<f32>) { self.l[KEY].goes(n, d, k); let raw = k[..n * D].to_vec(); for r in k[..n * D].chunks_exact_mut(H) { let l = 1.0 / (dot(r, r).sqrt() + NEAR0); for x in r { *x *= l; } } const W: usize = D + WHAT - DEED; let mut x = vec![0.0; n * W]; for j in 0..n { x[j * W..j * W + D].copy_from_slice(&d[j * D..(j + 1) * D]); came(j, &mut x[j * W + D..(j + 1) * W]); } self.l[WORTH].goes(n, &x, v); (raw, x) }
    fn body(&self, n: usize, x: &[f32], mid: &mut [f32], y: &mut [f32]) { self.l[BODY1].goes(n, x, mid); for v in &mut mid[..n * 96] { *v = v.max(0.0); } self.l[BODY2].goes(n, mid, y); }
    /// The running state goes on by one turn. `keep`: r, z, n, and what the old state said for n.
    fn runs(&self, x: &[f32], h: &mut [f32], keep: &mut [f32]) { let mut a = [0.0; 3 * S]; let mut b = [0.0; 3 * S]; self.x.goes(1, x, &mut a); self.h.goes(1, h, &mut b); for k in 0..S { let r = 1.0 / (1.0 + e_to(-(a[k] + b[k]))); let z = 1.0 / (1.0 + e_to(-(a[S + k] + b[S + k]))); let n = bends(a[2 * S + k] + r * b[2 * S + k]); keep[k] = r; keep[S + k] = z; keep[2 * S + k] = n; keep[3 * S + k] = b[2 * S + k]; h[k] = (1.0 - z) * n + z * h[k]; } }
}

const MOST: usize = crate::given::COMES_TO_MIND + 2;
/// Everything that comes up while one person thinks for one turn; kept, because learning goes the same way back.
struct Turn { q: Vec<f32>, a: Vec<f32>, by: [[f32; HEADS]; MOST], w: Vec<f32>, got: Vec<f32>, x: Vec<f32>, s: Vec<f32>, ma: Vec<f32>, u: Vec<f32>, score: Vec<f32>, sp: Vec<f32>, mid: Vec<f32>, hope: f32, sx: Vec<f32>, says: Vec<f32>, log: Vec<f32>, kt: Vec<f32>, m: usize, n: usize }
impl Turn {
    fn new() -> Turn { let z = |n: usize| vec![0.0f32; n]; Turn { q: z(MOST * D), a: z(MOST * D), by: [[0.0; HEADS]; MOST], w: z(HEADS * MOST * KEPT), got: z(MOST * D), x: z(MOST * D), s: z(S + D), ma: z(2 * D), u: z(MOST * D), score: z(MOST), sp: z(S + 2 * D), mid: z(64), hope: 0.0, sx: z(S + 2 * D), says: z(SAID), log: z(KEPT), kt: z(KEPT * H), m: 0, n: 0 } }
    /// d: how the n things one could do look, the first is doing nothing. k, v: the m things in mind, and ln(1 + how long ago / 64) of each.
    fn goes(&mut self, b: &Brain, state: &[f32], n: usize, d: &[f32], m: usize, k: &[f32], v: &[f32], log: &[f32]) {
        self.n = n; self.m = m; b.l[ASK].goes(n, d, &mut self.q); b.l[ASKS].goes(1, state, &mut self.q[n * D..]); self.log[..m].copy_from_slice(&log[..m]); self.got[..(n + 1) * D].fill(0.0);
        for h in 0..HEADS { let sharp = b.sharp[h].exp(); let fades = -(1.0 + b.pales[h].exp()).ln(); for j in 0..=n { let (q, a) = (&self.q[j * D + h * H..][..H], &mut self.a[j * D + h * H..][..H]); let len = dot(q, q).sqrt(); self.by[j][h] = len; let c = sharp / (len + NEAR0); for (a, q) in a.iter_mut().zip(q) { *a = c * q; } }
            for j in 0..m { for z in 0..H { self.kt[z * KEPT + j] = k[j * D + h * H + z]; } } let w = &mut self.w[h * MOST * KEPT..][..MOST * KEPT]; for j in 0..=n { for (w, l) in w[j * KEPT..][..m].iter_mut().zip(log) { *w = fades * l; } } adds(n + 1, H, m, &self.a[h * H..], (D, 1), &self.kt, KEPT, w, KEPT);
            for j in 0..=n { let w = &mut w[j * KEPT..][..m]; let top = w.iter().copied().fold(0.0, f32::max); let mut all = (-top).exp(); for x in w.iter_mut() { *x = e_to(*x - top); } all += w.iter().sum::<f32>(); let all = 1.0 / all; for x in w { *x *= all; } } if m > 0 { adds(n + 1, m, H, w, (KEPT, 1), &v[h * H..], D, &mut self.got[h * H..], D); } }
        b.l[A].goes(n, d, &mut self.x); adds(n, D, D, &self.got, (D, 1), &b.l[B].t, D, &mut self.x, D); for x in &mut self.x[..n * D] { *x = bends(*x); }
        self.s[..S].copy_from_slice(state); self.s[S..].copy_from_slice(&self.got[n * D..(n + 1) * D]); b.l[C].goes(1, &self.s, &mut self.ma); let (mul, more) = self.ma.split_at(D); let last = &b.l[LAST];
        for j in 0..n { let (x, u) = (&self.x[j * D..][..D], &mut self.u[j * D..][..D]); for z in 0..D { u[z] = bends(x[z] + more[z]); } self.score[j] = dot(u, &last.w) + last.b[0] + dot(x, mul) / (D as f32).sqrt(); } likely(&mut self.score[..n]);
        self.sp[..S + D].copy_from_slice(&self.s); let pool = &mut self.sp[S + D..]; pool.fill(0.0); for j in 0..n { add(pool, 1.0 / n as f32, &self.x[j * D..][..D]); } b.l[HOPE1].goes(1, &self.sp, &mut self.mid); for x in &mut self.mid { *x = bends(*x); } self.hope = dot(&self.mid, &b.l[HOPE2].w) + b.l[HOPE2].b[0];
    }
    /// What one says while doing that.
    fn speaks(&mut self, b: &Brain, choice: usize) { self.sx[..S + D].copy_from_slice(&self.s); self.sx[S + D..].copy_from_slice(&self.x[choice * D..][..D]); b.l[SAYS].goes(1, &self.sx, &mut self.says); likely(&mut self.says); }
    /// The same way back. score, says, hope, ex: how each should change; what has to change before it is added to gd, gk, gv, gs.
    #[allow(clippy::too_many_arguments)]
    fn back(&mut self, b: &Brain, c: &mut Changes, choice: usize, score: &[f32], says: &[f32], hope: f32, ex: &[f32; 2], d: &[f32], k: &[f32], v: &[f32], gd: &mut [f32], gk: &mut [f32], gv: &mut [f32], gs: &mut [f32]) {
        let (n, m) = (self.n, self.m); let mut gx = [0.0f32; MOST * D]; let mut gma = [0.0f32; 2 * D]; let last = &b.l[LAST]; let by = 1.0 / (D as f32).sqrt();
        for j in 0..n { let e = score[j]; let (x, u) = (&self.x[j * D..][..D], &self.u[j * D..][..D]); let g = &mut gx[j * D..][..D]; for z in 0..D { let f = e * (1.0 - u[z] * u[z]) * last.w[z]; g[z] = f + e * by * self.ma[z]; gma[D + z] += f; gma[z] += e * by * x[z]; } add(&mut c.l[LAST].t, e, u); c.l[LAST].b[0] += e; }
        let mut gsp = [0.0f32; S + 2 * D]; let mut g = [0.0f32; 64]; for z in 0..64 { let e = hope * b.l[HOPE2].w[z]; g[z] = e * (1.0 - self.mid[z] * self.mid[z]); c.l[HOPE2].t[z] += hope * self.mid[z]; } c.l[HOPE2].b[0] += hope; b.l[HOPE1].back(1, &self.sp, &g, &mut c.l[HOPE1], Some(&mut gsp)); for j in 0..n { add(&mut gx[j * D..][..D], 1.0 / n as f32, &gsp[S + D..]); }
        let mut gsx = [0.0f32; S + 2 * D]; b.l[SAYS].back(1, &self.sx, says, &mut c.l[SAYS], Some(&mut gsx)); add(&mut gx[choice * D..][..D], 1.0, &gsx[S + D..]); b.l[EXPECTS].back(1, &self.x[choice * D..][..D], ex, &mut c.l[EXPECTS], Some(&mut gx[choice * D..][..D]));
        let mut gall = [0.0f32; S + D]; for z in 0..S + D { gall[z] = gsp[z] + gsx[z]; } b.l[C].back(1, &self.s, &gma, &mut c.l[C], Some(&mut gall)); add(gs, 1.0, &gall[..S]);
        for (g, x) in gx[..n * D].iter_mut().zip(&self.x) { *g *= 1.0 - x * x; } b.l[A].back(n, d, &gx, &mut c.l[A], Some(gd)); let mut ggot = [0.0f32; MOST * D]; b.l[B].back(n, &self.got, &gx, &mut c.l[B], Some(&mut ggot)); ggot[n * D..(n + 1) * D].copy_from_slice(&gall[S..]);
        let mut gq = [0.0f32; MOST * D]; if m == 0 { return; } let mut gw = [0.0f32; MOST * KEPT]; let mut ga = [0.0f32; MOST * H]; let mut vt = [0.0f32; KEPT * H];
        for h in 0..HEADS { let w = &self.w[h * MOST * KEPT..][..MOST * KEPT]; for j in 0..m { for z in 0..H { vt[z * KEPT + j] = v[j * D + h * H + z]; } } for j in 0..=n { gw[j * KEPT..][..m].fill(0.0); } adds(n + 1, H, m, &ggot[h * H..], (D, 1), &vt, KEPT, &mut gw, KEPT); adds(m, n + 1, H, w, (1, KEPT), &ggot[h * H..], D, &mut gv[h * H..], D);
            let mut old = 0.0; for j in 0..=n { let (w, g) = (&w[j * KEPT..][..m], &mut gw[j * KEPT..][..m]); let mean = dot(w, g); for (g, w) in g.iter_mut().zip(w) { *g = w * (*g - mean); } old += dot(g, &self.log[..m]); }
            c.pales[h] -= old / (1.0 + (-b.pales[h]).exp()); ga[..(n + 1) * H].fill(0.0); adds(n + 1, m, H, &gw, (KEPT, 1), &k[h * H..], D, &mut ga, H); adds(m, n + 1, H, &gw, (1, KEPT), &self.a[h * H..], D, &mut gk[h * H..], D); let sharp = b.sharp[h].exp();
            for j in 0..=n { let (q, a, g) = (&self.q[j * D + h * H..][..H], &self.a[j * D + h * H..][..H], &ga[j * H..][..H]); c.sharp[h] += dot(a, g); let len = self.by[j][h]; let f = sharp / (len + NEAR0); let t = f * dot(g, q) / ((len + NEAR0) * len.max(1e-12)); let o = &mut gq[j * D + h * H..][..H]; for z in 0..H { o[z] = f * g[z] - t * q[z]; } } }
        b.l[ASK].back(n, d, &gq, &mut c.l[ASK], Some(gd)); b.l[ASKS].back(1, &self.s[..S], &gq[n * D..], &mut c.l[ASKS], Some(gs));
    }
}

// ---------------------------------------------------------------- living
/// What everybody has in their head right now.
pub struct Heads { b: Brain, rows: usize, state: Vec<f32>, what: Vec<f32>, sound: Vec<u8>, turn: Vec<f32>, there: Vec<bool>, k: Vec<f32>, v: Vec<f32>, none: Vec<f32>, t: Box<Turn>, luck: earth::luck::Luck }
impl Heads {
    fn reads(&mut self, at: &[usize]) { for at in at.chunks(256) { let n = at.len(); let mut x = vec![0.0; n * IN]; for (j, a) in at.iter().enumerate() { self.b.line(&self.what[a * WHAT..], self.sound[*a] as usize, &mut x[j * IN..]); } let (mut mid, mut d, mut k, mut v) = (vec![0.0; n * 96], vec![0.0; n * D], vec![0.0; n * D], vec![0.0; n * D]); self.b.looks(n, &x, &mut mid, &mut d); let what = &self.what; self.b.minds(n, &d, &|j, o| o.copy_from_slice(&what[at[j] * WHAT + DEED..(at[j] + 1) * WHAT]), &mut k, &mut v); for (j, a) in at.iter().enumerate() { self.k[a * D..(a + 1) * D].copy_from_slice(&k[j * D..(j + 1) * D]); self.v[a * D..(a + 1) * D].copy_from_slice(&v[j * D..(j + 1) * D]); } } }
    fn born(&mut self, r: usize) { self.state[r * S..(r + 1) * S].fill(0.0); self.there[r * KEPT..(r + 1) * KEPT].fill(false); }
}
/// # Safety
/// `p`: all numbers of the brain; `at`: PLACES of them, where each part begins.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn heads_new(rows: u64, luck: u64, p: *const f32, many: u64, at: *const u64) -> *mut Heads { let b = unsafe { Brain::new(of(p, many as usize), of(at, PLACES)) }; let r = rows as usize; let mut h = Heads { b, rows: r, state: vec![0.0; r * S], what: vec![0.0; r * KEPT * WHAT], sound: vec![0; r * KEPT], turn: vec![0.0; r * KEPT], there: vec![false; r * KEPT], k: vec![0.0; r * KEPT * D], v: vec![0.0; r * KEPT * D], none: vec![0.0; D], t: Box::new(Turn::new()), luck: earth::luck::Luck(luck) }; h.empties(); Box::into_raw(Box::new(h)) }
impl Heads { fn empties(&mut self) { let mut x = vec![0.0; IN]; self.b.line(&[0.0; DEED], 0, &mut x); let mut mid = vec![0.0; 96]; let mut d = vec![0.0; D]; self.b.looks(1, &x, &mut mid, &mut d); self.none = d; } }
/// # Safety
/// `h` comes from heads_new and isn't used again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn heads_free(h: *mut Heads) { drop(unsafe { Box::from_raw(h) }) }
/// The brain changed: everything kept in mind is read anew.
/// # Safety
/// As heads_new.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn heads_again(h: *mut Heads, p: *const f32, many: u64, at: *const u64) { let h = unsafe { &mut *h }; h.b = unsafe { Brain::new(of(p, many as usize), of(at, PLACES)) }; h.empties(); let all: Vec<usize> = (0..h.rows * KEPT).filter(|k| h.there[*k]).collect(); h.reads(&all); }
/// The running state of all.
/// # Safety
/// Room for rows times S.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn heads_state(h: *const Heads, out: *mut f32) { let h = unsafe { &*h }; unsafe { of_mut(out, h.rows * S) }.copy_from_slice(&h.state); }
/// What changed in memories.
/// # Safety
/// n lines of each.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn heads_learns(h: *mut Heads, n: u64, row: *const i64, slot: *const i64, what: *const f32, sound: *const i64, turn: *const f32) { let h = unsafe { &mut *h }; let n = n as usize; if n == 0 { return; } let (row, slot, what, sound, turn) = unsafe { (of(row, n), of(slot, n), of(what, n * WHAT), of(sound, n), of(turn, n)) }; for j in 0..n { if slot[j] < 0 { h.born(row[j] as usize); } } let mut at = vec![]; for j in 0..n { if slot[j] < 0 { continue; } let a = row[j] as usize * KEPT + slot[j] as usize; h.what[a * WHAT..(a + 1) * WHAT].copy_from_slice(&what[j * WHAT..(j + 1) * WHAT]); h.sound[a] = sound[j] as u8; h.turn[a] = turn[j]; h.there[a] = true; at.push(a); } h.reads(&at); }
/// What each does and says next. `peeks`: only how they hope it goes on, nobody changes.
/// # Safety
/// n lines of each, and as many looks and sounds as there are ideas.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn heads_decide(h: *mut Heads, n: u64, row: *const i64, new: *const u8, ideas: *const i64, turn: *const f32, felt: *const f32, looks: *const f32, sound: *const i64, peeks: u8, choice: *mut i64, said: *mut i64, lp: *mut f32, hope: *mut f32) {
    let h = unsafe { &mut *h }; let n = n as usize; if n == 0 { return; } let (row, new, ideas, turn, felt) = unsafe { (of(row, n), of(new, n), of(ideas, n), of(turn, n), of(felt, n * FELT)) }; let all = ideas.iter().sum::<i64>() as usize; let (looks, sound) = unsafe { if all == 0 { (&[][..], &[][..]) } else { (of(looks, all * DEED), of(sound, all)) } }; let (choice, said, lp, hope) = unsafe { (of_mut(choice, n), of_mut(said, n), of_mut(lp, n), of_mut(hope, n)) };
    let (mut mid, mut body) = (vec![0.0; n * 96], vec![0.0; n * D]); h.b.body(n, felt, &mut mid, &mut body); let mut z = 0; let (mut x, mut mid, mut d) = (vec![0.0; MOST * IN], vec![0.0; MOST * 96], vec![0.0; MOST * D]); let mut keep = [0.0; 4 * S]; let (mut k, mut v, mut log) = (vec![0.0; KEPT * D], vec![0.0; KEPT * D], [0.0; KEPT]);
    for i in 0..n { let r = row[i] as usize; let c = ideas[i] as usize; let mut state = [0.0; S]; let fresh = new[i] != 0; if !fresh { state.copy_from_slice(&h.state[r * S..(r + 1) * S]); } if fresh && peeks == 0 { h.born(r); }
        h.b.runs(&body[i * D..(i + 1) * D], &mut state, &mut keep); if peeks == 0 { h.state[r * S..(r + 1) * S].copy_from_slice(&state); }
        for j in 0..c { h.b.line(&looks[(z + j) * DEED..], sound[z + j] as usize, &mut x[j * IN..]); } z += c; d[..D].copy_from_slice(&h.none); h.b.looks(c, &x, &mut mid, &mut d[D..]);
        let mut m = 0; if !fresh { for a in r * KEPT..(r + 1) * KEPT { if h.there[a] { k[m * D..(m + 1) * D].copy_from_slice(&h.k[a * D..(a + 1) * D]); v[m * D..(m + 1) * D].copy_from_slice(&h.v[a * D..(a + 1) * D]); log[m] = ((turn[i] - h.turn[a]).max(0.0) / 64.0).ln_1p(); m += 1; } } }
        h.t.goes(&h.b, &state, c + 1, &d, m, &k, &v, &log); hope[i] = h.t.hope; if peeks != 0 { continue; } let takes = |v: &[f32], mut u: f32| { for (k, x) in v.iter().enumerate() { u -= x.exp(); if u < 0.0 { return k; } } v.len() - 1 }; let u = h.luck.unit(); let a = takes(&h.t.score[..c + 1], u); h.t.speaks(&h.b, a); let u = h.luck.unit(); let s = takes(&h.t.says, u); choice[i] = a as i64; said[i] = s as i64; lp[i] = h.t.score[a] + h.t.says[s]; }
}

// ---------------------------------------------------------------- learning
/// Everything that was lived (raise.py: `lives`), one line for each person and turn.
#[repr(C)]
pub struct Lived { n: u64, rows: u64, minds: u64, t: *const i64, row: *const i64, new: *const u8, ideas: *const i64, turn: *const f32, felt: *const f32, looks: *const f32, sound: *const i64, choice: *const i64, said: *const i64, lp: *const f32, better: *const f32, aim: *const f32, came: *const f32, mind: *const i32, what: *const f32, heard: *const i64, when: *const f32, start: *const f32, all: f32, spread: f32, varies: [f32; 2], clip: f32, hope: f32, expect: f32, tries: f32 }
/// How every number of the brain should change so that what turned out better than hoped is done more often, for the lines of `some`. Also told: how far off hopes were, how undecided one was, about sounds too, how much the brain has moved, how far off what one expected was.
/// # Safety
/// `l` as raise.py fills it, `out`: as many as the brain has numbers, `told`: five.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn learns(l: *const Lived, some: *const i64, many: u64, p: *const f32, size: u64, at: *const u64, out: *mut f32, told: *mut f64) {
    let l = unsafe { &*l }; let n = l.n as usize; let (p, at) = unsafe { (of(p, size as usize), of(at, PLACES)) }; let b = Brain::new(p, at); let mut c = b.changes(); let some = unsafe { of(some, many as usize) }; let told = unsafe { of_mut(told, 5) }; told.fill(0.0);
    let (row, new, ideas, turn, felt, choice, said, lp0, better, aim, came, mind, start) = unsafe { (of(l.row, n), of(l.new, n), of(l.ideas, n), of(l.turn, n), of(l.felt, n * FELT), of(l.choice, n), of(l.said, n), of(l.lp, n), of(l.better, n), of(l.aim, n), of(l.came, 2 * n), of(l.mind, n * KEPT), of(l.start, l.rows as usize * S)) };
    let mut first = vec![0usize; n + 1]; for i in 0..n { first[i + 1] = first[i] + ideas[i] as usize; } let (looks, sound) = unsafe { (of(l.looks, first[n] * DEED), of(l.sound, first[n])) }; let (what, heard, when) = unsafe { (of(l.what, l.minds as usize * WHAT), of(l.heard, l.minds as usize), of(l.when, l.minds as usize)) };
    let mut mine: Vec<Vec<usize>> = vec![vec![]; l.rows as usize]; for i in 0..n { mine[row[i] as usize].push(i); }
    let mut xn = vec![0.0; IN]; b.line(&[0.0; DEED], 0, &mut xn); let (mut mn, mut dn, mut gn) = (vec![0.0; 96], vec![0.0; D], vec![0.0; D]); b.looks(1, &xn, &mut mn, &mut dn);
    let mut place = vec![u32::MAX; l.minds as usize]; let mut w = Box::new(Turn::new()); let by = 1.0 / l.all;
    for &r in some { let r = r as usize; let v = &mine[r]; let n = v.len(); if n == 0 { continue; }
        // the body and the running state, turn after turn
        let mut f = vec![0.0; n * FELT]; for (k, i) in v.iter().enumerate() { f[k * FELT..(k + 1) * FELT].copy_from_slice(&felt[i * FELT..(i + 1) * FELT]); } let (mut fm, mut fb) = (vec![0.0; n * 96], vec![0.0; n * D]); b.body(n, &f, &mut fm, &mut fb); let mut before = vec![0.0; n * S]; let mut after = vec![0.0; n * S]; let mut keep = vec![0.0; n * 4 * S]; let mut state = [0.0; S]; state.copy_from_slice(&start[r * S..(r + 1) * S]);
        for (k, i) in v.iter().enumerate() { if new[*i] != 0 { state.fill(0.0); } before[k * S..(k + 1) * S].copy_from_slice(&state); b.runs(&fb[k * D..(k + 1) * D], &mut state, &mut keep[k * 4 * S..(k + 1) * 4 * S]); after[k * S..(k + 1) * S].copy_from_slice(&state); }
        // all they could have done, and all they had in mind
        let of_idea: Vec<usize> = v.iter().flat_map(|i| first[*i]..first[*i + 1]).collect(); let m = of_idea.len(); let mut x = vec![0.0; m * IN]; for (k, j) in of_idea.iter().enumerate() { b.line(&looks[j * DEED..], sound[*j] as usize, &mut x[k * IN..]); } let (mut mid, mut d) = (vec![0.0; m * 96], vec![0.0; m * D]); b.looks(m, &x, &mut mid, &mut d); let mut gd = vec![0.0; m * D];
        let mut ids: Vec<usize> = vec![]; for i in v { for e in &mind[i * KEPT..(i + 1) * KEPT] { let e = *e as usize; if e > 0 && place[e] == u32::MAX { place[e] = ids.len() as u32; ids.push(e); } } } let q = ids.len(); let mut mx = vec![0.0; q * IN]; for (k, e) in ids.iter().enumerate() { b.line(&what[e * WHAT..], heard[*e] as usize, &mut mx[k * IN..]); } let (mut mm, mut md, mut mk, mut mv) = (vec![0.0; q * 96], vec![0.0; q * D], vec![0.0; q * D], vec![0.0; q * D]); b.looks(q, &mx, &mut mm, &mut md); let (raw, wx) = b.minds(q, &md, &|j, o| o.copy_from_slice(&what[ids[j] * WHAT + DEED..(ids[j] + 1) * WHAT]), &mut mk, &mut mv); let (mut gmk, mut gmv) = (vec![0.0; q * D], vec![0.0; q * D]);
        let mut gs = vec![0.0; n * S]; let mut z = 0; let (mut k1, mut v1, mut gk1, mut gv1, mut log, mut has) = (vec![0.0; KEPT * D], vec![0.0; KEPT * D], vec![0.0; KEPT * D], vec![0.0; KEPT * D], [0.0; KEPT], [0usize; KEPT]); let (mut d1, mut gd1) = (vec![0.0; MOST * D], vec![0.0; MOST * D]);
        for (t, &i) in v.iter().enumerate() { let c1 = ideas[i] as usize; let mut m1 = 0; for e in &mind[i * KEPT..(i + 1) * KEPT] { let e = *e as usize; if e == 0 { continue; } let a = place[e] as usize; k1[m1 * D..(m1 + 1) * D].copy_from_slice(&mk[a * D..(a + 1) * D]); v1[m1 * D..(m1 + 1) * D].copy_from_slice(&mv[a * D..(a + 1) * D]); has[m1] = a; log[m1] = ((turn[i] - when[e]).max(0.0) / 64.0).ln_1p(); m1 += 1; }
            d1[..D].copy_from_slice(&dn); d1[D..(c1 + 1) * D].copy_from_slice(&d[z * D..(z + c1) * D]); let a = choice[i] as usize; let s = said[i] as usize; w.goes(&b, &after[t * S..(t + 1) * S], c1 + 1, &d1, m1, &k1, &v1, &log); w.speaks(&b, a);
            let lp = w.score[a] + w.says[s]; let ratio = (lp - lp0[i]).exp(); let g = better[i]; let pull = if ratio * g <= ratio.clamp(1.0 - l.clip, 1.0 + l.clip) * g { -ratio * g * by } else { 0.0 };
            let wide = |v: &[f32]| -v.iter().map(|x| x.exp() * x).sum::<f32>(); let (w1, w2) = (wide(&w.score[..c1 + 1]), wide(&w.says)); let turns = |v: &[f32], a: usize, wide: f32, tries: f32, o: &mut [f32]| for (j, x) in v.iter().enumerate() { let e = x.exp(); o[j] = pull * ((j == a) as u8 as f32 - e) + tries * by * e * (x + wide); };
            let (mut gsc, mut gsy) = ([0.0; MOST], [0.0; SAID]); turns(&w.score[..c1 + 1], a, w1, l.tries, &mut gsc); turns(&w.says, s, w2, 0.3 * l.tries, &mut gsy); let off = w.hope - aim[i]; let ghope = 2.0 * off * l.hope / l.spread * by;
            let mut e = [0.0; 2]; b.l[EXPECTS].goes(1, &w.x[a * D..][..D], &mut e); let ex: [f32; 2] = std::array::from_fn(|k| 2.0 * (e[k] - came[2 * i + k]) / l.varies[k] * l.expect * by); told[0] += (off * off / l.spread * by) as f64; told[1] += (w1 * by) as f64; told[2] += (w2 * by) as f64; told[3] += ((lp0[i] - lp) * by) as f64; told[4] += (0..2).map(|k| (e[k] - came[2 * i + k]).powi(2) / l.varies[k]).sum::<f32>() as f64 * by as f64 / 2.0;
            gd1[..(c1 + 1) * D].fill(0.0); gk1[..m1 * D].fill(0.0); gv1[..m1 * D].fill(0.0); w.back(&b, &mut c, a, &gsc, &gsy, ghope, &ex, &d1, &k1, &v1, &mut gd1, &mut gk1, &mut gv1, &mut gs[t * S..(t + 1) * S]);
            add(&mut gn, 1.0, &gd1[..D]); gd[z * D..(z + c1) * D].copy_from_slice(&gd1[D..(c1 + 1) * D]); for j in 0..m1 { let a = has[j]; add(&mut gmk[a * D..(a + 1) * D], 1.0, &gk1[j * D..(j + 1) * D]); add(&mut gmv[a * D..(a + 1) * D], 1.0, &gv1[j * D..(j + 1) * D]); } z += c1; }
        // and all the way back
        b.looks_back(m, &x, &|k| sound[of_idea[k]] as usize, &mid, &gd, &mut c);
        for (g, k) in gmk.chunks_exact_mut(H).zip(raw.chunks_exact(H)) { let len = dot(k, k).sqrt(); let f = 1.0 / (len + NEAR0); let t = f * f * dot(g, k) / len.max(1e-12); for (g, k) in g.iter_mut().zip(k) { *g = f * *g - t * k; } } let mut gmd = vec![0.0; q * D]; b.l[KEY].back(q, &md, &gmk, &mut c.l[KEY], Some(&mut gmd)); let wide = b.l[WORTH].i; let mut gwx = vec![0.0; q * wide]; b.l[WORTH].back(q, &wx, &gmv, &mut c.l[WORTH], Some(&mut gwx)); for k in 0..q { add(&mut gmd[k * D..(k + 1) * D], 1.0, &gwx[k * wide..k * wide + D]); } b.looks_back(q, &mx, &|k| heard[ids[k]] as usize, &mm, &gmd, &mut c); for e in &ids { place[*e] = u32::MAX; }
        let mut gb = vec![0.0; n * D]; let mut on = [0.0; S]; for t in (0..n).rev() { for k in 0..S { on[k] += gs[t * S + k]; } let kp = &keep[t * 4 * S..(t + 1) * 4 * S]; let h = &before[t * S..(t + 1) * S]; let (mut ga, mut gh) = ([0.0; 3 * S], [0.0; 3 * S]); let mut back = [0.0; S]; for k in 0..S { let (r, z, n, o) = (kp[k], kp[S + k], kp[2 * S + k], kp[3 * S + k]); let g = on[k]; let gn = g * (1.0 - z) * (1.0 - n * n); let gz = g * (h[k] - n) * z * (1.0 - z); let gr = gn * o * r * (1.0 - r); ga[k] = gr; ga[S + k] = gz; ga[2 * S + k] = gn; gh[k] = gr; gh[S + k] = gz; gh[2 * S + k] = gn * r; back[k] = g * z; }
            b.x.back(1, &fb[t * D..(t + 1) * D], &ga, &mut c.x, Some(&mut gb[t * D..(t + 1) * D])); b.h.back(1, h, &gh, &mut c.h, Some(&mut back)); on = if new[v[t]] != 0 { [0.0; S] } else { back }; }
        let mut g = vec![0.0; n * 96]; b.l[BODY2].back(n, &fm, &gb, &mut c.l[BODY2], Some(&mut g)); for (g, m) in g.iter_mut().zip(&fm) { if *m <= 0.0 { *g = 0.0; } } b.l[BODY1].back(n, &f, &g, &mut c.l[BODY1], None);
    }
    b.looks_back(1, &xn, &|_| 0, &mn, &gn, &mut c);
    let out = unsafe { of_mut(out, size as usize) }; out.fill(0.0); let mut puts = |at: u64, i: usize, o: usize, t: &[f32]| { let g = &mut out[at as usize..]; for r in 0..o { for k in 0..i { g[r * i + k] = t[k * o + r]; } } }; for (j, (i, o, has)) in FORM.iter().enumerate() { puts(at[2 * j], *i, *o, &c.l[j].t); if *has { puts(at[2 * j + 1], *o, 1, &c.l[j].b); } } let k = 2 * LAYERS; puts(at[k], SAID * E, 1, &c.sound); puts(at[k + 1], D, 3 * S, &c.x.t); puts(at[k + 2], S, 3 * S, &c.h.t); puts(at[k + 3], 3 * S, 1, &c.x.b); puts(at[k + 4], 3 * S, 1, &c.h.b); puts(at[k + 5], HEADS, 1, &c.sharp); puts(at[k + 6], HEADS, 1, &c.pales);
}
