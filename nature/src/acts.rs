//! What hands can do to matter. This is the only place that can say no, and only because nature says no.
//! Every refusal is counted by its reason.

use crate::matter::{Kind, Matter, StuffId};
use crate::things::*;
use serde::{Deserialize, Serialize};
use crate::luck::FastMap;

/// Ways of working on matter that a pair of hands is capable of.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Act {
    /// break it with a blow
    Strike,
    /// cut it into a form
    Cut,
    /// rub or peck it into a form
    Rub,
    /// press wet stuff into a form
    Press,
    /// beat it into a form
    Hammer,
    /// melt it and pour it into the print of a form
    Pour,
    /// roll fibres together
    Twist,
    /// lay strands over and under each other
    Cross,
    /// put two things together
    Join,
    /// lay many of the same together
    Lay,
    /// close in a space
    Enclose,
    /// put it in a fire
    Heat,
    /// stir things together
    Mix,
    /// leave it in water
    Soak,
    /// dip it in water while it is hot
    Dip,
}
pub const ACTS: [Act; 15] = [
    Act::Strike, Act::Cut, Act::Rub, Act::Press, Act::Hammer, Act::Pour, Act::Twist, Act::Cross, Act::Join, Act::Lay,
    Act::Enclose, Act::Heat, Act::Mix, Act::Soak, Act::Dip,
];

/// Why nature said no.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Why {
    NothingHappens,
    ToolTooSoft,
    NoEdge,
    TooWeakABlow,
    ShattersOrTears,
    PieceTooBig,
    NotWetEnough,
    NoStrands,
    NothingToTieWith,
    NothingToGlueWith,
    CannotMakeAHole,
    DoesNotStand,
    FireNotHotEnough,
    VesselBreaksInFire,
    NoPrintToPourIn,
    ItBurns,
}
impl Why {
    pub const ALL: [Why; 16] = {
        use Why::*;
        [NothingHappens, ToolTooSoft, NoEdge, TooWeakABlow, ShattersOrTears, PieceTooBig, NotWetEnough, NoStrands, NothingToTieWith, NothingToGlueWith, CannotMakeAHole, DoesNotStand, FireNotHotEnough, VesselBreaksInFire, NoPrintToPourIn, ItBurns]
    };
}

/// One thing to do: `act` on `on` (and `also`), with the tool `with`, aiming at a form.
/// For a fire: `with` is the kiln or furnace (NONE: an open fire), `fuel` what burns, `air` 0 smothered, 1 open.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Try {
    pub act: Act,
    pub on: DesignId,
    pub also: DesignId,
    pub with: DesignId,
    pub fuel: DesignId,
    pub form: Form,
    pub size: u8,
    pub joint: Joint,
    pub air: u8,
    /// which water, wind and beasts there are to drive a machine here (see `Power::code`)
    pub place: u8,
}
impl Try {
    pub fn new(act: Act, on: DesignId) -> Self {
        Try { act, on, also: NONE, with: NONE, fuel: NONE, form: Form::Lump, size: 0, joint: Joint::Tied, air: 1, place: 0 }
    }
}

/// What comes of it, for one act with one piece (or 1 kg of loose matter).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Outcome {
    pub made: Vec<(DesignId, f32)>,
    pub uses: Vec<(DesignId, f32)>,
    /// Tools worn: how many hours each is used.
    pub wears: Vec<(DesignId, f32)>,
    pub hours: f32,
    /// How many can be done in one go, sharing one fire.
    pub batch: f32,
    /// K, if there was a fire
    pub heat: f32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Nature {
    pub m: Matter,
    pub t: Things,
    /// saved with the world: what somebody once tried stays known to nature, or a saved world would go on differently
    cache: FastMap<Try, u32>,
    nos: crate::nos::Nos,
    pub outcomes: Vec<Outcome>,
    /// what was tried with something that played no part, and the same without it
    pub plainer: FastMap<Try, Try>,
    /// questions asked since the last `mark`
    #[serde(skip)]
    asked: Vec<Try>,
    /// is there a `mark`? Without one nobody will want to go back, and the questions are not kept
    #[serde(skip)]
    marked: bool,
    pub refused: std::collections::BTreeMap<Why, u64>,
    /// by design: one bit for each act that ever gave it. Worked out again after loading.
    #[serde(skip)]
    by: Vec<u32>,
}

impl Nature {
    pub fn new() -> Self {
        let mut n = Nature { m: Matter::new(), t: Things::new(), cache: Default::default(), nos: Default::default(), outcomes: vec![], plainer: Default::default(), asked: vec![], marked: false, refused: Default::default(), by: vec![] };
        for i in 0..n.m.stuffs.len() {
            n.t.bulk(&n.m, i as StuffId);
        }
        n
    }
    /// After loading: files things by shape again.
    pub fn wake(&mut self) {
        self.t.reindex(&self.m);
        self.by.clear();
        let all: Vec<(Act, u32)> = self.cache.iter().map(|(t, o)| (t.act, *o)).collect();
        for (a, o) in all { self.note(a, o); }
    }
    fn note(&mut self, a: Act, o: u32) {
        for &(d, _) in &self.outcomes[o as usize].made {
            if self.by.len() <= d as usize { self.by.resize(d as usize + 1, 0); }
            self.by[d as usize] |= 1 << a as u32;
        }
    }
    /// One bit for each act by which anybody ever got this.
    pub fn acts_for(&self, d: DesignId) -> u32 { self.by.get(d as usize).copied().unwrap_or(0) }
    pub fn bulk(&mut self, name: &str) -> DesignId {
        let s = self.m.id(name);
        self.t.bulk(&self.m, s)
    }
    pub fn name(&self, id: DesignId) -> String {
        self.t.name(&self.m, id)
    }

