//! What people say to each other about what will be done: "when this happens, you or I or all of us will do that".
//! Any part of a sentence can be put together with any other. Which sentences are said, agreed to, kept, broken,
//! changed, copied or dropped is up to people. A group is whoever has agreed to the same sentences.
//! A group can agree to something as one, so groups can be made of groups.

use crate::log::Event;
use crate::luck::Luck;
use crate::people::*;
use crate::plan::BOUGHT;
use crate::things::*;
use crate::world::World;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum When {
    Always,
    /// every so many months
    Each(u8),
    /// something was taken from one of us, or one of us was attacked
    Harmed,
    /// one of us did not do what we said
    Broken,
    /// one of us has too little to eat
    Lacking,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Who {
    Each,
    /// the one who was named first
    First,
    /// all but the first
    Rest,
    Doer,
    /// the one it was done to, or who lacks something
    Sufferer,
    /// the heap that is nobody's and everybody's
    Heap,
    /// people who never agreed to this
    Stranger,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Do {
    /// not take what they have
    Leave,
    Give,
    /// take from the doer and hand on
    Take,
    Hit,
    DriveOut,
    /// have nothing more to do with them
    Shun,
    /// stand by them when it comes to blows
    Come,
    /// keep an eye on things for them
    Watch,
    Work,
    Teach,
    /// say who will be first from now on
    Name,
    /// what the first one says goes
    Obey,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum Much {
    /// one part in so many of what they have in store
    Part(u8),
    /// so many half times what was done
    Same(u8),
    /// so many times ten hours, or as much as others work ten hours for
    Tens(u8),
    /// what is missing
    Lack,
    Strongest,
    Trusted,
    /// one after the other
    Turns,
    Richest,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub struct Rule {
    pub when: When,
    pub who: Who,
    pub act: Do,
    pub much: Much,
    pub whom: Who,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    /// a group, or else a hearth
    pub group: bool,
    pub slot: u32,
    pub id: u32,
    pub since: i32,
    /// hours it got minus hours it gave, a year, slowly averaged
    pub tally: f32,
    /// hours a year lost to others when they joined
    pub hurt: f32,
}
/// A thing that a group keeps for all its people.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Shared {
    pub d: DesignId,
    pub n: f32,
    /// hours of use last month, and so far in this one
    pub used: f32,
    pub now: f32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Pact {
    pub id: u32,
    pub alive: bool,
    pub born: i32,
    /// groups this one took its sentences from
    pub from: [u32; 2],
    pub who: Vec<Member>,
    pub first: Option<u32>,
    /// the last to be first, for taking turns
    pub turn: u32,
    pub rules: Vec<Rule>,
    /// how often each was kept and broken of late
    pub kept: Vec<[f32; 2]>,
    /// agreed to because the other side was stronger
    pub forced: bool,
    pub food: [f32; FOODS],
    pub gear: Vec<Shared>,
    /// hours of work put in and not used yet
    pub hours: f32,
    /// hours of keeping watch in the last month
    pub watch: f32,
    /// all hearths in it, those of member groups too
    pub folk: Vec<u32>,
    pub might: f32,
    /// where most of them live
    pub sq: u16,
    /// the group it is itself a member of
    pub above: Vec<u32>,
    pub most: u32,
    /// how well members do, compared with others near: hours a year
    pub good: f32,
}

pub const MOST_RULES: usize = 12;

impl Rule {
    pub fn say(&self) -> String {
        let when = match self.when {
            When::Always => "always".to_string(),
            When::Each(1) => "every month".to_string(),
            When::Each(12) => "every year".to_string(),
            When::Each(n) => format!("every {n} months"),
            When::Harmed => "when one of us is robbed or attacked".to_string(),
            When::Broken => "when one of us breaks our word".to_string(),
            When::Lacking => "when one of us goes hungry".to_string(),
        };
        let name = |w: Who| match w {
            Who::Each => "each of us",
            Who::First => "the first one",
            Who::Rest => "all but the first one",
            Who::Doer => "the one who did it",
            Who::Sufferer => "the one who suffers",
            Who::Heap => "the common heap",
            Who::Stranger => "strangers",
        };
        let much = match self.much {
            Much::Part(n) => format!("one part in {n} of the store"),
            Much::Same(k) => match k { 1 => "half of what was done".into(), 2 => "as much as was done".into(), 4 => "twice what was done".into(), k => format!("{:.1} times what was done", k as f32 / 2.0) },
            Much::Tens(n) => format!("{} hours", n as u32 * 10),
            Much::Lack => "what is missing".into(),
            Much::Strongest => "the strongest".into(),
            Much::Trusted => "the most trusted".into(),
            Much::Turns => "one after the other".into(),
            Much::Richest => "the one with the most food".into(),
        };
        let (who, whom) = (name(self.who), name(self.whom));
        match self.act {
            Do::Leave => format!("{when}, {who} leaves alone what belongs with {whom}"),
            Do::Give => format!("{when}, {who} gives {much} to {whom}"),
            Do::Take => format!("{when}, {who} takes {much} from the one who did it, for {whom}"),
            Do::Hit => format!("{when}, {who} beats the one who did it"),
            Do::DriveOut => format!("{when}, {who} drives out the one who did it"),
            Do::Shun => format!("{when}, {who} has nothing more to do with the one who did it"),
            Do::Come => format!("{when}, {who} stands by {whom} when it comes to blows"),
            Do::Watch => format!("{when}, {who} keeps watch for {whom}, {much}"),
            Do::Work => format!("{when}, {who} works {much} for {whom}"),
            Do::Teach => format!("{when}, {who} shows {whom} how things are made"),
            Do::Name => format!("{when}, {much} becomes the first one"),
            Do::Obey => format!("{when}, what the first one says goes for {who}"),
        }
    }
    /// Does it make any sense at all? (Only that the words fit together, not that it is wise.)
    pub fn fits(&self) -> bool {
        let about_doer = matches!(self.when, When::Harmed | When::Broken);
        let size = matches!(self.much, Much::Part(_) | Much::Same(_) | Much::Tens(_) | Much::Lack);
        if matches!(self.who, Who::Heap) && self.act != Do::Give || matches!(self.who, Who::Stranger) {
            return false;
        }
        if (self.who == Who::Doer || self.whom == Who::Doer) && !about_doer || (self.who == Who::Sufferer || self.whom == Who::Sufferer) && !(about_doer || self.when == When::Lacking) || matches!(self.much, Much::Same(_)) && !about_doer || self.much == Much::Lack && self.when != When::Lacking {
            return false;
        }
        match self.act {
            Do::Leave => self.when == When::Always && matches!(self.whom, Who::Each | Who::First | Who::Rest | Who::Stranger | Who::Heap),
            Do::Come => matches!(self.when, When::Always | When::Harmed) && matches!(self.whom, Who::Each | Who::First | Who::Rest | Who::Sufferer),
            Do::Obey => self.when == When::Always && matches!(self.who, Who::Each | Who::Rest),
            Do::Name => matches!(self.when, When::Each(_)) && !size,
            Do::Give => self.when != When::Always && size && self.who != self.whom && self.whom != Who::Stranger,
            Do::Take => about_doer && size && !matches!(self.whom, Who::Doer | Who::Stranger) && self.who != Who::Doer,
            Do::Hit | Do::DriveOut | Do::Shun => about_doer && matches!(self.who, Who::Each | Who::First | Who::Rest | Who::Sufferer),
            Do::Watch => matches!(self.when, When::Each(1)) && matches!(self.much, Much::Tens(_)) && matches!(self.whom, Who::Each | Who::First | Who::Heap),
            Do::Work => matches!(self.when, When::Each(_)) && matches!(self.much, Much::Tens(_)) && matches!(self.whom, Who::First | Who::Heap | Who::Each),
            Do::Teach => matches!(self.when, When::Each(_)) && matches!(self.whom, Who::Each | Who::First | Who::Rest),
        }
    }
    /// Any sentence at all.
    pub fn any(l: &mut Luck) -> Rule {
        loop {
            let r = Rule { when: some_when(l), who: some_who(l), act: some_do(l), much: some_much(l), whom: some_who(l) }.plain();
            if r.fits() {
                return r;
            }
        }
    }
    /// The same sentence with one word changed.
    pub fn other(&self, l: &mut Luck) -> Rule {
        for _ in 0..30 {
            let mut r = *self;
            match l.below(6) {
                0 => r.when = some_when(l),
                1 => r.who = some_who(l),
                2 => r.whom = some_who(l),
                3 => r.act = some_do(l),
                _ => r.much = match r.much {
                    Much::Part(n) => Much::Part(if l.chance(0.5) { (n as u32 * 3 / 2).min(40) as u8 } else { (n * 2 / 3).max(2) }),
                    Much::Same(n) => Much::Same(if l.chance(0.5) { (n + 1).min(12) } else { n.saturating_sub(1).max(1) }),
                    Much::Tens(n) => Much::Tens(if l.chance(0.5) { (n + 1).min(20) } else { n.saturating_sub(1).max(1) }),
                    _ => some_much(l),
                },
            }
            let r = r.plain();
            if r.fits() && r != *self {
                return r;
            }
        }
        *self
    }
    /// Words that change nothing are left out, so that the same sentence always looks the same.
    fn plain(mut self) -> Rule {
        match self.act {
            Do::Leave | Do::Come | Do::Teach => self.much = Much::Lack.for_nothing(),
            Do::Hit | Do::DriveOut | Do::Shun => {
                self.much = Much::Lack.for_nothing();
                self.whom = Who::Doer;
            }
            Do::Obey => {
                self.much = Much::Lack.for_nothing();
                self.whom = Who::First;
            }
            Do::Work if self.whom == Who::Each => self.whom = Who::Heap,
            Do::Name => {
                self.who = Who::Each;
                self.whom = Who::Each;
            }
            _ => {}
        }
        self
    }
}
impl Much {
    fn for_nothing(self) -> Much {
        Much::Tens(1)
    }
}
fn some_when(l: &mut Luck) -> When {
    match l.below(6) {
        0 => When::Always,
        1 => When::Each(12),
        2 => When::Each(1),
        3 => When::Harmed,
        4 => When::Broken,
        _ => When::Lacking,
    }
}
fn some_who(l: &mut Luck) -> Who {
    [Who::Each, Who::Each, Who::First, Who::Rest, Who::Doer, Who::Sufferer, Who::Heap, Who::Stranger][l.below(8)]
}
fn some_do(l: &mut Luck) -> Do {
    [Do::Leave, Do::Give, Do::Take, Do::Hit, Do::DriveOut, Do::Shun, Do::Come, Do::Watch, Do::Work, Do::Teach, Do::Name, Do::Obey][l.below(12)]
}
fn some_much(l: &mut Luck) -> Much {
    match l.below(8) {
        0 | 1 => Much::Part([2, 3, 5, 10, 20][l.below(5)]),
        2 => Much::Same(1 + l.below(6) as u8),
        3 | 4 => Much::Tens(1 + l.below(8) as u8),
        5 => Much::Lack,
        _ => [Much::Strongest, Much::Trusted, Much::Turns, Much::Richest][l.below(4)],
    }
}

impl Pact {
    pub fn rule(&self, f: impl Fn(&Rule) -> bool) -> bool {
        self.rules.iter().any(f)
    }
    /// How reliably sentence `i` is kept.
    pub fn trust_in(&self, i: usize) -> f32 {
        let [a, b] = self.kept[i];
        (a + 1.0) / (a + b + 1.5)
    }
    pub fn text(&self) -> String {
        self.rules.iter().map(|r| r.say()).collect::<Vec<_>>().join("; ")
    }
    fn holds(&self, slot: u32) -> bool {
        self.folk.contains(&slot)
    }
}

/// Said twice with another number is said once: the later word holds.
pub fn settle(rules: &mut Vec<Rule>) {
    let key = |r: &Rule| (r.when, r.who, r.act, r.whom);
    let mut out: Vec<Rule> = vec![];
    for r in rules.iter() {
        match out.iter_mut().find(|x| key(x) == key(r)) {
            Some(x) => *x = *r,
            None => out.push(*r),
        }
    }
    out.sort_unstable();
    out.truncate(MOST_RULES);
    *rules = out;
}

/// What follows for someone who does not do as was said, in hours.
fn follows(rules: &[Rule], kept: &dyn Fn(usize) -> f32, much: f32, cost: f32, worth: f32) -> f32 {
    let mut v = 0.0;
    for (i, r) in rules.iter().enumerate() {
        if r.when == When::Broken {
            v += kept(i) * much * match r.act {
                Do::Take => match r.much { Much::Same(k) => 0.5 * k as f32 * cost, Much::Part(n) => 200.0 / n as f32, Much::Tens(n) => 10.0 * n as f32, _ => 10.0 },
                Do::Hit => 80.0,
                Do::DriveOut => 50.0 + worth,
                Do::Shun => 20.0 + 0.3 * worth,
                _ => 0.0,
            };
        }
    }
    v
}

/// What someone goes by when they picture a rule: who would be in it and how strong everyone is.
struct Picture {
    n: f32,
    might: f32,
    /// my part of the strength, and whether I would be first
    first: bool,
    has_first: bool,
    /// part of those near who would be in it
    inside: f32,
    /// food of the others, in my hours, and months of hunger they have a year
    others_food: f32,
    others_lack: f32,
    others_hurt: f32,
    /// how many times a year one of them, or I, would go hungry
    hungry: f32,
}

impl World {
    // ---------- what others can count on ----------

    /// How sharply people look out for this hearth: chance of being seen that comes on top.
    pub(crate) fn pact_watch(&self, o: &Hearth) -> f32 {
        o.pacts.iter().map(|&p| { let p = &self.pacts[p as usize]; if p.watch > 0.0 { (p.watch / (p.folk.len() as f32 * 10.0)).min(1.0) * 0.4 } else { 0.0 } }).fold(0.0, f32::max)
    }
    /// All groups this hearth is in, also through other groups.
    pub fn all_pacts(&self, h: &Hearth) -> Vec<u32> {
        let mut out = h.pacts.clone();
        let mut i = 0;
        while i < out.len() && out.len() < 24 {
            for &a in &self.pacts[out[i] as usize].above {
                if !out.contains(&a) {
                    out.push(a);
                }
            }
            i += 1;
        }
        out
    }
    fn covers(&self, p: &Pact, who: Who, slot: u32) -> bool {
        match who {
            Who::Each => p.folk.contains(&slot),
            Who::First => self.is_first(p, slot),
            Who::Rest => p.folk.contains(&slot) && !self.is_first(p, slot),
            Who::Stranger => !p.folk.contains(&slot),
            _ => false,
        }
    }
    /// Is this hearth the first one, or in the group that is first?
    pub fn is_first(&self, p: &Pact, slot: u32) -> bool {
        match p.first.and_then(|f| p.who.get(f as usize)) {
            Some(m) if m.group => self.pacts[m.slot as usize].folk.contains(&slot),
            Some(m) => m.slot == slot,
            None => false,
        }
    }
    /// Hours that taking from `o` would cost `h`, going by what was said and by how it went for others.
    pub(crate) fn pact_dread(&self, h: &Hearth, o: &Hearth) -> f32 {
        if o.pacts.is_empty() {
            return 0.0;
        }
        let mut worst = 0.0f32;
        for a in self.all_pacts(o) {
            let p = &self.pacts[a as usize];
            let inside = p.holds(h.slot);
            let mut fine = 0.0;
            let promised = p.rules.iter().any(|r| r.act == Do::Leave && (inside && self.covers(p, r.who, h.slot) && self.covers(p, r.whom, o.slot) || r.whom == Who::Stranger && inside && !p.holds(o.slot)));
            // The strength they can bring together near here.
            let much = (p.might / h.might.max(0.5)).min(3.0) / 3.0;
            for (i, r) in p.rules.iter().enumerate() {
                if r.when == When::Harmed || r.when == When::Broken && promised {
                    fine += p.trust_in(i) * much * match r.act {
                        Do::Take => match r.much { Much::Same(k) => 20.0 * k as f32, Much::Part(n) => 200.0 / n as f32, Much::Tens(n) => 10.0 * n as f32, _ => 20.0 },
                        Do::Hit => 80.0,
                        Do::DriveOut if inside => 200.0,
                        Do::Shun if inside => 60.0,
                        _ => 0.0,
                    };
                }
            }
            if promised {
                fine += 25.0 * h.honest;
            }
            worst = worst.max(fine);
        }
        worst
    }
    /// Those who said they would stand by this hearth, if they are near enough. `out`: when it goes out to take, not when it is attacked.
    pub(crate) fn sworn(&self, slot: u32, against: u32, out: bool) -> Vec<(u32, f32)> {
        let h = &self.hearths[slot as usize];
        let mut list = vec![];
        if h.pacts.is_empty() {
            return list;
        }
        for a in self.all_pacts(h) {
            let p = &self.pacts[a as usize];
            if p.holds(against) {
                continue;
            }
            for (i, r) in p.rules.iter().enumerate() {
                if r.act != Do::Come || out && r.when != When::Always || !(r.whom == Who::Sufferer && !out || self.covers(p, r.whom, slot)) {
                    continue;
                }
                let t = p.trust_in(i);
                for &x in &p.folk {
                    let o = &self.hearths[x as usize];
                    if x != slot && o.alive && self.covers(p, r.who, x) && self.land.km(o.sq as usize, h.sq as usize) < 16.0 && !list.iter().any(|y: &(u32, f32)| y.0 == x) {
                        list.push((x, o.might * t));
                    }
                }
            }
        }
        list
    }

    // ---------- how it is lived ----------

    /// One month of all groups.
    pub(crate) fn groups(&mut self, m: usize) {
        for i in 0..self.pacts.len() as u32 {
            if self.pacts[i as usize].alive {
                self.look_after(i);
            }
        }
        for i in 0..self.pacts.len() as u32 {
            if self.pacts[i as usize].alive {
                self.keep_word(i, m);
            }
        }
    }

    /// Who is still in it, where are they, who is first?
    fn look_after(&mut self, i: u32) {
        let mut p = std::mem::take(&mut self.pacts[i as usize]);
        let head = p.first.and_then(|f| p.who.get(f as usize)).map(|m| (m.group, m.slot, m.id));
        let was = p.who.len();
        let mut gone = vec![];
        p.who.retain(|m| {
            let stays = if m.group {
                let g = &self.pacts[m.slot as usize];
                g.alive && g.id == m.id
            } else {
                let h = &self.hearths[m.slot as usize];
                h.alive && h.id == m.id && self.land.km(h.sq as usize, p.sq as usize) < 45.0
            };
            if !stays {
                gone.push(*m);
            }
            stays
        });
        for m in gone {
            if m.group {
                if self.pacts[m.slot as usize].id == m.id {
                    self.pacts[m.slot as usize].above.retain(|&x| x != i);
                }
            } else if self.hearths[m.slot as usize].id == m.id {
                self.hearths[m.slot as usize].pacts.retain(|&x| x != i);
            }
        }
        if p.who.len() != was {
            p.first = head.and_then(|h| p.who.iter().position(|m| (m.group, m.slot, m.id) == h)).map(|x| x as u32);
        }
        p.folk.clear();
        for m in &p.who {
            if m.group {
                for &x in &self.pacts[m.slot as usize].folk {
                    if self.hearths[x as usize].alive && !p.folk.contains(&x) {
                        p.folk.push(x);
                    }
                }
            } else if !p.folk.contains(&m.slot) {
                p.folk.push(m.slot);
            }
        }
        p.might = p.folk.iter().map(|&x| self.hearths[x as usize].might).sum();
        p.most = p.most.max(p.folk.len() as u32);
        // The place where most of them live.
        let mut at: std::collections::BTreeMap<u16, u32> = Default::default();
        for &x in &p.folk {
            *at.entry(self.hearths[x as usize].sq).or_default() += 1;
        }
        if let Some((&s, _)) = at.iter().max_by_key(|x| (*x.1, std::cmp::Reverse(*x.0))) {
            if p.sq != s {
                // What is heavy stays where it was.
                p.gear.retain(|g| self.n.t.get(g.d).can.kg < 30.0);
            }
            p.sq = s;
        }
        // Stores rot here as anywhere.
        for f in 0..self.foods.len() {
            if p.food[f] > 0.0 {
                p.food[f] *= (-1.0 / self.k.food(self.foods[f]).keeps.max(0.1)).exp() * 0.96;
            }
        }
        for g in &mut p.gear {
            let c = &self.n.t.get(g.d).can;
            g.n -= (g.now / if c.life <= 0.0 { 1e6 } else { c.life }).max(1.0 / self.n.t.months(g.d).max(1.0));
            g.used = g.now;
            g.now = 0.0;
        }
        p.gear.retain(|g| g.n >= 0.34);
        for k in &mut p.kept {
            k[0] *= 0.98;
            k[1] *= 0.98;
        }
        p.watch *= 0.3;
        // Words that nobody keeps are soon not said any more.
        if (self.month - p.born) % 12 == 0 {
            for n in (0..p.rules.len()).rev() {
                let [a, b] = p.kept[n];
                if b > 3.0 && a < 0.2 * b {
                    p.rules.remove(n);
                    p.kept.remove(n);
                }
            }
        }
        let over = p.who.len() < 2 || p.rules.is_empty();
        if over {
            // Whoever is left keeps what was in the heap.
            if let Some(m) = p.who.first().filter(|m| !m.group) {
                let h = &mut self.hearths[m.slot as usize];
                for f in 0..FOODS {
                    h.food[f] += p.food[f];
                }
                for g in &p.gear {
                    h.give_gear(g.d, g.n);
                }
            }
            self.log.events.push((self.month, p.sq, Event::Parted { group: p.id, most: p.most, years: ((self.month - p.born) / 12) as u16 }));
            p.alive = false;
        }
        self.pacts[i as usize] = p;
        if over {
            self.forget_group(i);
        }
    }
    fn forget_group(&mut self, i: u32) {
        for m in std::mem::take(&mut self.pacts[i as usize].who) {
            if m.group {
                self.pacts[m.slot as usize].above.retain(|&x| x != i);
            } else {
                self.hearths[m.slot as usize].pacts.retain(|&x| x != i);
            }
        }
        for a in std::mem::take(&mut self.pacts[i as usize].above) {
            self.pacts[a as usize].who.retain(|m| !(m.group && m.slot == i));
        }
        self.free_pacts.push(i);
    }

    fn some_of(&self, p: &Pact, who: Who, doer: u32, sufferer: u32) -> Vec<u32> {
        match who {
            Who::Each => p.folk.clone(),
            Who::First => match p.first.and_then(|f| p.who.get(f as usize)) {
                Some(m) => vec![self.mouth_of(m)],
                None => vec![],
            },
            Who::Rest => p.folk.iter().copied().filter(|&x| !self.is_first(p, x)).collect(),
            Who::Doer if doer != NOBODY => vec![doer],
            Who::Sufferer if sufferer != NOBODY => vec![sufferer],
            _ => vec![],
        }
    }
    /// The hearth that speaks for a member: itself, or the first one of the group, or its strongest.
    fn mouth_of(&self, m: &Member) -> u32 {
        let mut m = *m;
        for _ in 0..6 {
            if !m.group {
                return m.slot;
            }
            let g = &self.pacts[m.slot as usize];
            match g.first.and_then(|f| g.who.get(f as usize)) {
                Some(x) => m = *x,
                None => return g.folk.iter().copied().max_by(|&a, &b| self.hearths[a as usize].might.partial_cmp(&self.hearths[b as usize].might).unwrap()).unwrap_or(0),
            }
        }
        m.slot
    }

    /// What was said is done, or not.
    fn keep_word(&mut self, i: u32, m: usize) {
        let p = std::mem::take(&mut self.pacts[i as usize]);
        let mut p = p;
        let mut l = self.luck(p.id as u64, 11);
        // What was done to them this month?
        let mut wrongs: Vec<(u32, u32, f32, bool)> = vec![];
        for d in &self.deeds {
            if !p.holds(d.to.0) || self.hearths[d.to.0 as usize].id != d.to.1 || !self.hearths[d.doer.0 as usize].alive || self.hearths[d.doer.0 as usize].id != d.doer.1 {
                continue;
            }
            let inside = p.holds(d.doer.0);
            let mut broke = false;
            for (n, r) in p.rules.iter().enumerate() {
                if r.act == Do::Leave && self.covers(&p, r.who, d.doer.0) && self.covers(&p, r.whom, d.to.0) {
                    broke = true;
                    p.kept[n][1] += 1.0;
                }
            }
            wrongs.push((d.doer.0, d.to.0, d.hours, inside && broke));
        }
        for (n, r) in p.rules.iter().enumerate() {
            if r.act == Do::Leave {
                p.kept[n][0] += p.folk.len() as f32 * 0.02;
            }
        }
        for n in 0..p.rules.len() {
            let r = p.rules[n];
            match r.when {
                When::Harmed => {
                    for w in wrongs.clone() {
                        self.act_on(&mut p, n, w.0, w.1, w.2, m, &mut l, &mut wrongs);
                    }
                }
                When::Broken => {
                    for w in wrongs.clone() {
                        if w.3 {
                            self.act_on(&mut p, n, w.0, w.1, w.2, m, &mut l, &mut wrongs);
                        }
                    }
                }
                When::Each(k) if (self.month - p.born) % k as i32 == 0 && self.month > p.born => self.act_on(&mut p, n, NOBODY, NOBODY, 0.0, m, &mut l, &mut wrongs),
                When::Lacking => {
                    let hungry: Vec<u32> = p.folk.iter().copied().filter(|&x| self.hearths[x as usize].alive && self.hearths[x as usize].fed < 0.97).collect();
                    for x in hungry {
                        self.act_on(&mut p, n, NOBODY, x, 0.0, m, &mut l, &mut wrongs);
                    }
                }
                _ => {}
            }
        }
        self.pacts[i as usize] = p;
        self.build(i, m);
    }

    /// Would this hearth rather do it than live with what follows?
    fn will(&self, p: &Pact, x: u32, cost: f32) -> bool {
        let h = &self.hearths[x as usize];
        // What it means to be in this: what it has brought so far, and what happens to those who fail.
        let me = p.who.iter().find(|m| !m.group && m.slot == x);
        let worth = me.map_or(10.0, |m| (m.tally + (m.hurt - h.hurt)).max(0.0));
        let much = (p.might / h.might.max(0.5) / 3.0).min(1.0);
        let mut follows = 12.0 * h.honest + follows(&p.rules, &|i| p.trust_in(i), much, cost, worth);
        if p.forced {
            follows += 60.0 * much;
        }
        cost < follows + 0.1 * worth
    }
    fn tally(&mut self, p: &mut Pact, x: u32, hours: f32) {
        // Averaged over about three years, as hours a year.
        for m in &mut p.who {
            if !m.group && m.slot == x || m.group && self.pacts[m.slot as usize].folk.contains(&x) {
                m.tally += hours / 3.0;
            }
        }
        self.log.now.word_hours += hours.max(0.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn act_on(&mut self, p: &mut Pact, n: usize, doer: u32, sufferer: u32, hours: f32, m: usize, l: &mut Luck, wrongs: &mut Vec<(u32, u32, f32, bool)>) {
        let r = p.rules[n];
        let alive = |w: &World, x: u32| x != NOBODY && w.hearths[x as usize].alive;
        if r.who == Who::Heap {
            // The heap gives.
            let to: Vec<u32> = self.some_of(p, r.whom, doer, sufferer).into_iter().filter(|&x| alive(self, x)).collect();
            for x in to {
                let h = &mut self.hearths[x as usize];
                let all: f32 = p.food.iter().zip(&h.ready).map(|(f, r)| f * r.kcal).sum();
                if all < 1000.0 {
                    // Nothing there to give.
                    p.kept[n][1] += 1.0;
                    break;
                }
                let need = 66_000.0 * h.mouths;
                let kcal = match r.much {
                    Much::Lack => need * (1.0 - h.fed + 0.3),
                    Much::Part(k) => all / k as f32,
                    Much::Tens(k) => k as f32 * 10.0 * 1000.0 / h.lean[m].max(0.1),
                    Much::Same(k) => k as f32 * 0.5 * hours * 1000.0 / h.lean[m].max(0.1),
                    _ => 0.0,
                }.min(all);
                let part = kcal / all;
                let mut v = 0.0;
                for f in 0..FOODS {
                    let q = p.food[f] * part;
                    p.food[f] -= q;
                    h.food[f] += q;
                    v += q * h.dear[f];
                }
                self.tally(p, x, v);
                p.kept[n][0] += 1.0;
            }
            return;
        }
        let actors: Vec<u32> = self.some_of(p, r.who, doer, sufferer).into_iter().filter(|&x| alive(self, x)).collect();
        if actors.is_empty() {
            return;
        }
        match r.act {
            Do::Give => {
                for x in actors {
                    let to: Vec<u32> = self.some_of(p, r.whom, doer, sufferer).into_iter().filter(|&y| y != x && alive(self, y)).collect();
                    if to.is_empty() && r.whom != Who::Heap {
                        continue;
                    }
                    let h = &self.hearths[x as usize];
                    let store: f32 = (0..self.foods.len()).map(|f| h.food[f] * h.dear[f]).sum();
                    // How much is that, in their own hours?
                    let v = match r.much {
                        Much::Part(k) => store / k as f32,
                        Much::Same(k) => hours * k as f32 * 0.5,
                        Much::Tens(k) => k as f32 * 10.0,
                        Much::Lack => {
                            let o = &self.hearths[sufferer.min(self.hearths.len() as u32 - 1) as usize];
                            66.0 * o.mouths * (1.0 - o.fed + 0.3) * h.lean[m] / p.folk.len().max(2) as f32 * if r.who == Who::Each { 1.5 } else { p.folk.len() as f32 }
                        }
                        _ => 0.0,
                    };
                    // Nobody can give food they do not have, or that they need this month.
                    let can = if h.fed < 0.97 { 0.0 } else { store * 0.7 };
                    if v < 0.5 {
                        continue;
                    }
                    if can < v * 0.5 || !self.will(p, x, v.min(can)) {
                        if can >= v * 0.5 {
                            self.failed(p, n, x, to.first().copied().unwrap_or(NOBODY), v, wrongs);
                        }
                        continue;
                    }
                    let part = (v.min(can) / store.max(0.1)).min(0.7);
                    let mut got = vec![0.0; to.len()];
                    for f in 0..FOODS {
                        let q = self.hearths[x as usize].food[f] * part;
                        if q <= 0.0 {
                            continue;
                        }
                        self.hearths[x as usize].food[f] -= q;
                        if r.whom == Who::Heap {
                            p.food[f] += q;
                        } else {
                            for (j, &y) in to.iter().enumerate() {
                                let y = &mut self.hearths[y as usize];
                                y.food[f] += q / got.len() as f32;
                                got[j] += q / got.len() as f32 * y.dear[f];
                            }
                        }
                    }
                    self.tally(p, x, -v.min(can));
                    for (j, &y) in to.iter().enumerate() {
                        self.tally(p, y, got[j]);
                        if to.len() <= 3 {
                            let (a, month) = (self.hearths[x as usize].id, self.month);
                            self.hearths[y as usize].feel(x, a, 0.02, 0.03, month);
                        }
                    }
                    p.kept[n][0] += 1.0;
                }
            }
            Do::Work | Do::Watch => {
                let Much::Tens(k) = r.much else { return };
                for x in actors {
                    let want = k as f32 * 10.0;
                    let h = &self.hearths[x as usize];
                    let can = h.free.max(0.0);
                    let cost = want * (1.0 - 0.7 * h.spare.clamp(0.0, 1.0));
                    if can < want * 0.5 || !self.will(p, x, cost) {
                        if can >= want * 0.5 {
                            self.failed(p, n, x, NOBODY, cost, wrongs);
                        }
                        continue;
                    }
                    let q = want.min(can);
                    self.hearths[x as usize].free -= q;
                    self.tally(p, x, -cost);
                    if r.act == Do::Watch {
                        p.watch += q;
                    } else if r.whom == Who::First {
                        if let Some(&y) = self.some_of(p, Who::First, NOBODY, NOBODY).first() {
                            self.hearths[y as usize].helped += q;
                            self.tally(p, y, q * 0.8);
                        }
                    } else {
                        p.hours += q;
                    }
                    p.kept[n][0] += 1.0;
                }
            }
            Do::Take | Do::Hit | Do::DriveOut => {
                if !alive(self, doer) {
                    return;
                }
                let goes: Vec<u32> = actors.into_iter().filter(|&x| x != doer && self.land.km(self.hearths[x as usize].sq as usize, self.hearths[doer as usize].sq as usize) < 16.0).collect();
                let goes: Vec<u32> = goes.into_iter().filter(|&x| self.will(p, x, 6.0)).collect();
                if goes.is_empty() {
                    p.kept[n][1] += 1.0;
                    return;
                }
                let ours: f32 = goes.iter().map(|&x| self.hearths[x as usize].might).sum();
                let theirs = self.hearths[doer as usize].might + self.friends_at_hand(doer, goes[0]).iter().filter(|x| !p.holds(x.0)).map(|x| x.1).sum::<f32>();
                let bold = self.boldest(&self.hearths[doer as usize]);
                let mut won = true;
                if ours < theirs * (0.4 + 1.2 * bold) {
                    let r = self.clash(&goes, &[doer], ours, theirs, l);
                    won = r.0;
                }
                p.kept[n][if won { 0 } else { 1 }] += 1.0;
                if !won || !alive(self, doer) {
                    return;
                }
                let (id, month) = (self.hearths[goes[0] as usize].id, self.month);
                let mut cost = 0.0;
                match r.act {
                    Do::Take => {
                        let v = match r.much {
                            Much::Same(k) => hours * k as f32 * 0.5,
                            Much::Tens(k) => k as f32 * 10.0,
                            Much::Part(k) => { let h = &self.hearths[doer as usize]; (0..FOODS).map(|f| h.food[f] * h.dear[f]).sum::<f32>() / k as f32 }
                            _ => hours,
                        };
                        let to = self.some_of(p, r.whom, doer, sufferer);
                        let to: Vec<u32> = to.into_iter().filter(|&x| x != doer && alive(self, x)).collect();
                        if r.whom == Who::Heap {
                            let part = { let h = &self.hearths[doer as usize]; let s: f32 = (0..FOODS).map(|f| h.food[f] * h.dear[f]).sum(); (v / s.max(1.0)).min(0.8) };
                            for f in 0..FOODS {
                                let q = self.hearths[doer as usize].food[f] * part;
                                cost += q * self.hearths[doer as usize].dear[f];
                                self.hearths[doer as usize].food[f] -= q;
                                p.food[f] += q;
                            }
                        } else {
                            for &y in &to {
                                let got = self.seize(y, doer, v / to.len() as f32, 100.0);
                                self.tally(p, y, got.won);
                                cost += got.lost;
                            }
                        }
                    }
                    Do::Hit => {
                        for i in self.hearths[doer as usize].who.clone() {
                            let q = &mut self.people[i as usize];
                            if self.month - q.born > 168 && !q.woman {
                                q.health = (q.health - 0.3).max(0.05);
                            }
                        }
                        cost = 80.0;
                    }
                    _ => {
                        cost = 200.0;
                        self.leave(p, doer);
                        self.hearths[doer as usize].scare = 1.0;
                    }
                }
                let h = &mut self.hearths[doer as usize];
                h.fear += 0.3 * (cost - h.fear);
                h.feel(goes[0], id, -0.1, -0.05, month);
                self.log.now.punished += 1;
            }
            Do::Shun => {
                if !alive(self, doer) {
                    return;
                }
                let (id, month) = (self.hearths[doer as usize].id, self.month);
                for x in actors {
                    if x != doer {
                        self.hearths[x as usize].feel(doer, id, -0.3, -0.5, month);
                    }
                }
                p.kept[n][0] += 1.0;
                self.hearths[doer as usize].fear += 5.0;
                self.log.now.punished += 1;
            }
            Do::Teach => {
                let to = self.some_of(p, r.whom, doer, sufferer);
                for x in actors {
                    let Some(&y) = l.pick(&to) else { return };
                    if x == y || !alive(self, y) || self.land.km(self.hearths[x as usize].sq as usize, self.hearths[y as usize].sq as usize) > 16.0 {
                        continue;
                    }
                    let h = std::mem::take(&mut self.hearths[x as usize]);
                    let mut o = std::mem::take(&mut self.hearths[y as usize]);
                    self.look_and_copy(&mut o, &h, l, 2.0);
                    self.hearths[x as usize] = h;
                    self.hearths[y as usize] = o;
                    p.kept[n][0] += 1.0;
                }
            }
            Do::Name => {
                let new = match r.much {
                    Much::Turns => { p.turn = (p.turn + 1) % p.who.len().max(1) as u32; Some(p.turn) }
                    _ => {
                        let v = |w: &World, m: &Member| -> f32 {
                            let h = &w.hearths[w.mouth_of(m) as usize];
                            match r.much {
                                Much::Strongest => if m.group { w.pacts[m.slot as usize].might } else { h.might },
                                Much::Richest => h.food.iter().sum(),
                                _ => p.folk.iter().take(60).map(|&x| w.hearths[x as usize].tie(h.slot, h.id).map_or(0.0, |t| t.trust + 0.5 * t.fond)).sum(),
                            }
                        };
                        (0..p.who.len()).max_by(|&a, &b| v(self, &p.who[a]).partial_cmp(&v(self, &p.who[b])).unwrap()).map(|x| x as u32)
                    }
                };
                p.first = new;
                p.kept[n][0] += 1.0;
            }
            Do::Leave | Do::Come | Do::Obey => {}
        }
    }

    /// Someone did not do what was said. Those who suffer by it remember.
    fn failed(&mut self, p: &mut Pact, n: usize, x: u32, to: u32, hours: f32, wrongs: &mut Vec<(u32, u32, f32, bool)>) {
        p.kept[n][1] += 1.0;
        self.log.now.word_broken += 1;
        // Nobody minds much when nobody does it.
        let usual = p.trust_in(n);
        if usual < 0.3 {
            return;
        }
        let (id, month) = (self.hearths[x as usize].id, self.month);
        for &y in p.folk.iter().take(30) {
            if y != x {
                self.hearths[y as usize].feel(x, id, -0.01 * usual, -0.04 * usual, month);
            }
        }
        wrongs.push((x, if to == NOBODY { x } else { to }, hours, true));
    }

    /// Someone goes out of a group.
    pub(crate) fn leave(&mut self, p: &mut Pact, x: u32) {
        let head = p.first.and_then(|f| p.who.get(f as usize)).copied();
        p.who.retain(|m| m.group || m.slot != x);
        p.folk.retain(|&y| y != x);
        p.first = head.and_then(|h| p.who.iter().position(|m| m.group == h.group && m.slot == h.slot && m.id == h.id)).map(|x| x as u32);
        let id = p.id;
        let slot = self.slot_of_group(id);
        self.hearths[x as usize].pacts.retain(|&q| q != slot);
    }
    fn slot_of_group(&self, id: u32) -> u32 {
        self.group_slot.get(&id).copied().unwrap_or(NOBODY)
    }

    /// Work put in together goes where they think it does most good: a wall, a road, water for the fields.
    fn build(&mut self, i: u32, _m: usize) {
        let p = &self.pacts[i as usize];
        if p.hours < 50.0 || !p.alive || (self.month + p.id as i32) % 6 != 0 {
            return;
        }
        let sq = p.sq as usize;
        let q = p.hours;
        let near: Vec<&Hearth> = p.folk.iter().map(|&x| &self.hearths[x as usize]).filter(|h| h.sq as usize == sq).collect();
        let n = near.len().max(1) as f32;
        // What would each hour save them in a year?
        let hurt: f32 = near.iter().map(|h| h.hurt).sum::<f32>();
        let w = self.works[sq];
        let wall = hurt * (wall_help(w[0] + 100.0) - wall_help(w[0])) / 100.0 * 0.5;
        let haul: f32 = near.iter().map(|h| h.load[Task::Haul as usize] * 12.0).sum::<f32>();
        let road = haul * (1.0 / road_help(w[1]) - 1.0 / road_help(w[1] + 100.0)) / 100.0;
        let crops: f32 = self.fields_at[sq].iter().map(|&x| &self.patches[x as usize]).filter(|q| q.sown > 0.0 || q.ripe > 0.0).map(|q| 60.0 * q.ha * (1.0 - q.water)).sum::<f32>();
        let land = &self.land.sq[sq];
        let ditch = if near.iter().any(|h| crate::facts::has(h.facts, crate::facts::F::WaterGrows)) && land.river > 0.3 { crops / (120.0 * self.ha_at[sq].max(1.0)) * (1.2 - land.rain / 900.0).max(0.0) } else { 0.0 };
        let _ = n;
        let best = if wall >= road && wall >= ditch { 0 } else if road >= ditch { 1 } else { 2 };
        // Or something that all of them can use?
        let slots: Vec<u32> = near.iter().map(|h| h.slot).collect();
        if let Some((d, maker, cost, good)) = self.best_for_all(&slots, sq, q * 12.0, i) {
            if good > [wall, road, ditch][best] {
                if q < cost {
                    // They go on putting work into it.
                    return;
                }
                self.pacts[i as usize].hours -= cost;
                let mut h = std::mem::take(&mut self.hearths[maker as usize]);
                let mut tr = crate::step::Traces::default();
                self.made_by(&mut h, d, 1.0, &mut tr);
                self.hearths[maker as usize] = h;
                self.pacts[i as usize].gear.push(Shared { d, n: 1.0, used: 0.0, now: 0.0 });
                self.log.now.built += cost;
                self.log.now.shared += 1;
                self.log.events.push((self.month, sq as u16, Event::Shared { group: self.pacts[i as usize].id, d, cost, folk: slots.len() as u16 }));
                for s in slots {
                    self.hearths[s as usize].news = true;
                }
                return;
            }
        }
        self.pacts[i as usize].hours = 0.0;
        if [wall, road, ditch][best] <= 1e-6 {
            return;
        }
        if best == 2 {
            let share = q / (120.0 * self.ha_at[sq].max(1.0));
            for x in self.fields_at[sq].clone() {
                let x = &mut self.patches[x as usize];
                x.water = (x.water + share).min(1.0);
            }
        }
        self.works[sq][best] += q;
        self.log.now.built += q;
    }

    /// Among the things a few of them know how to make: which would save them all most for the work it takes?
    /// Gives back the thing, who would make it, hours for it, and hours saved in a year for each hour put in.
    fn best_for_all(&self, near: &[u32], sq: usize, most: f32, group: u32) -> Option<(DesignId, u32, f32, f32)> {
        if near.len() < 2 {
            return None;
        }
        let step = (near.len() / 24).max(1);
        let some: Vec<&Hearth> = near.iter().step_by(step).map(|&x| &self.hearths[x as usize]).collect();
        let many = near.len() as f32 / some.len() as f32;
        let beasts = some.iter().map(|h| crate::plan::pulling(&self.k, h)).fold(0.0, f32::max);
        let power = Power { beasts, ..self.places[sq].as_ref()?.power };
        let have: Vec<DesignId> = self.pacts[group as usize].gear.iter().filter(|g| g.n > 0.5 && g.used < 180.0).map(|g| g.d).collect();
        let mut best: Option<(DesignId, u32, f32, f32)> = None;
        let turn = (self.month / 6) as usize;
        for j in 0..some.len().min(3) {
            let h = some[(turn + j * 5) % some.len()];
            for c in &h.plan.cost {
                if c.idea >= BOUGHT || c.hours < 10.0 || c.hours > most || self.n.t.is_bulk(c.d) || have.contains(&c.d) {
                    continue;
                }
                let g = self.n.t.get(c.d);
                let sp = if driven(&g.can, &power) { speeds(&g.can, crate::facts::ALL_FACTS, &power, true) } else { g.speed };
                let (mut saved, mut used) = (0.0f32, 0.0f32);
                for t in 0..TASKS {
                    if sp[t] > HANDS[t] * 1.5 {
                        for x in &some {
                            if sp[t] > x.speed[t] * 1.05 {
                                let new = x.load[t] * x.speed[t] / sp[t];
                                saved += x.load[t] - new;
                                used += new;
                            }
                        }
                    }
                }
                let (saved, used) = (saved * many * 12.0, used * many);
                // One thing serves one pair of hands at a time.
                let part = (crate::body::HOURS / used.max(1.0)).min(1.0);
                let keep = c.hours * crate::plan::share(g.can.life, self.n.t.months(c.d), used * part) * used * part * 12.0;
                let good = (saved * part - keep) / c.hours;
                if good > 0.0 && best.map_or(true, |b| good > b.3) {
                    best = Some((c.d, h.slot, c.hours, good));
                }
            }
        }
        best
    }

    // ---------- how it comes about ----------

    /// What a year with these rules would be worth to `h`, as `h` sees it (hours).
    fn foresee(&self, h: &Hearth, rules: &[Rule], c: &Picture, known: &dyn Fn(usize) -> Option<f32>) -> f32 {
        let mut v = 0.0;
        // Will it be kept? By what they saw, or by what they would do themselves.
        let mut t = [0.5f32; MOST_RULES + 2];
        let much = (c.might / h.might.max(0.5) / 3.0).min(1.0);
        let spare = 1.0 - 0.7 * h.spare.clamp(0.0, 1.0);
        let usual: f32 = h.usual;
        for (i, r) in rules.iter().enumerate().take(MOST_RULES) {
            t[i] = known(i).unwrap_or_else(|| {
                let cost = match r.act {
                    Do::Give if r.who == Who::Heap => 0.0,
                    Do::Give => match r.much { Much::Part(k) => usual / k as f32, Much::Tens(k) => 10.0 * k as f32, Much::Same(k) => 0.5 * k as f32 * h.hurt.min(60.0), _ => 25.0 },
                    Do::Work | Do::Watch => match r.much { Much::Tens(k) => 10.0 * k as f32 * spare, _ => 0.0 },
                    Do::Leave => h.loot * c.inside / 6.0,
                    Do::Come | Do::Take | Do::Hit | Do::DriveOut => 7.0,
                    _ => 1.0,
                };
                let f = 12.0 * h.honest + follows(rules, &|_| 0.6, much, cost, 20.0);
                (f / (f + 0.7 * cost + 0.5)).min(0.9)
            });
        }
        let kept = |i: usize| t[i.min(MOST_RULES)];
        // Saying the same twice over does not help twice.
        let (mut leave, mut come, mut watch, mut teach, mut obey) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        // Every sentence is one more thing to keep in mind.
        v -= 2.0 * rules.len() as f32;
        let leaves = rules.iter().any(|r| r.act == Do::Leave);
        let bite = |k: When| rules.iter().any(|r| (r.when == k || r.when == When::Harmed) && matches!(r.act, Do::Take | Do::Hit | Do::DriveOut | Do::Shun));
        let me = |w: Who| match w { Who::Each => 1.0, Who::First => c.first as i32 as f32, Who::Rest => (!c.first && c.has_first) as i32 as f32, _ => 0.0 };
        // How many others does this word cover?
        let others = |w: Who| match w { Who::Each => c.n - 1.0, Who::First => if c.first || !c.has_first { 0.0 } else { 1.0 }, Who::Rest => if !c.has_first { 0.0 } else if c.first { c.n - 1.0 } else { c.n - 2.0 }, _ => 0.0 };
        let store: f32 = (0..self.foods.len()).map(|f| h.food[f] * h.dear[f]).sum::<f32>().max(h.usual);
        let grief = 0.7 * h.lack * 12.0 * 66.0 * h.mouths * 2.0;
        let hours = 1.0 - 0.7 * h.spare.clamp(0.0, 1.0);
        // What comes into the heap in a year (part of it rots), and what is asked of it.
        let part = |r: &Rule, food: f32| -> f32 { match (r.much, r.when) { (Much::Part(k), When::Each(m)) => food / k as f32 * 12.0 / m as f32, (Much::Tens(k), When::Each(m)) => k as f32 * 10.0 * 12.0 / m as f32, (Much::Part(k), _) => food / k as f32 * 0.5, (Much::Tens(k), _) => k as f32 * 5.0, (Much::Same(k), _) => 0.5 * k as f32 * (h.hurt + c.others_hurt).min(100.0) * 0.3, _ => 0.0 } };
        let mut heap = 0.0;
        for (i, r) in rules.iter().enumerate() {
            if r.whom == Who::Heap && matches!(r.act, Do::Give | Do::Take) {
                heap += 0.7 * kept(i) * (part(r, c.others_food) * others(r.who) + part(r, usual) * me(r.who)).max(if r.act == Do::Take { (h.loot + c.others_hurt * c.inside) * 0.3 } else { 0.0 });
            }
        }
        let grief_all = grief + c.others_lack * (c.n - 1.0);
        let asked: f32 = rules.iter().filter(|r| r.who == Who::Heap && r.act == Do::Give).map(|r| match (r.when, r.much) {
            (When::Lacking, _) => grief_all,
            (When::Each(m), Much::Part(k)) => heap * (12.0 / m as f32 / k as f32).min(1.0),
            (When::Each(m), Much::Tens(k)) => c.n * k as f32 * 10.0 * 12.0 / m as f32,
            (_, Much::Part(k)) => heap / k as f32,
            (_, Much::Tens(k)) => k as f32 * 5.0,
            _ => (h.hurt + c.others_hurt) * 0.3,
        }).sum();
        // Each of these gets what it asks for, or its part if the heap is too small.
        let enough = if asked > 0.0 { (heap / asked).min(1.0) } else { 0.0 };
        for (i, r) in rules.iter().enumerate() {
            let t = kept(i);
            let times = match r.when { When::Each(k) => 12.0 / k as f32, _ => 1.0 };
            match r.act {
                Do::Give if r.who == Who::Heap => {
                    let share = match r.whom { Who::Each => 1.0 / c.n, Who::First => me(Who::First), Who::Rest => me(Who::Rest) / (c.n - 1.0).max(1.0), _ => 1.0 / c.n };
                    v += enough * match (r.when, r.much) {
                        // Food is worth most to those who have none.
                        (When::Lacking, _) if r.whom == Who::Sufferer => 2.0 * grief,
                        (When::Lacking, _) => grief_all * share,
                        (When::Each(m), Much::Part(k)) => heap * (12.0 / m as f32 / k as f32).min(1.0) * share,
                        (When::Each(m), Much::Tens(k)) => c.n * k as f32 * 10.0 * 12.0 / m as f32 * share,
                        (_, Much::Part(k)) => heap / k as f32 * share,
                        (_, Much::Tens(k)) => k as f32 * 5.0 * share,
                        _ if r.whom == Who::Sufferer => h.hurt * 0.3,
                        _ => (h.hurt + c.others_hurt) * 0.3 * share,
                    };
                }
                Do::Leave => {
                    let keeps = t * if bite(When::Broken) { 0.9 } else { 0.35 };
                    leave = leave.max(h.hurt * c.inside * keeps * (others(r.who) / (c.n - 1.0).max(1.0)) * me(r.whom).max(if r.whom == Who::Each { 1.0 } else { 0.0 }));
                    v -= h.loot * c.inside * me(r.who) * if r.whom == Who::Stranger { 1.0 / c.inside.max(0.1) } else { 1.0 };
                }
                Do::Come => {
                    let helps = me(r.whom).max((r.whom == Who::Sufferer) as i32 as f32);
                    let band = h.band.max(1.0);
                    let alone = band * band / (band * band + h.might * h.might);
                    let with = h.might + c.might / c.n * others(r.who) * t * 0.7;
                    let together = band * band / (band * band + with * with);
                    come = come.max(helps * h.hurt * (1.0 - c.inside).max(0.2) * (1.0 - together / alone.max(0.01)).max(0.0));
                    v -= me(r.who) * c.others_hurt * 0.05;
                }
                Do::Watch => {
                    if let Much::Tens(k) = r.much {
                        let h10 = k as f32 * 10.0;
                        v -= me(r.who) * h10 * times * hours;
                        watch = watch.max(h.hurt * 0.3 * ((others(r.who) + me(r.who)) * h10 * t / (c.n * 10.0)).min(1.0));
                    }
                }
                Do::Give => {
                    let one = |food: f32, lean: f32| match r.much {
                        Much::Part(k) => food / k as f32 * times,
                        Much::Tens(k) => k as f32 * 10.0 * times,
                        Much::Same(k) => 0.5 * k as f32 * h.hurt * 0.3,
                        Much::Lack => lean,
                        _ => 0.0,
                    };
                    // What I give, what the others give, and who gets it.
                    let lacking = r.when == When::Lacking;
                    // Stores run low when it is asked for again and again.
                    let often = match r.when { When::Lacking if r.much != Much::Lack => c.hungry.min(3.0), When::Harmed => (c.others_hurt / 60.0).min(2.0), When::Broken => 0.3, _ => 1.0 };
                    let mine = me(r.who) * one(store, c.others_lack * c.n / c.n.max(2.0)) * often;
                    let theirs = others(r.who) * one(c.others_food, grief / c.n.max(2.0)) * t * often;
                    v -= mine;
                    v += match r.whom {
                        Who::First => theirs * c.first as i32 as f32,
                        Who::Each => (theirs + mine) / c.n,
                        Who::Rest => (theirs + mine) * me(Who::Rest) / (c.n - 1.0).max(1.0),
                        // Food is worth most to those who have none.
                        Who::Sufferer if lacking => 2.0 * theirs.min(grief),
                        // Whoever did it pays for it, if that was said to be wrong.
                        Who::Sufferer => 0.3 * h.hurt * c.inside * if r.when == When::Harmed || leaves { 1.0 } else { 0.1 },
                        _ => 0.0,
                    };
                }
                Do::Take => {
                    let k = match r.much { Much::Same(k) => 0.5 * k as f32, _ => 0.7 };
                    let covers = if r.when == When::Harmed { 1.0 } else if leaves { c.inside } else { 0.1 * c.inside };
                    v += match r.whom { Who::Sufferer => h.hurt * covers * (k * t).min(1.5) * 0.5, Who::First if c.first => c.others_hurt * covers * k * t * 0.4, Who::Each => h.hurt * covers * k * t * 0.1, _ => 0.0 };
                    v -= h.loot * covers * k * t * 0.4;
                }
                Do::Hit | Do::DriveOut | Do::Shun => v -= 3.0 + h.loot * c.inside * 0.2,
                Do::Work => {
                    if let Much::Tens(k) = r.much {
                        let q = k as f32 * 10.0 * times;
                        v -= me(r.who) * q * hours * t;
                        v += match r.whom {
                            Who::First if c.first => others(r.who) * q * 0.6 * t,
                            Who::Heap | Who::Each => { self.good_of_work(h, (others(r.who) + me(r.who)) * q * t) }
                            _ => 0.0,
                        };
                    }
                }
                Do::Teach => {
                    teach = teach.max(me(r.whom) * others(r.who).min(10.0) * 1.5 * times.min(4.0));
                    v -= me(r.who) * times;
                }
                Do::Name => v -= 1.0,
                // Only worth it when talking things through with everyone takes too long.
                Do::Obey => obey = if c.first { 10.0 } else { (c.n - 12.0).clamp(-10.0, 30.0) * 0.5 },
            }
        }
        v + leave + come + watch + teach + obey
    }
    /// Hours a year that so many hours of work together, year after year, would save this hearth.
    fn good_of_work(&self, h: &Hearth, hours: f32) -> f32 {
        let w = self.works[h.sq as usize];
        // It lasts for some years.
        let wall = h.hurt * (1.0 - (wall_help(w[0]) / wall_help(w[0] + 4.0 * hours)).powi(2)) * 0.8;
        let road = h.load[Task::Haul as usize] * 12.0 * (1.0 - road_help(w[1]) / road_help(w[1] + 4.0 * hours));
        // Something they could all use: they put it off until enough work has gone into it.
        let thing = h.plan.together.iter().filter(|x| x.0 < 4.0 * hours).map(|x| x.1 * 0.7).fold(0.0, f32::max);
        wall.max(road).max(thing) + h.from_shared
    }

    fn picture(&self, h: &Hearth, folk: &[u32], first: Option<u32>) -> Picture {
        let n = folk.len().max(1) as f32 + if folk.contains(&h.slot) { 0.0 } else { 1.0 };
        let mut c = Picture { n, might: h.might, first: first == Some(h.slot), has_first: first.is_some(), inside: 0.0, others_food: 0.0, others_lack: 0.0, others_hurt: 0.0, hungry: h.lack * 12.0 };
        let mut near = 0.0;
        for &x in folk {
            if x == h.slot {
                continue;
            }
            let o = &self.hearths[x as usize];
            c.might += o.might;
            c.others_food += o.usual;
            c.others_lack += 0.7 * o.lack * 12.0 * 66.0 * o.mouths * 2.0;
            c.others_hurt += o.hurt;
            c.hungry += o.lack * 12.0;
            if self.land.km(o.sq as usize, h.sq as usize) < 8.0 {
                near += o.might;
            }
        }
        c.others_food /= (n - 1.0).max(1.0);
        c.others_lack /= (n - 1.0).max(1.0);
        let sq = h.sq as usize;
        let around: f32 = std::iter::once(sq).chain(self.land.near(sq)).flat_map(|s| self.here[s].iter()).filter(|&&x| x != h.slot).map(|&x| self.hearths[x as usize].might).sum();
        c.inside = (near / around.max(0.5)).min(1.0);
        c
    }

    /// Once a year someone at this hearth thinks about how they live with others, and says something.
    pub(crate) fn speak(&mut self, slot: u32) {
        let h = &self.hearths[slot as usize];
        let mut l = self.luck(h.id as u64, 12);
        let bold = self.boldest(h);
        if !l.chance(0.25 + 0.5 * bold) {
            return;
        }
        let pacts = h.pacts.clone();
        // Is what they are in still good for them?
        for &i in &pacts {
            if self.weigh_up(slot, i, &mut l) {
                return;
            }
        }
        if !pacts.is_empty() && l.chance(0.75) {
            let i = pacts[l.below(pacts.len())];
            if l.chance(0.8) {
                self.propose_change(slot, i, &mut l);
            } else {
                self.propose_above(i, slot, &mut l);
            }
        } else if l.chance(0.25) {
            self.lean_on_someone(slot, &mut l);
        } else {
            self.propose_new(slot, &mut l);
        }
    }

    /// Sentences they might say: some they have heard, some they make up.
    fn think_of(&self, h: &Hearth, l: &mut Luck) -> Vec<Rule> {
        let mut rules: Vec<Rule> = vec![];
        if !h.heard.is_empty() && l.chance(0.7) {
            rules = h.heard.clone();
            if l.chance(0.5) {
                let i = l.below(rules.len());
                rules[i] = rules[i].other(l);
            }
        } else {
            for _ in 0..1 + l.below(3) {
                rules.push(Rule::any(l));
            }
        }
        settle(&mut rules);
        rules
    }

    fn propose_new(&mut self, slot: u32, l: &mut Luck) {
        let h = &self.hearths[slot as usize];
        if h.pacts.len() >= 3 {
            return;
        }
        // Friends near, and groups that friends are in.
        let mut near: Vec<(f32, u32)> = h.ties.iter().filter(|t| t.fond + t.trust > 0.3).filter(|t| { let o = &self.hearths[t.slot as usize]; o.alive && o.id == t.id && self.land.km(o.sq as usize, h.sq as usize) < 8.0 }).map(|t| (t.fond + t.trust, t.slot)).collect();
        near.sort_unstable_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        // Would one of the groups around take them, and is it good to be in?
        let mut best: (f32, u32) = (8.0, NOBODY);
        for t in near.iter().take(8) {
            for &g in &self.hearths[t.1 as usize].pacts {
                let p = &self.pacts[g as usize];
                if h.pacts.contains(&g) || p.forced {
                    continue;
                }
                let first = self.some_of(p, Who::First, NOBODY, NOBODY).first().copied();
                let v = self.foresee(h, &p.rules, &self.picture(h, &p.folk, first), &|i| Some(p.trust_in(i)));
                if v > best.0 {
                    best = (v, g);
                }
            }
        }
        if best.1 != NOBODY && l.chance(0.8) {
            if self.agrees_to_take(best.1, slot) {
                self.join(best.1, slot);
            }
            return;
        }
        near.truncate(2 + l.below(6));
        if near.is_empty() {
            return;
        }
        let mut folk: Vec<u32> = near.iter().map(|x| x.1).collect();
        folk.push(slot);
        let mut pick: (f32, Vec<Rule>, bool) = (10.0, vec![], false);
        for _ in 0..50 {
            let rules = self.think_of(h, l);
            let first = rules.iter().any(|r| r.who == Who::First || r.whom == Who::First || r.who == Who::Rest || r.whom == Who::Rest || r.act == Do::Obey);
            let c = self.picture(h, &folk, if first { Some(slot) } else { None });
            let v = self.foresee(h, &rules, &c, &|_| None);
            if v > pick.0 {
                pick = (v, rules, first);
            }
        }
        if pick.1.is_empty() {
            return;
        }
        // Each of them thinks it over for themselves.
        let yes: Vec<u32> = near.iter().map(|x| x.1).filter(|&x| {
            let o = &self.hearths[x as usize];
            if o.pacts.len() >= 3 {
                return false;
            }
            let c = self.picture(o, &folk, if pick.2 { Some(slot) } else { None });
            self.foresee(o, &pick.1, &c, &|_| None) > 5.0
        }).collect();
        if yes.is_empty() {
            return;
        }
        let from = self.hearths[slot as usize].heard_from;
        let first = if pick.2 { Some(0) } else { None };
        let mut who = vec![slot];
        who.extend(yes);
        self.found(who.into_iter().map(|x| (false, x)).collect(), pick.1, first, [from, NOBODY], false);
    }

    fn member(&self, group: bool, slot: u32) -> Member {
        if group {
            let p = &self.pacts[slot as usize];
            let hurt = p.folk.iter().map(|&x| self.hearths[x as usize].hurt).sum::<f32>() / p.folk.len().max(1) as f32;
            Member { group, slot, id: p.id, since: self.month, tally: 0.0, hurt }
        } else {
            let h = &self.hearths[slot as usize];
            Member { group, slot, id: h.id, since: self.month, tally: 0.0, hurt: h.hurt }
        }
    }
    pub fn found(&mut self, who: Vec<(bool, u32)>, rules: Vec<Rule>, first: Option<u32>, from: [u32; 2], forced: bool) -> u32 {
        let id = self.next_pact;
        self.next_pact += 1;
        let mut rules = rules;
        settle(&mut rules);
        let mut p = Pact { id, alive: true, born: self.month, from, first, kept: vec![[0.0, 0.0]; rules.len()], rules, forced, ..Default::default() };
        for &(g, s) in &who {
            p.who.push(self.member(g, s));
        }
        p.sq = if who[0].0 { self.pacts[who[0].1 as usize].sq } else { self.hearths[who[0].1 as usize].sq };
        self.log.now.founded += 1;
        self.log.events.push((self.month, p.sq, Event::Agreed { group: id, from: from[0], who: who.len() as u16, groups: who.iter().filter(|x| x.0).count() as u16, rules: p.rules.clone(), forced }));
        let slot = match self.free_pacts.pop() {
            Some(i) => {
                self.pacts[i as usize] = p;
                i
            }
            None => {
                self.pacts.push(p);
                self.pacts.len() as u32 - 1
            }
        };
        self.group_slot.insert(id, slot);
        for (g, s) in who {
            if g { self.pacts[s as usize].above.push(slot) } else { self.hearths[s as usize].pacts.push(slot) }
        }
        self.look_after(slot);
        slot
    }
    fn join(&mut self, i: u32, slot: u32) {
        let m = self.member(false, slot);
        let p = &mut self.pacts[i as usize];
        p.who.push(m);
        p.folk.push(slot);
        self.hearths[slot as usize].pacts.push(i);
        self.log.now.joined += 1;
        self.hear(slot, i);
    }
    fn hear(&mut self, slot: u32, i: u32) {
        let (r, id) = (self.pacts[i as usize].rules.clone(), self.pacts[i as usize].id);
        let h = &mut self.hearths[slot as usize];
        h.heard = r;
        h.heard_from = id;
    }
    /// Who has a say? The first one alone if that was agreed, or else everyone (a few of them, if they are many).
    fn voices(&self, p: &Pact, l: &mut Luck) -> Vec<u32> {
        if p.rule(|r| r.act == Do::Obey) {
            if let Some(&x) = self.some_of(p, Who::First, NOBODY, NOBODY).first() {
                return vec![x];
            }
        }
        // The more there are, the harder it is to talk everything through.
        if p.folk.len() > 12 && !l.chance(12.0 / p.folk.len() as f32) {
            return vec![];
        }
        p.folk.clone()
    }
    fn agrees_to_take(&self, i: u32, slot: u32) -> bool {
        let p = &self.pacts[i as usize];
        let h = &self.hearths[slot as usize];
        let (mut yes, mut no) = (0.0, 0.0);
        let first = self.some_of(p, Who::First, NOBODY, NOBODY).first().copied();
        let ask: Vec<u32> = if p.rule(|r| r.act == Do::Obey) && first.is_some() { vec![first.unwrap()] } else { p.folk.iter().copied().take(12).collect() };
        for x in ask {
            let o = &self.hearths[x as usize];
            let t = o.tie(slot, h.id).map_or(0.0, |t| t.fond + t.trust);
            // One more to stand by us, unless we do not trust them.
            if t > -0.1 { yes += 1.0 } else { no += 1.0 }
        }
        yes > no
    }

    /// Compares life in a group with life outside it. Leaves if it is not worth it (and if they can).
    fn weigh_up(&mut self, slot: u32, i: u32, l: &mut Luck) -> bool {
        let p = &self.pacts[i as usize];
        let h = &self.hearths[slot as usize];
        let Some(me) = p.who.iter().find(|m| !m.group && m.slot == slot).copied() else { return false };
        if self.month - me.since < 24 {
            return false;
        }
        let first = self.some_of(p, Who::First, NOBODY, NOBODY).first().copied();
        let c = self.picture(h, &p.folk, first);
        let hope = self.foresee(h, &p.rules, &c, &|n| Some(p.trust_in(n)));
        let real = me.tally + (me.hurt - h.hurt) * c.inside.max(0.3);
        let v = 0.35 * hope + 0.65 * real;
        let mut out = 0.0;
        if p.forced && first != Some(slot) {
            // They would come and take.
            let strong = first.map_or(0.0, |f| self.hearths[f as usize].might + self.sworn(f, slot, true).iter().map(|x| x.1).sum::<f32>());
            let mine = h.might + self.friends_at_hand(slot, first.unwrap_or(slot)).iter().map(|x| x.1).sum::<f32>();
            out = -(h.usual * 0.7 + 60.0) * strong * strong / (strong * strong + mine * mine).max(0.01);
        }
        if v < out - 15.0 && first != Some(slot) {
            let unhappy: Vec<u32> = p.who.iter().filter(|m| !m.group && m.slot != slot && m.tally < -20.0 && h.tie(m.slot, m.id).map_or(false, |t| t.fond > 0.2)).map(|m| m.slot).take(12).collect();
            let rules = p.rules.clone();
            let id = p.id;
            let mut p = std::mem::take(&mut self.pacts[i as usize]);
            self.leave(&mut p, slot);
            let mut gone = vec![slot];
            for x in unhappy {
                self.leave(&mut p, x);
                gone.push(x);
            }
            self.pacts[i as usize] = p;
            self.log.now.left += gone.len() as u32;
            if gone.len() >= 3 {
                // They go on by themselves, with something changed.
                let mut rules = rules;
                if !rules.is_empty() {
                    let n = l.below(rules.len());
                    if l.chance(0.5) { rules[n] = rules[n].other(l) } else { rules.remove(n); }
                }
                if !rules.is_empty() {
                    let first = if rules.iter().any(|r| r.who == Who::First || r.whom == Who::First || r.act == Do::Obey) { Some(0) } else { None };
                    self.found(gone.into_iter().map(|x| (false, x)).collect(), rules, first, [id, NOBODY], false);
                }
            }
            return true;
        }
        false
    }

    /// "Let us do it another way."
    fn propose_change(&mut self, slot: u32, i: u32, l: &mut Luck) {
        let p = &self.pacts[i as usize];
        let h = &self.hearths[slot as usize];
        let first = self.some_of(p, Who::First, NOBODY, NOBODY).first().copied();
        let c = self.picture(h, &p.folk, first);
        let now = self.foresee(h, &p.rules, &c, &|n| Some(p.trust_in(n)));
        let seen = |r: &[Rule], n: usize| p.rules.iter().position(|x| *x == r[n]).map(|k| p.trust_in(k));
        let voices = self.voices(p, l);
        if voices.is_empty() {
            return;
        }
        let mut best: (f32, Vec<Rule>) = (now + 6.0, vec![]);
        for _ in 0..50 {
            let mut r = p.rules.clone();
            match l.below(6) {
                0 | 1 if r.len() < MOST_RULES => r.push(Rule::any(l)),
                2 if !h.heard.is_empty() && r.len() < MOST_RULES => r.push(h.heard[l.below(h.heard.len())]),
                3 if r.len() > 1 => { let n = l.below(r.len()); r.remove(n); }
                _ => { let n = l.below(r.len()); r[n] = r[n].other(l); }
            }
            settle(&mut r);
            let v = self.foresee(h, &r, &c, &|n| seen(&r, n));
            if v > best.0 || r.len() < p.rules.len() && v + 4.5 > best.0 {
                best = (best.0.max(v), r);
            }
        }
        if best.1.is_empty() {
            return;
        }
        // Whoever has a say weighs it for themselves.
        let (mut yes, mut no) = (0, 0);
        for &x in &voices {
            if x == slot {
                yes += 1;
                continue;
            }
            let o = &self.hearths[x as usize];
            let c = self.picture(o, &p.folk, first);
            let (a, b) = (self.foresee(o, &p.rules, &c, &|n| Some(p.trust_in(n))), self.foresee(o, &best.1, &c, &|n| seen(&best.1, n)));
            if b > a - 1.0 { yes += 1 } else { no += 1 }
        }
        if yes <= no * 2 {
            return;
        }
        let old = p.rules.clone();
        let p = &mut self.pacts[i as usize];
        let kept: Vec<[f32; 2]> = best.1.iter().map(|r| old.iter().position(|x| x == r).map_or([0.0, 0.0], |n| p.kept[n])).collect();
        p.rules = best.1;
        p.kept = kept;
        if p.first.is_none() && p.rules.iter().any(|r| r.who == Who::First || r.whom == Who::First || r.who == Who::Rest || r.act == Do::Obey) {
            p.first = p.who.iter().position(|m| !m.group && m.slot == slot).map(|x| x as u32);
        }
        let (id, sq, rules) = (p.id, p.sq, p.rules.clone());
        self.log.now.changed += 1;
        self.log.events.push((self.month, sq, Event::Changed { group: id, rules }));
        for x in self.pacts[i as usize].folk.clone() {
            self.hear(x, i);
        }
    }

    /// One group speaks to another.
    fn propose_above(&mut self, i: u32, slot: u32, l: &mut Luck) {
        let p = &self.pacts[i as usize];
        if p.above.len() >= 2 || p.folk.len() < 3 {
            return;
        }
        // Only those who have a say can speak for it.
        if p.rule(|r| r.act == Do::Obey) && self.some_of(p, Who::First, NOBODY, NOBODY).first() != Some(&slot) {
            return;
        }
        let h = &self.hearths[slot as usize];
        let mut near: Vec<u32> = vec![];
        for (j, q) in self.pacts.iter().enumerate() {
            if q.alive && j as u32 != i && q.folk.len() >= 3 && !p.above.iter().any(|a| q.above.contains(a)) && !q.who.iter().any(|m| m.group && m.slot == i) && !p.who.iter().any(|m| m.group && m.slot == j as u32) && self.land.km(p.sq as usize, q.sq as usize) < 20.0 && !self.is_above(j as u32, i) && !self.is_above(i, j as u32) {
                near.push(j as u32);
            }
        }
        let Some(&j) = l.pick(&near) else { return };
        // Join the group that is already over the other, or make a new one.
        let q = &self.pacts[j as usize];
        let speaker = self.mouth_of(&Member { group: true, slot: j, id: q.id, since: 0, tally: 0.0, hurt: 0.0 });
        let o = &self.hearths[speaker as usize];
        if o.tie(slot, h.id).map_or(0.0, |t| t.fond) < -0.2 {
            return;
        }
        let mut folk = p.folk.clone();
        folk.extend(q.folk.iter().filter(|x| !p.folk.contains(x)));
        if folk.len() == p.folk.len() || folk.len() == q.folk.len() {
            return;
        }
        let stronger = p.might > 1.5 * q.might;
        let mut best: (f32, Vec<Rule>, bool) = (12.0, vec![], false);
        for _ in 0..50 {
            let r = self.think_of(h, l);
            let first = r.iter().any(|r| r.who == Who::First || r.whom == Who::First || r.who == Who::Rest || r.act == Do::Obey);
            let v = self.foresee(h, &r, &self.picture(h, &folk, if first { Some(slot) } else { None }), &|_| None);
            if v > best.0 {
                best = (v, r, first);
            }
        }
        if best.1.is_empty() {
            return;
        }
        let v = self.foresee(o, &best.1, &self.picture(o, &folk, if best.2 { Some(slot) } else { None }), &|_| None);
        // The weaker side also thinks of what happens if it says no.
        let no = if stronger { -(o.usual * 0.5 + 40.0) * p.might * p.might / (p.might * p.might + q.might * q.might) * (0.3 + 0.7 * self.boldest(h)) } else { 5.0 };
        if v <= no {
            return;
        }
        let from = [p.id, q.id];
        self.found(vec![(true, i), (true, j)], best.1, if best.2 { Some(0) } else { None }, from, stronger && v < 5.0);
    }
    fn is_above(&self, a: u32, b: u32) -> bool {
        let mut todo = self.pacts[b as usize].above.clone();
        let mut n = 0;
        while let Some(x) = todo.pop() {
            n += 1;
            if x == a || n > 40 {
                return true;
            }
            todo.extend(self.pacts[x as usize].above.iter());
        }
        false
    }

    /// "Do this for us, or we will come and take it."
    fn lean_on_someone(&mut self, slot: u32, l: &mut Luck) {
        let h = &self.hearths[slot as usize];
        let sq = h.sq as usize;
        let spots: Vec<usize> = std::iter::once(sq).chain(self.land.near(sq)).filter(|&s| !self.here[s].is_empty()).collect();
        let Some(&s) = l.pick(&spots) else { return };
        let t = self.here[s][l.below(self.here[s].len())];
        let o = &self.hearths[t as usize];
        if t == slot || !o.alive || h.tie(t, o.id).map_or(0.0, |x| x.fond) > 0.3 || h.pacts.iter().any(|p| o.pacts.contains(p)) || o.pacts.len() >= 3 || h.pacts.len() >= 6 {
            return;
        }
        let ours = h.might + self.friends_at_hand(slot, t).iter().map(|x| x.1 * 0.7).sum::<f32>() + self.sworn(slot, t, true).iter().map(|x| x.1).sum::<f32>();
        let theirs = o.might + self.friends_at_hand(t, slot).iter().map(|x| x.1).sum::<f32>() + self.sworn(t, slot, false).iter().map(|x| x.1).sum::<f32>();
        if ours < 1.6 * theirs {
            return;
        }
        // Someone who already gives to them this way is simply added.
        let old = h.pacts.iter().copied().find(|&g| { let p = &self.pacts[g as usize]; p.forced && self.is_first(p, slot) });
        let mut best: (f32, Vec<Rule>) = (15.0, vec![]);
        match old {
            Some(g) => best.1 = self.pacts[g as usize].rules.clone(),
            None => {
                for _ in 0..50 {
                    let r = self.think_of(h, l);
                    let v = self.foresee(h, &r, &self.picture(h, &[slot, t], Some(slot)), &|_| None);
                    if v > best.0 {
                        best = (v, r);
                    }
                }
            }
        }
        if best.1.is_empty() {
            return;
        }
        let v = self.foresee(o, &best.1, &self.picture(o, &[slot, t], Some(slot)), &|_| None);
        let p = ours * ours / (ours * ours + theirs * theirs);
        let no = -(o.usual * 0.7 + 60.0) * p * (1.0 - 0.5 * self.boldest(o));
        if v < no {
            // They refuse. Was it only words?
            let bold = self.boldest(&self.hearths[slot as usize]);
            if l.chance(bold) {
                self.hearths[slot as usize].raid = self.hearths[slot as usize].raid.max(0.9);
            }
            return;
        }
        let (hid, month) = (self.hearths[slot as usize].id, self.month);
        self.hearths[t as usize].feel(slot, hid, -0.15, 0.0, month);
        match old {
            Some(g) => self.join(g, t),
            None => {
                let from = self.hearths[slot as usize].heard_from;
                self.found(vec![(false, slot), (false, t)], best.1, Some(0), [from, NOBODY], true);
            }
        }
    }

    /// People see how others live together, and remember the words of those who live better.
    pub(crate) fn hear_of(&mut self, h: &mut Hearth, o: &Hearth, l: &mut Luck) {
        h.hurt += 0.04 * (o.hurt - h.hurt);
        h.band += 0.05 * (o.band - h.band);
        if o.pacts.is_empty() || !l.chance(0.1 * self.knobs.learn) {
            return;
        }
        let well = |h: &Hearth| h.spare + h.fed * 2.0 - h.hurt / 1000.0 + 0.1 * (h.usual / 200.0).min(3.0);
        if well(o) > well(h) || h.heard.is_empty() {
            let p = &self.pacts[o.pacts[l.below(o.pacts.len())] as usize];
            if !p.forced || h.heard.is_empty() {
                let mut r = p.rules.clone();
                if l.chance(self.knobs.slip * 2.0) && !r.is_empty() {
                    let n = l.below(r.len());
                    r[n] = r[n].other(l);
                }
                h.heard = r;
                h.heard_from = p.id;
            }
        }
    }
}

/// How much stronger those inside are behind a wall that took this many hours.
pub fn wall_help(hours: f32) -> f32 {
    1.0 + 2.5 * hours / (hours + 4000.0)
}
/// How much faster loads move where this many hours of road were made.
pub fn road_help(hours: f32) -> f32 {
    1.0 + 0.8 * hours / (hours + 5000.0)
}
