//! The engine itself, for a web page: the same program that runs the large worlds, not a copy and not a recording.
//!
//! The page asks in three ways and nothing else: what does the world look like (`land`, `look`, `home`, `book`), let time
//! pass (`season`), and what a stranger does (`carry`). A game built on this can only ever do what somebody in the world
//! could do too. Answers are JSON.
use nature::senses::USE_NAMES;
use nature::things::DesignId;
use people::home::Home;
use people::mind::{Known, Way};
use people::record::{name, Event};
use people::world::{Opts, World};
use std::fmt::Write;

static mut WORLD: Option<World> = None;
static mut OUT: String = String::new();
static mut BUF: Vec<u8> = Vec::new();
/// What the page follows from home to home.
static mut MARK: Option<Mark> = None;
#[derive(Clone, Copy)]
enum Mark { Thing(DesignId), Doing(Way) }

fn world() -> &'static mut World { unsafe { (&mut *std::ptr::addr_of_mut!(WORLD)).as_mut().unwrap() } }
fn mark() -> Option<Mark> { unsafe { *std::ptr::addr_of!(MARK) } }
fn say(s: String) -> u32 { let n = s.len() as u32; unsafe { OUT = s; } n }
/// Numbers in a page are exact up to 53 bits.
fn short(id: u64) -> u64 { id & ((1 << 53) - 1) }
fn full(id: f64) -> u64 { world().homes().map(|h| h.id).find(|x| short(*x) == id as u64).unwrap_or(0) }

#[no_mangle] pub extern "C" fn out() -> *const u8 { unsafe { (&*std::ptr::addr_of!(OUT)).as_ptr() } }
#[no_mangle] pub extern "C" fn room(n: u32) -> *mut u8 { unsafe { BUF = vec![0; n as usize]; (&mut *std::ptr::addr_of_mut!(BUF)).as_mut_ptr() } }
#[no_mangle] pub extern "C" fn new(seed: u32, size: u32, bands: u32) { unsafe { WORLD = Some(World::new(seed as u64, size as usize, bands as usize, Opts::default())); MARK = None; } }
/// The world as it is, to let it go on twice.
#[no_mangle] pub extern "C" fn save() -> u32 { unsafe { BUF = world().bytes(); (&*std::ptr::addr_of!(BUF)).len() as u32 } }
#[no_mangle] pub extern "C" fn saved() -> *const u8 { unsafe { (&*std::ptr::addr_of!(BUF)).as_ptr() } }
#[no_mangle] pub extern "C" fn load() { unsafe { WORLD = Some(World::from_bytes(&*std::ptr::addr_of!(BUF))); BUF = Vec::new(); } }
#[no_mangle] pub extern "C" fn season() { world().season(); }

#[no_mangle]
pub extern "C" fn land() -> u32 {
    let l = &world().s.land;
    let v: Vec<String> = l.sq.iter().map(|q| format!("[{},{:.0},{:.1},{:.0},{:.0},{:.2},{:.2}]", q.land as u8, q.height, q.warm, q.rain, q.river, q.open, q.wet)).collect();
    say(format!("{{\"w\":{},\"h\":{},\"sq\":[{}]}}", l.w, l.h, v.join(",")))
}

fn holds(k: &Known, m: Mark) -> bool { match m { Mark::Thing(d) => k.gives == d, Mark::Doing(w) => k.way == w } }
/// One row for each home: number, square, people, fields in ha, animals, hungry, how the others here feel about them,
/// whether they know what the page follows, and from whom they have it.
#[no_mangle]
pub extern "C" fn look() -> u32 {
    let w = world();
    let mut s = format!("{{\"now\":{},\"people\":{},\"homes\":[", w.s.now, w.people());
    let mut first = true;
    for q in &w.sq {
        let mut up = vec![0.0f32; q.homes.len()];
        for h in &q.homes { for t in &h.social.ties { if let Some(i) = q.homes.iter().position(|x| x.id == t.home) { up[i] += t.owe; } } }
        for (h, up) in q.homes.iter().zip(up) {
            let (knows, from) = mark().and_then(|m| h.know.iter().find(|k| holds(k, m))).map_or((0, 0), |k| (1, short(k.from)));
            let _ = write!(s, "{}[{},{},{},{:.1},{:.0},{},{:.0},{knows},{from}]", if first { "" } else { "," }, short(h.id), h.sq, h.who.len(), h.plots.iter().map(|p| p.ha).sum::<f32>(),
                h.herd.iter().map(|b| b.n).sum::<f32>(), (h.now_fed < 0.9) as u8, up);
            first = false;
        }
    }
    s += "]}";
    say(s)
}

