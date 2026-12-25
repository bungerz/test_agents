//! What things are made of, and what heat, water and time do to it.
//!
//! Nothing here is a recipe. What a fire does to a stone is worked out from the measured energies of the
//! minerals in it: of all the minerals that could form from the same atoms, the fire makes the ones with the
//! lowest free energy (H - T*S), as in nature. Which minerals can react at all depends on the heat.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

pub type StuffId = u16;

/// Measured properties of a stuff. Units: kg/m3, MPa, MPa*m^0.5, MPa, GPa, MJ/kg, W/m/K, K. The rest run from 0 to 1.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Props {
    pub dens: f32,
    pub hard: f32,
    pub tough: f32,
    pub strong: f32,
    pub stiff: f32,
    pub burn: f32,
    pub conduct: f32,
    /// K where it runs like water (0: never, it burns or breaks down first).
    pub melts: f32,
    /// K where it can be pressed into shape by hand tools (0: never).
    pub softens: f32,
    /// How well it can be hammered into shape when cold.
    pub ductile: f32,
    pub fibre: f32,
    pub tight: f32,
    pub bendy: f32,
    pub sticky: f32,
    pub split: f32,
    /// Breaks like glass, leaving sharp edges.
    pub grain: f32,
    pub rough: f32,
    pub loose: f32,
    /// Can be shaped when wet.
    pub wetsoft: f32,
    /// Turns to stone by itself after being wet.
    pub sets: f32,
    pub shine: f32,
    /// Months it lasts when damp (9999: does not rot).
    pub rots: f32,
    /// kg of the largest single piece one can find or make by melting or mixing.
    pub big: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Rock,
    Earth,
    Metal,
    Fired,
    Glass,
    Living,
    Food,
    Char,
    Water,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stuff {
    pub name: String,
    pub kind: Kind,
    /// Which minerals, by share of weight. Empty for living stuff.
    pub mix: Vec<(u8, f32)>,
    pub p: Props,
    /// Heat it was last fired at (K), for fired clay.
    pub fired: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Class {
    Gas,
    Carbon,
    Metal,
    Oxide,
    Sulphide,
    Silicate,
    Clay,
    Lime,
    Salt,
}

const ELEMENTS: [&str; 17] = ["H", "C", "O", "Na", "K", "Ca", "Al", "Si", "S", "Cl", "Fe", "Cu", "Sn", "Pb", "Ag", "Au", "Zn"];
const WEIGHTS: [f64; 17] = [1.008, 12.011, 15.999, 22.99, 39.098, 40.078, 26.982, 28.085, 32.06, 35.45, 55.845, 63.546, 118.71, 207.2, 107.868, 196.967, 65.38];
const E: usize = 17;

#[derive(Clone, Serialize, Deserialize)]
pub struct Compound {
    pub name: String,
    atoms: [f64; E],
    class: Class,
    h: f64,
    s: f64,
    melts: f32,
    wakes: f32,
    grams: f64,
    p: Props,
}

/// Where a raw stone or earth is found.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RawPlace {
    pub stuff: StuffId,
    pub rock: String,
    pub near_top: f32,
    pub deep: f32,
    pub share: f32,
}

/// All stuffs known to nature so far. New ones are added when a fire or a mix makes them.
#[derive(Clone, Serialize, Deserialize)]
pub struct Matter {
    pub compounds: Vec<Compound>,
    pub stuffs: Vec<Stuff>,
    pub raw: Vec<RawPlace>,
    names: HashMap<String, StuffId>,
    keys: HashMap<Vec<(u8, u16)>, StuffId>,
    /// what is usual for each property among the stuffs that lie about: a third has less, a third has more
    pub usual: Vec<(f32, f32)>,
    /// on a mixed-up Earth: which metal behaves like which (empty: as on Earth)
    swap: Vec<u8>,
}

fn rows(text: &str) -> (HashMap<String, usize>, Vec<Vec<String>>) {
    let mut lines = text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty());
    let head = lines.next().unwrap().split(',').enumerate().map(|(i, n)| (n.trim().to_string(), i)).collect();
    (head, lines.map(|l| l.split(',').map(|c| c.trim().to_string()).collect()).collect())
}

/// Reads a small table from the data folder.
pub struct Table {
    head: HashMap<String, usize>,
    pub rows: Vec<Vec<String>>,
}
impl Table {
    pub fn new(text: &str) -> Self {
        let (head, rows) = rows(text);
        Table { head, rows }
    }
    pub fn text<'a>(&self, row: &'a [String], col: &str) -> &'a str {
        &row[*self.head.get(col).unwrap_or_else(|| panic!("no column {col}"))]
    }
    pub fn num(&self, row: &[String], col: &str) -> f32 {
        let t = self.text(row, col);
        t.parse().unwrap_or_else(|_| panic!("not a number in column {col}: {t} (row {})", row[0]))
    }
}