    /// Do it and see. The same act always gives the same result, so it is worked out once.
    pub fn attempt(&mut self, t: &Try) -> Result<Outcome, Why> {
        self.look(t).map(|i| self.outcomes[i as usize].clone())
    }
    /// On an Earth where it is mixed up which stuff has which properties.
    pub fn mixed_up(seed: u64) -> Self {
        let mut n = Nature { m: Matter::new(), t: Things::new(), cache: Default::default(), nos: Default::default(), outcomes: vec![], plainer: Default::default(), asked: vec![], marked: false, refused: Default::default(), by: vec![] };
        n.m.mix_up(seed);
        for i in 0..n.m.stuffs.len() {
            n.t.bulk(&n.m, i as StuffId);
        }
        n
    }
    /// What has been tried before by anyone comes out the same way again. None: nobody ever did.
    #[inline]
    pub fn known(&self, t: &Try) -> Option<Result<u32, Why>> {
        match self.cache.get(t) { Some(o) => Some(Ok(*o)), None => self.nos.get(t).map(Err) }
    }
    /// The same, but gives only the number of the outcome (see `outcome`).
    pub fn look(&mut self, t: &Try) -> Result<u32, Why> {
        if t.on == NONE {
            return Err(Why::NothingHappens);
        }
        let r = match self.known(t) {
            Some(r) => r,
            None => {
                let r = self.work_out(t).map(|o| {
                    self.outcomes.push(o);
                    self.outcomes.len() as u32 - 1
                });
                match r { Ok(o) => { self.cache.insert(*t, o); self.note(t.act, o); } Err(w) => self.nos.add(t, w) }
                if self.marked { self.asked.push(*t); }
                r
            }
        };
        if let Err(w) = r {
            *self.refused.entry(w).or_default() += 1;
        }
        r
    }
    /// Does it, and then without each of the things that were at hand: whoever does something a few times finds out
    /// that the stone they held while weaving played no part. Returns the plainest way that gives the same.
    pub fn plain(&mut self, t: &Try) -> Try {
        let first = *t;
        let mut t = *t;
        let Ok(o) = self.look(&t) else { return t };
        let (d, hours) = (self.outcomes[o as usize].made[0].0, self.outcomes[o as usize].hours);
        let first_made = self.outcomes[o as usize].made.clone();
        for part in 0..3 {
            let mut x = t;
            match part { 0 => x.with = NONE, 1 => x.also = NONE, _ => x.fuel = NONE }
            if x == t { continue; }
            if let Ok(o) = self.look(&x) {
                let o = &self.outcomes[o as usize];
                // A furnace or a fuel that gives more of anything did play a part. (What was put in as well leaves something of its own.)
                let less = part != 1 && first_made.iter().any(|m| m.1 >= 0.05 && o.made.iter().filter(|x| x.0 == m.0).map(|x| x.1).sum::<f32>() < 0.98 * m.1);
                if o.made[0].0 == d && o.hours <= hours * 1.02 && !less { t = x; }
            }
        }
        if t != first { self.plainer.insert(first, t); }
        t
    }
    #[inline]
    pub fn outcome(&self, i: u32) -> &Outcome {
        &self.outcomes[i as usize]
    }
    /// Clears the remembered outcomes when there are too many. They are worked out again when needed.
    /// Returns true if numbers given by `look` before are no longer good.
    pub fn tidy(&mut self, most: usize) -> bool {
        if self.cache.len() + self.nos.len() > most {
            self.asked.clear();
            self.cache.clear();
            self.nos.clear();
            self.outcomes.clear();
            return true;
        }
        false
    }

    /// The same without remembering the answer.
    pub fn attempt_once(&mut self, t: &Try) -> Result<Outcome, Why> {
        let r = if t.on == NONE { Err(Why::NothingHappens) } else { self.work_out(t) };
        if let Err(w) = r {
            *self.refused.entry(w).or_default() += 1;
        }
        r
    }
    /// How many designs and stuffs there are now, and back to that number: for tries nobody kept.
    pub fn mark(&mut self) -> (usize, usize, usize) {
        self.asked.clear();
        self.marked = true;
        (self.t.list.len(), self.m.stuffs.len(), self.outcomes.len())
    }
    pub fn undo(&mut self, mark: (usize, usize, usize)) {
        self.marked = false;
        self.nos.forget(&self.asked);
        for t in self.asked.drain(..) {
            self.cache.remove(&t);
        }
        self.outcomes.truncate(mark.2);
        self.t.undo(&self.m, mark.0);
        self.by.truncate(mark.0);
        self.m.undo(mark.1);
    }

    pub fn piece(&mut self, stuff: StuffId, form: Form, size: u8, sharp: u8, worked: u8, fine: u8) -> DesignId {
        self.t.add(&self.m, Shape::Piece { stuff, form, size, sharp, worked, fine })
    }

    /// How exact a form this tool can give to this stuff. Hand and eye reach 1 with stone, 2 with metal.
    /// A blade or grindstone guided by a turning machine goes one step beyond the machine's own parts,
    /// because small errors of the parts are evened out. Soft, bending and swelling stuff never gets very exact.
    fn exact(&self, tool: &Can, stuff: StuffId) -> u8 {
        let p = &self.m.get(stuff).p;
        let hand = if tool.edge_hard > 0.0 && tool.edge_tough > 20.0 { 2 } else { 1 };
        let best = if p.stiff > 150.0 { 9 } else if p.stiff > 80.0 { 7 } else if p.stiff > 30.0 { 5 } else { 4 };
        if tool.turn > 0.0 && tool.turn_kg > 0.3 && (tool.saw > 0.0 || tool.mill > 0.0) && tool.fine < 9.5 {
            // Beyond level 5 only a much harder edge still bites evenly.
            let bite = if tool.edge_hard > 1.8 * p.hard { 9 } else { 5 };
            return ((tool.fine as u8).max(1) + 1).max(hand).min(best).min(bite);
        }
        hand.min(best)
    }

