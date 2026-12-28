//! What a flow does to whatever stands in it. Large and small differ only because an inside grows faster than its skin; no advantage of size is written anywhere.
use crate::stuff::*;

/// Any shape with an inside. Metres; `open` is the part of the skin that is missing.
#[derive(Clone, Copy, Debug)]
pub struct Hull { pub volume: f32, pub thick: f32, pub open: f32 }
impl Hull {
    /// Between a ball (4.8) and a box (6).
    pub fn skin(&self) -> f32 { 5.5 * self.volume.powf(2.0 / 3.0) }
    /// how much stuff is in it, cubic metres
    pub fn stuff(&self) -> f32 { let r = self.volume.cbrt(); (self.skin() * self.thick * (1.0 + 2.0 * self.thick / r)) * (1.0 - self.open) }
}

/// Watts that get out for each degree of difference. A still film of air clings to both sides of any wall.
pub fn leaks_warmth(h: &Hull, of: &Stuff) -> f32 { h.skin() * (1.0 - h.open) / (h.thick / of.get(WARMTH) + 0.17) }

/// How hot it gets where something burns, in a hull or under the open sky (`None`: the ground below, open above). `blown`: watts of strength that press air in.
pub fn fire(fuel: &Stuff, volume: f32, hull: Option<(&Stuff, f32, f32)>, blown: f32) -> f32 {
    let rich = fuel.get(BURNS); if rich < 1.0 { return 15.0; }
    let side2 = volume.powf(2.0 / 3.0);
    let (open, pass) = match hull { Some((s, thick, open)) => (open * 5.5 * side2, leaks_warmth(&Hull { volume, thick, open }, s)), None => (side2, 5.0 * side2 / (0.2 / 0.6 + 0.17)) };
    // A heap of wood gives some 300 kW a cubic metre with the draught it makes itself, and three watts for each watt of strength that brings it more air.
    let gives = 3.0e5 * volume * (rich / 15.0).min(1.5) + 3000.0 * blown;
    // The flame itself is only so hot, because the air it needs has to be heated too.
    let flame = 2100.0 * rich / (rich + 7.0);
    let (mut lo, mut hi) = (15.0, flame);
    for _ in 0..24 {
        let t = 0.5 * (lo + hi); let k = (t + 273.0) / 1000.0;
        let gone = open * 5.67e4 * k * k * k * k + pass * (t - 15.0);
        if gives * (1.0 - t / flame) > gone { lo = t } else { hi = t }
    }
    lo
}

/// What lies inside a hull for a year: the part that is lost. `rain`: metres a year on its skin; `small`: how many gnawing animals there are (1: as on an Earth farm).
pub fn lost_in_a_year(h: &Hull, of: &Stuff, what: &Stuff, rain: f32, warm: f32, small: f32) -> f32 {
    let per = h.skin() / h.volume;
    // water gets in through the skin and stays in what lies inside; sun and wind dry most of the skin again before it gets through
    let through = (of.get(WATER) * 365.0 * 0.02 / h.thick.max(0.002)).min(1.0) * (1.0 - h.open) + h.open;
    let wet = per * rain * 0.02 * through; let damp = wet / (wet + 0.15);
    let rot = 365.0 * what.get(ROTS) * (1.0 + 30.0 * damp * damp) * 2f32.powf((warm - 15.0) / 10.0);
    // animals get in where it is open, and where they can gnaw through
    let gnaw = 1.0 / (1.0 + of.get(HARD) / 20.0 * h.thick / 0.05);
    let eaten = per * 0.02 * small * (h.open.sqrt() + (1.0 - h.open) * gnaw).min(1.0);
    1.0 - (-rot - eaten).exp()
}

/// Whether it holds water for a day, and how much weight a hull carries on water (kg).
pub fn holds_water(of: &Stuff, thick: f32) -> bool { of.get(WATER) < thick }
pub fn floats(h: &Hull, of: &Stuff) -> f32 { if holds_water(of, h.thick) { (h.volume * 0.6 * 1000.0 - h.stuff() * of.get(HEAVY)).max(0.0) } else { 0.0 } }

/// Cubic metres an hour that break or come off where `watts` press an edge of one stuff on another. `fine`: how small the pieces have to be (1: chunks, 60: flour).
/// Digging, felling, carving, reaping, grinding and breaking through a wall are all this.
pub fn press(edge: &Stuff, on: &Stuff, watts: f32, fine: f32) -> f32 { press_on(edge, on.get(HARD), watts, fine) }
pub fn press_on(edge: &Stuff, hard: f32, watts: f32, fine: f32) -> f32 {
    let e = edge.get(HARD);
    // a hard edge bites, and only a tough one can be thin
    let bites = 1.0 / (1.0 + 3.0 * hard / e); let thin = (2.0 * (e * edge.get(TOUGH) / 1.0e5).powf(0.22)).min(1.0);
    watts * 0.0036 * bites * thin / (hard * fine)
}
/// Hours until an edge has to be made new.
pub fn edge_lasts(edge: &Stuff, hard: f32) -> f32 { 10.0 * (edge.get(HARD) / (3.0 * hard)).sqrt() * (edge.get(TOUGH) / 0.1).sqrt() }

/// Watts that a surface takes from a flow of air (1.2 kg) or water (1000 kg a cubic metre) that it is let to turn or to pull in.
pub fn takes_from(heavy: f32, fast: f32, surface: f32) -> f32 { 0.5 * heavy * fast * fast * fast * surface * 0.25 }

/// kcal a hectare gives in a year: never beyond what light allows, nor beyond what the ground gives. `gives`: kg of what growing things need; `takes`: kg of it for a million kcal.
pub fn grows(light: f32, gives: f32, takes: f32) -> f32 { let ground = gives / takes * 1.0e6; light * ground / (light * light + ground * ground).sqrt() }

/// Kilograms that are needed so that something can move with so many watts and not break. On Earth some 3 kg a watt for a mill of wood, 0.13 for an early engine of iron.
pub fn bears(of: &Stuff, watts: f32) -> f32 { 37.0 * watts / (of.get(HARD) * of.get(TOUGH)).sqrt().max(0.05) }