impl Matter {
    pub fn new() -> Self {
        let mut m = Matter { compounds: vec![], stuffs: vec![], raw: vec![], names: HashMap::new(), keys: HashMap::new(), usual: vec![], swap: vec![] };
        let t = Table::new(include_str!("../data/compounds.csv"));
        for r in &t.rows {
            let mut atoms = [0.0; E];
            for part in t.text(r, "atoms").split_whitespace() {
                let cut = part.find(|c: char| c.is_ascii_digit()).unwrap();
                let e = ELEMENTS.iter().position(|x| *x == &part[..cut]).unwrap();
                atoms[e] += part[cut..].parse::<f64>().unwrap();
            }
            let class = match t.text(r, "kind") {
                "gas" => Class::Gas,
                "carbon" => Class::Carbon,
                "metal" => Class::Metal,
                "oxide" => Class::Oxide,
                "sulphide" => Class::Sulphide,
                "silicate" => Class::Silicate,
                "clay" => Class::Clay,
                "lime" => Class::Lime,
                "salt" => Class::Salt,
                x => panic!("unknown kind {x}"),
            };
            let n = |c: &str| t.num(r, c);
            let p = Props {
                dens: n("dens"), hard: n("hard"), tough: n("tough"), strong: n("strong"), stiff: n("stiff"),
                conduct: n("conduct"), shine: n("shine"), melts: n("melts"), rots: 9999.0, tight: 0.8, ..Default::default()
            };
            let grams = atoms.iter().zip(WEIGHTS).map(|(a, w)| a * w).sum();
            m.compounds.push(Compound { name: t.text(r, "name").into(), atoms, class, h: n("H") as f64, s: n("S") as f64, melts: n("melts"), wakes: n("wakes"), grams, p });
        }
        m.add_named(Stuff { name: "water".into(), kind: Kind::Water, mix: vec![], fired: 0.0, p: Props { dens: 1000.0, loose: 1.0, rots: 9999.0, conduct: 0.6, shine: 0.1, big: 1e6, ..Default::default() } });
        let t = Table::new(include_str!("../data/raw.csv"));
        for r in &t.rows {
            let mut mix = vec![];
            let words: Vec<&str> = t.text(r, "mix").split_whitespace().collect();
            let mut name = String::new();
            for w in words {
                if let Ok(x) = w.parse::<f32>() {
                    mix.push((m.compound(name.trim()), x / 100.0));
                    name.clear();
                } else {
                    name = format!("{name} {w}");
                }
            }
            let mut p = m.average(&mix);
            let n = |c: &str| t.num(r, c);
            p.hard = n("hard");
            p.tough = n("tough");
            p.strong = n("strong");
            p.grain = n("grain");
            p.rough = n("rough");
            p.loose = n("loose");
            p.wetsoft = n("wetsoft");
            p.shine = n("shine");
            p.big = n("big");
            p.tight = if p.loose > 0.5 { 0.2 } else { 0.95 };
            let metal = m.metal_share(&mix) > 0.8;
            if metal {
                p.ductile = 0.95;
            } else {
                p.melts = 0.0; // what a rock does in a fire is worked out from its minerals
            }
            let kind = if metal { Kind::Metal } else if p.loose > 0.5 { Kind::Earth } else { Kind::Rock };
            let id = m.add_named(Stuff { name: r[0].clone(), kind, mix, p, fired: 0.0 });
            m.raw.push(RawPlace { stuff: id, rock: t.text(r, "rock").into(), near_top: n("near_top"), deep: n("deep"), share: n("share") });
        }
        let t = Table::new(include_str!("../data/tissues.csv"));
        for r in &t.rows {
            let n = |c: &str| t.num(r, c);
            let p = Props {
                dens: n("dens"), hard: n("hard"), tough: n("tough"), strong: n("strong"), stiff: n("stiff"), burn: n("burn"),
                conduct: n("conduct"), fibre: n("fibre"), tight: n("tight"), bendy: n("bendy"), sticky: n("sticky"), split: n("split"),
                softens: n("softens"), rots: n("rots"), shine: n("shine"), big: n("big"), ..Default::default()
            };
            let kind = if r[0] == "charcoal" { Kind::Char } else { Kind::Living };
            m.add_named(Stuff { name: r[0].clone(), kind, mix: vec![], p, fired: 0.0 });
        }
        // Ash is what is left of plants when they burn: mostly lime and potash (typical wood ash).
        let ash = vec![(m.compound("calcite"), 0.70), (m.compound("potash"), 0.18), (m.compound("quartz"), 0.12)];
        let mut p = m.average(&ash);
        p.loose = 1.0;
        p.tight = 0.0;
        p.melts = 0.0;
        m.add_named(Stuff { name: "ash".into(), kind: Kind::Earth, mix: ash, p, fired: 0.0 });
        m.usual = crate::senses::usual(&m);
        m
    }

    /// Mixes up which stuff has which properties, within stones, within living stuffs and within metals.
    /// Whoever climbs here cannot have been helped by knowledge of the real Earth.
    pub fn mix_up(&mut self, seed: u64) {
        let mut l = crate::luck::Luck::new(seed, 0, 0, 4711);
        let mut order = |n: usize| -> Vec<usize> {
            let mut v: Vec<usize> = (0..n).collect();
            for i in (1..n).rev() {
                v.swap(i, l.below(i + 1));
            }
            v
        };
        let fire: Vec<u8> = ["copper", "tin", "lead", "zinc", "silver", "gold", "iron"].iter().map(|n| self.compound(n)).collect();
        self.swap = (0..self.compounds.len() as u8).collect();
        for (a, b) in order(fire.len()).into_iter().enumerate() {
            self.swap[fire[a] as usize] = fire[b];
        }
        type Block = fn(&mut Props, &Props);
        let stone: [Block; 4] = [
            |p, q| { p.hard = q.hard; p.tough = q.tough; p.strong = q.strong },
            |p, q| { p.grain = q.grain },
            |p, q| { p.rough = q.rough },
            |p, q| { p.shine = q.shine },
        ];
        let alive: [Block; 4] = [
            |p, q| { p.hard = q.hard; p.tough = q.tough; p.dens = q.dens },
            |p, q| { p.strong = q.strong; p.stiff = q.stiff; p.bendy = q.bendy; p.split = q.split; p.fibre = q.fibre; p.big = q.big },
            |p, q| { p.tight = q.tight; p.sticky = q.sticky; p.softens = q.softens },
            |p, q| { p.burn = q.burn; p.conduct = q.conduct; p.rots = q.rots },
        ];
        for (kind, blocks) in [(Kind::Rock, &stone), (Kind::Living, &alive)] {
            let who: Vec<usize> = (0..self.stuffs.len()).filter(|&i| self.stuffs[i].kind == kind).collect();
            let old: Vec<Props> = who.iter().map(|&i| self.stuffs[i].p).collect();
            for b in blocks {
                for (a, c) in order(who.len()).into_iter().enumerate() {
                    b(&mut self.stuffs[who[a]].p, &old[c]);
                }
            }
        }
        self.usual = crate::senses::usual(self);
    }

