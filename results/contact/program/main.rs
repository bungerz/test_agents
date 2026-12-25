use people::world::{Opts, World};
use nature::senses::{without, USES};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let g = |i: usize, d: u64| a.get(i).map_or(d, |x| x.parse().unwrap());
    let (seed, years, words, size, bands) = (g(1, 5), g(2, 300), g(3, 1), g(4, 24) as usize, g(5, 16) as usize);
    rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap().install(|| {
        let mut opts = Opts { words: words > 0, ideas: std::env::var("NOREASON").is_err(), ..Opts::default() };
        knobs(&mut opts);
        let mut w = World::new(seed, size, bands, opts);
        let t0 = std::time::Instant::now();
        let mut ever = [0f32; USES]; let mut seen: std::collections::HashMap<(usize, u32), usize> = Default::default();
        for y in 0..years {
            for _ in 0..4 { w.season(); }
            if (y + 1) % 50 == 0 {
                let n = w.homes().count().max(1) as f32;
                let mut t = [[0f32; 2]; 4];
                let (mut kn, mut grip) = (0f32, 0f32);
                for h in w.homes() {
                    kn += h.know.len() as f32;
                    grip += (0..USES - 1).map(|u| (h.speed[u] / without(u)).max(1.0).ln()).sum::<f32>();
                    for i in &h.ideas { t[if i.of < 24 { 0 } else if i.of < 100 { 1 } else if i.of < 110 { 2 } else { 3 }][(i.deep > 0) as usize] += 1.0; }
                }
                {
                    use people::mind::Way;
                    let mut kinds = [0f32; 6]; let mut top = [0f32; USES]; let mut own = 0f32; let mut makers = 0f32;
                    for h in w.homes() {
                        for k in &h.know { kinds[match k.way { Way::Get(_) => 0, Way::Use(..) => 1, Way::Make(_) => 2, Way::Prep(..) => 3, Way::Field(_) => 4, Way::Keep(_) => 5 }] += 1.0; if k.from == 0 { own += 1.0; } }
                        for u in 0..USES - 1 { let v = (h.speed[u] / without(u)).max(1.0).ln(); if v > top[u] { top[u] = v; } }
                        makers += (0..USES - 1).filter(|&u| h.best[u] != u32::MAX && h.know.iter().any(|k| k.gives == h.best[u])).count() as f32;
                    }
                    for u in 0..USES { ever[u] = ever[u].max(top[u]); }
                    println!("KEEP year {} mean {:.2} top {:.2} ever {:.2} get {:.1} use {:.1} make {:.1} prep {:.1} field {:.1} keep {:.1} own {:.1} canmake {:.1}", y + 1, grip / n, top.iter().sum::<f32>(), ever.iter().sum::<f32>(), kinds[0] / n, kinds[1] / n, kinds[2] / n, kinds[3] / n, kinds[4] / n, kinds[5] / n, own / n, makers / n);
                }
                // By region of 8 x 8 squares: homes, steps, kinds of things in use by at least three homes there.
                { let mut reg: std::collections::BTreeMap<usize, (f32, f32, std::collections::HashMap<(usize, u32), usize>)> = Default::default();
                  for h in w.homes() { let r = h.sq as usize % size / 8 + 10 * (h.sq as usize / size / 8); let e = reg.entry(r).or_default(); e.0 += 1.0;
                    for u in 0..USES - 1 { e.1 += (h.speed[u] / without(u)).max(1.0).ln(); if h.best[u] != u32::MAX { *e.2.entry((u, w.s.nature.t.look(h.best[u]))).or_default() += 1; } } }
                  let mut all: std::collections::HashSet<(usize, u32)> = Default::default();
                  for e in reg.values() { all.extend(e.2.iter().filter(|x| *x.1 >= 3).map(|x| *x.0)); }
                  println!("REG {} union {} {}", y + 1, all.len(), reg.iter().map(|(r, e)| format!("{r}:{:.0}:{:.2}:{}", e.0, e.1 / e.0, e.2.values().filter(|x| **x >= 3).count())).collect::<Vec<_>>().join(" ")); }
                { let mut pop: std::collections::HashMap<(u16, String), usize> = Default::default();
                  for h in w.homes() { for x in &h.links { *pop.entry((x.mark, format!("{:?}", x.part))).or_default() += 1; } }
                  println!("MARKS year {} homes with rows {:.3} rows {:.2} links {:.2} habit {:.3} made {} read {} most shared {:?}", y + 1, w.homes().filter(|h| !h.rows.is_empty()).count() as f32 / n, w.homes().map(|h| h.rows.len()).sum::<usize>() as f32 / n, w.homes().map(|h| h.links.len()).sum::<usize>() as f32 / n, w.homes().map(|h| h.marking).sum::<f32>() / n, w.log.marked, w.log.read, pop.into_iter().max_by_key(|x| (x.1, x.0.clone()))); }
                { let mut c: std::collections::HashMap<(usize, u32), usize> = Default::default();
                  for h in w.homes() { for u in 0..USES - 1 { if h.best[u] != u32::MAX { *c.entry((u, w.s.nature.t.look(h.best[u]))).or_default() += 1; } } }
                  let m = (n * 0.02).max(3.0) as usize; let old = seen.len();
                  let common = c.values().filter(|x| **x >= m).count();
                  for (k, v) in c { if v >= m { *seen.entry(k).or_default() += v; } }
                  println!("KINDS year {} now {} ever {} new {}", y + 1, common, seen.len(), seen.len() - old); }
                if let Ok(p) = std::env::var("SAVE") { if y + 1 == years { w.save(&format!("{p}_{seed}.bin")).unwrap(); } }
                let l = std::mem::take(&mut w.log);
                use nature::things::Task;
                print!("{:4.0} kcal/h {:2.0}% fields | ", l.kcal / l.food_hours.max(1.0), 100.0 * l.field / l.kcal.max(1.0));
                let handle = |t: Task| 100.0 * w.homes().filter(|h| { let d = h.best[t as usize]; d != u32::MAX && matches!(w.s.nature.t.get(d).shape, nature::things::Shape::Joined { .. }) && { let c = w.s.nature.t.get(d).can; c.reach > 0.4 && (c.edge > 0.0 || c.blow > 0.0) } }).count() as f32 / n;
                let sp = |t: Task| w.homes().map(|h| h.speed[t as usize]).sum::<f32>() / n;
                print!("handles: chop {:3.0}% dig {:3.0}% mine {:3.0}% speeds dig {:.2} chop {:5.1} far {:.2} near {:.2} haul {:3.0} | ", handle(Task::Chop), handle(Task::Dig), handle(Task::Mine), sp(Task::Dig), sp(Task::Chop), sp(Task::Far), sp(Task::Near), sp(Task::Haul));
                println!("map {seed} words {words} year {:4} people {:6} | grip {:5.1} | knows {:5.1} | things {:4.1}+{:4.1} plants {:4.1}+{:4.1} people {:4.1}+{:4.1} works {:4.1}+{:4.1} | of 1000 tries better {:4.1} | {:.0} s", y + 1, w.people(), grip / n, kn / n, t[0][0] / n, t[0][1] / n, t[1][0] / n, t[1][1] / n, t[2][0] / n, t[2][1] / n, t[3][0] / n, t[3][1] / n, 1000.0 * l.better as f32 / l.tried.max(1) as f32, t0.elapsed().as_secs_f32());
            }
        }
    });
}

fn knobs(o: &mut Opts) { let v = |k: &str| std::env::var(k).ok().and_then(|x| x.parse::<f32>().ok()); if let Some(x) = v("WONDER") { o.wonder = x; } if let Some(x) = v("MARKS") { o.marks = x > 0.0; } }
