//! The whole world, one season after the other. Squares are worked out side by side; what goes from one square to
//! another happens between seasons, in a fixed order, so one core and many give the same history.

use crate::craft::{place, Place};
use crate::ground;
use crate::home::*;
use crate::live;
use crate::mind::*;
use crate::together::{self, Brought, Gid, Group, News, Table, Tally};
use crate::works;
use nature::acts::{Nature, Try};
use nature::land::{Deposit, Land};
use nature::life::{Kinds, Life, Patch, NO_KIND};
use nature::luck::Luck;
use nature::matter::StuffId;
use nature::senses::USES;
use nature::things::{DesignId, Task, NONE};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// Something is taken away from everybody at once, to see what it was good for.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Cut {
    /// one bit for each use of things that nobody can put to use any more; the same for things made by an act
    pub uses: u32,
    pub acts: u32,
    /// works that stay in a place fall apart at once
    pub works: u32,
    pub fields: bool,
    pub herds: bool,
    /// things are not given away; nothing is swapped
    pub things: bool,
    pub swaps: bool,
    /// marks do not stay
    pub marks: bool,
    /// no group has more homes than this (0: no limit)
    pub most: u32,
    /// for the test of the test: food is harder to get by this share, and nobody is told
    pub harm: f32,
}
/// Ways to weaken people or nature on purpose, to see what depends on what. All on in an ordinary world.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Opts {
    /// do they learn what signs go with what use; do two signs become a word
    pub ideas: bool,
    pub words: bool,
    /// how often a curious person with time tries something in a season, and how many thoughts come before a deed
    pub tries: f32,
    pub thoughts: usize,
    /// can a mark bring something to their mind
    pub marks: bool,
    /// how much a hunch counts where they are not sure
    pub wonder: f32,
    /// how likely a curious person notices that a plant stands thick where they live
    pub notice: f32,
    /// everyone thinks again every season (only to check that habits change nothing)
    pub awake: bool,
    /// people deal with each other
    pub social: bool,
    pub mixed_up: u64,
    /// can they say "when this, then that"; does everyone always keep what was agreed (only to test)
    pub says: bool,
    pub obey: bool,
    /// what one of a group did, they hold against (or in favour of) all of them
    pub blame: bool,
    /// how many lands with a nature of their own, with sea between them
    pub lands: u8,
    /// things please the eye while they are new and rare
    pub please: bool,
    /// a fire costs a whole fire, a tool has to be there, practice goes on for years
    pub whole: bool,
    /// they ask more than one for a thing, and remember what they can get instead of making it
    pub seek: bool,
    /// a craft is in the hands: learned by doing just that, and what lies before one's eyes need not be kept in mind
    pub hands: bool,
    /// they wish to count for something with the others (while this is only being tested it is not saved, so that worlds saved
    /// before can be read; it has to be said anew when one goes on)
    #[serde(skip)]
    pub regard: bool,
    pub cut: Cut,
}
impl Default for Opts {
    fn default() -> Self {
        Opts { ideas: true, words: true, tries: 2.0, thoughts: 12, wonder: 0.0, marks: true, notice: 0.05, awake: false, social: true, mixed_up: 0, says: true, obey: false, blame: true, lands: 1, please: false, whole: false, hands: false, regard: false, seek: false, cut: Cut::default() }
    }
}