    pub fn add_named(&mut self, s: Stuff) -> StuffId {
        let id = self.stuffs.len() as StuffId;
        self.names.insert(s.name.clone(), id);
        self.stuffs.push(s);
        id
    }

    /// Forgets the stuffs made after there were `count` of them (a fire whose results nobody kept).
    pub fn undo(&mut self, count: usize) {
        if self.stuffs.len() > count {
            self.names.retain(|_, v| (*v as usize) < count);
            self.keys.retain(|_, v| (*v as usize) < count);
            self.stuffs.truncate(count);
        }
    }

    pub fn id(&self, name: &str) -> StuffId {
        *self.names.get(name).unwrap_or_else(|| panic!("no stuff called {name}"))
    }
    pub fn find(&self, name: &str) -> Option<StuffId> {
        self.names.get(name).copied()
    }
    #[inline]
    pub fn get(&self, id: StuffId) -> &Stuff {
        &self.stuffs[id as usize]
    }
    fn compound(&self, name: &str) -> u8 {
        self.compounds.iter().position(|c| c.name == name).unwrap_or_else(|| panic!("no mineral called {name}")) as u8
    }
    fn metal_share(&self, mix: &[(u8, f32)]) -> f32 {
        mix.iter().filter(|(c, _)| self.compounds[*c as usize].class == Class::Metal).map(|(_, x)| x).sum()
    }
    /// Share of the weight that is this mineral.
    pub fn share(&self, id: StuffId, mineral: &str) -> f32 {
        let c = self.compound(mineral);
        self.get(id).mix.iter().filter(|(m, _)| *m == c).map(|(_, x)| x).sum()
    }

    fn average(&self, mix: &[(u8, f32)]) -> Props {
        let total: f32 = mix.iter().map(|(_, x)| x).sum();
        let mut p = Props { rots: 9999.0, tight: 0.8, big: 1e6, ..Default::default() };
        let mut room = 0.0;
        for &(c, x) in mix {
            let (q, x) = (&self.compounds[c as usize].p, x / total);
            room += x / q.dens;
            p.hard += x * q.hard;
            p.tough += x * q.tough;
            p.strong += x * q.strong;
            p.stiff += x * q.stiff;
            p.conduct += x * q.conduct;
            p.shine += x * q.shine;
            p.melts += x * q.melts;
            p.burn += x * match self.compounds[c as usize].name.as_str() { "carbon" => 32.8, "sulphur" => 9.3, _ => 0.0 };
        }
        p.dens = 1.0 / room;
        p
    }

    /// A metal, pure or mixed. How the mix changes hardness and toughness follows measured trends for
    /// tin in copper, carbon in iron, and mixed soft metals.
    fn metal_props(&self, mix: &[(u8, f32)]) -> Props {
        let swapped: Vec<(u8, f32)> = mix.iter().map(|&(c, x)| (self.swap.get(c as usize).copied().unwrap_or(c), x)).collect();
        let mix = &swapped[..];
        let mut p = self.average(mix);
        let part = |n: &str| mix.iter().filter(|(c, _)| self.compounds[*c as usize].name == n).map(|(_, x)| *x).sum::<f32>();
        let (cu, sn, zn, pb) = (part("copper"), part("tin"), part("zinc"), part("lead"));
        let carbon = part("iron carbide") * 6.7; // percent
        let iron = part("iron") + part("iron carbide");
        p.ductile = 0.9;
        if cu > 0.5 {
            p.hard = 500.0 * cu + 6500.0 * sn + 1500.0 * zn;
            p.tough = 120.0 / (1.0 + (sn / 0.10).powi(2) + (zn / 0.35).powi(4) + (pb / 0.2).powi(2));
            p.strong = 210.0 + 1400.0 * sn.min(0.13) - 1500.0 * (sn - 0.18).max(0.0) + 300.0 * zn;
            p.strong = p.strong.max(40.0);
            p.ductile = (0.95 - 4.0 * sn).clamp(0.05, 0.95);
        }
        if iron > 0.5 {
            p.hard = 1000.0 + 1500.0 * carbon;
            p.tough = 120.0 / (1.0 + (carbon / 0.6).powi(2));
            p.strong = if carbon < 1.2 { 250.0 + 600.0 * carbon } else { (970.0 - 300.0 * (carbon - 1.2)).max(150.0) };
            p.melts = 1811.0 - 91.0 * carbon;
            p.softens = if carbon < 2.0 { 1100.0 } else { 0.0 }; // hot iron can be hammered, cast iron shatters
            p.ductile = if carbon < 0.3 { 0.3 } else { 0.05 };
            p.stiff = 205.0;
        }
        p.tight = 1.0;
        p.shine = p.shine.max(0.3);
        p
    }

    /// Finds or adds the stuff with this mix of minerals.
    fn intern(&mut self, kind: Kind, mut mix: Vec<(u8, f32)>, p: Props, fired: f32, name: &str) -> StuffId {
        let total: f32 = mix.iter().map(|(_, x)| x).sum();
        for m in &mut mix {
            m.1 /= total;
        }
        mix.retain(|m| m.1 >= 0.004);
        mix.sort_by_key(|m| m.0);
        let step = |x: f32| if x < 0.05 { (x * 100.0).round() * 2.0 } else { (x * 25.0).round() * 8.0 };
        let mut key: Vec<(u8, u16)> = mix.iter().map(|&(c, x)| (c, step(x) as u16)).filter(|k| k.1 > 0).collect();
        key.push((200 + kind as u8, (fired / 50.0).round() as u16));
        if let Some(&id) = self.keys.get(&key) {
            return id;
        }
        let id = self.stuffs.len() as StuffId;
        let full = if self.names.contains_key(name) { format!("{name} #{id}") } else { name.to_string() };
        self.names.insert(full.clone(), id);
        self.keys.insert(key, id);
        self.stuffs.push(Stuff { name: full, kind, mix, p, fired });
        id
    }