fn thing(w: &World, d: DesignId) -> String { w.s.nature.name(d) }
fn quoted(s: &str) -> String { format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")) }
fn list(v: Vec<String>) -> String { format!("[{}]", v.join(",")) }
/// What somebody could carry from this home to another in their head.
fn crafts(w: &World, h: &Home) -> Vec<String> {
    let mut v = vec![];
    // How many know it anywhere: what hardly anybody knows is worth carrying.
    let mut makes: std::collections::BTreeMap<DesignId, u32> = Default::default();
    for o in w.homes() { for k in &o.know { if let Way::Make(_) = k.way { *makes.entry(k.gives).or_default() += 1; } } }
    let total = w.homes().count().max(1) as f32;
    for (i, k) in h.know.iter().enumerate() {
        let (what, kind) = match k.way {
            Way::Make(_) => {
                let mut good: Vec<&str> = h.know.iter().filter_map(|x| match x.way { Way::Use(u, d) if d == k.gives => Some(USE_NAMES[u as usize]), _ => None }).collect();
                good.truncate(3);
                (thing(w, k.gives), if good.is_empty() { "part of other things".to_string() } else { format!("for {}", good.join(", ")) })
            }
            Way::Field(p) => (format!("sowing {}", w.s.kinds.plants[p as usize].name), "a field".into()),
            Way::Keep(b) => (format!("keeping {}", w.s.kinds.beasts[b as usize].name), "animals that stay".into()),
            Way::Prep(f, b) => (w.s.nature.m.get(w.s.foods[f as usize]).name.to_string(), format!("eaten {}", (0..3).filter(|x| b >> x & 1 == 1).map(|x| ["heated", "ground", "soaked"][x]).collect::<Vec<_>>().join(" and "))),
            _ => continue,
        };
        let known = if let Way::Make(_) = k.way { makes.get(&k.gives).copied().unwrap_or(1) } else { w.homes().filter(|o| o.knows(&k.way).is_some()).count() as u32 };
        let owned = h.items.iter().any(|x| x.d == k.gives);
        // First what does them good and many others do not know.
        let worth = k.good * if kind.starts_with("part") { 0.2 } else { 1.0 } * (total / known as f32).ln();
        v.push((worth, format!("[{i},{},{},{},{},{},{known}]", quoted(&what), quoted(&kind), owned as u8, if k.from == 0 { "0".into() } else { quoted(&name(k.from)) }, (w.s.now - k.since) / 4)));
    }
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    v.into_iter().map(|x| x.1).collect()
}
#[no_mangle]
pub extern "C" fn home(id: f64) -> u32 {
    let w = world();
    let id = full(id);
    let Some(h) = w.homes().find(|h| h.id == id) else { return say("null".into()) };
    let now = w.s.now;
    let who = h.who.iter().map(|p| format!("[{},{:.0},{},{:.2},{:.2}]", quoted(&name(p.id)), p.age(now).max(0.0).floor(), p.woman as u8, p.curious, p.bold)).collect();
    let mut items: Vec<_> = h.items.iter().collect();
    items.sort_by_key(|i| std::cmp::Reverse(h.best.iter().filter(|b| **b == i.d).count()));
    let items = items.iter().take(14).map(|i| format!("[{:.0},{}]", i.n, quoted(&thing(w, i.d)))).collect();
    let mut ties: Vec<_> = h.social.ties.iter().filter(|t| t.owe.abs() > 5.0).collect();
    ties.sort_by(|a, b| b.owe.abs().total_cmp(&a.owe.abs()));
    let ties = ties.iter().take(5).map(|t| format!("[{},{:.0},{}]", quoted(&name(t.home)), t.owe, short(t.home))).collect();
    let mut says: Vec<_> = h.social.of.iter().filter_map(|g| w.s.groups.get(g)).filter(|g| g.homes > 1).collect();
    says.sort_by_key(|g| std::cmp::Reverse(g.people));
    let says = says.iter().take(3).map(|g| format!("[{},{},{}]", quoted(&name(g.id)), g.people, list(g.says.iter().filter(|x| x.kept > 0.3).take(2).map(|x| quoted(&x.say.text())).collect()))).collect();
    let mut words: Vec<_> = h.ideas.iter().filter(|i| (i.of as usize) < nature::senses::USES && i.deep > 0 && i.w > 0.0).collect();
    words.sort_by(|a, b| b.w.total_cmp(&a.w));
    let words = words.iter().take(3).map(|i| format!("[{},{}]", quoted(&nature::things::bits(i.sign as u32).chain(nature::things::bits((i.sign >> 32) as u32).map(|x| x + 32)).map(nature::senses::name).collect::<Vec<_>>().join(" and ")), quoted(USE_NAMES[i.of as usize]))).collect();
    let store = h.store() / (h.mouths(now).max(0.3) * 198_000.0) * 3.0;
    say(format!("{{\"name\":{},\"sq\":{},\"fed\":{:.2},\"store\":{store:.1},\"since\":{},\"who\":{},\"items\":{},\"ties\":{},\"groups\":{},\"words\":{},\"knows\":{}}}", quoted(&name(h.id)), h.sq, h.now_fed, (now - h.since) / 4, list(who), list(items), list(ties), list(says), list(words), list(crafts(w, h))))
}

/// What happened since this many entries ago, for the page's chronicle.
#[no_mangle]
pub extern "C" fn book(from: u32) -> u32 {
    let w = world();
    let e = &w.book.events;
    let v = e.iter().skip(from as usize).filter_map(|(y, e)| {
        let (kind, t) = match e {
            Event::Thing { of, d, homes, .. } => ("thing", format!("For {}, {homes} homes now take {}.", USE_NAMES[*of as usize], thing(w, *d))),
            Event::Work { k, .. } => ("work", format!("The first work that stays: {}.", people::works::DOING[*k as usize])),
            Event::Field { plant, homes } => ("field", format!("{homes} homes sow {} and bring it in.", w.s.kinds.plants[*plant as usize].name)),
            Event::Herd { kind, homes } => ("herd", format!("{homes} homes keep {}.", w.s.kinds.beasts[*kind as usize].name)),
            Event::Group { id, people, .. } => ("group", format!("The {} are {people} people now.", name(*id))),
            Event::Say { say, homes, by } => ("rule", format!("{homes} homes keep to what {} said: \u{201c}{}\u{201d}", name(*by), say.text())),
            Event::First { .. } => return None,
        };
        Some(format!("[{y},\"{kind}\",{}]", quoted(&t)))
    }).collect();
    say(format!("{{\"n\":{},\"kinds\":{},\"new\":{}}}", e.len(), w.book.pages.last().map_or(0, |p| p.kinds), list(v)))
}

/// From now on `look` shows who knows this, wherever they have it from.
#[no_mangle]
pub extern "C" fn follow(home: f64, way: u32) -> u32 {
    let id = full(home);
    let m = world().homes().find(|h| h.id == id).and_then(|h| h.know.get(way as usize)).map(|k| if let Way::Make(_) = k.way { Mark::Thing(k.gives) } else { Mark::Doing(k.way) });
    unsafe { MARK = m; }
    m.is_some() as u32
}
/// The stranger shows at one home what they saw at another. 0: they knew it already.
#[no_mangle]
pub extern "C" fn carry(from: f64, way: u32, to: f64) -> u32 {
    let (from, to) = (full(from), full(to));
    world().carry(from, way as usize, to) as u32
}
