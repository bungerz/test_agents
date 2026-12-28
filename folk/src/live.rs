//! A month as it really happens: work, harvest, carrying, eating, what lies there rots, bodies. The only place where anything really changes.
use crate::{deed::*, given::*, place::*, world::*};
use earth::{body::*, stuff::{Stuff, FEEDS}};

impl World {
    /// Something arrives somewhere: in a heap, or in somebody's mouth.
    fn arrives(&mut self, i: u32, to: Spot, much: f32, food: Option<Stuff>, had: &mut [f32]) {
        match to { Spot::Heap(h) => { let x = &self.heaps[h as usize]; if !x.on { return; } let rots = food.map(|k| lost(&self.cells[x.cell as usize].c, &x.hull, &k, (x.much + much).max(100.0))); let x = &mut self.heaps[h as usize];
                if let Some(r) = rots { x.rots = (x.rots * x.much + r * much) / (x.much + much).max(1e-3); } x.much += much; add(&mut x.who, i, much, 0.0); }
            Spot::Body(b) => if self.p[b as usize].on { had[b as usize] += much; }, _ => {} }
    }
    /// How much is still missing until there lies as much as this deed is meant to bring, or until that mouth is full?
    fn lacks(&self, d: &Deed, had: &[f32]) -> f32 { match d.to { Spot::Heap(t) if d.till.is_finite() => { let x = &self.heaps[t as usize]; (d.till * NEED * x.mouths.max(1.0) - x.much).max(0.0) } Spot::Body(b) => if self.p[b as usize].on { (NEED * self.mouth(b) - had[b as usize]).max(0.0) } else { 0.0 }, _ => f32::INFINITY } }
    pub fn free(&self, i: u32) -> f32 { (DAY * 30.4 - self.p[i as usize].hours).max(0.0) }
    /// Works up to so many hours, as far as the month goes; what part of it was done?
    fn works(&mut self, i: u32, hours: f32) -> f32 { let part = (self.free(i) / hours.max(1e-3)).clamp(0.0, 1.0); self.p[i as usize].hours += hours * part; part }
    fn is_on(&self, i: u32, d: &Deed, m: usize) -> bool { d.at(m) && self.now(i, d) }

    /// Somebody takes from where others stand ready against such as them. While none of these is there one takes. When one is, one goes away again, or goes on all the same and it comes to blows.
    /// What part of what one wants can one take?
    fn may_take(&mut self, i: u32, s: Spot, dares: bool, many: f32) -> f32 {
        let (ready, cell) = match s { Spot::Field(f) => (&self.fields[f as usize].ready, self.fields[f as usize].cell), Spot::Heap(h) => (&self.heaps[h as usize].ready, self.heaps[h as usize].cell), _ => return 1.0 };
        let mut against: Vec<u32> = vec![]; let (mut nobody, mut arms, mut n) = (1.0, 0.0, 0.0); for r in ready.iter().chain(&self.cells[cell as usize].ready) { if r.0 != i && self.p[r.0 as usize].on && !against.contains(&r.0) && self.against(r.0, &r.1, i, s) { against.push(r.0); nobody *= 1.0 - r.2; arms += self.arm(r.0) * r.2; n += r.2; } }
        if n <= 0.0 { return 1.0; } if !dares { self.count.away += 1.0; return nobody; } if self.l.chance(nobody) { return 1.0; }
        let won = self.l.chance(struggle(many, self.arm(i), n, arms / n)); let hit = against[self.l.below(against.len())]; self.fight(i, hit, won); for a in against { self.p[a as usize].skill[2] += 20.0; } if won { 1.0 } else { nobody }
    }
    fn fight(&mut self, i: u32, q: u32, won: bool) { self.count.fights += 1.0; self.p[i as usize].skill[2] += 20.0; self.blow(i, if won { 0.2 } else { 1.0 }); self.blow(q, if won { 1.0 } else { 0.2 }); }
    /// A blow hurts, and one is afraid for one's life. Those close to one feel a part of it.
    fn blow(&mut self, i: u32, hard: f32) { if !self.p[i as usize].on { return; } let p = &mut self.p[i as usize]; let die = DIES * hard * hard; p.hurt += hard * HURTS; p.pain += hard * HURTS + die * FEAR; p.feels -= hard * HURTS + die * FEAR; if self.l.chance(die) { self.dies(i, 0); } }