    fn work_out(&mut self, t: &Try) -> Result<Outcome, Why> {
        let kg = size_kg(t.size);
        let on_shape = self.t.get(t.on).shape;
        let stuff = self.t.stuff_of(t.on);
        let speed = if t.with == NONE { HANDS } else if t.place == 0 { self.t.get(t.with).speed } else { speeds(&self.t.get(t.with).can, &Power::from_code(t.place), true) };
        let tool = if t.with == NONE { Can { edge_hard: 1.0, blow: 5.0, kg: 0.5, holds: 1.0, ..Default::default() } } else { self.t.get(t.with).can };
        let v = |k: Task| speed[k as usize];
        let mut o = Outcome { batch: 1.0, ..Default::default() };
        let one = |o: &mut Outcome, made: DesignId, used: f32, hours: f32| {
            o.made.push((made, 1.0));
            o.uses.push((t.on, used));
            o.hours = hours;
            if t.with != NONE {
                o.wears.push((t.with, hours));
            }
        };
        match t.act {
            Act::Strike => {
                let s = self.m.get(stuff.ok_or(Why::NothingHappens)?).clone();
                if !matches!(s.kind, Kind::Rock | Kind::Glass | Kind::Metal) || !self.t.is_bulk(t.on) {
                    return Err(Why::NothingHappens);
                }
                if s.kind == Kind::Metal {
                    return Err(Why::NothingHappens); // it dents; see Hammer
                }
                if kg > s.p.big {
                    return Err(Why::PieceTooBig);
                }
                if t.form == Form::Lump && t.with == NONE && t.size <= 6 {
                    // One of the right size can be found lying there.
                    let id = self.piece(stuff.unwrap(), Form::Lump, t.size, 0, 0, 0);
                    one(&mut o, id, kg, 0.05);
                    return Ok(o);
                }
                if tool.blow < 2.0 * (1.0 + kg) {
                    return Err(Why::TooWeakABlow);
                }
                if tool.edge_hard < 0.25 * s.p.hard {
                    return Err(Why::ToolTooSoft);
                }
                match t.form {
                    Form::Flake if t.size <= 4 => {
                        let sharp = (10.0 * s.p.grain).round() as u8;
                        if sharp < 2 {
                            return Err(Why::ShattersOrTears);
                        }
                        let id = self.piece(stuff.unwrap(), Form::Flake, t.size, sharp, 0, 0);
                        one(&mut o, id, kg * 1.8, 0.03 + 0.12 * kg);
                    }
                    Form::Lump => {
                        let id = self.piece(stuff.unwrap(), Form::Lump, t.size, 0, 0, 0);
                        one(&mut o, id, kg * 1.1, 0.03 + 0.05 * kg);
                    }
                    _ => return Err(Why::NothingHappens),
                }
            }
            Act::Cut => {
                let id = stuff.ok_or(Why::NothingHappens)?;
                let s = self.m.get(id).clone();
                if kg > s.p.big {
                    return Err(Why::PieceTooBig);
                }
                if !self.t.is_bulk(t.on) {
                    return self.sharpen(t, id, &v, &tool);
                }
                if s.p.loose > 0.5 || s.kind == Kind::Metal || s.p.dens < 1.0 {
                    return Err(Why::NothingHappens);
                }
                if tool.edge <= 0.0 && !(t.form == Form::Rod && t.size <= 3 && s.p.hard < 60.0 && s.p.stiff > 1.0) {
                    return Err(Why::NoEdge);
                }
                if tool.edge > 0.0 && tool.edge_hard < 1.05 * s.p.hard {
                    return Err(Why::ToolTooSoft);
                }
                if s.p.fibre > 0.6 {
                    return Err(Why::NothingHappens); // a handful of loose fibres
                }
                let fine = self.exact(&tool, id);
                let soft = s.p.bendy > 0.5 && s.p.stiff < 1.0;
                if soft {
                    // Hides and the like: cut along a line, nothing lost.
                    let hours = 0.05 + kg.powf(0.7) * 0.25 / v(Task::CutSoft);
                    let id = match t.form {
                        Form::Sheet => self.piece(id, Form::Sheet, t.size, 0, 0, 0),
                        Form::Cord => self.piece(id, Form::Cord, t.size, 0, 0, 0),
                        _ => return Err(Why::ShattersOrTears),
                    };
                    one(&mut o, id, kg * 1.1, hours);
                    return Ok(o);
                }
                if s.p.hard > 1500.0 || s.p.stiff < 1.0 {
                    return Err(Why::ToolTooSoft);
                }
                // Only firm stuff keeps the form of a stick, a plate that turns, or a block.
                let firm = s.p.strong >= 30.0 && s.p.bendy < 0.5 && s.p.tight > 0.3;
                if !firm && matches!(t.form, Form::Rod | Form::Disc | Form::Block | Form::Flake | Form::Lump) {
                    return Err(Why::DoesNotStand);
                }
                let round = s.p.split > 0.0 || s.p.fibre > 0.0;
                let (lost, sharp) = match t.form {
                    Form::Rod => (if round { 0.12 } else { 0.4 }, 0),
                    Form::Sheet => (0.65 - 0.4 * s.p.split, 0),
                    Form::Disc => (0.5, 0),
                    Form::Vessel => (0.65, 0),
                    Form::Block => (0.25, 0),
                    Form::Flake => (0.45, 0),
                    Form::Tube => (if s.p.stiff > 10.0 && s.p.hard > 100.0 { 0.2 } else { 0.55 }, 0),
                    Form::Lump => (0.1, 0),
                    Form::Bulk | Form::Cord | Form::Cloth | Form::Net => return Err(Why::ShattersOrTears),
                };
                let need = kg / (1.0 - lost);
                let away = need - kg;
                // Big pieces are roughed out with heavy strokes.
                let rate = v(Task::Carve).max(if t.size >= 4 { v(Task::Chop) / 8.0 } else { 0.0 }).max(0.03);
                let slow = (s.p.hard / 45.0).max(1.0).powf(0.4);
                let id = self.piece(id, t.form, t.size, sharp, 0, fine);
                one(&mut o, id, need, 0.05 + away / rate * slow);
            }
            Act::Rub => {
                let id = stuff.ok_or(Why::NothingHappens)?;
                let s = self.m.get(id).clone();
                if !self.t.is_bulk(t.on) {
                    return self.sharpen(t, id, &v, &tool);
                }
                if !matches!(s.kind, Kind::Rock | Kind::Metal | Kind::Glass | Kind::Fired) && s.p.hard < 300.0 {
                    return Err(Why::NothingHappens);
                }
                if kg > s.p.big {
                    return Err(Why::PieceTooBig);
                }
                if v(Task::Peck) <= 0.0 || tool.edge_hard.max(tool.rough * 8000.0) < 0.6 * s.p.hard {
                    return Err(Why::ToolTooSoft);
                }
                let (lost, sharp) = match t.form {
                    Form::Flake => (0.35, if s.p.tough >= 1.2 { 7 } else { 4 }),
                    Form::Disc => (0.5, 0),
                    Form::Block => (0.3, 0),
                    Form::Vessel => (0.7, 0),
                    Form::Lump => (0.15, 0),
                    Form::Sheet if s.p.tough > 2.0 => (0.7, 0),
                    _ => return Err(Why::ShattersOrTears),
                };
                let need = kg / (1.0 - lost);
                let rate = v(Task::Peck) * (6500.0 / s.p.hard.max(300.0)).min(6.0);
                let fine = self.exact(&tool, id);
                let id = self.piece(id, t.form, t.size, sharp, 0, fine);
                one(&mut o, id, need, 0.1 + (need - kg) / rate);
            }
            Act::Press => {
                let id = stuff.ok_or(Why::NothingHappens)?;
                let s = self.m.get(id).clone();
                if s.p.wetsoft < 0.4 || !self.t.is_bulk(t.on) {
                    return Err(Why::NotWetEnough);
                }
                let made = if t.also != NONE {
                    // Press a thing into it: a print of that form.
                    match self.t.get(t.also).shape {
                        Shape::Piece { form, size, .. } if !matches!(form, Form::Bulk | Form::Cord | Form::Cloth | Form::Net) => self.t.add(&self.m, Shape::Hollow { stuff: id, of: form, size }),
                        _ => return Err(Why::NothingHappens),
                    }
                } else {
                    match t.form {
                        Form::Vessel | Form::Block | Form::Disc | Form::Tube | Form::Sheet | Form::Lump => self.piece(id, t.form, t.size, 0, 0, 1),
                        _ => return Err(Why::DoesNotStand),
                    }
                };
                let c = self.t.get(made).can;
                let wheel = v(Task::Wheel);
                let hollow = matches!(t.form, Form::Vessel | Form::Tube) && t.also == NONE;
                let hours = if hollow { (0.3 + 0.25 * c.kg.powf(0.7)) / (1.0 + 4.0 * wheel) } else { 0.03 + 0.02 * c.kg };
                one(&mut o, made, c.kg * 1.05, hours);
                if t.also != NONE {
                    o.wears.push((t.also, 0.01));
                }
            }
            Act::Hammer => {
                let id = stuff.ok_or(Why::NothingHappens)?;
                let s = self.m.get(id).clone();
                if s.kind != Kind::Metal {
                    return Err(Why::ShattersOrTears);
                }
                if tool.blow < 8.0 {
                    return Err(Why::TooWeakABlow);
                }
                let hot = t.fuel != NONE;
                let mut soft = s.p.ductile;
                if hot {
                    let (heat, _) = self.fire(NONE, t.fuel, 1);
                    let heat = heat + if t.also != NONE { 200.0 * (self.t.get(t.also).can.puff / 0.01).min(1.5) } else { 0.0 };
                    if s.p.softens > 0.0 && heat >= s.p.softens {
                        soft = 0.9;
                    } else if s.p.ductile > 0.3 {
                        soft = 0.95;
                    } else {
                        return Err(Why::FireNotHotEnough);
                    }
                }
                if soft < 0.1 {
                    return Err(Why::ShattersOrTears);
                }
                let work = match t.form {
                    Form::Flake => 1.5,
                    Form::Rod => 1.5,
                    Form::Lump | Form::Block => 0.8,
                    Form::Sheet => 5.0,
                    Form::Disc => 3.0,
                    Form::Vessel => 9.0,
                    Form::Tube => 8.0,
                    Form::Cord => 12.0,
                    _ => return Err(Why::ShattersOrTears),
                };
                if !self.t.is_bulk(t.on) && self.t.get(t.on).can.kg < kg * 0.99 {
                    return Err(Why::NothingHappens);
                }
                let used = if self.t.is_bulk(t.on) { kg * 1.08 } else { 1.0 };
                let sharp = if t.form == Form::Flake { 6 } else if t.form == Form::Rod { 5 } else { 0 };
                let made = self.piece(id, t.form, t.size, sharp, 1, 1);
                let hard = (s.p.hard / 700.0).max(0.5) * if hot { 0.35 } else { 1.0 };
                one(&mut o, made, used, 0.1 + work * 0.5 * kg * hard / v(Task::Pound).max(0.05));
                if hot {
                    o.uses.push((t.fuel, 2.0 + 4.0 * kg));
                    if t.also != NONE {
                        o.wears.push((t.also, o.hours));
                    }
                }
            }
            Act::Pour => {
                let id = stuff.ok_or(Why::NothingHappens)?;
                let s = self.m.get(id).clone();
                if s.p.melts <= 0.0 && s.p.softens <= 0.0 {
                    return Err(Why::NothingHappens);
                }
                let (form, size) = match t.also {
                    NONE => return Err(Why::NoPrintToPourIn),
                    p => match self.t.get(p).shape {
                        Shape::Hollow { of, size, .. } => (of, size),
                        _ => return Err(Why::NoPrintToPourIn),
                    },
                };
                let print = self.t.get(t.also).can;
                if print.heat_ok + 250.0 < s.p.melts.max(s.p.softens) || self.m.get(self.t.stuff_of(t.also).unwrap()).p.wetsoft > 0.5 && s.p.melts > 700.0 {
                    return Err(Why::VesselBreaksInFire); // damp earth bursts, soft stuff burns
                }
                let (heat, _) = self.fire(t.with, t.fuel, t.air);
                if heat < s.p.melts.max(s.p.softens) + 40.0 {
                    return Err(Why::FireNotHotEnough);
                }
                let kg = size_kg(size);
                let made = self.piece(id, form, size, if form == Form::Flake { 4 } else { 0 }, 0, 1);
                // Loose metal is counted in kg, things of metal one by one.
                let used = if self.t.is_bulk(t.on) { kg * 1.05 } else { kg * 1.05 / self.t.get(t.on).can.kg };
                one(&mut o, made, used, 0.3 + 0.05 * kg);
                o.wears.push((t.also, 1.5));
                o.uses.push((t.fuel, self.fuel_for(t.with, t.fuel, kg, heat)));
                o.heat = heat;
                o.batch = 6.0;
            }
            Act::Twist => {
                let id = stuff.ok_or(Why::NothingHappens)?;
                let s = self.m.get(id).clone();
                if s.p.fibre < 0.3 || !self.t.is_bulk(t.on) {
                    return Err(Why::NoStrands);
                }
                if t.size > 6 {
                    return Err(Why::PieceTooBig);
                }
                let made = self.piece(id, Form::Cord, t.size, 0, 0, 0);
                // Thick cords are twisted from many thin threads, but thicker threads go faster by weight.
                let c = self.t.get(made).can;
                let hours = c.long / v(Task::Spin) * (0.85 + c.wide / 0.002).powf(0.7);
                one(&mut o, made, kg * 1.15, 0.02 + hours);
            }
            Act::Cross => {
                let id = stuff.ok_or(Why::NoStrands)?;
                let s = self.m.get(id).clone();
                let (bulk, thread) = match on_shape {
                    Shape::Piece { form: Form::Bulk, .. } => (true, false),
                    Shape::Piece { form: Form::Cord, size, .. } => (false, size == 0),
                    _ => return Err(Why::NoStrands),
                };
                if t.size > 6 {
                    return Err(Why::PieceTooBig);
                }
                // Reeds, grass and thin branches can be crossed as they are. Threads make cloth, cords make nets.
                let raw_ok = bulk && s.kind == Kind::Living && s.p.fibre >= 0.15 && s.p.fibre < 0.75 && s.p.hard < 25.0 && s.p.stiff > 0.5;
                let ok = match t.form {
                    Form::Cloth => raw_ok || thread,
                    Form::Vessel => raw_ok || !bulk && !thread,
                    Form::Net => !bulk && !thread,
                    _ => false,
                };
                if !ok {
                    return Err(Why::NoStrands);
                }
                let made = self.piece(id, t.form, t.size, 0, 0, 0);
                let c = self.t.get(made).can;
                let used = if bulk { kg * 1.15 } else { kg * 1.05 / self.t.get(t.on).can.kg };
                let hours = match t.form {
                    Form::Cloth if thread => c.flat / v(Task::Weave),
                    Form::Cloth => c.flat * 0.25 / v(Task::Weave),
                    // knots: about 20 hours for a net of 10 m2
                    Form::Net => c.net * 2.0,
                    _ => 5.0 * c.room.powf(2.0 / 3.0) * 0.4 / v(Task::Weave).min(0.05),
                };
                one(&mut o, made, used, 0.1 + hours);
            }
            Act::Join => return self.join(t, &tool, &v),
            Act::Lay => {
                if t.size == 0 || t.size > 7 || matches!(on_shape, Shape::Many { .. }) || self.t.is_bulk(t.on) {
                    return Err(Why::NothingHappens);
                }
                let made = self.t.add(&self.m, Shape::Many { of: t.on, n: t.size });
                let k = (1u32 << t.size) as f32;
                let c = self.t.get(t.on).can;
                one(&mut o, made, k, k * (0.03 + 0.01 * c.kg));
            }
            Act::Enclose => {
                if t.size > 12 {
                    return Err(Why::PieceTooBig);
                }
                let c = self.t.get(t.on).can;
                let wall = self.t.stands(&self.m, t.on);
                if !wall && t.also == NONE {
                    return Err(Why::DoesNotStand);
                }
                let sheet = c.flat > 0.02 || matches!(on_shape, Shape::Piece { form: Form::Block, .. });
                let loose = stuff.map_or(false, |s| {
                    let s = self.m.get(s);
                    s.p.wetsoft > 0.4 || s.kind == Kind::Living && (s.p.fibre > 0.15 || s.p.bendy > 0.2)
                }) && self.t.is_bulk(t.on);
                if !sheet && !loose {
                    return Err(Why::DoesNotStand);
                }
                if t.also != NONE {
                    let f = self.t.get(t.also).can;
                    let need = 0.6 * room_m3(t.size).cbrt();
                    if f.flat > 0.0 || f.bind > 0.0 || f.bendy > 0.5 || f.long < need || f.long < 5.0 * f.wide {
                        return Err(Why::DoesNotStand);
                    }
                }
                let (n, f) = self.t.shell_needs(&self.m, t.on, t.also, t.size);
                let made = self.t.add(&self.m, Shape::Shell { skin: t.on, frame: t.also, size: t.size });
                let weight = self.t.get(made).can.kg;
                // Lifting and setting: heavy walls about 60 kg an hour, light stuff by the piece.
                let hours = 0.2 + weight / 90.0 + n.min(2000.0) * if self.t.is_bulk(t.on) { 0.004 } else { 0.03 } + f * 0.1;
                one(&mut o, made, n, hours);
                if t.also != NONE {
                    o.uses.push((t.also, f));
                }
            }
            Act::Heat => return self.heat(t),
            Act::Mix => {
                let (a, b) = (stuff.ok_or(Why::NothingHappens)?, t.also);
                if b == NONE || !self.t.is_bulk(t.on) || !self.t.is_bulk(b) {
                    return Err(Why::NothingHappens);
                }
                let b_stuff = self.t.stuff_of(b).unwrap();
                // `size` says how much of the second goes in: 1 part to 2, 4, 8 or 16.
                let part = 0.5f32.powi(1 + (t.size.min(3)) as i32);
                let Some(id) = self.m.stir_together(&[(a, 1.0 - part), (b_stuff, part)]) else { return Err(Why::NothingHappens) };
                let made = self.t.bulk(&self.m, id);
                o.made.push((made, 1.0));
                o.uses.push((t.on, 1.0 - part));
                o.uses.push((b, part));
                o.hours = 0.01;
            }
            Act::Soak => {
                let id = stuff.ok_or(Why::NothingHappens)?;
                let s = self.m.get(id).clone();
                if s.p.sets > 0.3 && self.t.is_bulk(t.on) {
                    return Err(Why::NothingHappens); // wet lime is used at once: see Press
                }
                let bark = t.also != NONE && self.t.stuff_of(t.also).map_or(false, |x| self.m.get(x).name == "bark");
                if s.name == "hide" && bark {
                    let leather = self.m.id("leather");
                    let made = match on_shape {
                        Shape::Piece { form: Form::Bulk, .. } => self.t.bulk(&self.m, leather),
                        Shape::Piece { form, size, .. } => self.piece(leather, form, size, 0, 0, 0),
                        _ => return Err(Why::NothingHappens),
                    };
                    let kg = self.t.get(t.on).can.kg;
                    o.made.push((made, 1.0));
                    o.uses.push((t.on, 1.0));
                    o.uses.push((t.also, 2.0 * kg));
                    o.hours = 0.5 * kg;
                    return Ok(o);
                }
                return Err(Why::NothingHappens);
            }
            Act::Dip => {
                let Shape::Piece { stuff, form, size, sharp, fine, .. } = on_shape else { return Err(Why::NothingHappens) };
                let s = self.m.get(stuff).clone();
                if s.kind != Kind::Metal || form == Form::Bulk || t.fuel == NONE {
                    return Err(Why::NothingHappens);
                }
                let (heat, _) = self.fire(t.with, t.fuel, t.air);
                if heat < 1050.0 {
                    return Err(Why::FireNotHotEnough);
                }
                let made = self.piece(stuff, form, size, sharp, 2, fine.min(6));
                one(&mut o, made, 1.0, 0.3);
                o.uses.push((t.fuel, 1.0 + 2.0 * size_kg(size)));
            }
        }
        Ok(o)
    }

