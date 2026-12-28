//! Chance that depends only on the seed (splitmix64).
#[derive(Clone)]
pub struct Luck(pub u64);
pub fn stir(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}
pub fn mix(a: u64, b: u64, c: u64) -> u64 { stir(stir(stir(a) ^ b) ^ c.rotate_left(23)) }
/// A number from 0 to 1 that belongs to these three for ever.
pub fn fixed(a: u64, b: u64, c: u64) -> f32 { (mix(a, b, c) >> 40) as f32 / (1u64 << 24) as f32 }
pub fn fixed_bell(a: u64, b: u64, c: u64) -> f32 {
    let (u, v) = (fixed(a, b, c).max(1e-6), fixed(a, b, c ^ 0x5555));
    (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
}
impl Luck {
    pub fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); stir(self.0) }
    pub fn unit(&mut self) -> f32 { (self.next() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn below(&mut self, n: usize) -> usize { if n == 0 { 0 } else { ((self.next() >> 32).wrapping_mul(n as u64) >> 32) as usize } }
    pub fn chance(&mut self, p: f32) -> bool { self.unit() < p }
    pub fn bell(&mut self) -> f32 {
        let (u, v) = (self.unit().max(1e-6), self.unit());
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    }
    pub fn mixup<T>(&mut self, v: &mut [T]) { for i in (1..v.len()).rev() { let j = self.below(i + 1); v.swap(i, j); } }
}