    pub fn live_month(&mut self, m: usize) {
        let mut all: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on).collect(); let mut l = self.l.clone(); l.mixup(&mut all); self.l = l; let who: Vec<u32> = all.iter().copied().filter(|i| self.p[*i as usize].acts).collect(); let mut had = vec![0.0f32; self.p.len()]; for i in &all { let p = &mut self.p[*i as usize]; p.feels = 0.0; p.pain = 0.0; p.hours = 0.0; }
        // how many do the same thing, asked by the same one, this month: they are there together
        let mut same: std::collections::HashMap<u32, f32> = Default::default(); for i in &who { for d in &self.p[*i as usize].life { if d.told != 0 && d.verb != Verb::Say && self.is_on(*i, d, m) { *same.entry(d.told).or_default() += 1.0; } } }
        let beside = |d: &Deed| if d.told == 0 { 1.0 } else { same.get(&d.told).copied().unwrap_or(1.0).max(1.0) };
        // the fire, the food and looking after small ones: shared by those who eat there, each as far as their size goes
        for &i in &who { let p = &self.p[i as usize]; let h = if let Some(Spot::Heap(x)) = self.fire(i) { let x = &self.heaps[x as usize]; (FIRE + MOUTH * x.mouths + CHILD * x.small) * p.size / x.fires.max(1e-3) + apart(x.cell, p.cell) / WALKS } else { FIRE + MOUTH + CHILD * p.follow }; let p = &mut self.p[i as usize]; p.hours = (ORDER * p.size + h).min(DAY) * 30.4; }
        for &i in &who { for k in 0..self.p[i as usize].life.len() { let Some(d) = self.p[i as usize].life.get(k).copied() else { break }; if !self.is_on(i, &d, m) { continue; } match d.verb { Verb::Stay => { let h = d.much * 30.4 * self.p[i as usize].size; self.works(i, h); }
            // going at somebody: one of those meant, whoever one meets
            Verb::Press if d.from == Spot::None => { let there: Vec<u32> = match d.to { Spot::Body(b) => vec![b], Spot::Place(c) => self.cells[c as usize].people.clone(), _ => vec![] }.into_iter().filter(|q| { let x = &self.p[*q as usize]; *q != i && x.on && x.acts && x.cell == self.p[i as usize].cell && self.against(i, &d.whom, *q, d.from) }).collect(); if there.is_empty() { continue; } let q = there[self.l.below(there.len())]; let won = self.l.chance(struggle(beside(&d), self.arm(i), 1.0, self.arm(q))); self.p[q as usize].skill[2] += 20.0; self.fight(i, q, won); } _ => {} } } }
        let mut was = 0.0; let mut spent = |s: &mut World, k: usize| { let now: f64 = who.iter().map(|i| s.p[*i as usize].hours as f64).sum(); s.count.spent[k] += now - was; was = now; }; spent(self, 0);
        self.gathers(&who, m, &beside, &mut had); spent(self, 1); self.sows(&who, m); self.ripens(m); self.reaps(&who, m, &beside, &mut had); spent(self, 2); self.carries(&who, m, &beside, &mut had); spent(self, 3); self.eats_now(&all, &mut had);
        for i in &all { let need = NEED * self.mouth(*i); self.count.food[2] += had[*i as usize].min(need) as f64; self.count.food[3] += need as f64; }
        let mut rots = 0.0; for h in self.heaps.iter_mut().filter(|h| h.on) { let was = h.much; h.much *= (1.0 - h.rots.clamp(0.0, 0.9999)).powf(1.0 / 12.0); rots += (was - h.much) as f64; } self.count.food[4] += rots;
        self.bodies(&all, &had);
    }
    /// Out into the wild, everybody at the same time: the more hours all together spend there, the less an hour brings.
    fn gathers(&mut self, who: &[u32], m: usize, beside: &impl Fn(&Deed) -> f32, had: &mut [f32]) {
        struct Out { i: u32, d: Deed, c: usize, w: usize, hours: f32, each: f32 } let mut out: Vec<Out> = vec![]; let mut nothing = vec![]; let mut there: std::collections::HashMap<(usize, usize), f32> = Default::default(); for x in &mut self.cells { for w in &mut x.wild { w.last[m] = 0.0; } }
        for &i in who { if !self.p[i as usize].on { continue; } let mut free = self.free(i); for d in &self.p[i as usize].life { let Spot::Wild(c) = d.from else { continue }; if d.verb != Verb::Move || !self.is_on(i, d, m) { continue; } let Some(w) = self.cells[c as usize].wild.iter().position(|w| w.kind == d.what && w.open[m]) else { nothing.push((i, c, d.what, d.much * self.p[i as usize].size * self.able(i, 0))); continue }; if self.lacks(d, had) <= 0.0 { continue; }
            let hours = (d.much * self.p[i as usize].size).min(free); free -= hours; let each = (1.0 - 2.0 * roams(c, self.p[i as usize].cell) / WALKS / 8.0).max(0.0) * self.able(i, 0); if hours * each > 0.0 { out.push(Out { i, d: *d, c: c as usize, w, hours, each }); } } }
        for (i, c, what, hours) in nothing { let when = self.month; self.p[i as usize].knows.saw(c, what, m, hours, 0.0, when, apart); }
        for x in &out { self.cells[x.c].wild[x.w].last[m] += x.hours * x.each; *there.entry((x.c, x.w)).or_default() += x.hours * self.able(x.i, 0); }
        // one stops when there is enough, in the order in which people come home
        let rate = |s: &World, x: &Out| { let w = &s.cells[x.c].wild[x.w]; if w.large { thins(w.had, hunts(&s.n.kinds[w.kind as usize], w.had, beside(&x.d), s.arm(x.i)), w.last[m]) } else { w.an_hour(w.last[m], m) } }; let rates: Vec<f32> = out.iter().map(|x| rate(self, x)).collect();
        for (x, r) in out.iter().zip(rates) { let much = (x.hours * x.each * r).min(self.lacks(&x.d, had)); let part = much / (x.hours * x.each * r).max(1e-6); let done = self.works(x.i, x.hours * part); self.p[x.i as usize].skill[0] += x.hours * part * done; let when = self.month; if much * done > 0.0 { self.p[x.i as usize].knows.saw(x.c as u16, x.d.what, m, there[&(x.c, x.w)], r, when, apart); } let food = self.cells[x.c].wild[x.w].food; if much * done > 0.0 { self.count.food[0] += (much * done) as f64; self.arrives(x.i, x.d.to, much * done, Some(food), had); } }
    }
    /// Work on the fields. At the wrong time of the year, or where something still stands, nothing comes of it.
    fn sows(&mut self, who: &[u32], m: usize) {
        for &i in who { for k in 0..self.p[i as usize].life.len() { let Some(d) = self.p[i as usize].life.get(k).copied() else { break }; let Spot::Field(f) = d.to else { continue }; if d.verb != Verb::Move || !self.is_on(i, &d, m) { continue; } let x = &self.fields[f as usize]; if !x.on || x.kind != d.what { continue; } let kind = d.what as usize;
            let s = self.able(i, 1); let ha = (d.much * self.p[i as usize].size / d.lasts.max(1) as f32).min(x.ha - x.sown).max(0.0); let each = 400.0 * self.made[self.p[i as usize].hands[0] as usize].digs / s + 20.0 / s + 20.0 * apart(x.cell, self.p[i as usize].cell) / WALKS; let good = x.stands <= 0.0 && in_time(m, self.ripe(kind), self.stays(kind)); let done = self.works(i, ha * each); self.p[i as usize].skill[1] += ha * each * done; let (when, at) = (self.month, self.fields[f as usize].cell); if ha * done > 0.0 { let k = self.p[i as usize].knows.field(at, d.what); k.sow = each * s; if !good { k.came[m] = 0.0; k.when[m] = when; } } if !good || ha * done <= 0.0 { continue; }
            let ha = ha * done; let b = &mut self.p[i as usize].bred[kind - SOWN.start]; let x = &mut self.fields[f as usize]; if x.sown <= 0.0 { x.bred = x.bred.max(*b); } *b = b.max(x.bred); let per = harvest(&self.n, &self.cells[x.cell as usize].c, kind, x.bred, x.rich); x.sown += ha; add(&mut x.who, i, ha * per, 0.0); } }
    }
    fn ripens(&mut self, m: usize) {
        for f in 0..self.fields.len() { let x = &self.fields[f]; if !x.on { continue; } let kind = x.kind as usize; let r = self.ripe(kind); if r == m { if x.sown <= 0.0 { let x = &mut self.fields[f]; x.grew = 0.0; x.stands = 0.0; x.who.clear(); continue; }
                let c = &self.cells[x.cell as usize]; let (px, py) = (self.off.0 + (x.cell as usize % SIDE) as f32, self.off.1 + (x.cell as usize / SIDE) as f32); let rich = x.rich * (x.ha / x.sown.max(0.01)).max(1.0); let good = self.n.year((self.month / 12) as u64, px, py, 0.25); let per = harvest(&self.n, &c.c, kind, x.bred, rich) * good;
                let grew = per * x.sown; let eats = grew / 1000.0 * self.n.kinds[kind].takes; let shifts = self.n.kinds[kind].shifts.ln(); let x = &mut self.fields[f]; x.grew = grew; x.stands = grew; x.rich = (x.rich - 0.6 * eats / x.ha.max(0.01)).max(0.0); x.bred = (x.bred + 0.0035 / shifts).min(1.0); x.sown = 0.0;
                let put: f32 = x.who.iter().map(|w| w.1).sum(); if put > 0.0 { for w in &mut x.who { w.1 *= grew / put; } } let (b, who, cell) = (x.bred, x.who.clone(), x.cell); let (when, stays) = (self.month, self.stays(kind)); let each = |s: &World, i: u32| reaps(&s.n, kind, &s.made[s.p[i as usize].hands[0] as usize].stuff) + grinds(&s.n, kind); for w in &who { if !self.p[w.0 as usize].on || w.1 <= 0.0 { continue; } let months: Vec<u8> = self.p[w.0 as usize].life.iter().filter(|d| d.to == Spot::Field(f as u32)).flat_map(|d| (0..12u8).filter(|m| d.at(*m as usize) && in_time(*m as usize, r, stays))).collect(); let reap = each(self, w.0); let k = self.p[w.0 as usize].knows.field(cell, kind as u8); for m in months { k.came[m as usize] = per; k.when[m as usize] = when; } k.ripe = r as u8; k.stays = stays as u8; k.reap = reap; } for w in who { let b0 = &mut self.p[w.0 as usize].bred[kind - SOWN.start]; *b0 = b0.max(b); } }
            else if (m + 12 - r) % 12 == self.stays(kind) { self.field_year(f); } }
    }
    fn reaps(&mut self, who: &[u32], m: usize, beside: &impl Fn(&Deed) -> f32, had: &mut [f32]) {
        for &i in who { for k in 0..self.p[i as usize].life.len() { let Some(d) = self.p[i as usize].life.get(k).copied() else { break }; let Spot::Field(f) = d.from else { continue }; if d.verb != Verb::Move || !self.is_on(i, &d, m) { continue; } let x = &self.fields[f as usize]; if !x.on || x.kind != d.what || x.stands <= 0.0 { continue; }
            // one goes on until one has the part one wants
            let kind = x.kind as usize; let c = x.cell; let want = (d.much * x.grew - of(&x.who, i).1).min(x.stands).min(self.lacks(&d, had)); if want <= 0.0 { continue; } let want = want * self.may_take(i, d.from, d.dares, beside(&d)); if want <= 0.0 || !self.p[i as usize].on { continue; }
            let edge = self.made[self.p[i as usize].hands[0] as usize].stuff; let per = (reaps(&self.n, kind, &edge) + grinds(&self.n, kind)) / self.able(i, 1) + apart(c, self.p[i as usize].cell) * bring(1.0) / self.p[i as usize].size * 1000.0 / self.n.kinds[kind].food.get(FEEDS).max(50.0); let done = self.works(i, want * per); let got = want * done; self.p[i as usize].skill[1] += want * per * done;
            let x = &mut self.fields[f as usize]; x.stands -= got; add(&mut x.who, i, 0.0, got); let food = self.n.kinds[kind].food; self.arrives(i, d.to, got, Some(food), had); } }
    }
    /// From heap to heap, and into other people's mouths.
    fn carries(&mut self, who: &[u32], m: usize, beside: &impl Fn(&Deed) -> f32, had: &mut [f32]) {
        for &i in who { for k in 0..self.p[i as usize].life.len() { let Some(d) = self.p[i as usize].life.get(k).copied() else { break }; let Spot::Heap(h) = d.from else { continue }; if d.verb != Verb::Move || d.to == Spot::Body(i) || !self.is_on(i, &d, m) { continue; } let x = &self.heaps[h as usize]; if !x.on || x.much <= 0.0 { continue; }
            let want = if let Spot::Body(b) = d.to { d.much * NEED * self.mouth(b) } else { d.much * self.p[i as usize].size }.min(x.much).min(self.lacks(&d, had)); if want <= 0.0 { continue; } let (c, rots) = (x.cell, x.rots); let asked = if let Spot::Body(b) = d.to { d.much * NEED * self.mouth(b) } else { d.much * self.p[i as usize].size }; let want = want * self.may_take(i, d.from, d.dares, beside(&d)); let when = self.month; if self.fire(i) != Some(d.from) { self.p[i as usize].knows.got(d.from, m, want / asked.max(1e-3), when); } if want <= 0.0 || !self.p[i as usize].on { continue; }
            let way = apart(c, self.p[i as usize].cell).max(apart(c, self.where_is(d.to))); let done = self.works(i, want / CARRIED / self.p[i as usize].size * (2.0 * way / WALKS + 0.2)); let got = want * done; let x = &mut self.heaps[h as usize]; x.much -= got; add(&mut x.who, i, 0.0, got);
            if let Spot::Heap(t) = d.to { let y = &mut self.heaps[t as usize]; y.rots = (y.rots * y.much + rots * got) / (y.much + got).max(1e-3); } self.arrives(i, d.to, got, None, had); } }
    }
    /// Everybody eats until they are full. Who comes first takes, and who comes first is luck. Who has no fire of their own eats where the one eats whom they go after, and from whatever else lies where they live.
    fn eats_now(&mut self, all: &[u32], had: &mut [f32]) {
        for &i in all { let p = &self.p[i as usize]; if !p.on { continue; } let need = NEED * self.mouth(i); if need <= 0.0 { continue; } let mut from = self.meals(i, &p.life); if !p.life.iter().any(|d| d.to == Spot::Body(i) && matches!(d.from, Spot::Heap(_))) { for h in &self.cells[p.cell as usize].heaps { if !from.contains(h) { from.push(*h); } } }
            for h in from { let left = need - had[i as usize]; if left <= 0.01 || !self.p[i as usize].on { break; } let x = &self.heaps[h as usize]; if !x.on || x.much <= 0.0 { continue; } let dares = self.p[i as usize].life.iter().any(|d| d.dares && d.from == Spot::Heap(h) && d.to == Spot::Body(i)); let want = left * self.may_take(i, Spot::Heap(h), dares, 1.0); if !self.p[i as usize].on { break; } let x = &mut self.heaps[h as usize]; let got = want.min(x.much); x.much -= got; add(&mut x.who, i, 0.0, got); had[i as usize] += got; } }
    }
    fn bodies(&mut self, all: &[u32], had: &[f32]) {
        let ill: Vec<f32> = self.cells.iter().map(|c| self.n.ill(c.people.len() as f32)).collect();
        for &i in all { if !self.p[i as usize].on { continue; } let (whole, mouth, age) = (self.whole(i), self.mouth(i), self.age(i)); let p = &mut self.p[i as usize]; let ate = had[i as usize].min(NEED * mouth); p.hungry = p.hungry * MENDS + (1.0 - (ate / NEED + p.gets) / whole).max(0.0); p.ate += ate;
            // it grows towards what it would be if it had always had enough, the hungrier the less
            if age < GROWS_UNTIL { p.size += (grows_to(age + 1) - p.size).max(0.0) * (1.0 - p.hungry).max(0.0); } self.count.lived += 1.0 / 12.0; let bad = self.starving(i); self.p[i as usize].pain += bad; }
        for &i in all { let p = &self.p[i as usize]; if !p.on { continue; } let with: f32 = p.dear.iter().filter(|d| self.p[d.0 as usize].on).map(|d| (p.heart[0] * d.1).min(1.0) * self.p[d.0 as usize].pain).sum(); let f = a_month(p.hungry, p.size, p.hours, self.fresh(i), self.alone(i), with, self.liked(i, &p.life)); let p = &mut self.p[i as usize]; p.feels += f; p.worked += p.hours; }
        for &i in all { if !self.p[i as usize].on { continue; } let (p, age) = (&self.p[i as usize], self.age(i)); let (hungry, cell, size) = (p.hungry, p.cell, p.size);
            // a child is born; or one begins, the sooner the less milk flows
            if p.due == self.month { let by = p.by; self.p[i as usize].bore = self.month; self.is_born(i, by, cell); self.count.born += 1.0; }
            else if p.woman && p.due < self.month && self.month - p.bore > 2 && bears(age) > 0.0 { let nurses = if p.gives > 0.0 { milk(self.month - p.bore) } else { 0.0 }; if self.l.chance(CONCEIVES * bears(age) * (1.0 - hungry).max(0.0) * (1.0 - nurses)) { if let Some(f) = self.meets(i) { let p = &mut self.p[i as usize]; p.due = self.month + BEFORE.0; p.by = f; } } }
            let die = frail(age) / 12.0 + ill[cell as usize] * 0.01 * (2.0 - size) + STARVES.1 * (hungry - lasts(size)).max(0.0); if self.l.chance(die) { let acts = self.p[i as usize].acts; self.dies(i, if hungry > lasts(size) { 1 } else if acts { 3 } else { 2 }); }
            else if !self.p[i as usize].acts && size >= ACTS { self.starts(i); } }
    }
    /// Which man? Whoever is there and not of her kin, the closer to her the sooner; one from around only if there is none.
    fn meets(&mut self, i: u32) -> Option<u32> {
        let cell = self.p[i as usize].cell; for far in [0.5, KNOWS as f32 + 0.5] { let mut men: Vec<(u32, f32)> = vec![]; for (c, x) in self.cells.iter().enumerate() { if x.people.is_empty() || apart(c as u16, cell) > far { continue; } for q in &x.people { let p = &self.p[*q as usize]; if self.age(*q) >= GROWN && !p.woman && !self.kin(i, *q) { men.push((*q, 0.05 + self.dear(i, *q).powi(2))); } } }
            if !men.is_empty() { let mut x = self.l.unit() * men.iter().map(|m| m.1).sum::<f32>(); for m in &men { x -= m.1; if x <= 0.0 { return Some(m.0); } } return Some(men[0].0); } } None
    }
}