    /// Giving an edge or a point to a piece that has none, or a better one.
    fn sharpen(&mut self, t: &Try, id: StuffId, v: &dyn Fn(Task) -> f32, tool: &Can) -> Result<Outcome, Why> {
        let Shape::Piece { form, size, sharp, worked, fine, .. } = self.t.get(t.on).shape else { return Err(Why::NothingHappens) };
        if matches!(form, Form::Bulk | Form::Cord | Form::Cloth | Form::Net) {
            return Err(Why::NothingHappens);
        }
        let edged = matches!(form, Form::Rod | Form::Flake | Form::Disc | Form::Sheet);
        let s = self.m.get(id).clone();
        if s.p.bendy > 0.5 || s.p.loose > 0.5 {
            return Err(Why::NothingHappens);
        }
        let metal = s.kind == Kind::Metal;
        let best = if metal { 9 } else if s.p.hard > 3000.0 { 7 } else if s.p.hard > 150.0 { 6 } else { 5 };
        // A guided tool trues the whole piece, a hand-held one only gives it an edge.
        let guided = tool.turn > 0.0 && tool.turn_kg > 0.3;
        let finer = if guided { self.exact(tool, id).max(fine) } else { fine };
        let wants_edge = edged && sharp < best && t.form != Form::Block;
        if !wants_edge && finer == fine {
            return Err(Why::NothingHappens);
        }
        let best = if wants_edge { best } else { sharp };
        let kg = size_kg(size);
        let hours = if t.act == Act::Cut {
            if tool.edge <= 0.0 {
                return Err(Why::NoEdge);
            }
            // Metal can only be cut by a much harder blade held by a machine.
            let bites = if metal { guided && tool.edge_hard > 1.5 * s.p.hard } else { tool.edge_hard > 1.05 * s.p.hard && s.p.hard <= 1500.0 };
            if !bites {
                return Err(Why::ToolTooSoft);
            }
            0.02 + 0.02 * kg.min(3.0).sqrt() / v(Task::Carve).max(0.03)
        } else {
            if tool.rough <= 0.05 || tool.edge_hard < 0.7 * s.p.hard {
                return Err(Why::ToolTooSoft);
            }
            0.1 + 0.25 * kg.min(3.0).sqrt() * (s.p.hard / 6500.0).max(0.2) / tool.rough
        };
        let made = self.piece(id, form, size, best, worked, finer);
        Ok(Outcome { made: vec![(made, 1.0)], uses: vec![(t.on, 1.0)], wears: if t.with == NONE { vec![] } else { vec![(t.with, hours)] }, hours, batch: 1.0, heat: 0.0 })
    }