    /// How hot a fire gets (K). Heat made by burning is balanced against heat lost.
    /// `flow`: air in m/s through the fire. `wall`: 0 open to the sky, 1 perfectly closed in.
    pub fn fire_heat(fuel: &Props, flow: f32, wall: f32) -> f32 {
        if fuel.burn <= 0.0 {
            return 300.0;
        }
        // Flame heat with all the air that gets in. Open fires pull in far more air than they burn.
        let clean = 1050.0 + 22.0 * fuel.burn.min(32.0);
        let flame = (clean * (1.0 + 0.45 * wall + 0.25 * (flow / 0.4).min(1.0))).min(2250.0);
        let q = 2.8e6 * flow.max(0.02);
        let (mut lo, mut hi) = (300.0f32, flame);
        for _ in 0..30 {
            let t = 0.5 * (lo + hi);
            let made = q * (1.0 - (t - 300.0) / (flame - 300.0));
            let lost = 5.67e-8 * t.powi(4) * (1.0 - 0.85 * wall);
            if made > lost { lo = t } else { hi = t }
        }
        lo
    }

    fn pure(c: &Compound) -> bool {
        c.atoms.iter().filter(|a| **a > 0.0).count() == 1
    }

    /// Of all minerals that can form from these atoms at this heat, find the ones with the lowest total free energy.
    fn lowest_energy(&self, atoms: &[f64; E], heat: f64) -> Vec<(usize, f64)> {
        let rows: Vec<usize> = (0..E).filter(|&e| atoms[e] > 1e-9).collect();
        let m = rows.len();
        if m == 0 {
            return vec![];
        }
        let gas_const = 8.314e-3;
        let cols: Vec<usize> = (0..self.compounds.len())
            .filter(|&j| {
                let c = &self.compounds[j];
                c.name != "iron carbide" && (0..E).all(|e| c.atoms[e] == 0.0 || atoms[e] > 1e-9) && (Self::pure(c) || (c.wakes as f64) <= heat.max(300.0) + 1.0)
            })
            .collect();
        let cost = |j: usize| {
            let c = &self.compounds[j];
            let push = match c.name.as_str() {
                "sulphur dioxide" => 0.03f64,
                "chlorine" => 1e-6,
                _ if c.class == Class::Gas => 0.25,
                _ => 1.0,
            };
            // Pure elements are always there to start the sum from, but a sleeping one is never the answer.
            let asleep = if (c.wakes as f64) > heat.max(300.0) + 1.0 { 1e4 } else { 0.0 };
            c.h - heat * c.s * 1e-3 + gas_const * heat * push.ln() + asleep
        };
        // Start from pure elements, then keep swapping in whatever lowers the energy (the simplex method).
        let n = cols.len();
        let mut tab = vec![vec![0.0f64; n + 1]; m];
        for (i, &e) in rows.iter().enumerate() {
            for (k, &j) in cols.iter().enumerate() {
                tab[i][k] = self.compounds[j].atoms[e];
            }
            tab[i][n] = atoms[e];
        }
        let mut base = vec![usize::MAX; m];
        for i in 0..m {
            let e = rows[i];
            let k = cols.iter().position(|&j| {
                let c = &self.compounds[j];
                c.atoms[e] > 0.0 && (0..E).all(|x| x == e || c.atoms[x] == 0.0)
            });
            let Some(k) = k else { return vec![] };
            let d = tab[i][k];
            for v in &mut tab[i] {
                *v /= d;
            }
            base[i] = k;
        }
        for _ in 0..400 {
            let mut enter = None;
            for k in 0..n {
                let gain: f64 = cost(cols[k]) - (0..m).map(|i| cost(cols[base[i]]) * tab[i][k]).sum::<f64>();
                if gain < -1e-7 {
                    enter = Some(k);
                    break;
                }
            }
            let Some(k) = enter else { break };
            let mut leave: Option<(usize, f64)> = None;
            for i in 0..m {
                if tab[i][k] > 1e-10 {
                    let r = tab[i][n] / tab[i][k];
                    if leave.map_or(true, |(b, br)| r < br - 1e-13 || (r < br + 1e-13 && base[i] < base[b])) {
                        leave = Some((i, r));
                    }
                }
            }
            let Some((l, _)) = leave else { break };
            let d = tab[l][k];
            for v in &mut tab[l] {
                *v /= d;
            }
            for i in 0..m {
                if i != l && tab[i][k].abs() > 0.0 {
                    let f = tab[i][k];
                    for c in 0..=n {
                        tab[i][c] -= f * tab[l][c];
                    }
                }
            }
            base[l] = k;
        }
        (0..m).filter(|&i| tab[i][n] > 1e-9).map(|i| (cols[base[i]], tab[i][n])).collect()
    }

