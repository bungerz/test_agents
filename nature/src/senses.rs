//! What a person sees and feels when holding a thing, as yes or no: is it harder than usual, does it have an edge, is it long?
//! And what comes out when it is used for one kind of work. Nobody is told what follows from what.

use crate::matter::{Kind, Matter, Props};
use crate::things::{Can, DesignId, Form, Shape, HANDS, NONE, TASKS};

/// Properties that hands and eyes can tell apart, with one bit for "more than usual".
const FELT: [(&str, fn(&Props) -> f32); 19] = [
    ("heavy stuff", |p| p.dens), ("hard", |p| p.hard), ("tough", |p| p.tough), ("strong", |p| p.strong), ("stiff", |p| p.stiff),
    ("burns well", |p| p.burn), ("cold to touch", |p| p.conduct), ("dents", |p| p.ductile), ("in threads", |p| p.fibre), ("lets nothing through", |p| p.tight),
    ("bends", |p| p.bendy), ("sticky", |p| p.sticky), ("splits", |p| p.split), ("breaks like glass", |p| p.grain), ("rough", |p| p.rough),
    ("loose", |p| p.loose), ("soft when wet", |p| p.wetsoft), ("shines", |p| p.shine), ("keeps", |p| p.rots),
];
const LESS: [(&str, usize); 4] = [("light stuff", 0), ("soft", 1), ("brittle", 2), ("weak", 3)];
const FORMS: [&str; 11] = ["lump", "flake", "stick", "sheet", "cord", "cloth", "net", "bowl", "disc", "block", "pipe"];
const WHOLE: [&str; 15] = [
    "hollow print", "many", "put together", "room", "edge", "point", "long", "big", "small", "lies in the hand", "turns", "springs", "closed", "comes from fire", "holds water",
];
pub const BITS: usize = 19 + 4 + 11 + 15;

/// What each bit is called when I write about it. People do not see these names.
pub fn name(bit: usize) -> &'static str {
    if bit < 19 { FELT[bit].0 } else if bit < 23 { LESS[bit - 19].0 } else if bit < 34 { FORMS[bit - 23] } else { WHOLE[bit - 34] }
}

/// For each property the level that a third of all stuffs lying about stays below, and the level that a third exceeds.
pub fn usual(m: &Matter) -> Vec<(f32, f32)> {
    FELT.iter().map(|(_, f)| {
        let mut v: Vec<f32> = m.stuffs.iter().filter(|s| s.kind != Kind::Food && s.kind != Kind::Water).map(|s| f(&s.p)).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        (v[v.len() / 3], v[v.len() * 2 / 3])
    }).collect()
}
pub fn stuff_bits(m: &Matter, p: &Props) -> u64 {
    let mut b = 0;
    for (i, (_, f)) in FELT.iter().enumerate() {
        b |= ((f(p) > m.usual[i].1.max(1e-4)) as u64) << i;
    }
    for (i, (_, j)) in LESS.iter().enumerate() {
        b |= ((FELT[*j].1(p) < m.usual[*j].0) as u64) << (19 + i);
    }
    b
}
pub fn form_bit(f: Form) -> u64 {
    let i = match f { Form::Bulk => return 0, Form::Lump => 0, Form::Flake => 1, Form::Rod => 2, Form::Sheet => 3, Form::Cord => 4, Form::Cloth => 5, Form::Net => 6, Form::Vessel => 7, Form::Disc => 8, Form::Block => 9, Form::Tube => 10 };
    1 << (23 + i)
}
pub const PUT_TOGETHER: u64 = 1 << 36;
pub const MANY: u64 = 1 << 35;
pub const ROOM: u64 = 1 << 37;