    fn join(&mut self, t: &Try, tool: &Can, v: &dyn Fn(Task) -> f32) -> Result<Outcome, Why> {
        let (a, b) = (t.on, t.also);
        if b == NONE || self.t.is_bulk(a) || self.t.is_bulk(b) {
            return Err(Why::NothingHappens);
        }
        let (ca, cb) = (self.t.get(a).can, self.t.get(b).can);
        let raw = |n: &Nature, x: DesignId| n.t.stuff_of(x).map_or(false, |s| n.m.get(s).p.wetsoft > 0.5);
        if raw(self, a) || raw(self, b) {
            return Err(Why::DoesNotStand);
        }
        if ca.kg > 20000.0 || cb.kg > 20000.0 {
            return Err(Why::PieceTooBig);
        }
        // A tiny part cannot carry a huge one, nor be fixed to it to any use.
        if ca.kg.max(cb.kg) > 300.0 * ca.kg.min(cb.kg) {
            return Err(Why::DoesNotStand);
        }
        let mut o = Outcome { batch: 1.0, uses: vec![(a, 1.0), (b, 1.0)], ..Default::default() };
        // How long it takes grows slowly with the weight of the parts.
        let heavy = 1.0 + (ca.kg.min(cb.kg)).powf(0.6) * 0.4;
        let hole = |n: &Nature, x: DesignId, c: &Can| -> Result<f32, Why> {
            // A hole through x: cut, pecked or burnt.
            let hard = n.t.stuff_of(x).map_or(c.edge_hard.max(45.0), |s| n.m.get(s).p.hard);
            if c.bendy > 0.5 {
                return Ok(0.1);
            }
            if tool.edge.max(tool.point) > 0.0 && tool.edge_hard > 1.05 * hard && hard < 1500.0 {
                return Ok(0.1 + 0.02 * c.kg.min(20.0) / v(Task::Carve).max(0.05));
            }
            let mut hours = f32::MAX;
            if v(Task::Peck) > 0.02 && tool.edge_hard > 0.6 * hard {
                hours = 0.2 + 0.05 * c.kg.min(30.0).powf(0.7) / (v(Task::Peck) * (6500.0 / hard.max(300.0)).min(6.0));
            }
            if tool.edge.max(tool.point) > 0.0 && tool.edge_hard > 0.9 * hard && c.edge_tough > 5.0 {
                hours = hours.min(0.3 + 0.15 * c.kg.min(30.0).powf(0.7)); // punched through hot metal
            }
            // A stick turned in wet sand goes through anything in time.
            Ok(hours.min(1.0 + 12.0 * c.kg.min(30.0).sqrt() * hard / 7000.0))
        };
        match t.joint {
            Joint::Tied => {
                // The tool slot holds the cord.
                let need = 60.0 * heavy;
                if ca.bind > need && ca.bendy < 1.5 || cb.bind > need {
                    o.hours = 0.1 * heavy; // one of the two is itself a cord
                } else {
                    if t.with == NONE || self.t.get(t.with).can.bind < need {
                        return Err(Why::NothingToTieWith);
                    }
                    let length = 0.5 + 6.0 * ca.wide.min(cb.wide).max(0.03) * heavy;
                    let c = self.t.get(t.with).can;
                    o.uses.push((t.with, (length / c.long.max(0.1)).max(0.02)));
                    o.hours = 0.15 * heavy;
                }
            }
            Joint::Glued => {
                let sticky = t.with != NONE && self.t.stuff_of(t.with).map_or(false, |s| self.m.get(s).p.sticky > 0.4);
                if !sticky {
                    return Err(Why::NothingToGlueWith);
                }
                o.uses.push((t.with, 0.02 + 0.03 * ca.kg.min(cb.kg)));
                o.hours = 0.25 * heavy;
            }
            Joint::Sewn => {
                if ca.bendy < 0.5 || cb.bendy < 0.5 {
                    return Err(Why::CannotMakeAHole);
                }
                if tool.point <= 0.0 && tool.edge <= 0.0 {
                    return Err(Why::CannotMakeAHole);
                }
                o.hours = 0.5 + 0.8 * (ca.flat.min(cb.flat)).sqrt();
                o.wears.push((t.with, o.hours));
            }
            Joint::Socket | Joint::Pivot => {
                // The thinner one goes into a hole in the thicker one.
                let (x, c) = if ca.wide >= cb.wide { (a, ca) } else { (b, cb) };
                let h = hole(self, x, &c)?;
                o.hours = h + 0.2 * heavy * if t.joint == Joint::Pivot { 1.5 } else { 1.0 };
                if t.with != NONE {
                    o.wears.push((t.with, h));
                }
            }
        }
        let made = self.t.add(&self.m, Shape::Joined { a, b, joint: t.joint });
        o.made.push((made, 1.0));
        Ok(o)
    }