    /// Puts stuffs together in a fire. `heat` in K. `closed`: 0 = plenty of air, 1 = almost none gets in.
    /// `fine`: how small the pieces are, 1 = crushed. Returns what is left, and whether it ran together into a lump.
    pub fn burn_together(&mut self, put: &[(StuffId, f32)], heat: f32, closed: f32, fine: f32) -> Vec<(StuffId, f32, bool)> {
        let mut atoms = [0.0f64; E];
        let mut still: BTreeMap<u8, f64> = BTreeMap::new(); // grams that do not react
        let mut char_kg = 0.0f32;
        for &(id, kg) in put {
            let s = self.get(id).clone();
            match s.kind {
                Kind::Living | Kind::Food => {
                    if heat < 550.0 {
                        continue;
                    }
                    // Little air: about 28% stays behind as charcoal. Plenty of air: only ash, about 1%.
                    char_kg += kg * 0.28 * closed;
                    for (c, x) in self.get(self.id("ash")).mix.clone() {
                        *still.entry(c).or_default() += (kg * 0.01 * x * 1000.0) as f64;
                    }
                }
                Kind::Char => char_kg += kg * if closed > 0.5 { 1.0 } else { 0.3 },
                Kind::Water => {}
                _ => {
                    let metal = s.kind == Kind::Metal;
                    let liquid = s.p.melts > 0.0 && heat >= s.p.melts;
                    let reach = if metal { if liquid { 0.15 } else { 0.03 } } else { fine.max(if s.p.loose > 0.5 { 1.0 } else { 0.0 }) };
                    for &(c, x) in &s.mix {
                        let grams = (kg * x * 1000.0) as f64;
                        let k = &self.compounds[c as usize];
                        if k.class == Class::Carbon {
                            char_kg += kg * x * if closed > 0.5 { 1.0 } else { 0.3 };
                            continue;
                        }
                        let part = if heat >= k.wakes { reach as f64 } else { 0.0 };
                        *still.entry(c).or_default() += grams * (1.0 - part);
                        for e in 0..E {
                            atoms[e] += k.atoms[e] * grams * part / k.grams;
                        }
                    }
                }
            }
        }
        let carbon = self.compounds.iter().position(|c| c.class == Class::Carbon).unwrap();
        let coal_mol = (char_kg * 1000.0 * 0.92) as f64 / 12.011;
        let awake: f64 = atoms.iter().sum();
        let mut grams: BTreeMap<u8, f64> = still;
        let closed = closed as f64;
        // A fire is not the same everywhere. Part of the stone lies in the glowing charcoal, part meets only the gas
        // that comes off it, and the part near the outside meets fresh air.
        let coal = coal_mol > 1e-9;
        let parts = [if coal { 0.75 * closed } else { 0.0 }, if coal { 0.25 * closed } else { closed }, 1.0 - closed];
        // The air-burnt part is worked out first, because some of it falls into the embers and is changed again there.
        let mut fallen = [0.0f64; E];
        for zone in [2usize, 0, 1] {
            let part = parts[zone];
            if part <= 1e-9 {
                continue;
            }
            let mut a = atoms;
            for x in &mut a {
                *x *= part;
            }
            let gas = 3.0 * awake * part;
            match zone {
                0 => {
                    for (x, f) in a.iter_mut().zip(fallen) {
                        *x += f;
                    }
                    a[1] += coal_mol;
                    a[2] += coal_mol * 0.45;
                }
                1 if coal => {
                    a[1] += gas;
                    a[2] += gas * 1.5;
                }
                1 => {}
                _ => a[2] += gas,
            }
            for (j, mol) in self.lowest_energy(&a, heat as f64) {
                let c = &self.compounds[j];
                if c.class == Class::Gas || (zone != 0 && j == carbon) {
                    continue;
                }
                let falls = if zone == 2 && coal && c.class != Class::Silicate { closed } else { 0.0 };
                for e in 0..E {
                    fallen[e] += c.atoms[e] * mol * falls;
                }
                *grams.entry(j as u8).or_default() += mol * c.grams * (1.0 - falls);
            }
        }
        let mut list: Vec<(u8, f64)> = grams.into_iter().filter(|g| g.1 > 1e-6).collect();
        list.sort_by_key(|g| g.0);
        let mut out = vec![];
        let left_coal = list.iter().find(|g| g.0 as usize == carbon).map_or(0.0, |g| g.1);
        if left_coal > 1.0 {
            out.push((self.id("charcoal"), (left_coal / 920.0) as f32, false));
        }
        list.retain(|g| g.0 as usize != carbon);

        // Metals gather into a lump if they melt, or if the slag around them runs and lets the hot grains stick.
        let is = |m: &Matter, g: &(u8, f64), c: Class| m.compounds[g.0 as usize].class == c;
        let mut metal: Vec<(u8, f32)> = list.iter().filter(|g| is(self, g, Class::Metal)).map(|g| (g.0, g.1 as f32 / 1000.0)).collect();
        let rest: Vec<(u8, f32)> = list.iter().filter(|g| !is(self, g, Class::Metal)).map(|g| (g.0, g.1 as f32 / 1000.0)).collect();
        let runny: f32 = rest.iter().filter(|g| heat >= self.compounds[g.0 as usize].melts && self.compounds[g.0 as usize].melts > 0.0).map(|g| g.1).sum();
        let rest_kg: f32 = rest.iter().map(|g| g.1).sum();
        // Hot iron drinks carbon from the charcoal around it: more when hotter, and a great deal once it melts.
        let iron = self.compound("iron");
        if left_coal > 5.0 && heat > 1011.0 {
            if let Some(i) = metal.iter().position(|g| g.0 == iron) {
                let percent = if heat >= 1430.0 && closed > 0.5 && heat >= 1560.0 { 4.0 } else { 0.35 * (0.68 + (heat.min(1427.0) - 1011.0) / 416.0 * 1.42) };
                let share = percent / 6.7;
                let kg = metal[i].1;
                metal[i].1 = kg * (1.0 - share);
                metal.push((self.compound("iron carbide"), kg * share));
            }
        }
        // Iron and the other metals hardly mix, so each gathers by itself.
        let carbide = self.compound("iron carbide");
        let (irons, others): (Vec<(u8, f32)>, Vec<(u8, f32)>) = metal.into_iter().partition(|g| g.0 == iron || g.0 == carbide);
        let mut specks: Vec<(u8, f32)> = vec![];
        for lot in [irons, others] {
            let kg: f32 = lot.iter().map(|g| g.1).sum();
            if kg <= 1e-6 {
                continue;
            }
            let p = self.metal_props(&lot);
            let melts = heat >= p.melts;
            let sticks = heat >= 0.72 * p.melts && (runny > 0.25 * rest_kg || rest_kg < 0.05 * kg);
            if melts || sticks {
                let name = self.metal_name(&lot);
                let id = self.intern(Kind::Metal, lot, p, 0.0, &name);
                out.push((id, kg, true));
            } else {
                specks.extend(lot);
            }
        }
        let specks_kg: f32 = specks.iter().map(|g| g.1).sum();
        if rest_kg + specks_kg > 1e-6 {
            let mut all = rest;
            all.extend(specks);
            let (id, lump) = self.stone_after_fire(all, heat);
            out.push((id, rest_kg + specks_kg, lump));
        }
        out
    }

