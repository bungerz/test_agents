//! What people say to each other about what will be done: "when this happens, you or I or all of us will do that".
//! Any part of a sentence can be put together with any other. Which sentences are said, agreed to, kept, broken,
//! changed, copied or dropped is up to people. A group is whoever has agreed to the same sentences.
//! A group can agree to something as one, so groups can be made of groups.

use crate::log::Event;
use crate::luck::Luck;
use crate::people::*;
use crate::plan::{BOUGHT, FAR};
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
    /// someone new is one of us from now on
    Comes,
    /// one of us will not be one of us any more
    Goes,
    /// the last grown one at a hearth is dead
    Dies,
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
    /// those who stand closest to the one it is about
    Dear,
    /// the heap that is nobody's and everybody's
    Heap,
    /// people who never agreed to this
    Stranger,
    /// those who have more food than most of us, and those who have less
    More,
    Less,
}
/// What it is about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub enum What {
    #[default]
    Any,
    /// what grows and runs wild where we live
    Wild,
    /// ground to sow where we live
    Ground,
    Thing(DesignId),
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
    /// what the first one says goes, or what most of us want
    Obey,
    /// what is around us is for us, not for strangers
    Keep,
    /// come together in one place, to talk and swap
    Meet,
    /// work together on things that others give something for
    Make,
    /// do not show strangers how things are made
    Hush,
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
    /// to each as much as they put in
    Fair,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, PartialOrd, Ord)]
pub struct Rule {
    pub when: When,
    pub who: Who,
    pub act: Do,
    pub much: Much,
    pub whom: Who,
    pub what: What,
}

/// Which places are taken, one bit for each.
#[derive(Clone, Debug, Default)]
pub struct Slots(Vec<u64>);
impl Slots {
    #[inline]
    fn has(&self, x: u32) -> bool {
        self.0.get(x as usize / 64).map_or(false, |b| b >> (x % 64) & 1 == 1)
    }
    /// Was it free until now?
    fn add(&mut self, x: u32) -> bool {
        let i = x as usize / 64;
        if self.0.len() <= i {
            self.0.resize(i + 1, 0);
        }
        let new = !self.has(x);
        self.0[i] |= 1 << (x % 64);
        new
    }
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
    /// hours' worth put into the heap of late
    pub put: f32,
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
    /// the same, for things to pass on to others; those things; food that came in for them, over about a year (hours)
    pub making: f32,
    /// (what, how many, hours of work each took)
    pub goods: Vec<(DesignId, f32, f32)>,
    pub came_in: f32,
    /// part of what they do and leave undone that anyone keeps track of
    pub watched: f32,
    /// squares where most people belong to it
    pub land: Vec<u16>,
    /// hours of keeping watch in the last month
    pub watch: f32,
    /// all hearths in it, those of member groups too
    pub folk: Vec<u32>,
    /// the same once more, only to look up quickly who is in it
    #[serde(skip)]
    pub members: Slots,
    pub might: f32,
    /// where most of them live
    pub sq: u16,
    /// the group it is itself a member of
    pub above: Vec<u32>,
    pub most: u32,
    /// how well members do, compared with others near: hours a year
    pub good: f32,
    /// hours that were given, worked, watched, taught or fought because it had been agreed on, over about the last year (only written down)
    pub did: f32,
}