    /// Heat (K) and how closed the fire is, for this furnace, fuel and air.
    pub fn fire(&self, furnace: DesignId, fuel: DesignId, air: u8) -> (f32, f32) {
        if fuel == NONE { return (300.0, 0.0); }
        let Some(f) = self.t.stuff_of(fuel) else { return (300.0, 0.0) };
        let p = &self.m.get(f).p;
        if p.burn < 5.0 {
            return (300.0, 0.0);
        }
        let char = p.burn > 28.0 && p.burn < 34.0;
        if air == 0 {
            return (850.0, 1.0);
        }
        if furnace == NONE {
            return (Matter::fire_heat(p, 0.1, 0.0), if char { 0.5 } else { 0.3 });
        }
        let c = self.t.get(furnace).can;
        let area = 0.5 * c.room.max(0.005).powf(2.0 / 3.0);
        let flow = 0.1 + 0.02 * c.closed + c.puff / area;
        // Whoever tends it blows no harder than the walls can stand.
        let heat = Matter::fire_heat(p, flow.min(0.6), 0.85 * c.closed).min(c.heat_ok.max(700.0) + 100.0);
        (heat, if char { 0.55 + 0.4 * c.closed } else { 0.3 + 0.3 * c.closed })
    }

    /// kg of fuel to bring `kg` of matter to this heat.
    fn fuel_for(&self, furnace: DesignId, fuel: DesignId, kg: f32, heat: f32) -> f32 {
        let burn = self.t.stuff_of(fuel).map_or(16.0, |f| self.m.get(f).p.burn).max(5.0);
        let (closed, room) = if furnace == NONE { (0.0, 0.3) } else { let c = &self.t.get(furnace).can; (c.closed, c.room.max(0.005)) };
        // Heat is lost through the walls, and a big oven has less wall for what it holds.
        let loss = 0.5 + 0.5 * (0.3 / room).cbrt();
        (0.3 + 4.0 * kg) * ((heat - 300.0) / 1000.0).max(0.1) * (1.5 - closed) * loss * 18.0 / burn
    }

