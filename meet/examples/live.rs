//! live <from> <to> <years> <kinds…>: worlds of step 2, one line each 25 years. Kinds: all, twin (the same land, other luck), nofaces, nolook, wrong, notraces
use meet::lives::*;
use rayon::prelude::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (from, to, years): (u64, u64, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap(), a[2].parse().unwrap());
    let mut jobs = vec![];
    for s in from..=to { for k in &a[3..] { jobs.push((s, k.clone())); } }
    jobs.into_par_iter().for_each(|(s, k)| {
        let (can, life) = match k.as_str() { "twin" => (ALL, 2), "nofaces" => (Can { faces: false, ..ALL }, 1), "nolook" => (Can { look: false, ..ALL }, 1), "wrong" => (Can { right: false, ..ALL }, 1), "notraces" => (Can { traces: false, ..ALL }, 1), "gather" => (Can { gather: true, ..ALL }, 1), _ => (ALL, 1) };
        let mut w = World::new(s, life, can);
        let mut out = String::new();
        let (mut feel, mut n) = (0.0f64, 0.0f64);
        for t in 0..years * 4 {
            w.season();
            for c in &w.places { for &i in &c.who { feel += w.p[i as usize].feels as f64; n += 1.0; } }
            if (t + 1) % 100 == 0 {
                // what people did in each place in these 25 years, as shares of a hundred; how many live there
                let did: Vec<String> = w.did.iter().zip(&w.places).map(|(d, p)| { let all: f32 = d.iter().sum(); format!("{}:{}", p.who.len(), d.iter().map(|x| format!("{:.0}", 1000.0 * x / all.max(1.0))).collect::<Vec<_>>().join(",")) }).collect();
                let deep = w.places.iter().flat_map(|c| &c.who).flat_map(|&i| &w.p[i as usize].hold).map(|h| h.t.steps).max().unwrap_or(0);
                let mut eyed: Vec<f32> = w.places.iter().filter(|c| c.who.len() >= 8).map(|c| c.who.iter().map(|&i| w.p[i as usize].seen_by).fold(0.0, f32::max)).collect(); eyed.sort_by(f32::total_cmp);
                out += &format!("{s} {k} {} pop {} feel {:.3} deep {deep} ever {} made {} dead {:?} eyed {:.2} full {} | {}\n", (t + 1) / 4, w.alive(), feel / n.max(1.0), w.deepest, w.made, w.dead, eyed.get(eyed.len() / 2).unwrap_or(&0.0), w.full as u8, did.join(" "));
                feel = 0.0; n = 0.0; w.did = [[0.0; SORTS]; meet::land::PLACES]; w.made = 0; w.dead = [0; 4];
            }
            if w.alive() == 0 { break; }
        }
        // the kind of land, as nature made it: how much food and how much else grows, winter, ways out, and how good the food is
        if k == "all" { let n = meet::land::Nature::new(s); let land: Vec<String> = n.places().iter().map(|p| { let (mut f, mut o, mut g) = (0.0, 0.0, 0.0f32); for w in &p.wild { let d = n.does(&n.raw[w.kind]); if d[0] > 0.2 { f += d[0] * w.room; g = g.max(d[0]); } else { o += w.room; } } format!("{:.0},{:.0},{:.2},{},{:.2}", f, o, p.winter, p.near.len(), g) }).collect(); out += &format!("{s} land | {}\n", land.join(" ")); }
        print!("{out}");
    });
}
