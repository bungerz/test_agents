//! Earth's own ladder, put in by hand in a test world: does each rung exist in this nature, and does it pay?

use crate::plan::*;
use world::acts::{Act, Nature, Try};
use world::facts::ALL_FACTS;
use world::life::Kinds;
use world::things::*;

pub struct Hands<'a> {
    pub n: &'a mut Nature,
    pub steps: Vec<Try>,
    pub tool: [DesignId; TASKS],
    pub hard: [DesignId; TASKS],
}

impl<'a> Hands<'a> {
    fn go(&mut self, t: Try) -> DesignId {
        let mut t = t;
        let mut r = self.n.attempt(&t);
        if r.is_err() && t.on != NONE {
            if let Some(w) = world::ways::tool_work(self.n, &t) {
                let old = t.with;
                t.with = self.hard[w as usize];
                r = self.n.attempt(&t);
                if r.is_err() {
                    t.with = old;
                }
            }
        }
        match r {
            Ok(o) => {
                self.steps.push(t);
                o.made[0].0
            }
            Err(w) => {
                println!("      cannot: {:?} {} ({:?} {}) with {}: {w:?}", t.act, if t.on == NONE { "nothing".into() } else { self.n.name(t.on) }, t.form, t.size, self.n.name(t.with));
                NONE
            }
        }
    }
    /// Tries to make a part truer; keeps the old one if that does nothing.
    pub fn truer(&mut self, t: Try) -> DesignId {
        match self.n.attempt(&t) {
            Ok(o) => {
                self.steps.push(t);
                o.made[0].0
            }
            Err(_) => t.on,
        }
    }
    pub fn b(&mut self, s: &str) -> DesignId {
        self.n.bulk(s)
    }
    pub fn strike(&mut self, s: &str, form: Form, size: u8) -> DesignId {
        let on = self.b(s);
        let with = if form == Form::Lump { NONE } else { self.tool[Task::Pound as usize] };
        self.go(Try { form, size, with, ..Try::new(Act::Strike, on) })
    }
    pub fn cut(&mut self, s: &str, form: Form, size: u8) -> DesignId {
        let on = self.b(s);
        let st = self.n.t.stuff_of(on).unwrap();
        let soft = self.n.m.get(st).p.bendy > 0.5;
        self.go(Try { form, size, with: self.tool[if soft { Task::CutSoft } else { Task::Carve } as usize], ..Try::new(Act::Cut, on) })
    }
    pub fn rub(&mut self, on: DesignId, form: Form, size: u8) -> DesignId {
        let with = self.tool[Task::Peck as usize];
        self.go(Try { form, size, with, ..Try::new(Act::Rub, on) })
    }
    pub fn point(&mut self, on: DesignId) -> DesignId {
        self.go(Try { with: self.tool[Task::Carve as usize], ..Try::new(Act::Cut, on) })
    }
    pub fn hone(&mut self, on: DesignId, stone: DesignId) -> DesignId {
        self.go(Try { with: stone, ..Try::new(Act::Rub, on) })
    }
    pub fn cord(&mut self, s: &str, size: u8) -> DesignId {
        let on = self.b(s);
        self.go(Try { size, with: self.tool[Task::Spin as usize], ..Try::new(Act::Twist, on) })
    }
    pub fn weave(&mut self, on: DesignId, form: Form, size: u8) -> DesignId {
        self.go(Try { form, size, with: self.tool[Task::Weave as usize], ..Try::new(Act::Cross, on) })
    }
    pub fn join(&mut self, a: DesignId, b: DesignId, joint: Joint, with: DesignId) -> DesignId {
        let with = if with == NONE { self.tool[Task::Carve as usize] } else { with };
        self.go(Try { also: b, joint, with, ..Try::new(Act::Join, a) })
    }
    pub fn many(&mut self, of: DesignId, n: u8) -> DesignId {
        self.go(Try { size: n, ..Try::new(Act::Lay, of) })
    }
    pub fn room(&mut self, skin: DesignId, frame: DesignId, size: u8) -> DesignId {
        self.go(Try { also: frame, size, ..Try::new(Act::Enclose, skin) })
    }
    pub fn press(&mut self, s: &str, form: Form, size: u8) -> DesignId {
        let on = self.b(s);
        self.go(Try { form, size, with: self.tool[Task::Wheel as usize], ..Try::new(Act::Press, on) })
    }
    pub fn print(&mut self, of: DesignId) -> DesignId {
        let clay = self.b("clay");
        self.go(Try { also: of, ..Try::new(Act::Press, clay) })
    }
    pub fn fire(&mut self, on: DesignId, also: DesignId, part: u8, with: DesignId, fuel: DesignId, air: u8) -> DesignId {
        self.go(Try { also, size: part, with, fuel, air, ..Try::new(Act::Heat, on) })
    }
    pub fn pour(&mut self, on: DesignId, print: DesignId, with: DesignId, fuel: DesignId) -> DesignId {
        self.go(Try { also: print, with, fuel, ..Try::new(Act::Pour, on) })
    }
    pub fn beat(&mut self, on: DesignId, form: Form, size: u8, fuel: DesignId, bellows: DesignId) -> DesignId {
        self.go(Try { form, size, with: self.tool[Task::Pound as usize], fuel, also: bellows, ..Try::new(Act::Hammer, on) })
    }
}