    fn heat(&mut self, t: &Try) -> Result<Outcome, Why> {
        let mut o = Outcome::default();
        if t.fuel == NONE {
            return Err(Why::FireNotHotEnough);
        }
        if t.with != NONE {
            let c = self.t.get(t.with).can;
            if c.closed < 0.5 || c.room < 0.005 {
                return Err(Why::NothingHappens);
            }
            if c.heat_ok < 700.0 {
                return Err(Why::VesselBreaksInFire);
            }
        }
        let (heat, closed) = self.fire(t.with, t.fuel, t.air);
        if heat < 500.0 {
            return Err(Why::FireNotHotEnough);
        }
        let on = self.t.get(t.on).shape;
        let stuff = self.t.stuff_of(t.on).ok_or(Why::ItBurns)?;
        let kg = self.t.get(t.on).can.kg;
        o.heat = heat;
        // What one fire can take.
        let room = if t.with == NONE { 0.3 } else { self.t.get(t.with).can.room };
        let load = (room * 400.0).max(1.0);
        if kg > load {
            return Err(Why::PieceTooBig);
        }
        o.batch = (load / kg.max(1.0)).max(1.0);
        match on {
            Shape::Piece { form: Form::Bulk, .. } => {
                let mut put = vec![(stuff, 1.0f32)];
                o.uses.push((t.on, 1.0));
                if t.also != NONE {
                    let b = self.t.stuff_of(t.also).ok_or(Why::NothingHappens)?;
                    // `size`: how much of the second: as much, half, a quarter, an eighth.
                    let part = 0.5f32.powi(t.size.min(4) as i32);
                    put.push((b, part));
                    o.uses.push((t.also, part));
                }
                // Charcoal burning around the stones touches them.
                let coal = self.m.id("charcoal");
                let fuel_stuff = self.t.stuff_of(t.fuel).unwrap();
                let bed = if fuel_stuff == coal { 1.0 } else if t.air > 0 { 0.25 } else { 0.0 };
                if bed > 0.0 && self.m.get(stuff).kind != Kind::Living {
                    put.push((coal, bed));
                }
                let out = self.m.burn_together(&put, heat, closed, 0.8);
                for (id, kg, _) in out {
                    let kg = if id == coal { (kg - bed).max(0.0) } else { kg };
                    if kg > 0.004 {
                        let d = self.t.bulk(&self.m, id);
                        o.made.push((d, kg));
                    }
                }
                o.uses.push((t.fuel, self.fuel_for(t.with, t.fuel, put.iter().map(|p| p.1).sum(), heat)));
                o.hours = 0.05 + 0.6 / o.batch;
                if o.made.is_empty() {
                    return Err(Why::ItBurns);
                }
                if o.made.len() == 1 && o.made[0].0 == t.on {
                    return Err(Why::NothingHappens);
                }
            }
            Shape::Piece { form, size, sharp, fine, .. } => {
                let out = self.m.burn_together(&[(stuff, 1.0)], heat, if closed > 0.7 { 0.5 } else { closed }, 1.0);
                let got = out.iter().find(|x| x.1 > 0.5).ok_or(Why::ItBurns)?;
                if self.m.get(got.0).kind == Kind::Earth || !got.2 {
                    return Err(if self.m.get(stuff).kind == Kind::Living { Why::ItBurns } else { Why::NothingHappens });
                }
                if got.0 == stuff {
                    return Err(Why::NothingHappens);
                }
                let made = self.piece(got.0, form, size, sharp, 0, fine.min(1));
                self.fired(t, &mut o, made, kg, heat);
            }
            Shape::Hollow { of, size, .. } => {
                let out = self.m.burn_together(&[(stuff, 1.0)], heat, closed.min(0.5), 1.0);
                let got = out.iter().find(|x| x.1 > 0.5 && x.2).ok_or(Why::NothingHappens)?;
                if got.0 == stuff {
                    return Err(Why::NothingHappens);
                }
                let made = self.t.add(&self.m, Shape::Hollow { stuff: got.0, of, size });
                self.fired(t, &mut o, made, kg, heat);
            }
            _ => return Err(Why::NothingHappens),
        }
        if t.with != NONE {
            o.wears.push((t.with, 0.02));
        }
        Ok(o)
    }