    fn metal_name(&self, mix: &[(u8, f32)]) -> String {
        let total: f32 = mix.iter().map(|m| m.1).sum();
        let part = |n: &str| mix.iter().filter(|(c, _)| self.compounds[*c as usize].name == n).map(|(_, x)| *x).sum::<f32>() / total;
        let carbon = part("iron carbide") * 6.7;
        let mut main: Vec<(f32, &str)> = mix.iter().filter(|m| self.compounds[m.0 as usize].name != "iron carbide").map(|m| (m.1 / total, self.compounds[m.0 as usize].name.as_str())).collect();
        main.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        if main[0].1 == "iron" {
            return if carbon < 0.25 { "iron".into() } else if carbon < 2.0 { "carbon iron".into() } else { "brittle iron".into() };
        }
        if main.len() > 1 && main[1].0 > 0.02 { format!("{} with {}", main[0].1, main[1].1) } else { main[0].1.into() }
    }

    /// What earth and stone turn into in a fire: baked clay, glass, lime or burnt stone.
    fn stone_after_fire(&mut self, mix: Vec<(u8, f32)>, heat: f32) -> (StuffId, bool) {
        let total: f32 = mix.iter().map(|m| m.1).sum();
        let part = |m: &Matter, f: &dyn Fn(&Compound) -> bool| mix.iter().filter(|x| f(&m.compounds[x.0 as usize])).map(|x| x.1).sum::<f32>() / total;
        let clayish = part(self, &|c| c.class == Class::Clay || c.name == "burnt kaolinite" || c.name == "mullite" || c.name == "alumina" || c.name == "anorthite");
        let raw_clay = part(self, &|c| c.class == Class::Clay);
        let flux = part(self, &|c| matches!(c.name.as_str(), "soda silicate" | "soda glass" | "potash silicate" | "iron slag" | "yellow lead oxide"));
        let melted = part(self, &|c| c.class == Class::Silicate && c.melts > 0.0 && heat >= c.melts || c.name == "yellow lead oxide" && heat >= c.melts);
        let sandy = part(self, &|c| c.class == Class::Silicate);
        let lime = part(self, &|c| c.class == Class::Lime);
        let gyps = part(self, &|c| c.name == "plaster");
        let iron = part(self, &|c| c.name.contains("iron") || c.name == "magnetite" || c.name == "wuestite");
        let shine = part(self, &|c| c.class == Class::Metal);
        let mut p = self.average(&mix);
        p.melts = 0.0;
        // A melt also dissolves about one and a half times its own weight of sand once it is well past melting.
        let runs = if melted > 0.0 { (melted * (1.0 + 1.5 * ((heat - 1150.0) / 200.0).clamp(0.0, 1.0))).min(1.0) } else { 0.0 };
        if runs > 0.8 && sandy > 0.5 {
            p = Props { dens: p.dens, hard: 5200.0, tough: 0.75, strong: 45.0, stiff: 65.0, conduct: 1.0, tight: 1.0, grain: 1.0, rots: 9999.0, melts: heat.max(1150.0), softens: 950.0, big: 1e6, shine: if iron < 0.03 { 0.9 } else { 0.3 }, ..Default::default() };
            let name = if iron < 0.03 { "clear glass" } else { "dark glass" };
            return (self.intern(Kind::Glass, mix, p, 0.0, name), true);
        }
        if clayish > 0.15 {
            if raw_clay > 0.10 {
                // Dried only: it goes soft again in water.
                p.wetsoft = 1.0;
                p.loose = 1.0;
                return (self.intern(Kind::Earth, mix, p, 0.0, "dried clay"), false);
            }
            let full = 1500.0 - 500.0 * flux.min(0.3);
            let s = ((heat - 850.0) / (full - 850.0)).clamp(0.0, 1.0);
            p = Props { dens: 1700.0 + 600.0 * s, hard: 800.0 + 6000.0 * s, tough: 0.4 + 0.9 * s, strong: 3.0 + 45.0 * s.powf(1.5), stiff: 10.0 + 50.0 * s, conduct: 0.6 + 0.8 * s, tight: 0.35 + 0.65 * s, rough: 0.6 - 0.4 * s, rots: 9999.0, big: 1e6, shine: 0.1 + 0.2 * s, ..Default::default() };
            let slump = heat > full + 200.0;
            let name = if s < 0.35 { "soft baked clay" } else if s < 0.9 { "baked clay" } else { "stone-hard baked clay" };
            return (self.intern(Kind::Fired, mix, p, heat.min(1600.0), name), !slump);
        }
        if lime > 0.4 || gyps > 0.5 {
            p.loose = 1.0;
            p.wetsoft = 1.0;
            p.sets = 1.0;
            p.hard = 300.0;
            p.strong = 0.1;
            return (self.intern(Kind::Earth, mix, p, 0.0, if gyps > 0.5 { "burnt gypsum" } else { "burnt lime" }), false);
        }
        p.shine = (p.shine + shine).min(1.0);
        p.loose = 1.0;
        p.strong *= 0.3;
        let mut main: Vec<&(u8, f32)> = mix.iter().collect();
        main.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        let words: Vec<&str> = main.iter().take(2).filter(|x| x.1 > 0.1 * total).map(|x| self.compounds[x.0 as usize].name.as_str()).collect();
        let name = format!("burnt stone ({}){}", words.join(" and "), if shine > 0.02 { " with bright specks" } else { "" });
        (self.intern(Kind::Earth, mix, p, 0.0, &name), false)
    }