/// Puts Earth's ladder in, rung by rung, and says how many hours a month a good life takes after each.
pub fn ladder(n: &mut Nature, k: &Kinds, site: &Site, people: f32, rich: f32, talk: bool) -> Vec<(String, f32)> {
    climb(n, k, site, people, rich, talk).0
}
pub fn climb(n: &mut Nature, k: &Kinds, site: &Site, people: f32, rich: f32, talk: bool) -> (Vec<(String, f32)>, Vec<Book>) {
    let mut books = vec![];
    let planner = Planner { k, site, people, rich };
    let mut book = Book { ways: vec![], facts: ALL_FACTS };
    let mut now = planner.live(n, &book);
    let mut out = vec![("bare hands".to_string(), now.hours)];
    let (mut x, mut y) = (std::collections::HashMap::<&str, DesignId>::new(), 0usize);
    let place = Power { beasts: 2.0, ..site.power }.code();
    let rungs = [
        "stone flakes", "digging stick and spear", "cord, handled axe", "bow, basket, net", "grindstone, hide clothes", "huts", "baked pots", "spindle and loom",
        "kiln and charcoal", "copper axe", "bronze", "bellows and iron", "quenched iron", "cart", "plough", "potter's wheel", "turning mill", "water mill", "spinning wheel",
        "burnt bricks and lime", "planks from a water saw", "boat with a sail", "glass", "water hammer", "spinning by water", "weaving by water", "coal", "finer water wheel", "still finer water wheel", "iron water wheel", "finer iron wheel", "exact iron wheel", "very exact iron wheel",
    ];
    for r in rungs {
        let mut h = Hands { n, steps: vec![], tool: now.tool, hard: now.hard };
        match r {
            "stone flakes" => {
                let l = h.strike("granite", Form::Lump, 4);
                h.tool[Task::Pound as usize] = l;
                let f = h.strike("flint", Form::Flake, 2);
                x.insert("flake", f);
                x.insert("lump", l);
                let q = h.strike("sandstone", Form::Lump, 4);
                x.insert("stone", q);
            }
            "digging stick and spear" => {
                let r = h.cut("hard wood", Form::Rod, 4);
                let p = h.point(r);
                x.insert("stick", p);
                h.cut("hard wood", Form::Rod, 3);
            }
            "cord, handled axe" => {
                let c = h.cord("bast fibre", 2);
                x.insert("cord", c);
                let on = h.b("basalt");
                h.tool[Task::Peck as usize] = x["lump"];
                let a = h.rub(on, Form::Flake, 4);
                let s = h.cut("hard wood", Form::Rod, 3);
                x.insert("handle", s);
                h.join(a, s, Joint::Tied, c);
                h.join(x["lump"], s, Joint::Tied, c);
            }
            "bow, basket, net" => {
                let c = h.cord("sinew", 2);
                let j = h.join(x["handle"], c, Joint::Tied, c);
                let _ = j;
                let b = h.b("reed");
                h.weave(b, Form::Vessel, 4);
                let c1 = h.cord("bast fibre", 1);
                h.weave(c1, Form::Net, 4);
                let hoe = h.cut("bone", Form::Flake, 3);
                h.join(hoe, x["handle"], Joint::Tied, x["cord"]);
            }
            "grindstone, hide clothes" => {
                let on = h.b("sandstone");
                let q = h.rub(on, Form::Block, 5);
                x.insert("quern", q);
                h.cut("hide", Form::Sheet, 4);
                let bark = h.b("bark");
                let hide = h.b("hide");
                h.go(Try { also: bark, ..Try::new(Act::Soak, hide) });
                h.cut("leather", Form::Sheet, 4);
            }
            "huts" => {
                let pole = h.cut("hard wood", Form::Rod, 5);
                x.insert("pole", pole);
                let reed = h.b("reed");
                h.room(reed, pole, 6);
                let clay = h.b("clay");
                h.room(clay, pole, 6);
            }
            "baked pots" => {
                let p = h.press("clay", Form::Vessel, 4);
                let wood = h.b("hard wood");
                h.fire(p, NONE, 0, NONE, wood, 1);
                let p = h.press("clay", Form::Vessel, 6);
                h.fire(p, NONE, 0, NONE, wood, 1);
            }
            "spindle and loom" => {
                let w = h.press("clay", Form::Disc, 1);
                let wood = h.b("hard wood");
                let w = h.fire(w, NONE, 0, NONE, wood, 1);
                let r = h.cut("hard wood", Form::Rod, 1);
                h.join(w, r, Joint::Socket, NONE);
                let rods = h.many(x["pole"], 2);
                h.join(rods, x["cord"], Joint::Tied, x["cord"]);
                let flax = h.cord("flax fibre", 0);
                h.weave(flax, Form::Cloth, 3);
                h.weave(flax, Form::Cloth, 4);
                let rods = h.many(x["pole"], 4);
                h.join(rods, x["cord"], Joint::Tied, x["cord"]);
            }
            "kiln and charcoal" => {
                let clay = h.b("clay");
                let kiln = h.room(clay, NONE, 4);
                x.insert("kiln", kiln);
                let small = h.room(clay, NONE, 2);
                x.insert("furnace", small);
                let wood = h.b("hard wood");
                let coal = h.fire(wood, NONE, 0, NONE, wood, 0);
                let _ = coal;
                let p = h.press("clay", Form::Vessel, 6);
                h.fire(p, NONE, 0, kiln, wood, 1);
                let p = h.press("clay", Form::Vessel, 4);
                h.fire(p, NONE, 0, kiln, wood, 1);
            }
            "copper axe" => {
                let (coal, wood) = (h.b("charcoal"), h.b("hard wood"));
                let mut ore = h.b("green stone");
                if now.cost[ore as usize] >= FAR {
                    let y = h.b("fools gold copper stone");
                    ore = h.fire(y, NONE, 0, NONE, wood, 1);
                }
                let cu = h.fire(ore, NONE, 0, x["furnace"], coal, 1);
                x.insert("copper", cu);
                let model = h.cut("hard wood", Form::Flake, 3);
                let p = h.print(model);
                let mould = h.fire(p, NONE, 0, NONE, wood, 1);
                x.insert("mould", mould);
                let a = h.pour(cu, mould, x["furnace"], coal);
                let a = h.hone(a, x["stone"]);
                h.join(a, x["handle"], Joint::Socket, NONE);
                let s = h.beat(cu, Form::Sheet, 3, NONE, NONE);
                h.join(s, x["stick"], Joint::Socket, NONE);
            }
            "bronze" => {
                let coal = h.b("charcoal");
                let ore = h.b("heavy black tin stone");
                let tin = h.fire(ore, NONE, 0, x["furnace"], coal, 1);
                let mix = h.fire(x["copper"], tin, 3, x["furnace"], coal, 1);
                let a = h.pour(mix, x["mould"], x["furnace"], coal);
                let a = h.hone(a, x["stone"]);
                h.join(a, x["handle"], Joint::Socket, NONE);
            }
            "bellows and iron" => {
                let coal = h.b("charcoal");
                let bag = h.cut("leather", Form::Sheet, 4);
                let t = h.cut("bone", Form::Tube, 2);
                let bel = h.join(bag, t, Joint::Tied, x["cord"]);
                x.insert("bellows", bel);
                let f = h.join(x["furnace"], bel, Joint::Socket, NONE);
                x.insert("blast", f);
                let mut ore = h.b("red iron stone");
                if now.cost[ore as usize] >= FAR {
                    ore = h.b("bog iron");
                }
                let fe = h.fire(ore, NONE, 0, f, coal, 1);
                x.insert("iron", fe);
                let hammer = h.beat(fe, Form::Lump, 4, coal, bel);
                let hammer = h.join(hammer, x["handle"], Joint::Socket, NONE);
                x.insert("hammer", hammer);
                let a = h.beat(fe, Form::Flake, 3, coal, bel);
                let a = h.hone(a, x["stone"]);
                h.join(a, x["handle"], Joint::Socket, NONE);
                let k = h.beat(fe, Form::Flake, 2, coal, bel);
                x.insert("knife", k);
                let s = h.beat(fe, Form::Flake, 4, coal, bel);
                h.join(s, x["stick"], Joint::Socket, NONE);
                let p = h.beat(fe, Form::Rod, 4, coal, bel);
                h.join(p, x["handle"], Joint::Socket, NONE);
            }
            "quenched iron" => {
                let coal = h.b("charcoal");
                for z in [2, 3, 4] {
                    let a = h.beat(x["iron"], Form::Flake, z, coal, x["bellows"]);
                    let q = h.go(Try { fuel: coal, ..Try::new(Act::Dip, a) });
                    let q = h.hone(q, x["quern"]);
                    h.join(q, x["handle"], Joint::Socket, NONE);
                }
            }
            "cart" => {
                let w = h.cut("hard wood", Form::Disc, 5);
                let wheels = h.many(w, 1);
                let axle = h.join(wheels, x["pole"], Joint::Pivot, NONE);
                x.insert("axle", axle);
                let bed = h.cut("hard wood", Form::Sheet, 5);
                let cart = h.join(axle, bed, Joint::Socket, NONE);
                let rope = h.cord("bast fibre", 4);
                x.insert("rope", rope);
                h.join(cart, rope, Joint::Tied, rope);
            }
            "plough" => {
                let coal = h.b("charcoal");
                let s = h.beat(x["iron"], Form::Flake, 4, coal, x["bellows"]);
                let beam = h.join(s, x["pole"], Joint::Socket, NONE);
                h.join(beam, x["rope"], Joint::Tied, x["rope"]);
            }
            "potter's wheel" => {
                let d = h.cut("hard wood", Form::Disc, 5);
                h.join(d, x["pole"], Joint::Pivot, NONE);
            }
            "turning mill" => {
                let on = h.b("sandstone");
                let d = h.rub(on, Form::Disc, 6);
                x.insert("millstone", d);
                h.join(d, x["quern"], Joint::Pivot, NONE);
            }
            "water mill" => {
                let board = h.cut("soft wood", Form::Sheet, 5);
                let board = if board == NONE { h.cut("hard wood", Form::Sheet, 5) } else { board };
                let boards = h.many(board, 3);
                let d = h.cut("hard wood", Form::Disc, 6);
                let w = h.join(d, boards, Joint::Tied, x["rope"]);
                let axle = h.cut("hard wood", Form::Rod, 6);
                let turning = h.join(w, axle, Joint::Pivot, NONE);
                x.insert("water wheel", turning);
                let m = h.join(turning, x["millstone"], Joint::Socket, NONE);
                x.insert("water mill", m);
            }
            "spinning wheel" => {
                let d = h.cut("hard wood", Form::Disc, 4);
                let w = h.join(d, x["pole"], Joint::Pivot, NONE);
                h.join(w, x["cord"], Joint::Tied, x["cord"]);
            }
            "burnt bricks and lime" => {
                let b = h.press("clay", Form::Block, 4);
                let wood = h.b("hard wood");
                let b = h.fire(b, NONE, 0, x["kiln"], wood, 1);
                h.room(b, NONE, 7);
                let l = h.b("limestone");
                h.fire(l, NONE, 0, x["kiln"], wood, 1);
            }
            "planks from a water saw" => {
                let coal = h.b("charcoal");
                let s = h.beat(x["iron"], Form::Flake, 4, coal, x["bellows"]);
                let s = h.go(Try { fuel: coal, ..Try::new(Act::Dip, s) });
                let s = h.hone(s, x["quern"]);
                x.insert("saw blade", s);
                let s = h.join(x["water wheel"], s, Joint::Socket, NONE);
                x.insert("water saw", s);
            }
            "boat with a sail" => {
                let plank = h.cut("hard wood", Form::Sheet, 5);
                let hull = h.room(plank, x["pole"], 5);
                h.steps.clear();
                let t = Try { also: x["pole"], size: 5, ..Try::new(Act::Enclose, plank) };
                h.go(t);
                let flax = h.cord("flax fibre", 0);
                let sail = h.weave(flax, Form::Cloth, 5);
                let mast = h.join(sail, x["pole"], Joint::Tied, x["cord"]);
                h.join(hull, mast, Joint::Socket, NONE);
            }
            "glass" => {
                let coal = h.b("charcoal");
                let (sand, ash) = (h.b("sand"), h.b("ash"));
                let soda = h.b("soda crust");
                let flux = if now.cost[soda as usize] < FAR { soda } else { ash };
                let g = h.fire(sand, flux, 1, x["blast"], coal, 1);
                x.insert("glass", g);
            }
            "water hammer" => {
                let coal = h.b("charcoal");
                let l = h.beat(x["iron"], Form::Lump, 5, coal, x["bellows"]);
                h.join(x["water wheel"], l, Joint::Socket, NONE);
            }
            "spinning by water" => {
                h.join(x["water wheel"], x["rope"], Joint::Tied, x["rope"]);
            }
            "weaving by water" => {
                let rods = h.many(x["pole"], 4);
                let f = h.join(rods, x["rope"], Joint::Tied, x["rope"]);
                x.insert("loom frame", f);
                h.join(x["water wheel"], f, Joint::Tied, x["rope"]);
            }
            "finer water wheel" | "still finer water wheel" | "iron water wheel" | "finer iron wheel" | "exact iron wheel" | "very exact iron wheel" => {
                // Every part is made anew by the saw or grindstone that the last wheel drives, so it fits better.
                let saw = x["water saw"];
                let grinder = x["water mill"];
                h.tool[Task::Carve as usize] = saw;
                h.hard[Task::Carve as usize] = saw;
                let iron = r.contains("iron");
                let coal = h.b("charcoal");
                let make = |h: &mut Hands, name: &'static str, form: Form, size: u8, old: Option<DesignId>| -> DesignId {
                    if !iron {
                        return h.cut("hard wood", form, size);
                    }
                    let raw = match old {
                        Some(o) if r != "iron water wheel" => o,
                        _ => h.beat(x["iron"], form, size, coal, x["bellows"]),
                    };
                    let _ = name;
                    let t = h.truer(Try { with: saw, form: Form::Block, ..Try::new(Act::Cut, raw) });
                    h.truer(Try { with: grinder, form: Form::Block, ..Try::new(Act::Rub, t) })
                };
                let old = |k: &str| x.get(k).copied();
                let board = make(&mut h, "board", Form::Sheet, 5, old("i board"));
                let disc = make(&mut h, "disc", Form::Disc, 6, old("i disc"));
                let axle = make(&mut h, "axle", Form::Rod, 5, old("i axle"));
                let blade = h.truer(Try { with: grinder, form: Form::Block, ..Try::new(Act::Rub, x["saw blade"]) });
                let stone = h.truer(Try { with: grinder, form: Form::Block, ..Try::new(Act::Rub, x["millstone"]) });
                x.insert("i board", board);
                x.insert("i disc", disc);
                x.insert("i axle", axle);
                x.insert("saw blade", blade);
                x.insert("millstone", stone);
                let boards = h.many(board, 3);
                let w = h.join(disc, boards, Joint::Socket, NONE);
                let t = h.join(w, axle, Joint::Pivot, NONE);
                x.insert("water wheel", t);
                let s = h.join(t, blade, Joint::Socket, NONE);
                x.insert("water saw", s);
                let m = h.join(t, stone, Joint::Socket, NONE);
                x.insert("water mill", m);
                h.join(t, x["rope"], Joint::Tied, x["rope"]);
                h.join(t, x["loom frame"], Joint::Tied, x["rope"]);
            }
            "coal" => {
                let ring = h.beat(x["copper"], Form::Disc, 1, NONE, NONE);
                let _ = ring;
                h.b("coal");
            }
            _ => {}
        }
        let steps = h.steps.clone();
        for t in steps {
            let t = match t.act {
                Act::Strike if t.form == Form::Lump => t,
                Act::Strike | Act::Cut | Act::Rub | Act::Press | Act::Twist | Act::Cross => Try { with: NONE, ..t },
                Act::Hammer => Try { with: NONE, ..t },
                Act::Join if !matches!(t.joint, Joint::Tied | Joint::Glued) => Try { with: NONE, ..t },
                _ => t,
            };
            if !book.ways.contains(&t) {
                book.ways.push(t);
            }
        }
        let next = planner.live(n, &book);
        let change = 100.0 * (1.0 - next.hours / now.hours);
        y += 1;
        if talk {
            let mut new: Vec<String> = (0..TASKS).filter(|&t| next.tool[t] != now.tool[t]).map(|t| format!("{:?}", ALL_TASKS[t])).collect();
            for g in 0..GOODS {
                if next.goods[g].0 != now.goods[g].0 {
                    new.push(GOOD_NAMES[g].into());
                }
            }
            println!("{y:>3}. {r:<28}{:>8.1} h a month ({change:>5.1}% less)  better: {}", next.hours, new.join(", "));
        }
        if talk {
            let deep = storeys(n, &book, place);
            let all: Vec<(u16, usize)> = (0..TASKS).filter(|&t| next.tool[t] != NONE).map(|t| (deep.get(next.tool[t] as usize).copied().unwrap_or(65535), t)).collect();
            let top = all.iter().filter(|d| d.0 < 999).max().unwrap();
            let lost: Vec<String> = all.iter().filter(|d| d.0 > 999).map(|d| format!("{:?} {}", ALL_TASKS[d.1], n.name(next.tool[d.1]))).collect();
            println!("       highest storey in use {} ({}) {}", top.0, n.name(next.tool[top.1]), if lost.is_empty() { String::new() } else { format!("NO CHAIN FOR {}", lost.join("; ")) });
        }
        out.push((r.to_string(), next.hours));
        books.push(book.clone());
        now = next;
    }
    if talk {
        for t in 0..TASKS {
            println!("     {:?}: {}, {:.4} h each, costs {:.1} h", ALL_TASKS[t], n.name(now.tool[t]).chars().take(110).collect::<String>(), now.each[t], if now.tool[t] == NONE { 0.0 } else { now.cost[now.tool[t] as usize] });
        }
        for s in ["flax fibre", "bast fibre", "wool", "hide", "leather", "hard wood", "charcoal", "coal", "clay", "green stone", "fools gold copper stone", "heavy black tin stone", "red iron stone", "bog iron"] {
            if let Some(id) = n.m.find(s) {
                let b = n.t.bulk(&n.m, id);
                print!("{s} {:.2} h/kg, ", now.cost.get(b as usize).copied().unwrap_or(FAR));
            }
        }
        println!();
        for t in &book.ways {
            if t.act == Act::Cross || t.act == Act::Twist {
                let o = n.attempt(&Try { with: now.tool[if t.act == Act::Cross { Task::Weave } else { Task::Spin } as usize], ..*t });
                if let Ok(o) = o {
                    let d = o.made[0].0;
                    println!("     {} costs {:.2} h (work {:.2})", n.name(d), now.cost[d as usize], o.hours);
                }
            }
        }
        for g in 0..GOODS {
            println!("     {}: {} {:.2} h", GOOD_NAMES[g], n.name(now.goods[g].0).chars().take(80).collect::<String>(), now.goods[g].1);
        }
        for (f, share, rate) in now.foods.iter().take(6) {
            println!("     food: {f} {:.0}%  {rate:.0} kcal an hour", share * 100.0);
        }
        let mut c: Vec<(f32, &str)> = now.craft.iter().take(40).zip(CRAFT_NAMES).map(|(h, n)| (*h, n)).collect();
        c.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        println!("     hours: {}", c.iter().take(14).map(|x| format!("{} {:.1}", x.1, x.0)).collect::<Vec<_>>().join(", "));
    }
    (out, books)
}