    fn fired(&mut self, t: &Try, o: &mut Outcome, made: DesignId, kg: f32, heat: f32) {
        // Some always crack, more in an open fire.
        let good = if t.with == NONE { 0.75 } else { 0.9 };
        o.made.push((made, good));
        o.uses.push((t.on, 1.0));
        o.uses.push((t.fuel, self.fuel_for(t.with, t.fuel, kg, heat)));
        o.hours = 0.05 + 1.5 / o.batch;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(n: &mut Nature, stuff: &str, form: Form, size: u8, sharp: u8) -> DesignId { let id = n.m.id(stuff); n.piece(id, form, size, sharp, 0, 0) }

    /// A string holds nothing up.
    #[test]
    fn no_house_stands_on_a_string() {
        let mut n = Nature::new();
        let grass = { let id = n.m.id("grass"); n.t.bulk(&n.m, id) };
        let cord = piece(&mut n, "bast fibre", Form::Cord, 5, 0);
        let rod = piece(&mut n, "hard wood", Form::Rod, 7, 0);
        let house = |also| Try { also, size: 8, ..Try::new(Act::Enclose, grass) };
        assert_eq!(n.attempt_once(&house(cord)).err(), Some(Why::DoesNotStand));
        assert!(n.attempt_once(&house(rod)).is_ok());
    }
    /// A bark bowl burns, whatever it is fixed to. A clay room beside it does not help.
    #[test]
    fn a_bowl_of_bark_does_not_stand_in_the_fire() {
        let mut n = Nature::new();
        let clay = { let id = n.m.id("clay"); n.t.bulk(&n.m, id) };
        let bark = piece(&mut n, "bark", Form::Vessel, 6, 0);
        let room = n.t.add(&n.m, Shape::Shell { skin: clay, frame: NONE, size: 3 });
        let both = n.t.add(&n.m, Shape::Joined { a: bark, b: room, joint: Joint::Socket });
        assert!(n.t.get(bark).can.wet > 1.0 && n.t.get(both).can.pot == 0.0);
        let stone = piece(&mut n, "limestone", Form::Vessel, 8, 0);
        assert!(n.t.get(stone).can.pot > 0.5);
    }
    /// A blade on a stick is no frame to weave on, a second stick makes it no better, and a mat of twigs is no spade.
    #[test]
    fn handles_frames_and_mats_are_different_things() {
        let mut n = Nature::new();
        let (blade, rod, twigs) = (piece(&mut n, "bone", Form::Flake, 3, 8), piece(&mut n, "hard wood", Form::Rod, 5, 0), piece(&mut n, "green branch", Form::Cloth, 7, 0));
        let put = |n: &mut Nature, a, b| n.t.add(&n.m, Shape::Joined { a, b, joint: Joint::Socket });
        let (axe, frame) = (put(&mut n, rod, blade), put(&mut n, rod, rod));
        let twice = put(&mut n, rod, axe);
        let does = |n: &Nature, d: DesignId, t: Task| n.t.get(d).speed[t as usize];
        assert!(does(&n, frame, Task::Weave) > 0.02);
        assert!(does(&n, axe, Task::Weave) <= HANDS[Task::Weave as usize] && does(&n, twice, Task::Weave) <= HANDS[Task::Weave as usize]);
        assert!(does(&n, axe, Task::Chop) > does(&n, blade, Task::Chop) && does(&n, twice, Task::Chop) <= does(&n, axe, Task::Chop));
        assert!(does(&n, twigs, Task::Dig) <= HANDS[Task::Dig as usize]);
    }
    use crate::things::Form::*;

    fn go(n: &mut Nature, t: Try) -> (DesignId, f32) {
        let r = n.attempt(&t);
        match r {
            Ok(o) => {
                let made: Vec<String> = o.made.iter().map(|x| format!("{} x{:.2}", n.name(x.0), x.1)).collect();
                let uses: Vec<String> = o.uses.iter().map(|x| format!("{:.2} {}", x.1, n.name(x.0))).collect();
                println!("{:?}: {} <- {} | {:.2} h{}", t.act, made.join(", "), uses.join(" + "), o.hours, if o.heat > 0.0 { format!(" at {:.0} C", o.heat - 273.0) } else { String::new() });
                o.made[0]
            }
            Err(w) => panic!("{:?} on {} refused: {w:?}", t.act, n.name(t.on)),
        }
    }

    /// The long way from a stone to an iron axe, every step done with what came before.
    #[test]
    fn hands_can_climb_to_iron() {
        let mut n = Nature::new();
        let b = |n: &mut Nature, s: &str| n.bulk(s);
        let (flint, granite, wood, bast, clay, hide, ore, iron_ore) = (b(&mut n, "flint"), b(&mut n, "granite"), b(&mut n, "hard wood"), b(&mut n, "bast fibre"), b(&mut n, "clay"), b(&mut n, "hide"), b(&mut n, "green stone"), b(&mut n, "red iron stone"));
        let pebble = n.t.add(&n.m, Shape::Piece { stuff: n.m.id("granite"), form: Lump, size: 4, sharp: 0, worked: 0, fine: 0 });
        let (flake, _) = go(&mut n, Try { with: pebble, form: Flake, size: 2, ..Try::new(Act::Strike, flint) });
        let (handle, _) = go(&mut n, Try { with: flake, form: Rod, size: 3, ..Try::new(Act::Cut, wood) });
        let (cord, _) = go(&mut n, Try { size: 2, ..Try::new(Act::Twist, bast) });
        let basalt = b(&mut n, "basalt");
        let (head, _) = go(&mut n, Try { with: pebble, form: Flake, size: 4, ..Try::new(Act::Rub, basalt) });
        let (axe, _) = go(&mut n, Try { also: handle, with: cord, joint: Joint::Tied, ..Try::new(Act::Join, head) });
        let (_plank, _) = go(&mut n, Try { with: axe, form: Sheet, size: 5, ..Try::new(Act::Cut, wood) });
        let (pot, _) = go(&mut n, Try { form: Vessel, size: 4, ..Try::new(Act::Press, clay) });
        let (_pot, _) = go(&mut n, Try { fuel: wood, ..Try::new(Act::Heat, pot) });
        let (kiln, _) = go(&mut n, Try { size: 3, ..Try::new(Act::Enclose, clay) });
        let (_pot2, _) = go(&mut n, Try { fuel: wood, with: kiln, ..Try::new(Act::Heat, pot) });
        let (coal, _) = go(&mut n, Try { fuel: wood, air: 0, ..Try::new(Act::Heat, wood) });
        let (copper, _) = go(&mut n, Try { fuel: coal, with: kiln, ..Try::new(Act::Heat, ore) });
        assert!(n.name(copper).starts_with("copper"));
        let (print, _) = go(&mut n, Try { also: head, ..Try::new(Act::Press, clay) });
        let (mould, _) = go(&mut n, Try { fuel: wood, ..Try::new(Act::Heat, print) });
        let (cast, _) = go(&mut n, Try { also: mould, fuel: coal, with: kiln, ..Try::new(Act::Pour, copper) });
        // A thing of metal gives no more to pour than it weighs.
        let small = { let id = n.t.stuff_of(copper).unwrap(); n.piece(id, Lump, 1, 0, 0, 0) };
        let again = n.attempt_once(&Try { also: mould, fuel: coal, with: kiln, ..Try::new(Act::Pour, small) }).unwrap();
        assert!(again.uses[0].1 * n.t.get(small).can.kg >= n.t.get(again.made[0].0).can.kg);
        let sand = b(&mut n, "sandstone");
        let rubber = n.t.add(&n.m, Shape::Piece { stuff: n.t.stuff_of(sand).unwrap(), form: Block, size: 4, sharp: 0, worked: 0, fine: 0 });
        let (blade, _) = go(&mut n, Try { with: rubber, ..Try::new(Act::Rub, cast) });
        let (_copper_axe, _) = go(&mut n, Try { also: handle, with: flake, joint: Joint::Socket, ..Try::new(Act::Join, blade) });
        let (sheet, _) = go(&mut n, Try { with: flake, form: Sheet, size: 4, ..Try::new(Act::Cut, hide) });
        let bone = b(&mut n, "bone");
        let (tube, _) = go(&mut n, Try { with: flake, form: Tube, size: 2, ..Try::new(Act::Cut, bone) });
        let (bellows, _) = go(&mut n, Try { also: tube, with: cord, joint: Joint::Tied, ..Try::new(Act::Join, sheet) });
        let (small, _) = go(&mut n, Try { size: 1, ..Try::new(Act::Enclose, clay) });
        let no = n.attempt(&Try { fuel: coal, with: kiln, ..Try::new(Act::Heat, iron_ore) }).unwrap();
        println!("iron stone in the plain kiln at {:.0} C gives {}", no.heat - 273.0, no.made.iter().map(|x| n.name(x.0)).collect::<Vec<_>>().join(", "));
        let furnace = n.t.add(&n.m, Shape::Joined { a: small, b: bellows, joint: Joint::Socket });
        let (iron, kg) = go(&mut n, Try { fuel: coal, with: furnace, ..Try::new(Act::Heat, iron_ore) });
        assert!(n.name(iron).contains("iron") && kg > 0.2, "{}", n.name(iron));
        let anvil_hammer = n.t.add(&n.m, Shape::Joined { a: pebble, b: handle, joint: Joint::Tied });
        let (hot, _) = go(&mut n, Try { with: anvil_hammer, also: bellows, fuel: coal, form: Flake, size: 3, ..Try::new(Act::Hammer, iron) });
        println!("{} chops {:.0} kg an hour, the stone axe {:.0}", n.name(hot), 0.0, n.t.get(axe).speed[Task::Chop as usize]);
        let _ = granite;
    }

    /// More tin comes out of a blown furnace than out of an open fire: it is no stone that somebody happened to hold.
    #[test]
    fn what_gives_more_played_a_part() {
        let mut n = Nature::new();
        let (ore, coal, clay) = (n.bulk("heavy black tin stone"), n.bulk("charcoal"), n.bulk("clay"));
        let small = n.t.add(&n.m, Shape::Shell { skin: clay, frame: NONE, size: 1 });
        let (sheet, tube) = (piece(&mut n, "hide", Sheet, 4, 0), piece(&mut n, "bone", Tube, 2, 0));
        let bellows = n.t.add(&n.m, Shape::Joined { a: sheet, b: tube, joint: Joint::Tied });
        let furnace = n.t.add(&n.m, Shape::Joined { a: small, b: bellows, joint: Joint::Socket });
        let t = Try { fuel: coal, with: furnace, ..Try::new(Act::Heat, ore) };
        let open = Try { with: NONE, ..t };
        let (a, b) = (n.attempt(&t).unwrap(), n.attempt(&open).unwrap());
        assert!(a.made[0].0 == b.made[0].0 && a.made[0].1 > 1.2 * b.made[0].1);
        assert_eq!(n.plain(&t).with, furnace);
        // A stone in the hand while weaving still plays none.
        let (reed, pebble) = (n.bulk("reed"), piece(&mut n, "granite", Lump, 4, 0));
        assert_eq!(n.plain(&Try { with: pebble, form: Cloth, size: 4, ..Try::new(Act::Cross, reed) }).with, NONE);
    }

    #[test]
    fn nature_says_no_only_for_a_reason() {
        let mut n = Nature::new();
        let (wood, clay, sand) = (n.bulk("hard wood"), n.bulk("clay"), n.bulk("sandstone"));
        assert_eq!(n.attempt(&Try { form: Sheet, size: 4, ..Try::new(Act::Cut, wood) }).unwrap_err(), Why::NoEdge);
        assert_eq!(n.attempt(&Try { form: Cloth, size: 2, ..Try::new(Act::Cross, sand) }).unwrap_err(), Why::NoStrands);
        assert_eq!(n.attempt(&Try { size: 2, ..Try::new(Act::Twist, clay) }).unwrap_err(), Why::NoStrands);
        assert_eq!(n.refused.values().sum::<u64>(), 3);
    }
}
