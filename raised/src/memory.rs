//! What somebody keeps in mind: what they did or saw somebody do, how it looked, and what came of it as it felt or looked. The same thing again is added to what one remembers of it. When the head is full, what moved one least goes first. What to make of it is the brain's affair.
use crate::given::*;
use std::collections::HashSet;

/// So many numbers say how a deed looks (deeds.rs fills them), and so many what came of it: 0 how much worse or better it felt; 1 how much one got; 2 how often one has seen it; 3 whether one did it oneself; 4 whether it was done to one; 5 how close whoever did it is, 6 what came from them until now, 7 their size, 8 and 9 their looks.
pub const DEED: usize = 64;
pub const CAME: usize = 10;
#[derive(Clone)]
pub struct Entry { pub key: u64, pub deed: [f32; DEED], pub came: [f32; CAME], pub sound: u8, pub turn: i32, pub n: f32 }
#[derive(Clone, Default)]
pub struct Memory { pub kept: Vec<Entry>, /// what one has ever done
    pub done: HashSet<u64> }
/// What changed in somebody's mind this turn, for whoever holds the brain.
#[derive(Clone)]
pub enum Note { Empty(u32), Kept(u32, usize) }

/// What came of something is kept as it looks from inside: small things apart, large ones closer together. Added up is what it really was, so that one large thing among many tries counts for what it is.
pub fn shown(j: usize, x: f32) -> f32 { if j == 0 { (5.0 * x).asinh() / 2.0 } else { x.ln_1p() / 2.0 } }
fn meant(j: usize, x: f32) -> f32 { if j == 0 { (2.0 * x).sinh() / 5.0 } else { (2.0 * x).exp_m1() } }

impl Memory {
    /// Where it is kept now.
    pub fn keeps(&mut self, mut e: Entry) -> usize {
        if let Some(k) = self.kept.iter().position(|x| x.key == e.key) { let x = &self.kept[k]; let n = x.n.min(OFTEN); for j in 0..2 { e.came[j] = shown(j, (meant(j, x.came[j]) * n + meant(j, e.came[j])) / (n + 1.0)); } e.n = x.n + 1.0; e.came[2] = e.n.ln_1p(); self.kept[k] = e; return k; }
        e.n = 1.0; e.came[2] = 1f32.ln_1p(); if self.kept.len() < KEPT { self.kept.push(e); return self.kept.len() - 1; }
        let now = e.turn; let moves = |x: &Entry| (0.05 + x.came[0].abs()) / (1.0 + (now - x.turn) as f32 / (MOMENTS as f32 * TURNS as f32)).sqrt(); let k = (0..KEPT).min_by(|a, b| moves(&self.kept[*a]).total_cmp(&moves(&self.kept[*b]))).unwrap(); self.kept[k] = e; k
    }
}