/// `shape_of`: the shapes of the parts, which exist already.
pub fn of(m: &Matter, shape: Shape, c: &Can, shape_of: &dyn Fn(DesignId) -> Shape) -> u64 {
    let mut b = parts(m, shape, shape_of, 0);
    for (i, yes) in [
        (4, c.edge > 0.2), (5, c.point > 0.2), (6, c.reach.max(c.long) > 0.8), (7, c.kg > 5.0), (8, c.kg < 0.3), (9, c.handy > 0.5), (10, c.turn > 0.0), (11, c.spring > 0.0), (12, c.closed > 0.5), (14, c.wet > 0.05),
    ] {
        b |= (yes as u64) << (34 + i);
    }
    b
}
fn parts(m: &Matter, shape: Shape, shape_of: &dyn Fn(DesignId) -> Shape, deep: u8) -> u64 {
    let part = |d: DesignId| if d == NONE || deep > 6 { 0 } else { parts(m, shape_of(d), shape_of, deep + 1) };
    match shape {
        Shape::Piece { stuff, form, .. } => stuff_bits(m, &m.get(stuff).p) | form_bit(form) | (matches!(m.get(stuff).kind, Kind::Fired | Kind::Glass | Kind::Char) as u64) << 47,
        Shape::Hollow { stuff, .. } => stuff_bits(m, &m.get(stuff).p) | 1 << 34,
        Shape::Joined { a, b, .. } => part(a) | part(b) | PUT_TOGETHER,
        Shape::Many { of, .. } => part(of) | MANY,
        Shape::Shell { skin, frame, .. } => part(skin) | part(frame) | ROOM,
    }
}

/// Everything a thing can be used for: the kinds of work, and wearing it, sleeping in it, keeping things in it, cooking in it,
/// burning things in it, looking at it, and burning it.
pub const USES: usize = TASKS + 7;
pub const WEAR: usize = TASKS;
pub const ROOF: usize = TASKS + 1;
pub const KEEP: usize = TASKS + 2;
pub const COOK: usize = TASKS + 3;
pub const OVEN: usize = TASKS + 4;
pub const PLEASE: usize = TASKS + 5;
pub const FUEL: usize = TASKS + 6;
pub const USE_NAMES: [&str; USES] = [
    "cutting soft stuff", "chopping wood", "carving", "pecking stone", "digging", "breaking rock", "grinding", "pounding", "spinning", "weaving", "carrying", "carrying over water",
    "hunting near", "hunting from afar", "catching small ones", "blowing air", "lifting water", "turning clay", "wearing", "sleeping in", "keeping things in", "cooking in", "burning things in", "looking at", "burning",
];
/// What one gets without any thing for it, and the smallest amount one would notice.
pub fn without(u: usize) -> f32 {
    if u < TASKS {
        HANDS[u].max([0.02, 1.0, 0.02, 0.02, 0.02, 3.0, 0.2, 0.02, 5.0, 0.01, 4.0, 20.0, 0.02, 0.02, 0.02, 0.005, 0.02, 0.05][u])
    } else {
        [0.08, 1.0, 5.0, 0.5, 900.0, 0.2, 600.0][u - TASKS]
    }
}
/// What comes of using it that way (the unit differs from use to use). `speed`: how fast work goes with it here.
pub fn yields(m: &Matter, shape: Shape, c: &Can, speed: &[f32; TASKS], u: usize) -> f32 {
    match u {
        u if u < TASKS => speed[u],
        // A scrap covers nobody: it takes about half a square metre in one piece, or sewn together, to stay on a body.
        WEAR => if c.bendy > 0.5 && c.kg < 12.0 { c.warm * (c.flat / 0.5).min(1.0).powi(2) } else { 0.0 },
        // m2 kept dry. In a small hut one can only crouch.
        ROOF => if c.room > 2.0 { c.cover * (c.room / 20.0).min(1.0).powf(0.33) } else { 0.0 },
        KEEP => if c.closed > 0.5 || c.kg < 60.0 { c.dry.min(20000.0) } else { 0.0 },
        COOK => c.pot,
        // K
        OVEN => if c.closed > 0.5 && c.room >= 0.005 && c.heat_ok > 700.0 {
            let flow = 0.1 + 0.02 * c.closed + c.puff / (0.5 * c.room.max(0.005).powf(2.0 / 3.0));
            Matter::fire_heat(&m.get(m.id("hard wood")).p, flow.min(0.6), 0.85 * c.closed).min(c.heat_ok.max(700.0) + 100.0)
        } else { 0.0 },
        // Anything can be looked at, and what shines draws the eye. How new it is to them, and how rare, is another matter.
        PLEASE => 0.2 + 0.8 * c.shine.clamp(0.0, 1.0),
        _ => match shape { Shape::Piece { stuff, form: Form::Bulk, .. } => { let p = &m.get(stuff).p; if p.burn > 5.0 { Matter::fire_heat(p, 0.1, 0.0) } else { 0.0 } } _ => 0.0 },
    }
}