    /// Mixes loose or wet stuffs into one, by weight.
    pub fn stir_together(&mut self, put: &[(StuffId, f32)]) -> Option<StuffId> {
        let mut grams: BTreeMap<u8, f32> = BTreeMap::new();
        let mut living = 0.0;
        let total: f32 = put.iter().map(|x| x.1).sum();
        let mut p = Props { rots: 9999.0, big: 1e6, ..Default::default() };
        let mut glue = 0.0;
        for &(id, kg) in put {
            let s = self.get(id);
            let w = kg / total;
            p.wetsoft = p.wetsoft.max(s.p.wetsoft * (w * 2.5).min(1.0));
            p.sets = p.sets.max(s.p.sets * (w * 3.0).min(1.0));
            p.rough += w * s.p.rough;
            p.dens += w * s.p.dens;
            p.strong += w * s.p.strong.min(10.0);
            p.hard += w * s.p.hard;
            p.burn += w * s.p.burn;
            p.conduct += w * s.p.conduct;
            p.shine += w * s.p.shine;
            glue += w * s.p.sticky;
            if s.mix.is_empty() {
                living += w;
            }
            for &(c, x) in &s.mix {
                *grams.entry(c).or_default() += kg * x;
            }
        }
        p.sticky = glue;
        p.loose = 1.0;
        if grams.is_empty() || living > 0.5 {
            return None;
        }
        let mut mix: Vec<(u8, f32)> = grams.into_iter().collect();
        mix.sort_by_key(|m| m.0);
        // Straw or dung in clay keeps it from cracking.
        p.tough = 0.1 + 0.6 * living;
        let name = if p.sets > 0.3 { "mortar" } else if p.wetsoft > 0.3 { "mixed clay" } else { "mixed earth" };
        Some(self.intern(Kind::Earth, mix, p, 0.0, name))
    }

    /// What a wet, setting stuff becomes after drying in the air for a month.
    pub fn after_setting(&mut self, id: StuffId) -> StuffId {
        let s = self.get(id).clone();
        if s.p.sets < 0.3 {
            return id;
        }
        let p = Props { dens: 1800.0, hard: 900.0, tough: 0.5, strong: 4.0 * s.p.sets, stiff: 12.0, conduct: 0.8, tight: 0.6, rots: 9999.0, big: 1e6, shine: 0.3, ..Default::default() };
        self.intern(Kind::Fired, s.mix.clone(), p, 300.0, "set stone")
    }

    /// Hammering cold metal makes it harder but less forgiving. Dipping hot carbon iron in water makes it very hard.
    pub fn worked(&self, id: StuffId, quenched: bool) -> Props {
        let mut p = self.get(id).p;
        let carbon = self.share(id, "iron carbide") * 6.7;
        if quenched && carbon > 0.25 && carbon < 2.0 {
            p.hard = (p.hard + 6000.0 * (carbon / 0.7).min(1.0)).min(8000.0);
            p.tough = (p.tough * 0.35).max(8.0);
            p.strong *= 1.6;
        } else if p.ductile > 0.02 {
            let gain = 1.0 + 1.2 * p.ductile.max(0.45);
            p.hard *= gain;
            p.strong *= 1.0 + 0.6 * p.ductile.max(0.45);
            p.tough *= 0.6;
        }
        p
    }
}

