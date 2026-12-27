//! count <from> <to> <years> <way>: who lives how? (Only looks.) For each ten years: age, alone, fed, children.
use society::world::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let years: u32 = a[2].parse().unwrap();
    let mut t = vec![[0.0f64; 14]; years as usize / 10 + 1];
    std::thread::scope(|s| { let hs: Vec<_> = (a[0].parse::<u64>().unwrap()..=a[1].parse().unwrap()).map(|seed| { let way = Way { gather: a[3] == "gather", ..Way::default() }; s.spawn(move || { let mut t = vec![[0.0f64; 14]; years as usize / 10 + 1]; let mut w = World::new(seed, 1, way);
        while w.now < years * 4 { w.season(); let t = &mut t[w.now as usize / 40]; for (c, pl) in w.places.iter().enumerate() { let _ = c; for &i in &pl.who { let p = &w.p[i as usize]; let alone = pl.who.len() < 2; let young = p.age >= 16.0 && p.age < 42.0;
            for (k, v) in [1.0, p.age as f64, alone as u8 as f64, (p.fed <= 0.5) as u8 as f64, young as u8 as f64, (young && alone) as u8 as f64, (young && !alone && p.fed <= 0.5) as u8 as f64, (young && !alone && p.fed > 0.5) as u8 as f64, p.kids.len() as f64, (p.fed < 0.0) as u8 as f64, p.food() as f64, p.kids.iter().filter(|&&k| k == 0.0).count() as f64, p.health as f64, (p.age < 25.0 && p.born > 0) as u8 as f64].iter().enumerate() { t[k] += v; } } } } t }) }).collect(); for h in hs { for (a, b) in t.iter_mut().zip(h.join().unwrap()) { for k in 0..14 { a[k] += b[k]; } } } });
    println!("years  person-years  age  alone  hungry  starving  of childbearing age: all  alone  hungry  could  | children each  born a year each  food  health  younger than 25");
    for (d, t) in t.iter().enumerate() { let n = t[0]; if n > 0.0 { println!("{:3}   {:7.0}  {:5.1}  {:.2}  {:.2}  {:.3}   {:.2}  {:.2}  {:.2}  {:.2}  |  {:.2}  {:.3}  {:.2}  {:.2}  {:.2}", d * 10, n / 4.0, t[1] / n, t[2] / n, t[3] / n, t[9] / n, t[4] / n, t[5] / n, t[6] / n, t[7] / n, t[8] / n, 4.0 * t[11] / n, t[10] / n, t[12] / n, t[13] / n); } }
}
