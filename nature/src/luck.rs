//! Chance. Every random number depends only on the world's seed, the month and who is asking.
//! So a seed always gives the same history, on one core or on many.

#[derive(Clone, Debug)]
pub struct Luck(u64);

/// Stirs a number until nothing of its pattern is left (splitmix64).
#[inline]
pub fn stir(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

impl Luck {
    /// `stream` keeps separate uses in the same month apart.
    pub fn new(seed: u64, month: u32, who: u64, stream: u64) -> Self {
        Luck(stir(stir(stir(seed) ^ month as u64) ^ who.rotate_left(17)) ^ stream.wrapping_mul(0xD6E8_FEB8_6659_FD93))
    }
    /// Where it stands now, to start another stream from.
    pub fn peek(&self) -> u64 { self.0 }
    #[inline]
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }
    /// From 0 up to, but not including, 1.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    #[inline]
    pub fn between(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    /// A whole number from 0 to n-1 (0 when n is 0).
    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 { 0 } else { ((self.next() >> 32).wrapping_mul(n as u64) >> 32) as usize }
    }
    #[inline]
    pub fn chance(&mut self, p: f32) -> bool {
        self.unit() < p
    }
    /// `chance` asked `n` times in a row, many at a time: which of them came true is added to `out`, counted from `from`.
    pub fn chances(&mut self, p: f32, n: usize, from: usize, out: &mut Vec<usize>) {
        const MANY: usize = 16;
        let mut k = 0;
        while k < n {
            let mut hit = [false; MANY];
            for (j, x) in hit.iter_mut().enumerate() {
                *x = ((stir(self.0.wrapping_add((j as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))) >> 40) as u32 as f32 / (1u64 << 24) as f32) < p;
            }
            let m = MANY.min(n - k);
            if hit.contains(&true) { for (j, x) in hit[..m].iter().enumerate() { if *x { out.push(from + k + j); } } }
            self.0 = self.0.wrapping_add((m as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            k += m;
        }
    }
    /// The same for things that hardly ever happen: `chance` cannot tell apart anything below one in ten million.
    pub fn rare(&mut self, p: f64) -> bool {
        ((self.next() >> 11) as f64 / (1u64 << 53) as f64) < p
    }
    /// Bell-shaped, middle 0, typical size 1.
    pub fn bell(&mut self) -> f32 {
        let (u, v) = (self.unit().max(1e-7), self.unit());
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    }
    /// A whole number whose average is `mean`.
    pub fn count(&mut self, mean: f32) -> u32 {
        let whole = mean.floor();
        whole as u32 + self.chance(mean - whole) as u32
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> Option<&'a T> {
        if v.is_empty() { None } else { Some(&v[self.below(v.len())]) }
    }
}

/// A quick way to file things by number. Not for anything secret.
#[derive(Clone, Copy, Default)]
pub struct Quick(u64);
impl std::hash::Hasher for Quick {
    #[inline]
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
    #[inline]
    fn write(&mut self, b: &[u8]) {
        for c in b.chunks(8) {
            let mut x = [0u8; 8];
            x[..c.len()].copy_from_slice(c);
            self.write_u64(u64::from_le_bytes(x));
        }
    }
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.write_u64(i as u64)
    }
    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.write_u64(i as u64)
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.write_u64(i as u64)
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = (self.0.rotate_left(5) ^ i).wrapping_mul(0x517C_C1B7_2722_0A95);
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.write_u64(i as u64)
    }
    #[inline]
    fn write_isize(&mut self, i: isize) {
        self.write_u64(i as u64)
    }
}
pub type Fast = std::hash::BuildHasherDefault<Quick>;
pub type FastMap<K, V> = std::collections::HashMap<K, V, Fast>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn many_at_a_time_is_the_same_as_one_by_one() {
        for n in [0, 1, 15, 16, 17, 100, 333] { for p in [0.0, 0.03, 0.5, 1.0] {
            let (mut a, mut b) = (Luck::new(7, 3, n as u64, 1), Luck::new(7, 3, n as u64, 1));
            let one: Vec<usize> = (0..n).filter(|_| a.chance(p)).map(|i| i + 5).collect();
            let mut many = vec![];
            b.chances(p, n, 5, &mut many);
            assert_eq!(one, many);
            assert_eq!(a.peek(), b.peek());
        } }
    }
}