/// What everybody can look at during a season and nobody changes.
#[derive(Serialize, Deserialize)]
pub struct Shared {
    pub seed: u64,
    /// where luck comes from: the seed, except when the same world is lived through again with other luck
    pub luck: u64,
    /// seasons since the beginning, and which season of the year (0 is winter)
    pub now: i32,
    pub q: i32,
    pub opts: Opts,
    pub nature: Nature,
    pub kinds: Kinds,
    pub land: Land,
    pub foods: Vec<StuffId>,
    pub free: Vec<f32>,
    /// kcal in 1 kg as it comes
    pub raw: Vec<f32>,
    pub by_keeping: Vec<usize>,
    pub part_food: Vec<usize>,
    /// by plant: which food its seeds are, which part, and in which season they are ripe
    pub seed_food: Vec<usize>,
    pub seed_part: Vec<usize>,
    pub ripe: Vec<i32>,
    pub meat: usize,
    pub fish: usize,
    pub milk: usize,
    pub fat: usize,
    /// one home of each square, as others saw it last season
    pub shown: Vec<Option<Home>>,
    /// how many people live in each square, and how well they eat
    pub people: Vec<(f32, f32)>,
    /// stuffs that lay about from the beginning
    pub first_stuffs: usize,
    /// by square: how well each plant does there, and how many of each animal it can feed (kg on 1 km2)
    pub fits: Vec<f32>,
    pub herds: Vec<f32>,
    pub groups: std::collections::BTreeMap<Gid, Group>,
}
impl Shared {
    pub fn id(&self, home: Id, n: u64) -> Id {
        nature::luck::stir(home ^ (self.now as u64) << 40 ^ n << 32 ^ 0x51) | 1
    }
    /// Loose matter that somebody made: it does not lie about in nature.
    pub fn is_made(&self, d: DesignId) -> bool {
        d as usize >= self.first_stuffs
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Log {
    pub born: u32,
    pub died: u32,
    pub food_hours: f32,
    pub kcal: f32,
    pub field: f32,
    pub fed: f32,
    pub moved: u32,
    /// seasons lived by all together, and hours worked
    pub lives: f32,
    pub used: f32,
    /// things tried, how many of them worked, and how many were better for something than all they knew
    pub tried: u32,
    pub worked: u32,
    pub better: u32,
    /// rows of marks made, and things that came to mind from marks which those who saw them did not know
    pub marked: u32,
    pub read: u32,
    /// trips over the water, and how many drowned
    pub crossed: u32,
    pub drowned: u32,
    /// hours spent on making things for themselves, and for others
    pub own: f32,
    pub others: f32,
    pub deals: Tally,
}

impl Log {
    pub fn add(&mut self, o: &Log) {
        self.born += o.born; self.died += o.died; self.food_hours += o.food_hours; self.kcal += o.kcal; self.field += o.field; self.fed += o.fed; self.moved += o.moved;
        self.lives += o.lives; self.used += o.used; self.tried += o.tried; self.worked += o.worked; self.better += o.better; self.marked += o.marked; self.read += o.read; self.crossed += o.crossed; self.drowned += o.drowned; self.own += o.own; self.others += o.others; self.deals.add(&o.deals);
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Square {
    pub homes: Vec<Home>,
    pub life: Life,
    pub stones: Vec<Deposit>,
    pub place: Place,
    pub patches: Vec<Patch>,
    /// ha under fields; ha that kept animals grazed last season, and are grazing now
    pub ha: f32,
    pub grazed: f32,
    pub graze: f32,
    /// rain this year compared with usual; how much water ditches bring to the fields
    pub wet: f32,
    pub water_brought: f32,
    /// works that stay here (see `works.rs`): hours in them, how good they are (0 to 1), hours put in lately; how often strangers took lately
    pub works: [f32; works::WORKS],
    pub done: [f32; works::WORKS],
    pub put: [f32; works::WORKS],
    pub robbed: f32,
    /// when seeds of each plant last lay about here
    pub spilt: Vec<i32>,
    /// what they want to try next season that nobody ever did
    pub asked: Vec<Try>,
    /// which homes set out for which square
    pub leaving: Vec<(Id, u32)>,
    /// food that lies in the common heaps of groups here
    pub heaps: Vec<(Gid, together::Pile)>,
    pub news: Vec<News>,
    pub log: Log,
}

impl Square {
    /// What those who live here gave to a heap or worked at while they met people from elsewhere stays here.
    fn take_in(&mut self, b: Brought) {
        for (g, p) in b.heaps { together::heap_up(&mut self.heaps, g, p); }
        for k in 0..works::WORKS { self.works[k] += b.works[k]; self.put[k] += b.put[k]; self.log.deals.toil += b.put[k]; }
    }
}

#[derive(Serialize, Deserialize)]
pub struct World {
    pub s: Shared,
    pub sq: Vec<Square>,
    pub log: Log,
    /// the same for the page of the book that is being written, and the book
    pub page: Log,
    pub book: crate::record::Book,
}

impl World {
    pub fn new(seed: u64, size: usize, bands: usize, opts: Opts) -> Self {
        let mut n = if opts.mixed_up > 0 { Nature::mixed_up(opts.mixed_up) } else { Nature::new() };
        let mut k = Kinds::new(&mut n.m);
        if opts.mixed_up > 0 { k.mix_up(opts.mixed_up); }
        for i in 0..n.m.stuffs.len() { n.t.bulk(&n.m, i as StuffId); }
        let land = Land::new(seed, size, size, &n.m, opts.lands);
        let all = Life::new(&k, &land, seed);
        let mut foods: Vec<StuffId> = vec![];
        let food_of = |s: StuffId, foods: &mut Vec<StuffId>| foods.iter().position(|x| *x == s).unwrap_or_else(|| { foods.push(s); foods.len() - 1 });
        let part_food: Vec<usize> = k.parts.iter().map(|p| if k.food(p.stuff).cooked > 0.0 { food_of(p.stuff, &mut foods) } else { usize::MAX }).collect();
        let (meat, fish, milk, fat) = (food_of(k.meat, &mut foods), food_of(k.fish, &mut foods), food_of(k.milk, &mut foods), food_of(k.fat, &mut foods));
        assert!(foods.len() <= FOODS);
        let raw = foods.iter().map(|f| k.kcal(*f, false, false, false)).collect();
        let free = foods.iter().map(|f| k.food(*f).free).collect();
        let mut by_keeping: Vec<usize> = (0..foods.len()).collect();
        by_keeping.sort_by(|a, b| k.food(foods[*a]).keeps.partial_cmp(&k.food(foods[*b]).keeps).unwrap());
        let seed_part: Vec<usize> = (0..k.plants.len()).map(|p| k.parts.iter().position(|x| k.food(x.stuff).seed_of == p as u8 && k.food(x.stuff).seed_of != NO_KIND).unwrap_or(0)).collect();
        let seed_food = seed_part.iter().map(|&p| if part_food[p] == usize::MAX { 0 } else { part_food[p] }).collect();
        let ripe = seed_part.iter().map(|&p| k.parts[p].m0 as i32 / 3).collect();
        let first_stuffs = n.m.stuffs.len();
        let (np, nb, npl) = (all.np, all.nb, all.npl);
        let sq: Vec<Square> = (0..land.sq.len()).map(|i| {
            let life = Life {
                parts: all.parts[i * np..(i + 1) * np].to_vec(), beasts: all.beasts[i * nb..(i + 1) * nb].to_vec(), shy: all.shy[i * nb..(i + 1) * nb].to_vec(),
                wood: vec![all.wood[i]], wood_full: vec![all.wood_full[i]], np, nb, npl,
                plant_fit: all.plant_fit[i * npl..(i + 1) * npl].to_vec(), beast_full: all.beast_full[i * nb..(i + 1) * nb].to_vec(), wild: vec![[1.0; 3]],
            };
            Square { life, stones: land.stones[i].clone(), wet: 1.0, spilt: vec![-99; k.plants.len()], ..Default::default() }
        }).collect();
        let count = land.sq.len();
        let s = Shared { seed, luck: seed, now: 0, q: 0, opts, nature: n, kinds: k, land, foods, free, raw, by_keeping, part_food, seed_food, seed_part, ripe, meat, fish, milk, fat, shown: vec![None; count], people: vec![(0.0, 1.0); count], first_stuffs, fits: all.plant_fit.clone(), herds: all.beast_full.iter().map(|x| x / nature::land::KM2).collect(), groups: Default::default() };
        let mut w = World { s, sq, log: Log::default(), page: Log::default(), book: Default::default() };
        for i in 0..count {
            if w.s.land.sq[i].land { w.sq[i].place = place(&w.s, &w.sq[i], i); }
        }
        // Let one year of plants grow before anyone comes.
        for q in 0..4 { for i in 0..count { if w.s.land.sq[i].land { let sq = &mut w.sq[i]; sq.life.season(&w.s.kinds, 0, q, 1.0); } } }
        w.settle(bands);
        w
    }

    /// The first people: a few bands of five homes each, where the land feeds well. They know how to take some of what grows and lives there.
    fn settle(&mut self, bands: usize) {
        let mut l = Luck::new(self.s.luck, 0, 0, 3);
        let good = |w: &World, i: usize| -> f32 {
            let k = &w.s.kinds;
            let sq = &w.sq[i];
            let plants: f32 = k.parts.iter().enumerate().map(|(_, p)| sq.life.plant_fit[p.plant as usize] * p.per_km2.min(700.0) * k.food(p.stuff).raw).sum();
            let game: f32 = k.beasts.iter().enumerate().map(|(j, b)| sq.life.beast_full[j] / 100.0 * b.young * 0.3 * b.meat * 1000.0).sum();
            plants * 0.3 + game
        };
        let mut best: Vec<(f32, usize)> = (0..self.sq.len()).filter(|&i| self.s.land.sq[i].land).map(|i| (good(self, i) * l.between(0.6, 1.4), i)).collect();
        best.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        let mut taken: Vec<usize> = vec![];
        for &(_, i) in &best {
            if taken.len() >= bands { break; }
            if taken.iter().any(|&j| self.s.land.km(i, j) < 25.0) { continue; }
            taken.push(i);
            for _ in 0..3 { self.new_home(i, &mut l); }
        }
    }
    pub fn new_home(&mut self, i: usize, l: &mut Luck) -> Id {
        let s = &self.s;
        let id = l.next() | 1;
        let mut h = Home { id, sq: i as u32, fed: 1.0, now_fed: 1.0, spare: 0.3, margin: 800.0, stale: true, since: s.now, best: [NONE; USES], ..Default::default() };
        let mut p = |age: f32, woman: bool| Person {
            id: l.next() | 1, mother: 0, father: 0, born: s.now - (age * 4.0) as i32, woman, health: 1.0, curious: l.unit(), bold: l.unit(), with: 0, due: -1, gave_birth: -99,
        };
        let (mut a, mut b) = (p(24.0, true), p(26.0, false));
        a.with = b.id;
        b.with = a.id;
        h.who = vec![a, b, p(5.0, true), p(8.0, false), p(45.0, true)];
        // They come with enough to eat for a season.
        h.food[s.fat] = 100.0;
        // What their mothers and fathers took from the wild.
        for (j, x) in s.kinds.parts.iter().enumerate() {
            if s.kinds.food(x.stuff).cooked > 0.0 && l.chance(0.7) { h.know.push(Known::new(Way::Get(Src::Part(j as u8)), 500.0, s.now)); }
        }
        for j in 0..s.kinds.beasts.len() {
            if l.chance(0.7) { h.know.push(Known::new(Way::Get(Src::Beast(j as u8)), 500.0, s.now)); }
        }
        self.sq[i].homes.push(h);
        id
    }

    pub fn season(&mut self) {
        self.s.q = self.s.now % 4;
        let s = &self.s;
        let year = s.now / 4;
        let whole = Luck::new(s.luck, year as u32, 1, 5).bell();
        let ends: Vec<(f32, f32, Option<Home>)> = self.sq.par_iter_mut().enumerate().with_min_len(8).map(|(i, sq)| {
            if !s.land.sq[i].land { return (0.0, 1.0, None); }
            // Weather: some of it is the same everywhere, some only near by.
            let (x, y) = (i % s.land.w, i / s.land.w);
            let near = Luck::new(s.luck, year as u32, (x / 6 + 100 * (y / 6)) as u64, 6).bell();
            let own = Luck::new(s.luck, year as u32, i as u64, 7).bell();
            sq.wet = (0.12 * whole + 0.14 * near + 0.08 * own).exp();
            square(s, sq, i)
        }).collect();
        for (i, (n, fed, shown)) in ends.into_iter().enumerate() {
            self.s.people[i] = (n, fed);
            if shown.is_some() || n == 0.0 { self.s.shown[i] = shown; }
        }
        // What nobody ever did before is done now, one after the other.
        for i in 0..self.sq.len() {
            for t in std::mem::take(&mut self.sq[i].asked) { self.s.nature.plain(&t); }
        }
        if self.s.opts.social { self.meet(); self.cross(); self.news(); }
        let mut tt = live::Clock::now();
        self.pair();
        live::tick(10, &mut tt);
        self.go();
        live::tick(11, &mut tt);
        if self.s.q == 0 { self.wander(); }
        let mut sum = Log::default();
        for sq in &mut self.sq {
            sum.add(&std::mem::take(&mut sq.log));
        }
        self.log.add(&sum);
        self.page.add(&sum);
        self.s.now += 1;
        if self.s.now % 4 == 0 { self.write_down(); }
    }

    /// People of squares side by side meet: every season other pairs of squares.
    fn meet(&mut self) {
        let s = &self.s;
        let (w, h) = (s.land.w, s.land.h);
        let mut l = Luck::new(s.luck, s.now as u32, 0, 21);
        let (dx, dy) = [(1i32, 0i32), (0, 1), (1, 1), (-1, 1)][l.below(4)];
        let half = l.below(2);
        let mut jobs: Vec<(usize, usize, Vec<Home>, usize, [f32; 4])> = vec![];
        for i in 0..self.sq.len() {
            let (x, y) = (i % w, i / w);
            if (if dy == 0 { x } else { y }) % 2 != half { continue; }
            let (x2, y2) = (x as i32 + dx, y as i32 + dy);
            if x2 < 0 || x2 >= w as i32 || y2 >= h as i32 { continue; }
            let j = y2 as usize * w + x2 as usize;
            if self.sq[i].homes.is_empty() || self.sq[j].homes.is_empty() { continue; }
            let mut a = std::mem::take(&mut self.sq[i].homes);
            let n = a.len();
            a.append(&mut self.sq[j].homes);
            let d = |i: usize, k: usize| self.sq[i].done[k];
            let way = [d(i, works::BANK), d(j, works::BANK), d(i, works::PATH), d(j, works::PATH)];
            jobs.push((i, j, a, n, way));
        }
        let done: Vec<(usize, usize, Vec<Home>, usize, Vec<News>, Tally, [f32; 2], [Brought; 2])> = jobs.into_par_iter().map(|(i, j, mut a, n, way)| {
            let (mut news, mut tally, mut heaps) = (vec![], Tally::default(), vec![]);
            let l = Luck::new(s.luck, s.now as u32, i as u64, 22);
            let mut t = Table::new(s, &mut a, &mut heaps, &mut news, &mut tally, l);
            t.bank = [way[0], way[1]];
            t.abroad(n, 1.0 + way[2] + way[3]);
            let (robbed, put, works, far) = (t.robbed, t.put, t.works, std::mem::take(&mut t.far));
            (i, j, a, n, news, tally, robbed, [Brought { heaps, put, works }, far])
        }).collect();
        for (i, j, mut a, n, news, tally, robbed, brought) in done {
            for ((k, r), b) in [i, j].into_iter().zip(robbed).zip(brought) { self.sq[k].robbed += r; self.sq[k].take_in(b); }
            let b = a.split_off(n);
            self.sq[i].homes = a;
            self.sq[j].homes = b;
            self.sq[i].log.deals.add(&tally);
            self.sq[i].log.died += tally.killed;
            self.sq[i].news.extend(news.iter().cloned());
            self.sq[j].news.extend(news.into_iter().filter(|x| matches!(x, News::Join(..) | News::Leave(..) | News::Found(..))));
        }
    }
    /// Whoever has something that carries them over the water now and then goes to see who lives on the other shore.
    /// Some do not come back.
    fn cross(&mut self) {
        let now = self.s.now;
        let mut trips: std::collections::BTreeMap<(usize, usize), Vec<Home>> = Default::default();
        for i in 0..self.sq.len() {
            if self.s.land.across[i].is_empty() { continue; }
            let mut j = 0;
            // Whoever lost somebody on the water turns back, and does not set out again this season.
            let mut back = vec![];
            while j < self.sq[i].homes.len() {
                let h = &self.sq[i].homes[j];
                let mut l = Luck::new(self.s.luck, now as u32, h.id, 24);
                let to = self.s.land.across[i][l.below(self.s.land.across[i].len())] as usize;
                let hours = self.s.land.km(i, to);
                if !crosses(h) || h.social.time < hours + 8.0 || !l.chance(0.5 * h.bold(now).max(h.curious(now))) || self.sq[to].homes.is_empty() { j += 1; continue; }
                let mut h = self.sq[i].homes.swap_remove(j);
                h.social.time -= hours;
                h.used += hours;
                h.work[Task::Float as usize] += 0.25 * hours;
                h.skill[Task::Float as usize] += hours;
                let lost = drown(&mut h, hours, now, &mut l);
                self.sq[i].log.died += lost;
                self.sq[i].log.drowned += lost;
                self.sq[i].log.crossed += 1;
                if lost > 0 { if !h.who.is_empty() { back.push(h); } } else { trips.entry((i, to)).or_default().push(h); }
            }
            self.sq[i].homes.append(&mut back);
        }
        for ((i, j), mut a) in trips {
            let n = a.len();
            // Those they wanted to see may be on the water themselves.
            if self.sq[j].homes.is_empty() { self.sq[i].homes.append(&mut a); continue; }
            a.append(&mut self.sq[j].homes);
            let (mut news, mut tally, mut heaps) = (vec![], Tally::default(), vec![]);
            let mut t = Table::new(&self.s, &mut a, &mut heaps, &mut news, &mut tally, Luck::new(self.s.luck, now as u32, (i * self.sq.len() + j) as u64, 25));
            t.bank = [self.sq[i].done[works::BANK], self.sq[j].done[works::BANK]];
            t.abroad(n, 3.0);
            let (robbed, put, works, far) = (t.robbed, t.put, t.works, std::mem::take(&mut t.far));
            for ((k, r), b) in [i, j].into_iter().zip(robbed).zip([Brought { heaps, put, works }, far]) { self.sq[k].robbed += r; self.sq[k].take_in(b); }
            // They look at how the others live, and the others look at them.
            let mut l = Luck::new(self.s.luck, now as u32, (i * self.sq.len() + j) as u64, 26);
            for x in 0..n {
                for _ in 0..3 {
                    let y = n + l.below(a.len() - n);
                    for (x, y) in [(x, y), (y, x)] {
                        if a[x].who.is_empty() || a[y].who.is_empty() { continue; }
                        let mut h = std::mem::take(&mut a[x]);
                        self.sq[j].log.read += learn_from(&self.s, &self.sq[j], &mut h, &a[y], &mut l);
                        a[x] = h;
                    }
                }
            }
            self.sq[j].homes = a.split_off(n);
            self.sq[i].homes.append(&mut a);
            self.sq[i].log.deals.add(&tally);
            self.sq[i].log.died += tally.killed;
            self.sq[i].news.extend(news.iter().cloned());
            self.sq[j].news.extend(news.into_iter().filter(|x| matches!(x, News::Join(..) | News::Leave(..) | News::Found(..))));
        }
    }
    /// Who joined whom, who left, what was agreed. Then all groups are counted.
    pub fn news(&mut self) {
        let now = self.s.now;
        for i in 0..self.sq.len() {
            if self.sq[i].news.is_empty() { continue; }
            let news = std::mem::take(&mut self.sq[i].news);
            let (join, leave) = together::tell(&mut self.s.groups, news, self.s.opts.cut.most);
            for (h, g) in leave { if let Some(h) = self.sq[i].homes.iter_mut().find(|x| x.id == h) { h.social.of.retain(|x| *x != g); } }
            let most = self.s.opts.cut.most;
            for (h, g) in join { if let Some(h) = self.sq[i].homes.iter_mut().find(|x| x.id == h) { if !h.social.of.contains(&g) && h.social.of.len() < 5 && (most == 0 || together::room(&mut self.s.groups, g, 1, most)) { h.social.of.push(g); } } }
        }
        together::count(&mut self.s.groups, &mut self.sq, now);
    }

    fn wander(&mut self) {
        let s = &self.s;
        for i in 0..self.sq.len() {
            if !s.land.sq[i].land { continue; }
            let next: Vec<usize> = s.land.near(i).filter(|&j| j > i).collect();
            for j in next {
                let (a, b) = self.sq.split_at_mut(j);
                let (a, b) = (&mut a[i].life, &mut b[0].life);
                for x in 0..a.nb {
                    let (fi, fj) = (a.beast_full[x], b.beast_full[x]);
                    if fi <= 0.0 || fj <= 0.0 { continue; }
                    let d = 0.12 * (a.beasts[x] / fi - b.beasts[x] / fj) * fi.min(fj);
                    a.beasts[x] -= d;
                    b.beasts[x] += d;
                }
            }
        }
    }

    /// Homes that set out for another square arrive there.
    fn go(&mut self) {
        let mut on_the_way = vec![];
        for i in 0..self.sq.len() {
            // Some may have been over the water since they made up their minds: the homes no longer stand in the same order.
            let mut v: Vec<(usize, u32)> = std::mem::take(&mut self.sq[i].leaving).into_iter().filter_map(|(id, to)| self.sq[i].homes.iter().position(|h| h.id == id).map(|j| (j, to))).collect();
            v.sort_by(|a, b| b.0.cmp(&a.0));
            for (j, to) in v {
                let mut h = self.sq[i].homes.swap_remove(j);
                if self.s.land.isle[i] != self.s.land.isle[to as usize] {
                    let mut l = Luck::new(self.s.luck, self.s.now as u32, h.id, 27);
                    let lost = drown(&mut h, self.s.land.km(i, to as usize), self.s.now, &mut l);
                    self.log.died += lost; self.page.died += lost;
                    self.log.drowned += lost; self.page.drowned += lost;
                    if h.who.is_empty() { continue; }
                }
                h.sq = to;
                h.since = self.s.now;
                h.plots.clear();
                h.stale = true;
                // They take what they can carry.
                let most = 25.0 * h.hands(self.s.now);
                let kg: f32 = h.food.iter().sum();
                if kg > most { for f in &mut h.food { *f *= most / kg; } }
                let t = &self.s.nature.t;
                h.items.retain(|x| t.get(x.d).can.kg < 15.0);
                h.herd.iter_mut().for_each(|b| b.n = (b.n * 0.9).floor());
                on_the_way.push(h);
            }
        }
        self.log.moved += on_the_way.len() as u32;
        self.page.moved += on_the_way.len() as u32;
        for h in on_the_way { self.sq[h.sq as usize].homes.push(h); }
    }

    /// Grown people without a partner look for one, here and in the squares around.
    fn pair(&mut self) {
        let now = self.s.now;
        let single = |p: &Person| p.with == 0 && if p.woman { p.age(now) >= 16.0 && p.age(now) < 45.0 } else { p.age(now) >= 18.0 && p.age(now) < 60.0 };
        let mut l = Luck::new(self.s.luck, now as u32, 0, 9);
        let mut men: Vec<Vec<(usize, usize)>> = vec![vec![]; self.sq.len()];
        let mut women = vec![];
        for (i, sq) in self.sq.iter().enumerate() {
            for (j, h) in sq.homes.iter().enumerate() {
                for (k, p) in h.who.iter().enumerate() {
                    if single(p) { if p.woman { women.push((i, j, k)); } else { men[i].push((j, k)); } }
                }
            }
        }
        // Who left which home, to take them out afterwards.
        let mut out: Vec<(usize, usize, Id)> = vec![];
        let mut new: Vec<(usize, Home)> = vec![];
        for (i, j, k) in women {
            if !l.chance(0.35) { continue; }
            let w = self.sq[i].homes[j].who[k];
            let mut found = None;
            for turn in 0..30 {
                // At home first, then next door, then where relatives and old neighbours went, some days' walk away.
                let far = match turn { 0..=3 => 0, 4..=11 => 1, _ => 6 };
                let (x, y) = ((i % self.s.land.w) as i32 + l.below(2 * far + 1) as i32 - far as i32, (i / self.s.land.w) as i32 + l.below(2 * far + 1) as i32 - far as i32);
                if x < 0 || y < 0 || x >= self.s.land.w as i32 || y >= self.s.land.h as i32 { continue; }
                let a = y as usize * self.s.land.w + x as usize;
                if men[a].is_empty() { continue; }
                let x = l.below(men[a].len());
                let (b, c) = men[a][x];
                // Over the water only if one of the two has something to cross it with.
                if self.s.land.isle[a] != self.s.land.isle[i] && !crosses(&self.sq[i].homes[j]) && !crosses(&self.sq[a].homes[b]) { continue; }
                let m = self.sq[a].homes[b].who[c];
                if (a, b) == (i, j) || m.mother == w.mother && w.mother != 0 || (m.age(now) - w.age(now)).abs() > 15.0 { continue; }
                found = Some((a, b, c, x));
                break;
            }
            let Some((a, b, c, x)) = found else { continue };
            men[a].swap_remove(x);
            let m = self.sq[a].homes[b].who[c];
            // They live where more is to be had: his people's place or hers.
            let (hw, hm) = (&self.sq[i].homes[j], &self.sq[a].homes[b]);
            let at = if hw.fed + 0.1 * l.bell() > hm.fed { i } else { a };
            let mut h = Home { id: self.s.id(w.id, 7), sq: at as u32, fed: 0.9, now_fed: 1.0, spare: 0.3, margin: (hw.margin + hm.margin) / 2.0, stale: true, since: now, best: [NONE; USES], ..Default::default() };
            let (mut w2, mut m2) = (w, m);
            w2.with = m.id;
            m2.with = w.id;
            h.who = vec![w2, m2];
            // Small children stay with their mother, and with their father if she is not there.
            for p in &hw.who { if p.mother == w.id && p.age(now) < 13.0 { h.who.push(*p); out.push((i, j, p.id)); } }
            for p in &hm.who { if p.father == m.id && p.age(now) < 13.0 && !hm.who.iter().any(|q| q.id == p.mother) { h.who.push(*p); out.push((a, b, p.id)); } }
            // They know what they saw at home, both of them.
            for o in [hw, hm] {
                for k in &o.know { if h.knows(&k.way).is_none() && (k.gives == NONE || !h.know.iter().any(|x| x.gives == k.gives)) && l.chance(0.93) { h.know.push(Known { hours: k.hours * 0.6, ..*k }); } }
                for d in &o.ideas { if !h.ideas.iter().any(|e| e.of == d.of && e.sign == d.sign) && l.chance(0.93) { h.ideas.push(*d); } }
                for t in 0..h.skill.len() { h.skill[t] = h.skill[t].max(o.skill[t] * 0.6); h.work[t] = h.work[t].max(o.work[t] * 0.5); }
                for q in 0..4 { h.aim[q] = h.aim[q].max(o.aim[q]); }
                if self.s.opts.marks { crate::marks::grew_up_with(&mut h, o, &mut l); }
                h.social.learn_from(&o.social, &mut l);
                // They grew up among these people.
                if o.sq as usize == at { for g in &o.social.of { if !h.social.of.contains(g) && (self.s.opts.cut.most == 0 || together::room(&mut self.s.groups, *g, 1, self.s.opts.cut.most)) { h.social.of.push(*g); } } }
                for t in &o.social.ties { if h.social.ties.len() < 12 && !h.social.ties.iter().any(|x| x.home == t.home) { h.social.ties.push(together::Tie { owe: t.owe * 0.5, ..*t }); } }
                for e in &o.social.seen { if h.social.seen.len() < 16 && l.chance(0.5) { h.social.seen.push(*e); } }
            }
            h.forget(now, self.s.opts.hands);
            // Each takes along a part of the food and one of whatever there are several of.
            for (sq, o) in [(i, j), (a, b)] {
                let o = &mut self.sq[sq].homes[o];
                let part = 1.0 / o.who.len().max(2) as f32 * if sq == at { 1.0 } else { 0.3 };
                for f in 0..FOODS { let kg = o.food[f] * part; o.food[f] -= kg; h.food[f] += kg; }
                for it in &mut o.items { if it.n >= 2.0 { it.n -= 1.0; match h.items.iter_mut().find(|x| x.d == it.d) { Some(x) => { x.left = (x.left * x.n + it.left) / (x.n + 1.0); x.n += 1.0; } None => h.items.push(Item { d: it.d, n: 1.0, left: it.left }) } } }
                if o.herd.iter().any(|b| b.n >= 4.0) { for b in &mut o.herd { let n = (b.n * part).floor(); b.n -= n; if n > 0.0 { match h.herd.iter_mut().find(|x| x.kind == b.kind) { Some(x) => { x.tame = (x.tame * x.n + b.tame * n) / (x.n + n); x.n += n; } None => h.herd.push(Herd { n, ..*b }) } } } }
            }
            out.push((i, j, w.id));
            out.push((a, b, m.id));
            new.push((at, h));
        }
        for (i, j, id) in out { self.sq[i].homes[j].who.retain(|p| p.id != id); }
        for (at, h) in new { self.sq[at].homes.push(h); }
    }

    pub fn people(&self) -> usize { self.sq.iter().flat_map(|s| &s.homes).map(|h| h.who.len()).sum() }
    pub fn homes(&self) -> impl Iterator<Item = &Home> { self.sq.iter().flat_map(|s| s.homes.iter()) }

    pub fn bytes(&self) -> Vec<u8> { bincode::serialize(self).unwrap() }
    pub fn from_bytes(b: &[u8]) -> World { let mut w: World = bincode::deserialize(b).unwrap(); w.s.nature.wake(); w }
    pub fn save(&self, path: &str) -> std::io::Result<()> {
        let f = std::io::BufWriter::new(std::fs::File::create(path)?);
        bincode::serialize_into(f, self).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    }
    pub fn load(path: &str) -> std::io::Result<World> {
        let f = std::io::BufReader::new(std::fs::File::open(path)?);
        let mut w: World = bincode::deserialize_from(f).map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        w.s.nature.wake();
        Ok(w)
    }
}

/// Two people with what they carry float on it: about 80 kg at a walking pace.
pub fn crosses(h: &Home) -> bool { h.speed[Task::Float as usize] >= 150.0 }
/// The sea takes some of those who go: more on a long way, and with something that hardly floats.
fn drown(h: &mut Home, km: f32, now: i32, l: &mut Luck) -> u32 {
    let risk = 0.004 * km / 10.0 * (600.0 / h.speed[Task::Float as usize].max(1.0)).clamp(0.4, 4.0);
    if !l.chance(risk) { return 0; }
    let Some(k) = h.who.iter().position(|p| p.age(now) >= 13.0) else { return 0 };
    let gone = h.who.swap_remove(k).id;
    for p in &mut h.who { if p.with == gone { p.with = 0; } }
    h.social.lost = h.social.lost.saturating_add(1);
    1
}

/// One season in one square.
fn square(s: &Shared, sq: &mut Square, i: usize) -> (f32, f32, Option<Home>) {
    let ha = sq.patches.iter().filter(|p| p.idle < 12).map(|p| p.ha).sum::<f32>();
    sq.ha = ha;
    let used = (ha / 10_000.0).min(0.95);
    sq.grazed = std::mem::take(&mut sq.graze);
    sq.life.wild[0] = [1.0 - used, (1.0 - used - sq.grazed / 10_000.0).max(0.02), 1.0];
    let wet = sq.wet;
    sq.life.season(&s.kinds, 0, s.q as usize, wet);
    works::stand(s, sq, i);
    ground::grow(s, sq, i);
    if sq.homes.is_empty() { return (0.0, 1.0, None); }
    if s.now - sq.place.made > 40 { let c = std::mem::take(&mut sq.place.common); sq.place = place(s, sq, i); sq.place.common = c; }
    if s.opts.regard { crate::together::regards(&mut sq.homes); }
    if (s.opts.please || s.opts.regard) && s.now % 4 == 0 { sq.place.common = crate::craft::common(s, &sq.homes); }
    let mut l = Luck::new(s.luck, s.now as u32, i as u64, 8);
    let crowd = s.people[i].0;
    // Nobody is always first.
    let n = sq.homes.len();
    let first = l.below(n);
    for x in 0..n {
        let j = (first + x) % n;
        let mut h = std::mem::take(&mut sq.homes[j]);
        live::season(s, sq, i, &mut h, crowd);
        if s.opts.awake { h.stale = true; }
        sq.homes[j] = h;
    }
    let mut tt = live::Clock::now();
    // Children left alone go to whoever eats best here.
    for j in 0..n {
        if !sq.homes[j].who.is_empty() && !sq.homes[j].who.iter().any(|p| p.age(s.now) >= 13.0) {
            let to = (0..n).filter(|&k| k != j && sq.homes[k].who.iter().any(|p| p.age(s.now) >= 16.0)).max_by(|&a, &b| sq.homes[a].fed.partial_cmp(&sq.homes[b].fed).unwrap());
            let who = std::mem::take(&mut sq.homes[j].who);
            if let Some(to) = to { sq.homes[to].who.extend(who); } else { sq.log.died += who.len() as u32; }
        }
    }
    // What a home leaves behind when its last one is gone lies there, and whoever comes first takes it.
    let left: Vec<usize> = (0..n).filter(|&j| !sq.homes[j].who.is_empty()).collect();
    for j in 0..n {
        if !sq.homes[j].who.is_empty() || left.is_empty() { continue; }
        let to = left[l.below(left.len())];
        let o = std::mem::take(&mut sq.homes[j]);
        let h = &mut sq.homes[to];
        for f in 0..FOODS { h.food[f] += o.food[f]; }
        for g in 0..h.game.len() { h.game[g] += o.game[g]; }
        for it in o.items { match h.items.iter_mut().find(|x| x.d == it.d) { Some(x) => { x.left = (x.left * x.n + it.left * it.n) / (x.n + it.n).max(0.01); x.n += it.n; } None => h.items.push(it) } }
        for b in o.herd { match h.herd.iter_mut().find(|x| x.kind == b.kind) { Some(x) => x.n += b.n, None => if h.herd.len() < 3 { h.herd.push(b) } } }
        h.rows.extend(o.rows);
        h.stale = true;
    }
    sq.homes.retain(|h| !h.who.is_empty());
    if sq.homes.is_empty() { return (0.0, 1.0, None); }
    if s.opts.social && sq.homes.len() > 1 {
        let l = Luck::new(s.luck, s.now as u32, i as u64, 20);
        let mut tally = Tally::default();
        let mut t = Table::new(s, &mut sq.homes, &mut sq.heaps, &mut sq.news, &mut tally, l);
        t.season();
        let (works, put) = (t.works, t.put);
        for k in 0..works::WORKS { sq.works[k] += works[k]; sq.put[k] += put[k]; tally.toil += put[k]; }
        sq.log.deals.add(&tally);
        sq.log.died += tally.killed;
        let mut l = Luck::new(s.luck, s.now as u32, i as u64, 23);
        let mut homes = std::mem::take(&mut sq.homes);
        let n = homes.len();
        for h in &mut homes { works::learn_from(s, sq, h, n, &mut l); }
        sq.homes = homes;
    } else {
        // With nobody about there is nobody who sees that somebody died.
        for h in &mut sq.homes { h.social.lost = 0; }
    }
    // A heap lies as dry as an ordinary store.
    for h in &mut sq.heaps { for x in &mut h.1 { x.1 *= (-3.0 / (s.kinds.food(s.foods[x.0]).keeps * 0.7).max(0.1)).exp() * 0.95; } }
    live::tick(6, &mut tt);
    for j in 0..sq.homes.len() { visit(s, sq, i, j); }
    live::tick(7, &mut tt);
    let mut leaving: Vec<(usize, u32)> = vec![];
    for j in 0..sq.homes.len() {
        let h = &sq.homes[j];
        let mut l = Luck::new(s.luck, s.now as u32, h.id, 2);
        // Whoever is hungry looks for a better place, and now and then somebody just looks.
        let fields: f32 = h.plots.iter().map(|p| p.ha).sum();
        if h.now_fed < 0.9 && l.chance(0.7) || h.fed < 0.95 && l.chance(0.3) || l.chance(0.02) {
            leaving.extend(look_around(s, sq, h, i, fields, &mut l).map(|to| (j, to)));
        }
    }
    let people: f32 = sq.homes.iter().map(|h| h.who.len() as f32).sum();
    let fed = sq.homes.iter().map(|h| h.fed * h.who.len() as f32).sum::<f32>() / people;
    // Whoever owes much to those who leave may go with them.
    if !leaving.is_empty() {
        let go: Vec<(Id, u32)> = leaving.iter().map(|&(j, to)| (sq.homes[j].id, to)).collect();
        for j in 0..sq.homes.len() {
            if leaving.iter().any(|x| x.0 == j) { continue; }
            let h = &sq.homes[j];
            let fields: f32 = h.plots.iter().map(|p| p.ha).sum();
            if let Some(x) = go.iter().find(|x| h.social.owe(x.0) > 60.0 * (1.0 + 4.0 * fields)) { if l.chance(0.5) { leaving.push((j, x.1)); } }
        }
    }
    sq.leaving = leaving.into_iter().map(|(j, to)| (sq.homes[j].id, to)).collect();
    live::tick(8, &mut tt);
    let show = sq.homes[l.below(sq.homes.len())].clone();
    live::tick(9, &mut tt);
    (people, fed, Some(show))
}

/// Those who know this square and the ones around it compare: how much grows there, and how many live there already?
fn look_around(s: &Shared, sq: &Square, h: &Home, i: usize, fields: f32, l: &mut Luck) -> Option<u32> {
    let feeds = |j: usize| {
        let k = &s.kinds;
        // What they know how to take, as far as it does well there.
        let mut v = 0.0;
        for x in &h.know {
            if let Way::Get(Src::Part(p)) = x.way {
                let j0 = p as usize;
                let p = &k.parts[j0];
                let f = s.part_food[j0];
                v += s.land_fit(j, p.plant as usize) * p.per_km2.min(800.0) * h.kcal[f] * 0.3;
            } else if let Way::Get(Src::Beast(b)) = x.way {
                v += s.beast_fit(j, b as usize) * k.beasts[b as usize].young * k.beasts[b as usize].meat * 1000.0 * 0.3;
            }
        }
        v / (s.people[j].0 + 8.0) * (0.4 + 0.6 * s.people[j].1.min(1.0))
    };
    let _ = sq;
    let here = feeds(i) * (1.0 + fields * 2.0);
    let mut best = (here * if h.now_fed < 0.9 { 1.05 } else { 1.3 }, None);
    let over: &[u32] = if crosses(h) { &s.land.across[i] } else { &[] };
    for j in s.land.near(i).chain(over.iter().map(|&j| j as usize)) {
        let v = feeds(j) * (1.0 + 0.2 * l.bell()).max(0.1);
        if v > best.0 { best = (v, Some(j as u32)); }
    }
    best.1
}
impl Shared {
    fn land_fit(&self, j: usize, plant: usize) -> f32 { self.fits[j * self.kinds.plants.len() + plant] }
    fn beast_fit(&self, j: usize, beast: usize) -> f32 { self.herds[j * self.kinds.beasts.len() + beast] }
}

/// Going to see others, and copying what seems to do them good. Copies are not always exact.
fn visit(s: &Shared, sq: &mut Square, i: usize, j: usize) {
    let now = s.now;
    let mut l = Luck::new(s.luck, now as u32, sq.homes[j].id, 3);
    if !l.chance(0.5) { return; }
    let n = sq.homes.len();
    let well = |h: &Home| 2.0 * h.fed + h.spare - 0.2 * h.cold;
    let mut h = std::mem::take(&mut sq.homes[j]);
    let far = n < 2 || l.chance(0.15);
    let o: Option<&Home> = if far {
        let near: Vec<usize> = s.land.near(i).collect();
        l.pick(&near).and_then(|&k| s.shown[k].as_ref())
    } else {
        let pick = |l: &mut Luck| { let x = l.below(n - 1); &sq.homes[if x >= j { x + 1 } else { x }] };
        let (a, b) = (pick(&mut l), pick(&mut l));
        Some(if well(a) > well(b) { a } else { b })
    };
    let read = if let Some(o) = o { learn_from(s, sq, &mut h, o, &mut l) } else { 0 };
    sq.log.read += read;
    sq.homes[j] = h;
}
/// Going to see one home: what they have in use, how they work, what they think.
fn learn_from(s: &Shared, sq: &Square, h: &mut Home, o: &Home, l: &mut Luck) -> u32 {
    let now = s.now;
    let well = |h: &Home| 2.0 * h.fed + h.spare - 0.2 * h.cold;
    let read;
    {
        if !o.know.is_empty() {
            // What they see in use catches the eye.
            let mut best: Option<Known> = None;
            for _ in 0..4 {
                let k = o.know[l.below(o.know.len())];
                if h.knows(&k.way).is_none() && best.map_or(true, |b| k.good > b.good) { best = Some(k); }
            }
            if let Some(k) = best { copy(s, h, o, k, 3, l); crate::marks::shown_with(s, h, o, &k, l); }
            if let Some(k) = crate::marks::ask(s, h, o, l) { copy(s, h, o, k, 3, l); crate::marks::shown_with(s, h, o, &k, l); }
            // Whose field of the same plant stands better, they work theirs the same way.
            for k in &o.know {
                let Way::Field(p) = k.way else { continue };
                let Some(x) = h.knows(&k.way) else { continue };
                if k.n > 0 && k.v[0] * l.between(0.8, 1.2) > h.know[x].v[0] * 1.1 {
                    h.know[x].how = k.how;
                    for y in &mut h.plots { if y.plant == p { y.acts = k.how; } }
                }
            }
        }
        if !o.ideas.is_empty() && s.opts.ideas {
            let d = o.ideas[l.below(o.ideas.len())];
            if !h.ideas.iter().any(|e| e.of == d.of && e.sign == d.sign) { h.ideas.push(Idea { w: d.w * l.between(0.6, 1.1), n: 1, ..d }); }
        }
        read = crate::marks::see(s, sq, h, o, l);
        if s.opts.regard && o.sq == h.sq {
            // They look up to whoever has what they would be glad of themselves.
            let good = crate::craft::glad(s, h, o);
            if good > 0.0 { h.social.feel(o.id, o.social.face, (0.1 * good).min(5.0), now); }
        }
        // Whoever lives better is worth copying in this too.
        if well(o) > well(h) { h.marking += 0.2 * (o.marking - h.marking); }
        h.social.learn_from(&o.social, l);
        h.forget(now, s.opts.hands);
    }
    read
}
impl World {
    /// Only for whoever plays, never in a world that counts: a stranger who can do no more than anybody here can. They saw at one
    /// home how something is done and show it at another, a piece of it in their hand if that home can spare one.
    /// Whether anything comes of it is up to those who live there. False: there is nothing new in it for them.
    pub fn carry(&mut self, from: Id, way: usize, to: Id) -> bool {
        let find = |w: &World, id: Id| w.sq.iter().enumerate().find_map(|(i, q)| q.homes.iter().position(|h| h.id == id).map(|j| (i, j)));
        let (Some((i, j)), Some((x, y))) = (find(self, from), find(self, to)) else { return false };
        let World { s, sq, .. } = self;
        let Some(k) = sq[i].homes[j].know.get(way).copied() else { return false };
        if from == to || sq[x].homes[y].knows(&k.way).is_some() { return false; }
        let o = sq[i].homes[j].clone();
        let mut l = Luck::new(s.luck, s.now as u32, to, 78);
        let h = &mut sq[x].homes[y];
        copy(s, h, &o, k, 8, &mut l);
        let d = if let Way::Use(_, d) = k.way { d } else { k.gives };
        if d != NONE && !h.has(d) {
            if let Some(it) = sq[i].homes[j].items.iter_mut().find(|it| it.d == d && it.n >= 2.0) {
                it.n -= 1.0;
                let left = it.left;
                sq[x].homes[y].items.push(Item { d, n: 1.0, left });
            }
        }
        sq[x].homes[y].stale = true;
        true
    }
}

/// Shows how it is done, with what is needed for it.
fn copy(s: &Shared, h: &mut Home, o: &Home, k: Known, most: usize, l: &mut Luck) {
    let mut todo = vec![k];
    let mut done = 0;
    while let Some(k) = todo.pop() {
        if done >= most || h.knows(&k.way).is_some() || k.gives != NONE && h.know.iter().any(|x| x.gives == k.gives) { continue; }
        let mut c = Known { from: o.id, since: s.now, n: 0, last: s.now, good: k.good * 0.5, hours: 0.0, ..k };
        if let Way::Make(mut t) = c.way {
            if l.chance(0.03) {
                // Not seen well, or remembered wrongly.
                t.size = (t.size as i32 + if l.chance(0.5) { 1 } else { -1 }).clamp(0, 14) as u8;
                match s.nature.known(&t) {
                    Some(Ok(o)) => { c.way = Way::Make(t); c.gives = s.nature.outcome(o).made[0].0; }
                    _ => {}
                }
            }
        }
        if matches!(c.way, Way::Field(_)) && l.chance(0.03) { c.how ^= 1 << l.below(5); }
        for v in &mut c.v { *v *= l.between(0.85, 1.15); }
        h.know.push(c);
        h.stale = true;
        done += 1;
        // How the thing is made, what it is good for, and what goes into it.
        let need: Vec<DesignId> = match k.way { Way::Use(_, d) => vec![d], Way::Make(t) => vec![t.on, t.also, t.with, t.fuel], _ => vec![] };
        for d in need {
            if d == NONE { continue; }
            for x in &o.know { if x.gives == d && h.knows(&x.way).is_none() { todo.push(*x); } }
        }
        if let Way::Make(_) = k.way { for x in &o.know { if matches!(x.way, Way::Use(_, d) if d == k.gives) && h.knows(&x.way).is_none() { todo.push(*x); } } }
    }
    let _ = USES;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::together::{Act, Said, Say, What, Who};

    /// A stranger can show at one home what they saw at another, once; and a world that goes on from a copy is the same world.
    #[test]
    fn a_stranger_carries_what_somebody_knows() {
        let mut w = World::new(163, 8, 6, Default::default());
        for _ in 0..80 { w.season(); }
        let homes: Vec<Id> = w.homes().map(|h| h.id).collect();
        let (from, way, k) = w.homes().find_map(|h| h.know.iter().position(|k| matches!(k.way, Way::Make(_)) && w.homes().any(|o| o.knows(&k.way).is_none())).map(|i| (h.id, i, h.know[i].way))).unwrap();
        let to = *homes.iter().find(|&&t| t != from && w.homes().find(|h| h.id == t).unwrap().knows(&k).is_none()).unwrap();
        let mut copy = World::from_bytes(&w.bytes());
        for _ in 0..12 { w.season(); copy.season(); }
        let all = |w: &World| w.homes().map(|h| format!("{h:?}")).collect::<Vec<_>>();
        assert_eq!(all(&w), all(&copy));
        let mut w = World::from_bytes(&{ let mut w = World::new(163, 8, 6, Default::default()); for _ in 0..80 { w.season(); } w.bytes() });
        assert!(w.carry(from, way, to) && !w.carry(from, way, to));
        assert!(w.homes().find(|h| h.id == to).unwrap().know.iter().any(|x| x.way == k && x.from == from));
    }
    /// Two shores in sight of each other, with homes on both that have something that floats, though badly.
    fn shores() -> (World, usize, usize) {
        let mut w = World::new(181, 32, 0, Opts { lands: 4, ..Default::default() });
        let i = (0..w.sq.len()).find(|&i| !w.s.land.across[i].is_empty()).unwrap();
        let j = w.s.land.across[i][0] as usize;
        let mut l = Luck::new(1, 2, 3, 4);
        for _ in 0..30 { w.new_home(i, &mut l); w.new_home(j, &mut l); }
        (w, i, j)
    }
    #[test]
    fn whoever_loses_somebody_on_the_water_turns_back() {
        let (mut w, ..) = shores();
        let mut drowned = 0;
        for now in 1..400 {
            w.s.now = now;
            for h in w.sq.iter_mut().flat_map(|q| &mut q.homes) { h.social.time = 400.0; h.speed[Task::Float as usize] = 150.0; h.social.lost = 0; }
            let many = |w: &World| w.homes().map(|h| (h.id, h.who.len())).collect::<std::collections::BTreeMap<_, _>>();
            let before = many(&w);
            w.cross();
            let log = w.sq.iter_mut().map(|q| std::mem::take(&mut q.log)).fold(Log::default(), |mut a, b| { a.add(&b); a });
            if log.deals.killed > 0 { continue; }
            drowned += log.drowned;
            let after = many(&w);
            assert!(before.iter().all(|(id, n)| after.get(id).copied().unwrap_or(0) + 1 >= *n));
        }
        assert!(drowned > 0);
    }
    /// Homes that made up their minds to move go, whatever order the homes stand in by then.
    #[test]
    fn whoever_set_out_arrives_and_nobody_else() {
        let (mut w, i, _) = shores();
        let to = w.s.land.near(i).find(|&k| w.s.land.isle[k] == w.s.land.isle[i]).unwrap();
        let ids: Vec<Id> = w.sq[i].homes.iter().map(|h| h.id).collect();
        let last = *ids.last().unwrap();
        w.sq[i].leaving = vec![(ids[0], to as u32), (last, to as u32)];
        // The first is gone for good and another stands in its place.
        w.sq[i].homes.swap_remove(0);
        w.go();
        assert_eq!(w.sq[to].homes.iter().map(|h| h.id).collect::<Vec<_>>(), [last]);
    }
    /// What people give to the heap of their group and work at while they are with people from elsewhere stays where they live.
    #[test]
    fn what_was_given_among_strangers_is_not_lost() {
        let mut w = World::new(7, 8, 0, Opts { obey: true, ..Default::default() });
        let near = |w: &World, i: usize| (0..w.sq.len()).filter(|&j| w.s.land.sq[j].land && j != i && w.s.land.km(i, j) < 15.0).collect::<Vec<_>>();
        let i = (0..w.sq.len()).filter(|&i| w.s.land.sq[i].land).max_by_key(|&i| near(&w, i).len()).unwrap();
        let mut l = Luck::new(7, 0, 0, 40);
        let all: Vec<usize> = near(&w, i).into_iter().chain([i]).collect();
        for &k in &all { for _ in 0..5 { w.new_home(k, &mut l); } }
        let say = |act, toward_is| Said { say: Say { when: What::Hungry, by: 0, to: 0, who: Who::All, who_is: 0, act, toward: Who::Heap, toward_is, much: 2 }, by: 0, since: 0, kept: 0.7, used: 1, from: 0, why: Default::default() };
        w.s.groups.insert(1, Group { id: 1, says: vec![say(Act::Give, 0), say(Act::Toil, 1 << works::PATH)], homes: 5, ..Default::default() });
        for (k, h) in w.sq[i].homes.iter_mut().enumerate() { h.social.of = vec![1]; h.social.time = 200.0; h.kcal[w.s.fat] = 8000.0; h.food[w.s.fat] = 1000.0; h.now_fed = if k == 0 { 0.5 } else { 1.0 }; }
        for now in 1..9 { w.s.now = now; w.meet(); }
        assert!(w.sq[i].heaps.iter().any(|x| x.0 == 1 && together::kcal(&x.1) > 1000.0), "{:?}", w.sq[i].heaps);
        assert!(w.sq[i].works[works::PATH] > 0.0 && w.sq[i].put[works::PATH] > 0.0);
        assert!(all.iter().filter(|&&k| k != i).all(|&k| w.sq[k].heaps.is_empty() && w.sq[k].works[works::PATH] == 0.0));
    }
    /// Somebody who died in a fight or on the water is missed at home when the next season begins.
    #[test]
    fn the_dead_are_not_forgotten() {
        let (mut w, i, _) = shores();
        let mut h = w.sq[i].homes.pop().unwrap();
        h.social.lost = 1;
        live::season(&w.s, &mut w.sq[i], i, &mut h, 10.0);
        assert!(h.social.lost >= 1);
    }
}