impl Default for Matter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(m: &Matter, out: &[(StuffId, f32, bool)]) -> String {
        out.iter().map(|o| format!("{} {:.2} kg{}", m.get(o.0).name, o.1, if o.2 { " (lump)" } else { "" })).collect::<Vec<_>>().join(", ")
    }

    #[test]
    fn campfires_and_furnaces_reach_measured_heats() {
        let m = Matter::new();
        let wood = m.get(m.id("hard wood")).p;
        let coal = m.get(m.id("charcoal")).p;
        let c = |fuel: &Props, flow, wall| Matter::fire_heat(fuel, flow, wall) - 273.0;
        println!("open wood {:.0} C, kiln wood {:.0}, pit charcoal {:.0}, blown bowl {:.0}, bellows furnace {:.0}", c(&wood, 0.1, 0.0), c(&wood, 0.12, 0.6), c(&coal, 0.12, 0.6), c(&coal, 0.15, 0.4), c(&coal, 0.22, 0.7));
        assert!((750.0..1000.0).contains(&c(&wood, 0.1, 0.0)));
        assert!((950.0..1200.0).contains(&c(&wood, 0.12, 0.6)));
        assert!((1050.0..1350.0).contains(&c(&coal, 0.12, 0.6)));
        assert!(c(&coal, 0.22, 0.7) > 1300.0);
    }

    #[test]
    fn green_stone_gives_copper_only_in_a_hot_closed_fire_with_charcoal() {
        let mut m = Matter::new();
        let (ore, coal) = (m.id("green stone"), m.id("charcoal"));
        let copper = |m: &Matter, out: &[(StuffId, f32, bool)]| out.iter().filter(|o| o.2 && m.get(o.0).name.starts_with("copper")).map(|o| o.1).sum::<f32>();
        let good = m.burn_together(&[(ore, 1.0), (coal, 1.0)], 1450.0, 1.0, 1.0);
        println!("hot, closed: {}", show(&m, &good));
        assert!(copper(&m, &good) > 0.25);
        let open = m.burn_together(&[(ore, 1.0), (coal, 1.0)], 1450.0, 0.0, 1.0);
        println!("hot, open: {}", show(&m, &open));
        assert_eq!(copper(&m, &open), 0.0);
        let cool = m.burn_together(&[(ore, 1.0), (coal, 1.0)], 1100.0, 1.0, 1.0);
        println!("cool, closed: {}", show(&m, &cool));
        assert_eq!(copper(&m, &cool), 0.0);
        let bare = m.burn_together(&[(ore, 1.0)], 1450.0, 1.0, 1.0);
        println!("no charcoal: {}", show(&m, &bare));
        assert_eq!(copper(&m, &bare), 0.0);
    }

    #[test]
    fn iron_needs_more_heat_than_copper_and_drinks_carbon() {
        let mut m = Matter::new();
        let (ore, coal) = (m.id("red iron stone"), m.id("charcoal"));
        let cool = m.burn_together(&[(ore, 1.0), (coal, 1.5)], 1400.0, 1.0, 1.0);
        println!("1400 K: {}", show(&m, &cool));
        assert!(!cool.iter().any(|o| m.get(o.0).kind == Kind::Metal));
        let hot = m.burn_together(&[(ore, 1.0), (coal, 1.5)], 1530.0, 1.0, 1.0);
        println!("1530 K: {}", show(&m, &hot));
        let iron = hot.iter().find(|o| m.get(o.0).kind == Kind::Metal).expect("iron lump");
        assert!(iron.1 > 0.2 && m.get(iron.0).name.contains("iron"));
        let very = m.burn_together(&[(ore, 1.0), (coal, 1.5)], 1700.0, 1.0, 1.0);
        println!("1700 K: {}", show(&m, &very));
        assert!(very.iter().any(|o| m.get(o.0).name.starts_with("brittle iron")));
    }

    #[test]
    fn other_facts_come_out_right() {
        let mut m = Matter::new();
        let id = |m: &Matter, n: &str| m.id(n);
        let coal = id(&m, "charcoal");
        let clay = id(&m, "clay");
        let pot = m.burn_together(&[(clay, 1.0)], 1150.0, 0.0, 1.0);
        println!("clay at 1150 K: {}", show(&m, &pot));
        assert!(m.get(pot[0].0).kind == Kind::Fired && m.get(pot[0].0).p.wetsoft == 0.0);
        let dried = m.burn_together(&[(clay, 1.0)], 600.0, 0.0, 1.0);
        println!("clay at 600 K: {}", show(&m, &dried));
        assert!(m.get(dried[0].0).p.wetsoft > 0.5);
        let lime = m.burn_together(&[(id(&m, "limestone"), 1.0)], 1250.0, 0.0, 1.0);
        println!("limestone at 1250 K: {}", show(&m, &lime));
        assert!(m.get(lime[0].0).p.sets > 0.5);
        let glass = m.burn_together(&[(id(&m, "sand"), 1.0), (id(&m, "soda crust"), 0.6), (id(&m, "limestone"), 0.1)], 1450.0, 0.3, 1.0);
        println!("sand, soda, lime at 1450 K: {}", show(&m, &glass));
        assert!(glass.iter().any(|o| m.get(o.0).kind == Kind::Glass));
        let tin = m.burn_together(&[(id(&m, "heavy black tin stone"), 1.0), (coal, 1.0)], 1400.0, 1.0, 1.0);
        println!("tin stone at 1400 K: {}", show(&m, &tin));
        assert!(tin.iter().any(|o| m.get(o.0).name.starts_with("tin")));
        let copper = m.burn_together(&[(id(&m, "green stone"), 1.0), (coal, 1.0)], 1450.0, 1.0, 1.0).iter().find(|o| o.2).unwrap().0;
        let tin = tin.iter().find(|o| m.get(o.0).name.starts_with("tin")).unwrap().0;
        let both = m.burn_together(&[(copper, 0.9), (tin, 0.1), (coal, 0.5)], 1450.0, 1.0, 1.0);
        println!("copper and tin: {}", show(&m, &both));
        let b = both.iter().find(|o| o.2 && m.get(o.0).kind == Kind::Metal).unwrap().0;
        assert!(m.get(b).p.hard > 1.7 * m.get(copper).p.hard);
        let raw = m.burn_together(&[(id(&m, "fools gold copper stone"), 1.0), (coal, 1.0)], 1450.0, 1.0, 1.0);
        println!("yellow copper stone straight: {}", show(&m, &raw));
        let roast = m.burn_together(&[(id(&m, "fools gold copper stone"), 1.0)], 1000.0, 0.0, 1.0);
        println!("roasted first: {}", show(&m, &roast));
        let then = m.burn_together(&[(roast[0].0, 1.0), (coal, 1.0)], 1500.0, 1.0, 1.0);
        println!("then with charcoal: {}", show(&m, &then));
        assert!(then.iter().any(|o| m.get(o.0).name.starts_with("copper")));
        let lead = m.burn_together(&[(id(&m, "lead stone"), 1.0), (coal, 0.5)], 1150.0, 0.4, 1.0);
        println!("lead stone in a camp fire: {}", show(&m, &lead));
        assert!(lead.iter().any(|o| m.get(o.0).name.starts_with("lead")));
    }

    #[test]
    fn nothing_solid_comes_from_nothing() {
        let mut m = Matter::new();
        let n = m.raw.len();
        for i in 0..n {
            let id = m.raw[i].stuff;
            for heat in [500.0, 900.0, 1200.0, 1500.0, 1800.0] {
                for closed in [0.0, 1.0] {
                    let out = m.burn_together(&[(id, 1.0)], heat, closed, 1.0);
                    let kg: f32 = out.iter().map(|o| o.1).sum();
                    // Metals may gain a little weight by rusting, never more than the oxygen they can hold.
                    assert!(kg < 1.45, "{} at {heat} K, closed {closed}: {kg} kg, {}", m.get(id).name, show(&m, &out));
                }
            }
        }
    }
}