pub const MOST_RULES: usize = 12;
/// How many groups one can have a place in and still keep in mind what was said where.
const MOST_PACTS: usize = 8;
/// How often someone is seen who helps themselves on ground that others keep, by month.
const CAUGHT: f32 = 0.25;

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
            When::Comes => "when someone new comes to us".to_string(),
            When::Goes => "when one of us leaves us".to_string(),
            When::Dies => "when the last grown one at a hearth dies".to_string(),
        };
        let name = |w: Who| match w {
            Who::Each => "each of us",
            Who::First => "the first one",
            Who::Rest => "all but the first one",
            Who::Doer if self.when == When::Goes => "the one who leaves",
            Who::Doer => "the one who did it",
            Who::Sufferer if self.when == When::Comes => "the one who comes",
            Who::Sufferer if self.when == When::Dies => "what they leave",
            Who::Sufferer => "the one who suffers",
            Who::Dear => "those closest to them",
            Who::Heap => "the common heap",
            Who::Stranger => "strangers",
            Who::More => "whoever has more food than most of us",
            Who::Less => "whoever has less food than most of us",
        };
        let much = match self.much {
            Much::Part(1) => "all there is in store".into(),
            Much::Part(n) => format!("one part in {n} of the store"),
            Much::Same(k) => match k { 1 => "half of what was done".into(), 2 => "as much as was done".into(), 4 => "twice what was done".into(), k => format!("{:.1} times what was done", k as f32 / 2.0) },
            Much::Tens(n) => format!("{} hours", n as u32 * 10),
            Much::Lack => "what is missing".into(),
            Much::Strongest => "the strongest".into(),
            Much::Trusted => "the most trusted".into(),
            Much::Turns => "one after the other".into(),
            Much::Richest => "the one with the most food".into(),
            Much::Fair => "as much as each put in".into(),
        };
        let (who, whom) = (name(self.who), name(self.whom));
        match self.act {
            Do::Leave => format!("{when}, {who} leaves alone what belongs with {whom}"),
            Do::Give => format!("{when}, {who} gives {much} to {whom}{}", if let What::Thing(d) = self.what { format!(", in thing {d}") } else { String::new() }),
            Do::Take => format!("{when}, {who} takes {much} from {}, for {whom}", name(Who::Doer)),
            Do::Hit => format!("{when}, {who} beats the one who did it"),
            Do::DriveOut => format!("{when}, {who} drives out the one who did it"),
            Do::Shun => format!("{when}, {who} has nothing more to do with the one who did it"),
            Do::Come => format!("{when}, {who} stands by {whom} when it comes to blows"),
            Do::Watch => format!("{when}, {who} keeps watch for {whom}, {much}"),
            Do::Work => format!("{when}, {who} works {much} for {whom}"),
            Do::Teach => format!("{when}, {who} shows {whom} how things are made"),
            Do::Name => format!("{when}, {much} becomes the first one"),
            Do::Obey => format!("{when}, what {} goes for {who}", if self.whom == Who::Each { "most of us want" } else { "the first one says" }),
            Do::Keep => format!("{when}, {who} keeps {} for us", if self.what == What::Ground { "the ground around us" } else { "what grows wild around us" }),
            Do::Meet => format!("{when}, {who} comes to one place to talk and swap{}", if self.whom == Who::Stranger { ", strangers too" } else { "" }),
            Do::Make => format!("{when}, {who} works {much} on things to pass on to others, for the common heap"),
            Do::Hush => format!("{when}, {who} does not show strangers how things are made"),
        }
    }
    /// Does it make any sense at all? (Only that the words fit together, not that it is wise.)
    pub fn fits(&self) -> bool {
        let about_doer = matches!(self.when, When::Harmed | When::Broken | When::Goes);
        let size = matches!(self.much, Much::Part(_) | Much::Same(_) | Much::Tens(_) | Much::Lack);
        // Words about coming, going and dying, and about who has more.
        if self.when == When::Comes && !(self.act == Do::Give || self.act == Do::Teach && self.whom == Who::Sufferer)
            || self.when == When::Dies && !(self.act == Do::Give && self.who == Who::Sufferer && matches!(self.much, Much::Part(_)))
            || self.when == When::Goes && !matches!(self.act, Do::Take | Do::Hit | Do::Shun)
            || self.when == When::Goes && matches!(self.much, Much::Same(_))
            || self.much == Much::Fair && !(self.act == Do::Give && self.who == Who::Heap && self.whom == Who::Each && matches!(self.when, When::Each(_)))
            || matches!(self.whom, Who::More | Who::Less) && self.act != Do::Give
            || matches!(self.who, Who::More | Who::Less) && !matches!(self.act, Do::Give | Do::Work | Do::Make | Do::Watch | Do::Come | Do::Teach)
        {
            return false;
        }
        if matches!(self.who, Who::Heap) && self.act != Do::Give || matches!(self.who, Who::Stranger) {
            return false;
        }
        // Closest to whom? It has to be about someone.
        if (self.who == Who::Dear || self.whom == Who::Dear) && !matches!(self.when, When::Harmed | When::Broken | When::Lacking | When::Dies) {
            return false;
        }
        if (self.who == Who::Doer || self.whom == Who::Doer) && !about_doer || (self.who == Who::Sufferer || self.whom == Who::Sufferer) && !(about_doer && self.when != When::Goes || matches!(self.when, When::Lacking | When::Comes | When::Dies)) || matches!(self.much, Much::Same(_)) && !about_doer || self.much == Much::Lack && self.when != When::Lacking {
            return false;
        }
        match self.act {
            Do::Leave => self.when == When::Always && matches!(self.whom, Who::Each | Who::First | Who::Rest | Who::Stranger | Who::Heap),
            Do::Come => matches!(self.when, When::Always | When::Harmed) && matches!(self.whom, Who::Each | Who::First | Who::Rest | Who::Sufferer),
            Do::Obey => self.when == When::Always && matches!(self.who, Who::Each | Who::Rest) && matches!(self.whom, Who::First | Who::Each) && !(self.who == Who::Rest && self.whom == Who::Each),
            Do::Name => matches!(self.when, When::Each(_)) && !size,
            Do::Give => self.when != When::Always && (size || self.much == Much::Fair) && self.who != self.whom && self.whom != Who::Stranger,
            Do::Take => about_doer && size && !matches!(self.whom, Who::Doer | Who::Stranger) && self.who != Who::Doer,
            Do::Hit | Do::DriveOut | Do::Shun => about_doer && matches!(self.who, Who::Each | Who::First | Who::Rest | Who::Sufferer | Who::Dear),
            Do::Watch => matches!(self.when, When::Each(1)) && matches!(self.much, Much::Tens(_)) && matches!(self.whom, Who::Each | Who::First | Who::Heap),
            Do::Work => matches!(self.when, When::Each(_)) && matches!(self.much, Much::Tens(_)) && matches!(self.whom, Who::First | Who::Heap | Who::Each),
            Do::Teach => matches!(self.when, When::Each(_)) && matches!(self.whom, Who::Each | Who::First | Who::Rest) || self.when == When::Comes,
            Do::Keep => self.when == When::Always && self.what != What::Any && self.who == Who::Each,
            Do::Meet => matches!(self.when, When::Each(_)) && matches!(self.who, Who::Each) && matches!(self.whom, Who::Each | Who::Stranger),
            Do::Make => matches!(self.when, When::Each(_)) && matches!(self.much, Much::Tens(_)) && !matches!(self.who, Who::Doer | Who::Sufferer),
            Do::Hush => self.when == When::Always && matches!(self.who, Who::Each | Who::Rest),
        }
    }
    /// Any sentence at all.
    pub fn any(l: &mut Luck) -> Rule {
        loop {
            let r = Rule { when: some_when(l), who: some_who(l), act: some_do(l), much: some_much(l), whom: some_who(l), what: some_what(l) }.plain();
            if r.fits() {
                return r;
            }
        }
    }
    /// The same sentence with one word changed.
    pub fn other(&self, l: &mut Luck) -> Rule {
        for _ in 0..30 {
            let mut r = *self;
            match l.below(7) {
                6 => r.what = some_what(l),
                0 => r.when = some_when(l),
                1 => r.who = some_who(l),
                2 => r.whom = some_who(l),
                3 => r.act = some_do(l),
                _ => r.much = match r.much {
                    Much::Part(n) => Much::Part(if l.chance(0.5) { (n as u32 * 3 / 2).max(n as u32 + 1).min(40) as u8 } else { (n * 2 / 3).max(1) }),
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
        match (self.act, self.what) {
            (Do::Keep, What::Wild | What::Ground) => {}
            (Do::Keep, _) => self.what = What::Wild,
            (Do::Give, What::Thing(_)) if self.who != Who::Heap && matches!(self.when, When::Each(_) | When::Comes) && matches!(self.much, Much::Tens(_)) => {}
            _ => self.what = What::Any,
        }
        match self.act {
            Do::Keep => {
                self.much = Much::Lack.for_nothing();
                self.who = Who::Each;
                self.whom = Who::Stranger;
            }
            Do::Hush => {
                self.much = Much::Lack.for_nothing();
                self.whom = Who::Stranger;
            }
            Do::Meet => {
                self.much = Much::Lack.for_nothing();
                self.who = Who::Each;
            }
            Do::Make => self.whom = Who::Heap,
            Do::Leave | Do::Come | Do::Teach => self.much = Much::Lack.for_nothing(),
            Do::Hit | Do::DriveOut | Do::Shun => {
                self.much = Much::Lack.for_nothing();
                self.whom = Who::Doer;
            }
            Do::Obey => {
                self.much = Much::Lack.for_nothing();
                if self.whom != Who::Each {
                    self.whom = Who::First;
                }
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
fn some_what(l: &mut Luck) -> What {
    [What::Any, What::Wild, What::Ground][l.below(3)]
}
fn some_when(l: &mut Luck) -> When {
    match l.below(9) {
        6 => When::Comes,
        7 => When::Goes,
        8 => When::Dies,
        0 => When::Always,
        1 => When::Each(12),
        2 => When::Each(1),
        3 => When::Harmed,
        4 => When::Broken,
        _ => When::Lacking,
    }
}
fn some_who(l: &mut Luck) -> Who {
    [Who::Each, Who::Each, Who::First, Who::Rest, Who::Doer, Who::Sufferer, Who::Dear, Who::Heap, Who::Stranger, Who::More, Who::Less][l.below(11)]
}
fn some_do(l: &mut Luck) -> Do {
    [Do::Leave, Do::Give, Do::Take, Do::Hit, Do::DriveOut, Do::Shun, Do::Come, Do::Watch, Do::Work, Do::Teach, Do::Name, Do::Obey, Do::Keep, Do::Meet, Do::Make, Do::Hush][l.below(16)]
}
fn some_much(l: &mut Luck) -> Much {
    match l.below(9) {
        8 => Much::Fair,
        0 | 1 => Much::Part([1, 2, 3, 5, 10, 20][l.below(6)]),
        2 => Much::Same(1 + l.below(6) as u8),
        3 | 4 => Much::Tens(1 + l.below(8) as u8),
        5 => Much::Lack,
        _ => [Much::Strongest, Much::Trusted, Much::Turns, Much::Richest][l.below(4)],
    }
}

impl Pact {
    /// More of a thing in the common heap, and what one of them took to make.
    fn lay_in(&mut self, d: DesignId, q: f32, hours: f32) {
        match self.goods.iter_mut().find(|g| g.0 == d) {
            Some(g) => {
                g.2 = (g.2 * g.1 + hours * q) / (g.1 + q).max(1e-3);
                g.1 += q;
            }
            None => self.goods.push((d, q, hours)),
        }
    }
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
        debug_assert_eq!(self.members.has(slot), self.folk.contains(&slot));
        self.members.has(slot)
    }
    /// Notes down anew who is in it (after loading).
    pub(crate) fn note_members(&mut self) {
        self.members = Slots::default();
        for &x in &self.folk {
            self.members.add(x);
        }
    }
}

/// Do these sentences speak of one who is first?
pub fn needs_first(rules: &[Rule]) -> bool {
    rules.iter().any(|r| r.who == Who::First || r.whom == Who::First || r.who == Who::Rest || r.whom == Who::Rest)
}

/// Said twice with another number is said once: the later word holds.
pub fn settle(rules: &mut Vec<Rule>) {
    let key = |r: &Rule| (r.when, r.who, r.act, r.whom, matches!(r.what, What::Ground), r.much == Much::Fair);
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
    /// part of them who have less food than I
    above: f32,
    /// am I one of them already?
    known: bool,
    /// how many of them stand close to me
    kin: f32,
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
        while i < out.len() && out.len() < 64 {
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
            Who::Each => p.holds(slot),
            Who::First => self.is_first(p, slot),
            Who::Rest => p.holds(slot) && !self.is_first(p, slot),
            Who::Stranger => !p.holds(slot),
            _ => false,
        }
    }
    /// Is this hearth the first one, or in the group that is first?
    pub fn is_first(&self, p: &Pact, slot: u32) -> bool {
        match p.first.and_then(|f| p.who.get(f as usize)) {
            Some(m) if m.group => self.pacts[m.slot as usize].holds(slot),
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
            // From far away they come less easily.
            let much = (p.might / h.might.max(0.5) / (1.0 + self.land.km(p.sq as usize, h.sq as usize) / 40.0)).min(3.0) / 3.0;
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
    /// Those who said they would stand by this hearth, how strong they are, and in which group they said so in which sentence.
    /// When it is attacked (not `out`), only those can help who are there within some four hours on foot. When it goes out to take, there is time.
    pub(crate) fn called(&self, slot: u32, against: u32, out: bool) -> Vec<(u32, f32, u32, usize)> {
        let h = &self.hearths[slot as usize];
        let mut list: Vec<(u32, f32, u32, usize)> = vec![];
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
                    if x != slot && o.alive && self.covers(p, r.who, x) && !list.iter().any(|y| y.0 == x) {
                        let km = self.land.km(o.sq as usize, h.sq as usize);
                        if out || km < 16.0 {
                            list.push((x, o.might * t / (1.0 + km / 60.0), a, i));
                        }
                    }
                }
            }
        }
        list
    }
    pub(crate) fn sworn(&self, slot: u32, against: u32, out: bool) -> Vec<(u32, f32)> {
        self.called(slot, against, out).into_iter().map(|x| (x.0, x.1)).collect()
    }

    // ---------- how it is lived ----------

    /// One month of all groups.
    pub(crate) fn groups(&mut self, m: usize) {
        for i in 0..self.pacts.len() as u32 {
            if self.pacts[i as usize].alive {
                self.look_after(i);
            }
        }
        self.claim = vec![Default::default(); self.here.len()];
        for i in 0..self.pacts.len() as u32 {
            let p = &self.pacts[i as usize];
            for (n, what) in [What::Wild, What::Ground].into_iter().enumerate() {
                if p.alive && p.rules.iter().any(|r| r.act == Do::Keep && r.what == what) {
                    for &s in &p.land {
                        self.claim[s as usize][n].push(i);
                    }
                }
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
        let mut homes: std::collections::BTreeMap<u16, u32> = Default::default();
        for &x in &p.folk {
            *homes.entry(self.hearths[x as usize].sq).or_default() += 1;
        }
        p.who.retain(|m| {
            let stays = if m.group {
                let g = &self.pacts[m.slot as usize];
                g.alive && g.id == m.id
            } else {
                let h = &self.hearths[m.slot as usize];
                // Whoever lives a day's walk from all the others never sees them any more.
                h.alive && h.id == m.id && (self.land.km(h.sq as usize, p.sq as usize) < 45.0 || homes.iter().any(|(&s, &n)| (s != h.sq || n > 1) && self.land.km(h.sq as usize, s as usize) < 20.0))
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
        p.members.0.clear();
        for m in &p.who {
            if m.group {
                for &x in &self.pacts[m.slot as usize].folk {
                    if self.hearths[x as usize].alive && p.members.add(x) {
                        p.folk.push(x);
                    }
                }
            } else if p.members.add(m.slot) {
                p.folk.push(m.slot);
            }
        }
        p.might = p.folk.iter().map(|&x| self.hearths[x as usize].might).sum();
        for m in &mut p.who {
            m.put *= 0.96;
        }
        p.came_in *= 1.0 - 1.0 / 12.0;
        p.did *= 1.0 - 1.0 / 12.0;
        p.goods.retain(|g| g.1 > 0.05);
        p.most = p.most.max(p.folk.len() as u32);
        // Nobody can keep hundreds of others in mind one by one: who gave, who did not. Marks help.
        let (signs, know, who) = p.folk.iter().map(|&x| &self.hearths[x as usize]).map(|h| (h.signs, h.facts, h.slot)).fold((0.0f32, 0, NOBODY), |a, b| if b.0 > a.0 { b } else { a });
        let say = crate::marks::can_say(signs, know);
        p.watched = (60.0 * (1.0 + 2.0 * say[0] + 9.0 * say[1] + 20.0 * say[2]) / p.who.len().max(1) as f32).min(1.0);
        if who != NOBODY && p.who.len() > 60 {
            // Whoever keeps the marks for all has work with it.
            let h = &mut self.hearths[who as usize];
            h.free -= (0.1 * p.who.len() as f32).min(0.6 * h.free.max(0.0));
        }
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
        p.land = at.iter().filter(|x| *x.1 >= 2 && *x.1 as usize * 2 > self.here[*x.0 as usize].len()).map(|x| *x.0).collect();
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
            // What was said for a case that never comes up is forgotten within a generation, unless it stands written somewhere.
            let mut l = self.luck(p.id as u64, 15);
            for n in (0..p.rules.len()).rev() {
                if p.rules[n].when != When::Always && p.kept[n][0] + p.kept[n][1] < 0.01 && l.chance(0.05 * (1.0 - 0.9 * say[2])) {
                    p.rules.remove(n);
                    p.kept.remove(n);
                }
            }
        }
        let over = p.who.len() < 2 || p.rules.is_empty();
        if over {
            // What was in the common heap lies there. Those who put it there know of it first.
            let near: Vec<(u32, u32, f32)> = p.folk.iter().map(|&x| (x, self.hearths[x as usize].id, 1.0)).collect();
            let gear = p.gear.iter().map(|g| Item { d: g.d, n: g.n, got: 0.0 }).chain(p.goods.iter().map(|g| Item { d: g.0, n: g.1, got: 0.0 })).collect();
            self.first_come(p.sq as usize, crate::step::Loose { food: std::mem::take(&mut p.food), gear, from: p.id, ..Default::default() }, &near);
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
            Who::Dear if sufferer != NOBODY || doer != NOBODY => {
                let h = &self.hearths[if sufferer != NOBODY { sufferer } else { doer } as usize];
                let mut v: Vec<(f32, u32)> = h.ties.iter().filter(|t| t.fond > 0.5 && { let o = &self.hearths[t.slot as usize]; o.alive && o.id == t.id }).map(|t| (t.fond, t.slot)).collect();
                v.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
                v.into_iter().take(3).map(|x| x.1).collect()
            }
            Who::More | Who::Less => {
                let mut v: Vec<(f32, u32)> = p.folk.iter().filter(|&&x| self.hearths[x as usize].alive).map(|&x| (self.hearths[x as usize].months_of_food(), x)).collect();
                v.sort_unstable_by(|a, b| b.partial_cmp(a).unwrap());
                let half = v.len() / 2;
                if who == Who::More { v.truncate(half) } else { v.drain(..v.len() - half); }
                v.into_iter().map(|x| x.1).collect()
            }
            _ => vec![],
        }
    }

    /// The group that keeps the wild food (0) or the ground (1) here for itself, if this hearth is not in it.
    pub(crate) fn kept_from(&self, h: &Hearth, sq: usize, n: usize) -> u32 {
        // If several say so, the strongest of them matters most.
        let mut best = (0.0f32, NOBODY);
        for &g in &self.claim[sq][n] {
            let p = &self.pacts[g as usize];
            if p.might >= best.0 && !h.pacts.contains(&g) && !p.holds(h.slot) {
                best = (p.might, g);
            }
        }
        best.1
    }
    /// How much dearer it feels to take what a group keeps for itself: by how it goes for those who are caught.
    pub(crate) fn nerve(&self, h: &Hearth, sq: usize, n: usize) -> f32 {
        let g = self.kept_from(h, sq, n);
        if g == NOBODY {
            return 1.0;
        }
        let p = &self.pacts[g as usize];
        let much = (p.might / h.might.max(0.5) / 3.0).min(1.0);
        let mut fine = 0.0;
        for (i, r) in p.rules.iter().enumerate() {
            if r.when == When::Harmed {
                fine += p.trust_in(i) * much * match r.act {
                    Do::Take => match r.much { Much::Same(k) => 10.0 * k as f32, Much::Part(n) => 200.0 / n as f32, Much::Tens(n) => 10.0 * n as f32, _ => 20.0 },
                    Do::Hit => 80.0,
                    Do::Shun => 15.0,
                    _ => 0.0,
                };
            }
        }
        1.0 + (0.05 * much + CAUGHT * fine / 40.0).min(4.0)
    }
    /// Someone helped themselves to what others keep. Now and then they are seen.
    pub(crate) fn cross(&mut self, h: &Hearth, sq: usize, n: usize, hours: f32, l: &mut Luck) {
        let g = self.kept_from(h, sq, n);
        if g == NOBODY || !l.chance(CAUGHT) {
            return;
        }
        let Some(&to) = l.pick(&self.pacts[g as usize].folk) else { return };
        let id = self.hearths[to as usize].id;
        self.log.now.crossed += 1;
        self.crossed.push(crate::force::Deed { harm: crate::force::Harm::Crossed, doer: (h.slot, h.id), to: (to, id), hours, seen: true, settled: 0.0 });
    }
    /// For tests: all groups end. How many would stand by this hearth? Does this hearth keep from that one how things are made?
    pub fn disband(&mut self) {
        for i in 0..self.pacts.len() as u32 {
            if self.pacts[i as usize].alive {
                self.pacts[i as usize].alive = false;
                self.forget_group(i);
            }
        }
    }
    /// For tests: all groups made of groups end. How many were there?
    pub fn disband_over(&mut self) -> u32 {
        let mut n = 0;
        for i in 0..self.pacts.len() as u32 {
            if self.pacts[i as usize].alive && self.pacts[i as usize].who.iter().any(|m| m.group) {
                self.pacts[i as usize].alive = false;
                self.forget_group(i);
                n += 1;
            }
        }
        n
    }
    pub fn sworn_to(&self, slot: u32) -> usize {
        self.sworn(slot, NOBODY, true).len()
    }
    pub fn keeps_quiet(&self, x: u32, from: u32) -> bool {
        self.hushes(&self.hearths[x as usize], x, from)
    }
    /// Does `o` keep from `h` how things are made?
    pub(crate) fn hushes(&self, o: &Hearth, os: u32, hs: u32) -> bool {
        o.pacts.iter().any(|&g| { let p = &self.pacts[g as usize]; !p.holds(hs) && p.rules.iter().any(|r| r.act == Do::Hush && (r.who == Who::Each || !self.is_first(p, os))) })
    }
    /// When someone comes to a group or leaves it.
    fn at_the_door(&mut self, i: u32, slot: u32, when: When) {
        let mut p = std::mem::take(&mut self.pacts[i as usize]);
        let mut l = self.luck(p.id as u64 ^ (slot as u64) << 32, 13);
        let m = self.month.rem_euclid(12) as usize;
        for n in 0..p.rules.len() {
            if n < p.rules.len() && p.rules[n].when == when {
                let (doer, about) = if when == When::Goes { (slot, NOBODY) } else { (NOBODY, slot) };
                self.act_on(&mut p, n, doer, about, 30.0, m, &mut l, &mut vec![]);
            }
        }
        self.pacts[i as usize] = p;
    }
    /// The last grown one at this hearth is dead. Was anything said about what they leave?
    pub(crate) fn what_they_leave(&mut self, slot: u32) {
        for i in self.hearths[slot as usize].pacts.clone() {
            if !self.pacts[i as usize].rules.iter().any(|r| r.when == When::Dies) {
                continue;
            }
            let mut p = std::mem::take(&mut self.pacts[i as usize]);
            for n in 0..p.rules.len() {
                let r = p.rules[n];
                let (When::Dies, Much::Part(k)) = (r.when, r.much) else { continue };
                let to: Vec<u32> = self.some_of(&p, r.whom, NOBODY, slot).into_iter().filter(|&x| x != slot && self.hearths[x as usize].alive).collect();
                if to.is_empty() && r.whom != Who::Heap {
                    continue;
                }
                let part = 1.0 / k as f32;
                for f in 0..FOODS {
                    let q = self.hearths[slot as usize].food[f] * part;
                    self.hearths[slot as usize].food[f] -= q;
                    if r.whom == Who::Heap { p.food[f] += q } else { for &y in &to { self.hearths[y as usize].food[f] += q / to.len() as f32 } }
                }
                // Of the things, every so-manieth one.
                let things: Vec<(DesignId, f32)> = self.hearths[slot as usize].gear.iter().map(|g| (g.d, g.n)).collect();
                for (j, (d, q)) in things.into_iter().enumerate() {
                    if j % k as usize == 0 && q >= 0.5 {
                        self.hearths[slot as usize].take_gear(d, q);
                        if r.whom == Who::Heap { let c = self.hearths[slot as usize].cost_of(d).min(100.0); p.lay_in(d, q, c) } else { self.hearths[to[j / k as usize % to.len()] as usize].give_gear(d, q) }
                    }
                }
                p.kept[n][0] += 1.0;
            }
            self.pacts[i as usize] = p;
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
            // What has been got back or paid for makes nobody angry any more.
            let left = d.hours - d.settled;
            if d.settled > 0.0 && left < 0.1 * d.hours {
                continue;
            }
            wrongs.push((d.doer.0, d.to.0, left, inside && broke));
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
        if self.pacts[i as usize].making > 0.0 || !self.pacts[i as usize].goods.is_empty() {
            self.make_together(i, m);
        }
        self.build(i, m);
    }

    /// Would this hearth rather do it than live with what follows?
    pub(crate) fn will(&self, p: &Pact, x: u32, cost: f32) -> bool {
        if self.knobs.willing {
            return true;
        }
        let h = &self.hearths[x as usize];
        // What it means to be in this: what it has brought so far, and what happens to those who fail.
        let me = p.who.iter().find(|m| !m.group && m.slot == x);
        let worth = me.map_or(10.0, |m| (m.tally + (m.hurt - h.hurt)).max(0.0));
        let much = (p.might / h.might.max(0.5) / 3.0).min(1.0);
        let mut follows = 12.0 * h.honest + p.watched * follows(&p.rules, &|i| p.trust_in(i), much, cost, worth);
        if p.forced {
            follows += 60.0 * much;
        }
        cost < follows + 0.1 * worth
    }
    fn tally(&mut self, p: &mut Pact, x: u32, hours: f32) {
        p.did += hours.max(0.0);
        // Averaged over about three years, as hours a year.
        for m in &mut p.who {
            if !m.group && m.slot == x || m.group && self.pacts[m.slot as usize].holds(x) {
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
            let fair0: f32 = to.first().map_or(0.0, |&x| p.food.iter().zip(&self.hearths[x as usize].ready).map(|(f, r)| f * r.kcal).sum());
            for x in to {
                let km = self.way_to(x, p.sq);
                let h = &mut self.hearths[x as usize];
                let all: f32 = p.food.iter().zip(&h.ready).map(|(f, r)| f * r.kcal).sum();
                if all < 1000.0 {
                    // Nothing there to give. Before anything was due to come in, nobody is to blame.
                    let waiting = p.rules.iter().zip(&p.kept).any(|(r, k)| r.whom == Who::Heap && k[0] + k[1] == 0.0);
                    p.kept[n][1] += (r.much != Much::Fair && !waiting) as i32 as f32;
                    break;
                }
                let need = 66_000.0 * h.mouths;
                let kcal = match r.much {
                    Much::Fair => {
                        let sum: f32 = p.who.iter().map(|m| m.put).sum();
                        let mine: f32 = p.who.iter().map(|m| if m.group { let f = &self.pacts[m.slot as usize].folk; if f.contains(&x) { m.put / f.len() as f32 } else { 0.0 } } else if m.slot == x { m.put } else { 0.0 }).sum();
                        fair0 * 0.9 * mine / sum.max(0.1)
                    }
                    Much::Lack => need * (1.0 - h.fed + 0.3),
                    Much::Part(k) => all / k as f32,
                    Much::Tens(k) => k as f32 * 10.0 * 1000.0 / h.lean[m].max(0.1),
                    Much::Same(k) => k as f32 * 0.5 * hours * 1000.0 / h.lean[m].max(0.1),
                    _ => 0.0,
                }.min(all);
                // They have to come and carry it home.
                let kg = kcal / all * p.food.iter().sum::<f32>();
                let hours = 0.5 * km + kg * km / h.speed[Task::Haul as usize].max(HANDS[Task::Haul as usize]) * h.ease_carry();
                let part = kcal / all * (h.free.max(0.0) / hours.max(0.01)).min(1.0);
                h.free -= hours * part * all / kcal.max(1.0);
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
            Do::Give if matches!((r.what, r.much), (What::Thing(_), Much::Tens(_))) => {
                let (What::Thing(d), Much::Tens(k)) = (r.what, r.much) else { return };
                let to: Vec<u32> = self.some_of(p, r.whom, doer, sufferer).into_iter().filter(|&y| alive(self, y)).collect();
                for x in actors {
                    let mut h = std::mem::take(&mut self.hearths[x as usize]);
                    let (cost, known) = (h.cost_of(d), h.would_bring(d).unwrap_or(0.0));
                    let each = cost.min(if known > 0.0 { known } else { FAR }).max(0.02);
                    let v = k as f32 * 10.0;
                    let q = if self.n.t.is_bulk(d) { v / each } else { (v / each + l.unit()).floor() };
                    let have = h.has(d);
                    let make = (q - have).max(0.0);
                    let can = q > 0.0 && q < 1e5 && (make == 0.0 || cost < FAR && make * cost < h.free.max(0.0));
                    if can && self.leaves(&h, d, make.max(0.01), true).is_empty() | (make == 0.0) {
                        if make > 0.0 {
                            let mut tr = crate::step::Traces::default();
                            self.made_by(&mut h, d, make, &mut tr);
                            h.give_gear(d, make);
                            h.free -= make * cost;
                        }
                        self.hearths[x as usize] = h;
                        let way = self.bring(x, if r.whom == Who::Heap { p.sq } else { to.first().map_or(p.sq, |&y| self.hearths[y as usize].sq) }, q * self.n.t.get(d).can.kg);
                        if way > self.hearths[x as usize].free.max(0.0) + 5.0 {
                            p.kept[n][1] += 0.5;
                            continue;
                        }
                        if !self.will(p, x, v + way) {
                            self.failed(p, n, x, to.first().copied().unwrap_or(NOBODY), v, wrongs);
                            continue;
                        }
                        self.hearths[x as usize].free -= way;
                        self.hearths[x as usize].take_gear(d, q);
                        self.hearths[x as usize].learn_passed(d, v / q, 0.5);
                        if r.whom == Who::Heap {
                            p.lay_in(d, q, v / q);
                            self.put_in(p, x, v);
                        } else if let Some(&y) = l.pick(&to) {
                            self.hearths[y as usize].give_gear(d, q);
                            self.hearths[y as usize].learn_passed(d, v / q, 0.3);
                            self.tally(p, y, v);
                        }
                        self.tally(p, x, -v);
                        p.kept[n][0] += 1.0;
                    } else {
                        self.hearths[x as usize] = h;
                        p.kept[n][1] += 0.5;
                    }
                }
            }
            Do::Give => {
                // Who has more and who has less only changes once someone really gave something. (Working it out
                // anew for each one who gives took most of the time in large groups.)
                let lasts = matches!(r.whom, Who::Each | Who::Rest | Who::More | Who::Less);
                let mut known: Option<Vec<u32>> = None;
                for x in actors {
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
                    let all = known.take().unwrap_or_else(|| self.some_of(p, r.whom, doer, sufferer).into_iter().filter(|&y| alive(self, y)).collect());
                    let to: Vec<u32> = all.iter().copied().filter(|&y| y != x).collect();
                    if lasts {
                        known = Some(all);
                    }
                    if to.is_empty() && r.whom != Who::Heap {
                        continue;
                    }
                    let h = &self.hearths[x as usize];
                    // Nothing gets there by itself.
                    let kg = (v.min(can) / store.max(0.1)).min(0.7) * h.food.iter().sum::<f32>();
                    let most = self.hearths[x as usize].free.max(0.0) + 5.0;
                    let way = if r.whom == Who::Heap { self.bring(x, p.sq, kg) } else {
                        let mut way = 0.0;
                        for &y in &to {
                            way += self.bring(x, self.hearths[y as usize].sq, kg / to.len() as f32);
                            if way > most {
                                break;
                            }
                        }
                        way
                    };
                    if way > most {
                        p.kept[n][1] += 0.5;
                        continue;
                    }
                    if can < v * 0.5 || !self.will(p, x, v.min(can) + way) {
                        if can >= v * 0.5 {
                            self.failed(p, n, x, to.first().copied().unwrap_or(NOBODY), v, wrongs);
                        }
                        continue;
                    }
                    known = None;
                    self.hearths[x as usize].free -= way;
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
                    if r.whom == Who::Heap {
                        self.put_in(p, x, v.min(can));
                    }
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
            Do::Work | Do::Watch | Do::Make => {
                let Much::Tens(k) = r.much else { return };
                for x in actors {
                    let want = k as f32 * 10.0;
                    let way = 0.5 * self.way_to(x, p.sq);
                    let h = &self.hearths[x as usize];
                    let can = (h.free - way).max(0.0);
                    let cost = (want + way) * (1.0 - 0.7 * h.spare.clamp(0.0, 1.0));
                    if can < want * 0.5 || !self.will(p, x, cost) {
                        if can >= want * 0.5 {
                            self.failed(p, n, x, NOBODY, cost, wrongs);
                        }
                        continue;
                    }
                    let q = want.min(can);
                    self.hearths[x as usize].free -= q + way;
                    self.tally(p, x, -cost);
                    if r.act == Do::Watch {
                        p.watch += q;
                        p.did += q;
                    } else if r.act == Do::Make {
                        p.making += q;
                        self.put_in(p, x, q);
                    } else if r.whom == Who::First {
                        if let Some(&y) = self.some_of(p, Who::First, NOBODY, NOBODY).first() {
                            self.hearths[y as usize].helped += q;
                            self.tally(p, y, q * 0.8);
                        }
                    } else {
                        p.hours += q;
                        self.put_in(p, x, q);
                    }
                    p.kept[n][0] += 1.0;
                }
            }
            Do::Take | Do::Hit | Do::DriveOut => {
                if !alive(self, doer) {
                    return;
                }
                let there = self.hearths[doer as usize].sq;
                let mut goes: Vec<u32> = actors.into_iter().filter(|&x| x != doer && self.will(p, x, 4.0 + 0.5 * self.way_to(x, there))).collect();
                if goes.is_empty() {
                    p.kept[n][1] += 1.0;
                    return;
                }
                let theirs = self.hearths[doer as usize].might + self.friends_at_hand(doer, goes[0]).iter().filter(|x| !p.holds(x.0)).map(|x| x.1).sum::<f32>();
                let bold = self.boldest(&self.hearths[doer as usize]);
                let might = |w: &World, v: &[u32]| v.iter().map(|&x| w.hearths[x as usize].might).sum::<f32>();
                let mut ours = might(self, &goes);
                if ours < theirs * (0.4 + 1.2 * bold) {
                    // It will come to blows. Each of them thinks of what that may cost them.
                    let danger = crate::force::peril(goes.len(), theirs * theirs / (ours * ours + theirs * theirs).max(1e-6));
                    goes.retain(|&x| { let h = &self.hearths[x as usize]; self.will(p, x, 4.0 + 0.5 * self.way_to(x, there) + h.hands * danger * (1.5 - self.boldest(h))) });
                    if goes.is_empty() {
                        p.kept[n][1] += 1.0;
                        return;
                    }
                    ours = might(self, &goes);
                }
                let mut won = true;
                if ours < theirs * (0.4 + 1.2 * bold) {
                    let r = self.clash(&goes, &[doer], ours, theirs, l);
                    won = r.0;
                }
                p.kept[n][if won { 0 } else { 1 }] += 1.0;
                p.did += goes.iter().map(|&x| 4.0 + 0.5 * self.way_to(x, there)).sum::<f32>();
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
                                let got = self.seize(y, doer, v / to.len() as f32, 100.0, l);
                                self.tally(p, y, got.won);
                                cost += got.lost;
                            }
                        }
                    }
                    Do::Hit => {
                        // Most likely it was the boldest one there.
                        if let Some(i) = self.hearths[doer as usize].who.iter().copied().filter(|&i| self.month - self.people[i as usize].born > 168).max_by(|&a, &b| self.people[a as usize].bold.total_cmp(&self.people[b as usize].bold)) {
                            let q = &mut self.people[i as usize];
                            q.health = (q.health - 0.3).max(0.05);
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
                h.fear += 0.3 * ((cost / hours.max(3.0)).min(10.0) - h.fear);
                h.feel(goes[0], id, -0.1, -0.05, month);
                self.log.now.punished += 1;
                if let Some(d) = self.deeds.iter_mut().find(|d| d.doer.0 == doer && d.to.0 == sufferer && d.settled < 0.9 * d.hours) {
                    d.settled += cost;
                }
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
                self.hearths[doer as usize].fear += 0.2;
                self.log.now.punished += 1;
            }
            Do::Teach => {
                let to = self.some_of(p, r.whom, doer, sufferer);
                for x in actors {
                    let Some(&y) = l.pick(&to) else { return };
                    let way = 2.0 + 0.5 * self.way_to(x, self.hearths[y as usize].sq);
                    if x == y || !alive(self, y) || self.hearths[x as usize].free < way {
                        continue;
                    }
                    self.hearths[x as usize].free -= way;
                    p.did += way;
                    let h = std::mem::take(&mut self.hearths[x as usize]);
                    let mut o = std::mem::take(&mut self.hearths[y as usize]);
                    self.look_and_copy(&mut o, &h, None, l, 2.0);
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
            Do::Meet => {
                // They come to where most of them live. Strangers come too if they may and want to.
                let near = |w: &World, x: u32| w.land.km(w.hearths[x as usize].sq as usize, p.sq as usize);
                let mut list: Vec<u32> = actors.into_iter().filter(|&x| self.hearths[x as usize].free > 5.0 + 0.5 * near(self, x)).collect();
                if r.whom == Who::Stranger {
                    for s in std::iter::once(p.sq as usize).chain(self.land.near(p.sq as usize)).collect::<Vec<_>>() {
                        for &x in &self.here[s] {
                            if !p.holds(x) && self.hearths[x as usize].free > 5.0 && l.chance(0.5) {
                                list.push(x);
                            }
                        }
                    }
                }
                if list.len() < 3 {
                    return;
                }
                for &x in &list {
                    let km = near(self, x);
                    let h = &mut self.hearths[x as usize];
                    h.free -= (2.0 + 0.5 * km).min(h.free);
                }
                for i in 0..list.len() {
                    for _ in 0..2 {
                        let o = list[l.below(list.len())];
                        if o != list[i] && alive(self, o) && alive(self, list[i]) {
                            self.meet_with(list[i], o, None, l);
                        }
                    }
                }
                self.log.now.came += list.len() as u32;
                p.kept[n][0] += 1.0;
            }
            Do::Leave | Do::Come | Do::Obey | Do::Keep | Do::Hush => {}
        }
    }
    fn way_to(&self, x: u32, to: u16) -> f32 {
        let sq = self.hearths[x as usize].sq;
        if sq == to { 0.0 } else { self.land.km(sq as usize, to as usize) }
    }
    /// Hours to walk there and back with so many kg.
    fn bring(&self, x: u32, to: u16, kg: f32) -> f32 {
        let km = self.way_to(x, to);
        0.5 * km + if km > 0.0 { self.carry(&self.hearths[x as usize], to, kg) } else { 0.0 }
    }
    /// What someone put into the heap is remembered.
    fn put_in(&mut self, p: &mut Pact, x: u32, hours: f32) {
        p.did += hours;
        for m in &mut p.who {
            if !m.group && m.slot == x || m.group && self.pacts[m.slot as usize].holds(x) {
                m.put += hours;
            }
        }
    }

    /// The hours they gave for it go into things that others give much for. What comes in for them goes to the heap.
    fn make_together(&mut self, i: u32, m: usize) {
        let mut p = std::mem::take(&mut self.pacts[i as usize]);
        let mut l = self.luck(p.id as u64, 14);
        let squares: Vec<usize> = std::iter::once(p.sq as usize).chain(self.land.near(p.sq as usize)).filter(|&s| !self.here[s].is_empty()).collect();
        if p.making > 60.0 {
            // They look round: what do people here lack, and who of us makes that with the least work?
            let makers: Vec<u32> = (0..5).filter_map(|_| l.pick(&p.folk).copied()).collect();
            let mut lacks: std::collections::BTreeMap<DesignId, (f32, f32)> = Default::default();
            for _ in 0..24 {
                let Some(&s) = l.pick(&squares) else { break };
                let x = self.here[s][l.below(self.here[s].len())];
                let h = &self.hearths[x as usize];
                if !h.alive {
                    continue;
                }
                for (d, n) in h.plan.wish.iter().map(|w| (w.d, w.n.max(1.0))).chain(h.passed.iter().map(|y| (y.d, 1.0))) {
                    let v = self.worth(h, crate::deal::Good::Thing(d), m);
                    if v > 0.0 {
                        let e = lacks.entry(d).or_default();
                        e.0 += v * n;
                        e.1 += n;
                    }
                }
            }
            // The most hours' worth over and above the work.
            let mut best = (0.0f32, NOBODY, 0u32, 0.0f32, 0.0f32);
            for (&d, &(v, n)) in &lacks {
                for &x in &makers {
                    let h = &self.hearths[x as usize];
                    if let Ok(j) = h.plan.cost.binary_search_by_key(&d, |c| c.d) {
                        let c = h.plan.cost[j];
                        let lying = p.goods.iter().find(|g| g.0 == d).map_or(0.0, |g| g.1);
                        let open = (1.5 * n - lying).max(0.0).min(0.85 * p.making / c.hours.max(0.02));
                        let over = (v / n - 1.15 * c.hours) * open;
                        if c.idea < BOUGHT && c.hours > 0.02 && over > best.0 {
                            best = (over, x, d, c.hours, open);
                        }
                    }
                }
            }
            if best.1 != NOBODY {
                // Whoever knows it best leads, the others help: a little slower than doing it alone.
                let q = if self.n.t.is_bulk(best.2) { best.4 } else { best.4.floor() };
                let mut h = std::mem::take(&mut self.hearths[best.1 as usize]);
                if q > 0.0 && self.leaves(&h, best.2, q, true).is_empty() {
                    let mut tr = crate::step::Traces::default();
                    self.made_by(&mut h, best.2, q, &mut tr);
                    p.lay_in(best.2, q, best.3 / 0.85);
                    let hours = q * best.3 / 0.85;
                    self.log.now.made_together += hours;
                    p.making -= hours.min(p.making);
                }
                self.hearths[best.1 as usize] = h;
            }
            p.making = p.making.min(2000.0);
        }
        // One of them goes round with the things.
        if !p.goods.is_empty() {
            let mouth = match p.first.and_then(|f| p.who.get(f as usize)) { Some(x) => self.mouth_of(x), None => l.pick(&p.folk).copied().unwrap_or(NOBODY) };
            for _ in 0..(6 + p.folk.len()).min(60) {
                if p.goods.is_empty() || mouth == NOBODY || !self.hearths[mouth as usize].alive {
                    break;
                }
                let Some(&s) = l.pick(&squares) else { break };
                let x = self.here[s][l.below(self.here[s].len())];
                if x == mouth || !self.hearths[x as usize].alive {
                    continue;
                }
                let o = std::mem::take(&mut self.hearths[mouth as usize]);
                let mut h = std::mem::take(&mut self.hearths[x as usize]);
                // They look at all there is and take what they lack most.
                let mut pick = (0.0f32, usize::MAX, 0.0f32, 0.0f32, 0.0f32);
                for (j, &(d, have, took)) in p.goods.iter().enumerate() {
                    let worth = self.worth(&h, crate::deal::Good::Thing(d), m);
                    let ask = 1.1 * took.max(0.02);
                    let wish = h.plan.wish.iter().find(|w| w.d == d).map_or(1.0, |w| w.n).max(1.0);
                    let q = if self.n.t.is_bulk(d) { wish.min(have) } else { wish.min(have).floor() };
                    if q > 0.0 && ask < FAR && (worth - ask) * q > pick.0 {
                        pick = ((worth - ask) * q, j, q, ask, worth);
                    }
                }
                let (_, j, q, ask, worth) = pick;
                if j != usize::MAX {
                    if let Some(y) = self.best_pay(&h, &o, ask * q, m, false, crate::things::NONE) {
                        let done = y.cost < worth * q && match y.what {
                            crate::deal::Good::Food(f) => { h.food[f as usize] -= y.q; p.food[f as usize] += y.q; true }
                            crate::deal::Good::Thing(e) if h.has(e) >= y.q => {
                                h.take_gear(e, y.q);
                                p.lay_in(e, y.q, ask * q / y.q);
                                true
                            }
                            _ => false,
                        };
                        if done {
                            let d = p.goods[j].0;
                            p.goods[j].1 -= q;
                            h.put_gear(d, q, 1.0);
                            // What they paid in food they can tell others. What was asked in other things says nothing.
                            if let crate::deal::Good::Food(f) = y.what {
                                h.learn_brings(d, y.q * h.ready[f as usize].kcal / 1000.0 / q, 0.5);
                            }
                            p.came_in += ask * q;
                            self.log.now.sold_together += ask * q;
                        }
                    }
                }
                self.hearths[mouth as usize] = o;
                self.hearths[x as usize] = h;
            }
        }
        self.pacts[i as usize] = p;
    }

    /// Someone did not do what was said. Those who suffer by it remember.
    fn failed(&mut self, p: &mut Pact, n: usize, x: u32, to: u32, hours: f32, wrongs: &mut Vec<(u32, u32, f32, bool)>) {
        self.log.now.word_broken += 1;
        if p.watched < 1.0 && !self.luck((x as u64) << 20 ^ p.id as u64 ^ (n as u64) << 50, 41).chance(p.watched) {
            // Among so many nobody saw.
            p.kept[n][1] += 0.3;
            return;
        }
        p.kept[n][1] += 1.0;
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
        self.leave_as(p, false, x);
    }
    /// A hearth, or a whole group, goes out of a group.
    fn leave_as(&mut self, p: &mut Pact, group: bool, x: u32) {
        let head = p.first.and_then(|f| p.who.get(f as usize)).copied();
        p.who.retain(|m| m.group != group || m.slot != x);
        if group {
            let theirs = self.pacts[x as usize].folk.clone();
            p.folk.retain(|y| !theirs.contains(y));
        } else {
            p.folk.retain(|&y| y != x);
        }
        p.note_members();
        p.first = head.and_then(|h| p.who.iter().position(|m| m.group == h.group && m.slot == h.slot && m.id == h.id)).map(|x| x as u32);
        let slot = self.slot_of_group(p.id);
        if group { self.pacts[x as usize].above.retain(|&q| q != slot) } else { self.hearths[x as usize].pacts.retain(|&q| q != slot) }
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
            // Stuff that the one who makes it does not have has to lie at someone's home here.
            let lacks: Vec<(DesignId, f32)> = {
                let h = std::mem::take(&mut self.hearths[maker as usize]);
                let v = self.leaves(&h, d, 1.0, false).into_iter().map(|(x, n)| (x, n - h.has(x))).filter(|x| x.1 > 0.01 * x.1.abs().max(0.01)).collect();
                self.hearths[maker as usize] = h;
                v
            };
            let there = lacks.iter().all(|&(x, n)| slots.iter().filter(|&&s| s != maker).map(|&s| self.hearths[s as usize].has(x)).sum::<f32>() >= n);
            if there && good > [wall, road, ditch][best] {
                if q < cost {
                    // They go on putting work into it.
                    return;
                }
                for (x, mut n) in lacks {
                    for &s in slots.iter().filter(|&&s| s != maker) {
                        let y = self.hearths[s as usize].has(x).min(n);
                        if y > 0.0 {
                            let v = y * self.hearths[s as usize].would_bring(x).unwrap_or(0.0);
                            self.hearths[s as usize].take_gear(x, y);
                            self.hearths[maker as usize].give_gear(x, y);
                            let mut p = std::mem::take(&mut self.pacts[i as usize]);
                            self.put_in(&mut p, s, v);
                            self.pacts[i as usize] = p;
                            n -= y;
                        }
                    }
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
        let fire = some.iter().map(|h| self.fuel_hours(h).0).filter(|x| *x > 0.0).fold(f32::MAX, f32::min);
        let power = Power { beasts, fire: if fire < f32::MAX { fire } else { 0.0 }, ..self.places[sq].as_ref()?.power };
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
                    Do::Work | Do::Watch | Do::Make => match r.much { Much::Tens(k) => 10.0 * k as f32 * spare, _ => 0.0 },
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
        let (mut leave, mut come, mut watch, mut teach, mut obey, mut hush) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
        // Every sentence is one more thing to keep in mind.
        v -= 2.0 * rules.len() as f32;
        let leaves = rules.iter().any(|r| r.act == Do::Leave);
        let bite = |k: When| rules.iter().any(|r| (r.when == k || r.when == When::Harmed) && matches!(r.act, Do::Take | Do::Hit | Do::DriveOut | Do::Shun));
        let me = |w: Who| match w { Who::Each => 1.0, Who::First => c.first as i32 as f32, Who::Rest => (!c.first && c.has_first) as i32 as f32, Who::More => (2.0 * c.above - 0.5).clamp(0.0, 1.0), Who::Less => (1.5 - 2.0 * c.above).clamp(0.0, 1.0), Who::Dear => (c.kin / (c.n - 1.0).max(1.0)).min(1.0), _ => 0.0 };
        // How many others does this word cover?
        let others = |w: Who| match w { Who::Each => c.n - 1.0, Who::First => if c.first || !c.has_first { 0.0 } else { 1.0 }, Who::Rest => if !c.has_first { 0.0 } else if c.first { c.n - 1.0 } else { c.n - 2.0 }, Who::More | Who::Less => 0.5 * (c.n - 1.0), Who::Dear => c.kin.min(3.0), _ => 0.0 };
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
        // What each puts in, by hand or from the store, and what others would give for what is made together.
        let puts = |r: &Rule, food: f32| match r.act { Do::Give if r.whom == Who::Heap && r.who != Who::Heap => part(r, food), Do::Work | Do::Make if r.whom == Who::Heap => match (r.much, r.when) { (Much::Tens(k), When::Each(m)) => k as f32 * 10.0 * 12.0 / m as f32, _ => 0.0 }, _ => 0.0 };
        let mine: f32 = rules.iter().map(|r| puts(r, usual) * me(r.who)).sum();
        let theirs: f32 = rules.iter().map(|r| puts(r, c.others_food) * others(r.who)).sum();
        // An hour of work for others brings this many hours' worth, as far as they have seen.
        let brings = h.passed.iter().filter_map(|y| h.plan.cost.binary_search_by_key(&y.d, |m| m.d).ok().map(|i| (y, h.plan.cost[i]))).filter(|(y, m)| m.idea < BOUGHT && m.hours > 0.05 && y.often > 0.2).map(|(y, m)| (y.brings * h.meal() / m.hours).min(3.0)).fold(0.0, f32::max);
        for (i, r) in rules.iter().enumerate() {
            if r.act == Do::Make {
                let q = puts(r, 0.0) * (me(r.who) + others(r.who)) * kept(i);
                // There are only so many who want it.
                heap += 0.7 * brings * q / (1.0 + q / (1500.0 + 60.0 * c.n));
            }
        }
        let grief_all = grief + c.others_lack * (c.n - 1.0);
        let asked: f32 = rules.iter().filter(|r| r.who == Who::Heap && r.act == Do::Give).map(|r| match (r.when, r.much) {
            (When::Lacking, _) => grief_all,
            (_, Much::Fair) => 0.9 * heap,
            (When::Each(m), Much::Part(k)) => heap * (12.0 / m as f32 / k as f32).min(1.0),
            (When::Each(m), Much::Tens(k)) => c.n * k as f32 * 10.0 * 12.0 / m as f32,
            (_, Much::Part(k)) => heap / k as f32,
            (_, Much::Tens(k)) => k as f32 * 5.0,
            _ => (h.hurt + c.others_hurt) * 0.3,
        }).sum();
        // Each of these gets what it asks for, or its part if the heap is too small.
        let enough = if asked > 0.0 { (heap / asked).min(1.0) } else { 0.0 };
        // However many sentences ask for work, it is one heap of hours. And nobody can give half of their store twice.
        let (mut work, mut brought) = (0.0f32, 1.0f32);
        for (i, r) in rules.iter().enumerate() {
            let t = kept(i);
            let times = match r.when { When::Each(k) => 12.0 / k as f32, _ => 1.0 };
            match r.act {
                Do::Give if r.who == Who::Heap => {
                    let share = match r.whom { Who::Each => 1.0 / c.n, Who::First => me(Who::First), Who::Rest => me(Who::Rest) / (c.n - 1.0).max(1.0), Who::More | Who::Less => 2.0 * me(r.whom) / c.n, _ => 1.0 / c.n };
                    v += enough * match (r.when, r.much) {
                        // Food is worth most to those who have none.
                        (When::Lacking, _) if r.whom == Who::Sufferer => 2.0 * grief,
                        (When::Lacking, _) => grief_all * share,
                        (_, Much::Fair) => 0.9 * heap * mine / (mine + theirs).max(1.0),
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
                    if matches!(r.when, When::Comes | When::Dies) {
                        // How often does that happen? As often as they have seen it around them.
                        let new = !c.known;
                        let comes = self.often[1] * (c.n / 10.0).min(2.0);
                        let much = one(if new { store } else { c.others_food }, 0.0) * if r.when == When::Comes && r.who == Who::Sufferer { brought } else { 1.0 };
                        if let (When::Comes, Who::Sufferer, Much::Part(k)) = (r.when, r.who, r.much) {
                            brought *= 1.0 - 1.0 / (k as f32).max(1.0);
                        }
                        v += if r.when == When::Dies {
                            // What they leave to those they are fond of is not lost to them.
                            let k = match r.much { Much::Part(k) => k as f32, _ => 3.0 };
                            self.often[0] / k * (match r.whom { Who::First => c.n * c.others_food * me(Who::First), Who::Heap | Who::Each => c.others_food, Who::Dear => c.others_food * c.kin / 3.0, _ => 0.0 } + if r.whom == Who::Dear { 0.5 } else { -0.5 } * store)
                        } else if r.who == Who::Sufferer {
                            if new { -0.3 * much } else { comes * much * match r.whom { Who::First => me(Who::First), Who::Rest => me(Who::Rest) / c.n, _ => 1.0 / c.n } }
                        } else if new { 0.3 * much * others(r.who).min(10.0) } else { -me(r.who) * comes * much };
                        continue;
                    }
                    // A thing they have no use for and cannot pass on is worth little to them.
                    let (dear, good) = match r.what { What::Thing(d) => (if h.cost_of(d) >= FAR && h.passed(d).is_none() { 2.0 } else { 1.0 }, if h.passed(d).is_some() { 1.0 } else { 0.2 }), _ => (1.0, 1.0) };
                    // Stores run low when it is asked for again and again.
                    let often = match r.when { When::Lacking if r.much != Much::Lack => c.hungry.min(3.0), When::Harmed => (c.others_hurt / 60.0).min(2.0), When::Broken => 0.3, _ => 1.0 };
                    let mine = me(r.who) * one(store, c.others_lack * c.n / c.n.max(2.0)) * often;
                    let theirs = others(r.who) * one(c.others_food, grief / c.n.max(2.0)) * t * often;
                    v -= mine * dear;
                    v += good * match r.whom {
                        Who::First => theirs * c.first as i32 as f32,
                        Who::Each => (theirs + mine) / c.n,
                        Who::Rest => (theirs + mine) * me(Who::Rest) / (c.n - 1.0).max(1.0),
                        // To those who have less it is worth more.
                        Who::More => (theirs + mine) * 2.0 * me(Who::More) / c.n,
                        Who::Less => 1.3 * (theirs + mine) * 2.0 * me(Who::Less) / c.n,
                        // Food is worth most to those who have none.
                        Who::Sufferer if lacking => 2.0 * theirs.min(grief),
                        // Whoever did it pays for it, if that was said to be wrong.
                        Who::Sufferer => 0.3 * h.hurt * c.inside * if r.when == When::Harmed || leaves { 1.0 } else { 0.1 },
                        // Now mine get it, now I do.
                        Who::Dear => (theirs + mine) / c.n * 1.2,
                        _ => 0.0,
                    };
                }
                Do::Take if r.when == When::Goes => {
                    // It keeps the others in, and me too.
                    let much = match r.much { Much::Part(k) => usual / k as f32, Much::Tens(k) => 10.0 * k as f32, _ => 0.0 };
                    v += t * much * (0.03 * match r.whom { Who::First => c.n * me(Who::First), _ => 1.0 } - 0.05);
                }
                Do::Shun | Do::Hit if r.when == When::Goes => v -= 2.0,
                Do::Take => {
                    let k = match r.much { Much::Same(k) => 0.5 * k as f32, _ => 0.7 };
                    let covers = if r.when == When::Harmed { 1.0 } else if leaves { c.inside } else { 0.1 * c.inside };
                    v += match r.whom { Who::Sufferer | Who::Dear => h.hurt * covers * (k * t).min(1.5) * 0.5, Who::First if c.first => c.others_hurt * covers * k * t * 0.4, Who::Each => h.hurt * covers * k * t * 0.1, _ => 0.0 };
                    v -= h.loot * covers * k * t * 0.4;
                }
                Do::Hit | Do::DriveOut | Do::Shun => v -= 3.0 + h.loot * c.inside * 0.2,
                Do::Work => {
                    if let Much::Tens(k) = r.much {
                        let q = k as f32 * 10.0 * times;
                        v -= me(r.who) * q * hours * t;
                        v += match r.whom {
                            Who::First if c.first => others(r.who) * q * 0.6 * t,
                            Who::Heap | Who::Each => {
                                work += (others(r.who) + me(r.who)) * q * t;
                                0.0
                            }
                            _ => 0.0,
                        };
                    }
                }
                Do::Teach => {
                    if r.when == When::Comes {
                        v += if c.known { -0.5 * me(r.who) } else { 6.0 };
                        continue;
                    }
                    teach = teach.max(me(r.whom) * others(r.who).min(10.0) * 1.5 * times.min(4.0));
                    v -= me(r.who) * times;
                }
                Do::Make => {
                    // The heap gets it; see above.
                    v -= me(r.who) * puts(r, 0.0) * hours * t;
                }
                Do::Keep => {
                    // How much of what they live from do strangers take around here, and would they stop?
                    let bites = rules.iter().enumerate().filter(|(_, x)| x.when == When::Harmed && matches!(x.act, Do::Take | Do::Hit)).map(|(i, _)| kept(i)).fold(0.1, f32::max);
                    let land = if c.inside > 0.4 { (1.0 - c.inside).min(0.5) } else { 0.0 };
                    let dear = h.lean.iter().sum::<f32>() * 5.5 * h.mouths;
                    v += land * bites * dear * if r.what == What::Ground { if self.fields_at[h.sq as usize].is_empty() { 0.0 } else { 0.25 } } else { 0.4 * h.wild };
                    v -= 2.0;
                }
                Do::Meet => {
                    // News, and something to swap.
                    let swaps = 1.0 + (h.got_for / h.by_work.max(200.0)).min(200.0) / 60.0;
                    v += times * (0.8 * swaps * (c.n.min(30.0) / 30.0).sqrt() * if r.whom == Who::Stranger { 1.3 } else { 1.0 } / (1.0 + times / 6.0) - 3.0 * hours);
                }
                Do::Hush => hush = hush.max(0.05 * (h.got_for / h.by_work.max(200.0)).min(400.0) - 1.0),
                Do::Name => v -= 1.0,
                // Only worth it when talking things through with everyone takes too long.
                Do::Obey if r.whom == Who::Each => obey = obey.max((c.n - 12.0).clamp(-10.0, 30.0) * 0.4),
                Do::Obey => obey = if c.first { 10.0 } else { (c.n - 12.0).clamp(-10.0, 30.0) * 0.5 },
            }
        }
        if work > 0.0 {
            v += self.good_of_work(h, work);
        }
        v + leave + come + watch + teach + obey + hush
    }
    /// What it would add to what they already have. Whoever is already stood by by the same people gains nothing from hearing it
    /// said once more. `over`: only bother if it could be worth more than this.
    fn adds(&self, h: &Hearth, rules: &[Rule], folk: &[u32], first: Option<u32>, known: &dyn Fn(usize) -> Option<f32>, over: f32) -> f32 {
        let v = self.foresee(h, rules, &self.picture(h, folk, first), known);
        if v <= over || h.pacts.is_empty() {
            return v;
        }
        let mut have = 0.0f32;
        for a in self.all_pacts(h) {
            let p = &self.pacts[a as usize];
            let same: Vec<usize> = (0..rules.len()).filter(|&i| p.rules.iter().enumerate().any(|(j, r)| r.act == rules[i].act && r.whom == rules[i].whom && p.trust_in(j) > 0.3)).collect();
            if same.is_empty() {
                continue;
            }
            let both: Vec<u32> = folk.iter().copied().filter(|&x| p.holds(x)).collect();
            if both.len() < 2 {
                continue;
            }
            let r: Vec<Rule> = same.iter().map(|&i| rules[i]).collect();
            have = have.max(self.foresee(h, &r, &self.picture(h, &both, first.filter(|f| both.contains(f))), &|n| known(same[n])));
        }
        v - have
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
        let mut c = Picture { n, might: h.might, first: first == Some(h.slot), has_first: first.is_some(), inside: 0.0, others_food: 0.0, others_lack: 0.0, others_hurt: 0.0, hungry: h.lack * 12.0, above: 0.5, known: folk.contains(&h.slot), kin: h.ties.iter().filter(|t| t.fond > 0.5 && folk.contains(&t.slot)).count() as f32 };
        let mut near = 0.0;
        let (mine, mut less) = (h.months_of_food(), 0.0);
        for &x in folk {
            if x == h.slot {
                continue;
            }
            let o = &self.hearths[x as usize];
            c.might += o.might;
            less += (o.months_of_food() < mine) as i32 as f32;
            c.others_food += o.usual;
            c.others_lack += 0.7 * o.lack * 12.0 * 66.0 * o.mouths * 2.0;
            c.others_hurt += o.hurt;
            c.hungry += o.lack * 12.0;
            if self.land.km(o.sq as usize, h.sq as usize) < 8.0 {
                near += o.might;
            }
        }
        c.above = (less + 0.5) / n.max(1.0);
        c.others_food /= (n - 1.0).max(1.0);
        c.others_lack /= (n - 1.0).max(1.0);
        let sq = h.sq as usize;
        let around: f32 = std::iter::once(sq).chain(self.land.near(sq)).flat_map(|s| self.here[s].iter()).filter(|&&x| x != h.slot).map(|&x| self.hearths[x as usize].might).sum();
        c.inside = (near / around.max(0.5)).min(1.0);
        c
    }

    /// The groups in which this hearth speaks for one of the members (and which member that is): for itself,
    /// or for a whole group whose first one it is, or whose strongest if nobody is first.
    fn speaks_in(&self, slot: u32) -> Vec<(u32, usize)> {
        let mut out: Vec<(u32, usize)> = vec![];
        let mut todo = self.hearths[slot as usize].pacts.clone();
        for &g in &todo {
            if let Some(n) = self.pacts[g as usize].who.iter().position(|m| !m.group && m.slot == slot) {
                out.push((g, n));
            }
        }
        let mut i = 0;
        while i < todo.len() && i < 60 {
            let g = todo[i];
            i += 1;
            let p = &self.pacts[g as usize];
            if p.above.is_empty() || self.mouth_of(&Member { group: true, slot: g, id: p.id, since: 0, tally: 0.0, hurt: 0.0, put: 0.0 }) != slot {
                continue;
            }
            for &a in &p.above {
                if let Some(n) = self.pacts[a as usize].who.iter().position(|m| m.group && m.slot == g) {
                    if !out.contains(&(a, n)) {
                        out.push((a, n));
                        todo.push(a);
                    }
                }
            }
        }
        out
    }

    /// Once a year someone at this hearth thinks about how they live with others, and says something.
    pub(crate) fn speak(&mut self, slot: u32) {
        let h = &self.hearths[slot as usize];
        let mut l = self.luck(h.id as u64, 12);
        let bold = self.boldest(h);
        if !l.chance(0.25 + 0.5 * bold) {
            return;
        }
        let ins = self.speaks_in(slot);
        // Is what they are in still good for them?
        for &(i, _) in &ins {
            if self.weigh_up(slot, i, &mut l) {
                return;
            }
        }
        if !ins.is_empty() && l.chance(0.75) {
            // Whoever speaks for many has more to talk about.
            for _ in 0..1 + ins.len() / 3 {
                let (i, _) = ins[l.below(ins.len())];
                if l.chance(0.8) {
                    self.propose_change(slot, i, &mut l);
                } else {
                    self.propose_above(i, slot, &mut l);
                }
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
        for r in &mut rules {
            self.in_things(h, r, l);
        }
        settle(&mut rules);
        rules
    }
    /// "Give it in copper, then."
    fn in_things(&self, h: &Hearth, r: &mut Rule, l: &mut Luck) {
        if r.act == Do::Give && r.who != Who::Heap && matches!(r.much, Much::Tens(_)) && matches!(r.when, When::Each(_) | When::Comes) && l.chance(0.15) {
            if let Some(p) = h.passed.iter().max_by(|a, b| (a.often * a.brings).partial_cmp(&(b.often * b.brings)).unwrap()) {
                r.what = What::Thing(p.d);
            }
        }
    }

    fn propose_new(&mut self, slot: u32, l: &mut Luck) {
        let h = &self.hearths[slot as usize];
        if h.pacts.len() >= MOST_PACTS {
            return;
        }
        // Friends near, and groups that friends are in.
        let mut near: Vec<(f32, u32)> = h.ties.iter().filter(|t| t.fond + t.trust > 0.3).filter(|t| { let o = &self.hearths[t.slot as usize]; o.alive && o.id == t.id && self.land.km(o.sq as usize, h.sq as usize) < 20.0 }).map(|t| (t.fond + t.trust, t.slot)).collect();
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
                let v = self.adds(h, &p.rules, &p.folk, first, &|i| Some(p.trust_in(i)), 0.0);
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
            let first = needs_first(&rules);
            let v = self.adds(h, &rules, &folk, if first { Some(slot) } else { None }, &|_| None, pick.0);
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
            if o.pacts.len() >= MOST_PACTS {
                return false;
            }
            self.adds(o, &pick.1, &folk, if pick.2 { Some(slot) } else { None }, &|_| None, 5.0) > 5.0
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
            Member { group, slot, id: p.id, since: self.month, tally: 0.0, hurt, put: 0.0 }
        } else {
            let h = &self.hearths[slot as usize];
            Member { group, slot, id: h.id, since: self.month, tally: 0.0, hurt: h.hurt, put: 0.0 }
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
    /// Someone goes out by their own choice, and what was said about that is done.
    pub fn go_out(&mut self, i: u32, slot: u32) {
        self.at_the_door(i, slot, When::Goes);
        let mut p = std::mem::take(&mut self.pacts[i as usize]);
        self.leave(&mut p, slot);
        self.pacts[i as usize] = p;
    }
    pub fn join(&mut self, i: u32, slot: u32) {
        let m = self.member(false, slot);
        let p = &mut self.pacts[i as usize];
        p.who.push(m);
        p.folk.push(slot);
        p.members.add(slot);
        self.hearths[slot as usize].pacts.push(i);
        self.log.now.joined += 1;
        self.came.1 += 1.0;
        self.hear(slot, i);
        self.at_the_door(i, slot, When::Comes);
    }
    fn hear(&mut self, slot: u32, i: u32) {
        let (r, id) = (self.pacts[i as usize].rules.clone(), self.pacts[i as usize].id);
        let h = &mut self.hearths[slot as usize];
        h.heard = r;
        h.heard_from = id;
    }
    /// Does the word of one count for all, or what most of them want? Only if they have said so.
    fn one_word(p: &Pact) -> bool {
        p.first.is_some() && p.rule(|r| r.act == Do::Obey && r.whom == Who::First)
    }
    fn most_say(p: &Pact) -> bool {
        p.rule(|r| r.act == Do::Obey && r.whom == Who::Each)
    }
    /// Someone wants to come in. The first one says so if that was agreed. Where nothing was said about it,
    /// it goes by who stands more firmly behind it: those who like the newcomer or those who do not.
    fn agrees_to_take(&self, i: u32, slot: u32) -> bool {
        let p = &self.pacts[i as usize];
        let h = &self.hearths[slot as usize];
        let first = self.some_of(p, Who::First, NOBODY, NOBODY).first().copied();
        let ask: Vec<u32> = if Self::one_word(p) && first.is_some() { vec![first.unwrap()] } else { p.who.iter().map(|m| self.mouth_of(m)).take(40).collect() };
        let most = Self::most_say(p);
        let mut v = 0.0;
        for x in ask {
            let o = &self.hearths[x as usize];
            let t = o.tie(slot, h.id).map_or(0.0, |t| t.fond + t.trust);
            // One more to stand by us, unless we do not trust them.
            v += match (most, t > -0.1) { (true, true) => 1.0, (true, false) => -1.0, (false, true) => o.might * (0.2 + t.clamp(0.0, 0.8)), (false, false) => -o.might * (-2.0 * t).min(1.0) };
        }
        v > 0.0
    }

    /// Compares life in a group with life outside it. Leaves if it is not worth it (and if they can). `slot` speaks for a member,
    /// itself or a whole group.
    fn weigh_up(&mut self, slot: u32, i: u32, l: &mut Luck) -> bool {
        let p = &self.pacts[i as usize];
        let h = &self.hearths[slot as usize];
        let Some(me) = p.who.iter().find(|m| self.mouth_of(m) == slot).copied() else { return false };
        if self.month - me.since < 24 {
            return false;
        }
        let first = self.some_of(p, Who::First, NOBODY, NOBODY).first().copied();
        let c = self.picture(h, &p.folk, first);
        let hope = self.foresee(h, &p.rules, &c, &|n| Some(p.trust_in(n)));
        // What it has brought, for each of those they speak for.
        let (many, hurt) = if me.group { let f = &self.pacts[me.slot as usize].folk; (f.len().max(1) as f32, f.iter().map(|&x| self.hearths[x as usize].hurt).sum::<f32>() / f.len().max(1) as f32) } else { (1.0, h.hurt) };
        let real = me.tally / many + (me.hurt - hurt) * c.inside.max(0.3);
        let v = 0.35 * hope + 0.65 * real;
        let mut out = 0.0;
        if p.forced && first != Some(slot) {
            // They would come and take.
            let strong = first.map_or(0.0, |f| self.hearths[f as usize].might + self.sworn(f, slot, true).iter().map(|x| x.1).sum::<f32>());
            let mine = if me.group { self.pacts[me.slot as usize].might } else { h.might + self.friends_at_hand(slot, first.unwrap_or(slot)).iter().map(|x| x.1).sum::<f32>() };
            out = -(h.usual * 0.7 + 60.0) * strong * strong / (strong * strong + mine * mine).max(0.01);
        }
        if v < out - 15.0 && first != Some(slot) {
            let unhappy: Vec<(bool, u32)> = p.who.iter().filter(|m| (m.group, m.slot) != (me.group, me.slot)).filter(|m| {
                let n = if m.group { self.pacts[m.slot as usize].folk.len().max(1) as f32 } else { 1.0 };
                let x = self.mouth_of(m);
                m.tally / n < -20.0 && h.tie(x, self.hearths[x as usize].id).map_or(false, |t| t.fond > 0.2)
            }).map(|m| (m.group, m.slot)).take(12).collect();
            let rules = p.rules.clone();
            let id = p.id;
            self.at_the_door(i, slot, When::Goes);
            if !self.hearths[slot as usize].alive {
                return true;
            }
            let mut p = std::mem::take(&mut self.pacts[i as usize]);
            let mut gone = vec![(me.group, me.slot)];
            gone.extend(unhappy);
            for &(g, x) in &gone {
                self.leave_as(&mut p, g, x);
            }
            self.pacts[i as usize] = p;
            self.log.now.left += gone.len() as u32;
            if gone.len() >= 3 || gone.len() == 2 && me.group {
                // They go on by themselves, with something changed.
                let mut rules = rules;
                if !rules.is_empty() {
                    let n = l.below(rules.len());
                    if l.chance(0.5) { rules[n] = rules[n].other(l) } else { rules.remove(n); }
                }
                if !rules.is_empty() {
                    let first = if needs_first(&rules) { Some(0) } else { None };
                    self.found(gone, rules, first, [id, NOBODY], false);
                }
            }
            return true;
        }
        false
    }

    /// "Let us do it another way." Nobody can decide that for the others, unless they have said so. Whoever does not
    /// want it goes along all the same if that is better than being without them, or goes, and keeps the old words
    /// together with the others who think so.
    fn propose_change(&mut self, slot: u32, i: u32, l: &mut Luck) {
        let p = &self.pacts[i as usize];
        let h = &self.hearths[slot as usize];
        let first = self.some_of(p, Who::First, NOBODY, NOBODY).first().copied();
        let (one, most) = (Self::one_word(p), Self::most_say(p));
        if one && first != Some(slot) {
            return;
        }
        let Some(me) = p.who.iter().position(|m| self.mouth_of(m) == slot) else { return };
        // The more there are, the harder it is to talk everything through. To count who is for it goes faster, one word faster still.
        let many = p.who.len() as f32;
        if !one && !l.chance(if most { 40.0 } else { 12.0 } / many) {
            return;
        }
        let c = self.picture(h, &p.folk, first);
        let now = self.foresee(h, &p.rules, &c, &|n| Some(p.trust_in(n)));
        let seen = |r: &[Rule], n: usize| p.rules.iter().position(|x| *x == r[n]).map(|k| p.trust_in(k));
        let mut best: (f32, Vec<Rule>) = (now + 6.0, vec![]);
        for _ in 0..50 {
            let mut r = p.rules.clone();
            match l.below(6) {
                0 | 1 if r.len() < MOST_RULES => { let mut x = Rule::any(l); self.in_things(h, &mut x, l); r.push(x) }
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
        // Everyone weighs it for themselves.
        let mut against: Vec<(usize, u32, f32)> = vec![];
        for (k, m) in p.who.iter().enumerate() {
            if k == me {
                continue;
            }
            let x = self.mouth_of(m);
            let o = &self.hearths[x as usize];
            let c = self.picture(o, &p.folk, first);
            let (a, b) = (self.foresee(o, &p.rules, &c, &|n| Some(p.trust_in(n))), self.foresee(o, &best.1, &c, &|n| seen(&best.1, n)));
            if b <= a - 1.0 {
                against.push((k, x, b));
            }
        }
        if most && !one && against.len() * 2 >= p.who.len() {
            return;
        }
        let folk_of = |m: &Member| -> Vec<u32> { if m.group { self.pacts[m.slot as usize].folk.clone() } else { vec![m.slot] } };
        let mut go: Vec<(bool, u32)> = vec![];
        if !against.is_empty() {
            let mut theirs: Vec<u32> = against.iter().flat_map(|x| folk_of(&p.who[x.0])).collect();
            theirs.sort_unstable();
            theirs.dedup();
            for &(k, x, b) in &against {
                let o = &self.hearths[x as usize];
                let alone = if against.len() >= 2 { self.foresee(o, &p.rules, &self.picture(o, &theirs, first.filter(|f| theirs.contains(f))), &|n| Some(p.trust_in(n))).max(0.0) } else { 0.0 };
                // What holds them: that they once said others' word counts for them, or that those are stronger.
                let much = (p.might / o.might.max(0.5) / 3.0).min(1.0);
                let bound = 8.0 + if one || most { 12.0 * o.honest + p.watched * follows(&p.rules, &|i| p.trust_in(i), much, 10.0, 0.0) } else { 0.0 } + if p.forced { 60.0 * much } else { 0.0 };
                if alone > b + bound {
                    go.push((p.who[k].group, p.who[k].slot));
                }
            }
        }
        if p.who.len() < go.len() + 2 {
            return;
        }
        if !go.is_empty() {
            // Is it still worth it without them?
            let out: Vec<u32> = p.who.iter().filter(|m| go.contains(&(m.group, m.slot))).flat_map(|m| folk_of(m)).collect();
            let rest: Vec<u32> = p.folk.iter().copied().filter(|x| !out.contains(x)).collect();
            if self.foresee(h, &best.1, &self.picture(h, &rest, first.filter(|f| rest.contains(f))), &|n| seen(&best.1, n)) < now + 6.0 {
                return;
            }
        }
        let (old, id) = (p.rules.clone(), p.id);
        if !go.is_empty() {
            let mut p = std::mem::take(&mut self.pacts[i as usize]);
            for &(g, x) in &go {
                self.leave_as(&mut p, g, x);
            }
            self.pacts[i as usize] = p;
            self.log.now.left += go.len() as u32;
            self.log.now.split += 1;
            if go.len() >= 2 {
                let first = if needs_first(&old) { Some(0) } else { None };
                self.found(go, old.clone(), first, [id, NOBODY], false);
            }
        }
        let me = self.pacts[i as usize].who.iter().position(|m| self.mouth_of(m) == slot);
        let p = &mut self.pacts[i as usize];
        let kept: Vec<[f32; 2]> = best.1.iter().map(|r| old.iter().position(|x| x == r).map_or([0.0, 0.0], |n| p.kept[n])).collect();
        p.rules = best.1;
        p.kept = kept;
        if p.first.is_none() && needs_first(&p.rules) {
            p.first = me.map(|x| x as u32);
        }
        let (id, sq, rules) = (p.id, p.sq, p.rules.clone());
        self.log.now.changed += 1;
        self.log.events.push((self.month, sq, Event::Changed { group: id, rules }));
        for x in self.pacts[i as usize].folk.clone() {
            self.hear(x, i);
        }
    }

    /// A whole group comes to another one, as one member.
    pub fn join_as_group(&mut self, i: u32, g: u32) {
        let m = self.member(true, g);
        let mouth = self.mouth_of(&m);
        self.pacts[i as usize].who.push(m);
        self.pacts[g as usize].above.push(i);
        self.log.now.joined += 1;
        self.look_after(i);
        self.hear(mouth, i);
        self.at_the_door(i, mouth, When::Comes);
    }

    /// One group speaks to another.
    fn propose_above(&mut self, i: u32, slot: u32, l: &mut Luck) {
        let p = &self.pacts[i as usize];
        if p.above.len() >= MOST_PACTS || p.folk.len() < 3 {
            return;
        }
        // Where one word counts for all, only that one can speak for it.
        let i_am_first = self.some_of(p, Who::First, NOBODY, NOBODY).first() == Some(&slot);
        if Self::one_word(p) && !i_am_first {
            return;
        }
        let h = &self.hearths[slot as usize];
        let apart = |a: u32, b: u32| a != b && !self.is_above(a, b) && !self.is_above(b, a);
        let mut near: Vec<u32> = vec![];
        for (j, q) in self.pacts.iter().enumerate() {
            if q.alive && q.folk.len() >= 3 && j as u32 != i {
                let km = self.land.km(p.sq as usize, q.sq as usize);
                // They live near, or someone here knows someone there.
                if (km < 20.0 || km < 150.0 && h.ties.iter().any(|t| q.holds(t.slot))) && apart(i, j as u32) {
                    near.push(j as u32);
                }
            }
        }
        if near.is_empty() {
            return;
        }
        let with = |q: &Pact| -> Vec<u32> { let mut f = q.folk.clone(); f.extend(p.folk.iter().filter(|&&x| !q.holds(x))); f };
        // Would it be good to come to one of these groups, or to one that these are in, just as it is?
        let mut best: (f32, u32) = (8.0, NOBODY);
        for _ in 0..4 {
            let Some(&j) = l.pick(&near) else { break };
            for g in std::iter::once(j).chain(self.pacts[j as usize].above.iter().copied()) {
                let q = &self.pacts[g as usize];
                if q.forced || p.above.contains(&g) || !apart(i, g) {
                    continue;
                }
                let v = self.adds(h, &q.rules, &with(q), self.some_of(q, Who::First, NOBODY, NOBODY).first().copied(), &|n| Some(q.trust_in(n)), best.0);
                if v > best.0 {
                    best = (v, g);
                }
            }
        }
        if best.1 != NOBODY && l.chance(0.8) {
            if self.agrees_to_take(best.1, slot) {
                self.join_as_group(best.1, i);
            }
            return;
        }
        let Some(&j) = l.pick(&near) else { return };
        let q = &self.pacts[j as usize];
        if p.above.iter().any(|a| q.above.contains(a)) || q.above.len() >= MOST_PACTS {
            return;
        }
        let speaker = self.mouth_of(&Member { group: true, slot: j, id: q.id, since: 0, tally: 0.0, hurt: 0.0, put: 0.0 });
        let o = &self.hearths[speaker as usize];
        let stronger = p.might > 1.5 * q.might;
        let fond = o.tie(slot, h.id).map_or(0.0, |t| t.fond);
        if fond < -0.2 && !stronger || speaker == slot {
            return;
        }
        let folk = with(q);
        if folk.len() == p.folk.len() || folk.len() == q.folk.len() {
            return;
        }
        // Others may already give to them this way.
        let old = p.above.iter().copied().find(|&a| { let x = &self.pacts[a as usize]; x.forced && self.is_first(x, slot) });
        let mut best: (f32, Vec<Rule>, bool) = (12.0, vec![], false);
        match old.filter(|_| stronger) {
            Some(a) => best = (15.0, self.pacts[a as usize].rules.clone(), true),
            None => for _ in 0..50 {
                let r = self.think_of(h, l);
                let first = needs_first(&r);
                let v = self.adds(h, &r, &folk, if first { Some(slot) } else { None }, &|_| None, best.0);
                if v > best.0 {
                    best = (v, r, first);
                }
            },
        }
        if best.1.is_empty() {
            return;
        }
        let v = self.adds(o, &best.1, &folk, if best.2 { Some(slot) } else { None }, &|_| None, 0.0);
        // The weaker side also thinks of what happens if it says no.
        let no = if stronger { -(o.usual * 0.5 + 40.0) * p.might * p.might / (p.might * p.might + q.might * q.might) * (0.3 + 0.7 * self.boldest(h)) } else { 5.0 };
        if v <= no {
            // They refuse. Was it only words?
            if stronger && l.chance(self.boldest(h)) {
                let t = (slot, h.id, q.sq, best.0);
                self.threats.push(t);
            }
            return;
        }
        let from = [p.id, q.id];
        match old.filter(|_| stronger) {
            Some(a) => self.join_as_group(a, j),
            None => { self.found(vec![(true, i), (true, j)], best.1, if best.2 { Some(0) } else { None }, from, stronger && v < 5.0); }
        }
    }
    fn is_above(&self, a: u32, b: u32) -> bool {
        let mut todo = self.pacts[b as usize].above.clone();
        let mut n = 0;
        while let Some(x) = todo.pop() {
            n += 1;
            if x == a || n > 200 {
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
        if t == slot || !o.alive || h.tie(t, o.id).map_or(0.0, |x| x.fond) > 0.3 || h.pacts.iter().any(|p| o.pacts.contains(p)) || o.pacts.len() >= MOST_PACTS || h.pacts.len() >= MOST_PACTS + 4 {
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
            let h = &self.hearths[slot as usize];
            if l.chance(self.boldest(h)) {
                let t = (slot, h.id, o.sq, best.0);
                self.threats.push(t);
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
