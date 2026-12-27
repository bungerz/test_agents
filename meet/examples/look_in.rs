//! look_in <world> <seasons> <every>: how one world goes, season by season
use meet::lives::*;
fn main() {
    let a: Vec<u64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let mut w = World::new(a[0], 1, Can { gather: a[3] == 1, faces: a[3] != 2, ..ALL });
    for t in 0..a[1] {
        w.season();
        if t % a[2] == 0 {
            let who: Vec<&Person> = w.places.iter().flat_map(|c| &c.who).map(|&i| &w.p[i as usize]).collect();
            let m = |f: &dyn Fn(&Person) -> f32| who.iter().map(|p| f(p)).sum::<f32>() / who.len().max(1) as f32;
            let mut d = [0.0; SORTS]; for x in &w.did { for k in 0..SORTS { d[k] += x[k]; } } let all: f32 = d.iter().sum();
            println!("{t:4} n {:3} fed {:.2} health {:.2} pain {:.2} feels {:.2} liked {:.2} lack {:.2} burnt {:.1} off {:.2} hold {:.1} food {:.1} did {:?}", who.len(), m(&|p| p.fed), m(&|p| p.health), m(&|p| p.pain), m(&|p| p.feels), m(&|p| p.liked), m(&|p| p.lack), m(&|p| p.burnt), m(&|p| p.life.off[0]), m(&|p| p.hold.len() as f32), m(&|p| p.hold.iter().map(|h| h.d[0].max(0.0) * h.t.much).sum::<f32>()), d.map(|x| (100.0 * x / all) as i32));
            if a.len() > 4 { let p = who[0]; let names = ["1","health","pain","fed","food","lasts","warm","heal","hurt","fine","t0","t1","t2","t3","t4","kids","age","liked","reach","sin","cos","wfood","wother","g0","g1","g2","g3","g4","lie","fine","winter","n"];
                println!("   next feeling: {}", (0..32).map(|k| format!("{}{:.2}", names[k], p.life.w[0][k])).collect::<Vec<_>>().join(" "));
                println!("   life: {}", (0..32).map(|k| format!("{}{:.2}", names[k], p.goes[0][k])).collect::<Vec<_>>().join(" ")); }
            w.did = [[0.0; SORTS]; meet::land::PLACES];
        }
    }
}