/// How well do people live who know everything up to a rung, alone and in ever larger groups, in the same kind of country?
/// Nothing is said about how they share: this only asks how much there is to gain from being many.
pub fn together(n: &mut Nature, k: &Kinds, site: &Site, per_km2: f32, rich: f32) {
    let (rungs, books) = climb(n, k, &site.for_people(200.0, per_km2), 200.0, rich, false);
    println!("hours a month for a good life, by the number of people who work for each other");
    println!("{:<28}{:>9}{:>9}{:>9}{:>9}{:>9}   gain 1-10, 10-100, 100-1000", "knowing up to", 1, 10, 100, 1000, 10000);
    for (i, b) in books.iter().enumerate() {
        let h: Vec<f32> = [1.0, 10.0, 100.0, 1000.0, 10000.0].iter().map(|&p| Planner { k, site: &site.for_people(p, per_km2), people: p, rich }.live(n, b).hours).collect();
        println!("{:<28}{:>9.1}{:>9.1}{:>9.1}{:>9.1}{:>9.1}   {:>4.0}% {:>4.0}% {:>4.0}%", rungs[i + 1].0, h[0], h[1], h[2], h[3], h[4], 100.0 * (h[0] / h[1] - 1.0), 100.0 * (h[1] / h[2] - 1.0), 100.0 * (h[2] / h[3] - 1.0));
    }
}
