//! A month as it really happens: work, harvest, carrying, eating, what lies there rots, bodies. The only place where anything really changes.
use crate::{deed::*, given::*, place::*, world::*};
use earth::{body::*, stuff::Stuff};

impl World {
    /// Something arrives somewhere: in a heap, a mouth, or somebody else's hands.
    fn arrives(&mut self, i: u32, to: Spot, _m: usize, much: f32, food: Option<Stuff>, had: &mut [f32]) {
        match to { Spot::Heap(h) => { let x = &self.heaps[h as usize]; if !x.on { return; } let rots = food.map(|k| lost(&self.cells[x.cell as usize].c, &x.hull, &k, (x.much + much).max(100.0))); let x = &mut self.heaps[h as usize];
                if let Some(r) = rots { x.rots = (x.rots * x.much + r * much) / (x.much + much).max(1e-3); } x.much += much; add(&mut x.who, i, much, 0.0); }
            Spot::Body(b) => if self.p[b as usize].on { had[b as usize] += much; }, _ => {} }
    }
    /// How much is still missing until there lies as much as this deed is meant to bring?
    fn lacks(&self, d: &Deed) -> f32 { if let Spot::Heap(t) = d.to { (d.till - self.heaps[t as usize].much).max(0.0) } else { f32::INFINITY } }
    /// Works up to so many hours, as far as the month goes; what part of it was done?
    fn works(&mut self, i: u32, hours: f32) -> f32 { let p = &mut self.p[i as usize]; let part = ((DAY * 30.4 - p.hours) / hours.max(1e-3)).clamp(0.0, 1.0); p.hours += hours * part; part }
    /// Does this one do it now, going by what the others did?
    fn is_on(&self, d: &Deed, m: usize) -> bool { d.at(m) && self.does(d) }

    /// Somebody takes from where somebody would press for it. While nobody of them is there one takes; when somebody is, one sees them and goes away again, or lets it come to a fight.
    /// What part of the month can one take?
    fn may_take(&mut self, i: u32, s: Spot, ratio: f32, many: f32, worth: f32) -> f32 {
        let (ready, cell, first) = match s { Spot::Field(f) => (self.fields[f as usize].ready.clone(), self.fields[f as usize].cell, self.fields[f as usize].first), Spot::Heap(h) => (self.heaps[h as usize].ready.clone(), self.heaps[h as usize].cell, self.heaps[h as usize].first), _ => return 1.0 };
        if !self.way.takes && ratio <= 0.0 && !self.near(i, first) { return 0.0; }
        let mut against = vec![]; let mut nobody = 1.0; let (mut arms, mut n) = (0.0, 0.0); for r in ready.iter().chain(&self.cells[cell as usize].ready.clone()) { if r.1 > ratio && self.p[r.0 as usize].on && !self.near(r.0, i) && !against.contains(&r.0) { against.push(r.0); nobody *= 1.0 - r.2; arms += self.arm(r.0) * r.2; n += r.2; } }
        if ready.iter().any(|r| r.1 > ratio) || ratio < 0.5 { match s { Spot::Field(f) => self.fields[f as usize].tries += 1.0, Spot::Heap(h) => self.heaps[h as usize].tries += 1.0, _ => {} } }
        if n <= 0.0 { return 1.0; }
        let win = struggle(many, self.arm(i), n, arms / n); if win * worth < (1.0 - win) * BEATEN || win < 0.5 { self.count.away += 1.0; return nobody; }
        if self.l.chance(nobody) { return 1.0; }
        let won = self.l.chance(win); self.count.fights += 1.0; self.blow(i, if won { 0.2 } else { 1.0 }); let hit = against[self.l.below(against.len())]; self.blow(hit, if won { 1.0 } else { 0.2 }); for a in against { self.p[a as usize].skill[2] += 20.0; } self.p[i as usize].skill[2] += 20.0; if won { 1.0 } else { nobody }
    }
    fn blow(&mut self, i: u32, hard: f32) { if !self.p[i as usize].on { return; } let p = &mut self.p[i as usize]; p.hurt += hard * HURTS; p.feels -= hard * HURTS; p.fights += 1.0; if !self.settling && self.l.chance(DIES * hard * hard) { self.dies(i, 0); } }

    pub fn live_month(&mut self, m: usize) {
        let mut who: Vec<u32> = (0..self.p.len() as u32).filter(|i| self.p[*i as usize].on && self.p[*i as usize].grown).collect(); let mut l = self.l.clone(); l.mixup(&mut who); self.l = l; let mut had = vec![0.0f32; self.p.len()];
        for h in &mut self.heaps { h.level[m] = 0.0; } for c in &mut self.cells { for w in &mut c.wild { w.last[m] = 0.0; } }
        // how many do the same thing told by the same one this month
        let mut same: std::collections::HashMap<u32, f32> = Default::default(); for i in &who { for d in &self.p[*i as usize].life { if d.told != 0 && self.is_on(d, m) { *same.entry(d.told).or_default() += 1.0; } } }
        let beside = |d: &Deed| if d.told == 0 { 1.0 } else { same.get(&d.told).copied().unwrap_or(1.0).max(1.0) };
        for &i in &who { let mut h = ORDER * 30.4 + CHILD * 30.4 * self.small(i) + MOUTH * 30.4 * self.mouths(i); if let Some(Spot::Heap(x)) = self.eats(i) { let x = &self.heaps[x as usize]; h += 30.4 * (FIRE / x.fires.max(1.0) + apart(x.cell, self.p[i as usize].cell) / WALKS); } else { h += 30.4 * FIRE; } self.p[i as usize].hours = h; }
        // out into the wild, and onto the fields; everybody at the same time, so what comes of it is shared out after
        let mut out: Vec<(u32, Deed, usize, f32, f32)> = vec![];
        for &i in &who { let cell = self.p[i as usize].cell; for k in 0..self.p[i as usize].life.len() { let Some(d) = self.p[i as usize].life.get(k).copied() else { break }; if !self.is_on(&d, m) { continue; } match d.verb {
            Verb::Stay => { self.works(i, d.much * 30.4); }
            Verb::Move => match (d.from, d.to) {
                (Spot::Wild(c), _) => { let Some(w) = self.cells[c as usize].wild.iter().position(|w| w.kind == d.what) else { continue }; if !self.cells[c as usize].wild[w].open[m] { continue; } let part = (1.0 - 2.0 * roams(c, cell) / WALKS / 8.0).max(0.0); let goes = d.much * self.p[i as usize].part.get(k).map_or(1.0, |p| p[m]); let done = self.works(i, goes); let h = goes * done * part * self.skilled(i, 0); self.p[i as usize].skill[0] += goes * done; self.cells[c as usize].wild[w].last[m] += h; out.push((i, d, w, h, beside(&d))); }
                (_, Spot::Field(f)) => { if !self.fields[f as usize].on || self.fields[f as usize].kind != d.what || self.fields[f as usize].stands > 0.0 || !in_time(m, self.ripe(d.what as usize), self.stays(d.what as usize)) { continue; } let s = self.skilled(i, 1); let ha = (d.much / d.lasts.max(1) as f32).min(self.fields[f as usize].ha - self.fields[f as usize].sown).max(0.0); let each = 400.0 * self.made[self.p[i as usize].hands[0] as usize].digs / s + 20.0 / s; let done = self.works(i, ha * each); self.p[i as usize].skill[1] += ha * each * done;
                    let x = &mut self.fields[f as usize]; let ha = ha * done; let k = d.what as usize; let b = &mut self.p[i as usize].bred[k - SOWN.start]; x.bred = if x.sown > 0.0 { x.bred } else { x.bred.max(*b) }; *b = b.max(x.bred); let per = harvest(&self.n, &self.cells[x.cell as usize].c, k, x.bred, x.rich); x.sown += ha; add(&mut x.who, i, ha * per, 0.0); }
                _ => {} },
            Verb::Press => if let Spot::Body(_) = d.to { let on: Vec<u32> = match d.when { If::Not(t) => self.told[t as usize].no.clone(), _ => vec![] }; for q in on { if q == i || !self.p[q as usize].on || !self.p[i as usize].on || self.p[q as usize].cell != self.p[i as usize].cell { continue; } let win = struggle(beside(&d), self.arm(i), 1.0, self.arm(q)); let won = self.l.chance(win); self.count.fights += 1.0; self.p[i as usize].skill[2] += 20.0; self.blow(q, if won { 1.0 } else { 0.2 }); self.blow(i, if won { 0.2 } else { 1.0 }); } },
        } } }
        for (i, d, w, h, many) in out { let Spot::Wild(c) = d.from else { continue }; if !self.p[i as usize].on || h <= 0.0 { continue; } let x = &self.cells[c as usize].wild[w]; let much = if x.large { h * thins(x.had, hunts(&self.n.kinds[x.kind as usize], x.had, many, self.arm(i)), x.last[m]) } else { x.an_hour(x.last[m], m) * h }; let food = x.food; self.arrives(i, d.to, m, much, Some(food), &mut had); }
        // what is ripe
        for f in 0..self.fields.len() { let x = &self.fields[f]; if !x.on { continue; } let kind = x.kind as usize; let r = self.ripe(kind); if r == m { if x.sown <= 0.0 { self.fields[f].grew = 0.0; self.fields[f].stands = 0.0; self.fields[f].who.clear(); continue; }
                let c = &self.cells[x.cell as usize]; let (px, py) = (self.off.0 + (x.cell as usize % SIDE) as f32, self.off.1 + (x.cell as usize / SIDE) as f32); let rich = x.rich * (x.ha / x.sown.max(0.01)).max(1.0); let good = self.n.year((self.month / 12) as u64, px, py, 0.25); let per = harvest(&self.n, &c.c, kind, x.bred, rich) * good;
                let grew = per * x.sown; let eats = grew / 1000.0 * self.n.kinds[kind].takes; let shifts = self.n.kinds[kind].shifts.ln(); let x = &mut self.fields[f]; x.grew = grew; x.stands = grew; x.rich = (x.rich - 0.6 * eats / x.ha.max(0.01)).max(0.0); x.bred = (x.bred + 0.0035 / shifts).min(1.0); x.sown = 0.0;
                let per_put: f32 = x.who.iter().map(|w| w.1).sum(); if per_put > 0.0 { for w in &mut x.who { w.1 *= grew / per_put; } } let (b, who) = (x.bred, x.who.clone()); for w in who { let b0 = &mut self.p[w.0 as usize].bred[kind - SOWN.start]; *b0 = b0.max(b); } }
            else if (m + 12 - r) % 12 == self.stays(kind) { self.field_year(f); } }
        for &i in &who { let cell = self.p[i as usize].cell; for k in 0..self.p[i as usize].life.len() { if !self.p[i as usize].on { break; } let Some(d) = self.p[i as usize].life.get(k).copied() else { break }; if d.verb != Verb::Move || !self.is_on(&d, m) { continue; } let Spot::Field(f) = d.from else { continue }; let x = &self.fields[f as usize]; if !x.on || x.kind != d.what || x.stands <= 0.0 { continue; }
            let kind = x.kind as usize; let want = (d.much / x.plan.1.max(1.0) * x.grew / d.lasts.max(1) as f32).min(x.stands); let put = of(&x.who, i).0; let c = x.cell; let x_grew = x.grew; let part = self.may_take(i, d.from, put / (d.much * x_grew).max(1e-3), beside(&d), want * self.p[i as usize].worth); let want = (want * part).min(self.lacks(&d)); if want <= 0.0 || !self.p[i as usize].on { continue; }
            let edge = self.made[self.p[i as usize].hands[0] as usize].stuff; let per = (reaps(&self.n, kind, &edge) + grinds(&self.n, kind)) / self.skilled(i, 1); let mut most = want; if apart(c, cell) > 0.0 { most = most.min(85.0 * 30.0 * beside(&d)); } let done = self.works(i, most * per + 20.0 * apart(c, cell) / WALKS); let got = most * done; self.p[i as usize].skill[1] += most * per * done;
            let x = &mut self.fields[f as usize]; x.stands -= got; add(&mut x.who, i, 0.0, got); if put <= 0.0 { self.count.took += got; } let food = self.n.kinds[kind].food; self.arrives(i, d.to, m, got, Some(food), &mut had); } }
        // from heap to heap, and into other people's mouths
        for &i in &who { let cell = self.p[i as usize].cell; for k in 0..self.p[i as usize].life.len() { if !self.p[i as usize].on { break; } let Some(d) = self.p[i as usize].life.get(k).copied() else { break }; if d.verb != Verb::Move || !self.is_on(&d, m) || d.to == Spot::Body(i) { continue; } let Spot::Heap(h) = d.from else { continue }; let x = &self.heaps[h as usize]; if !x.on || x.much <= 0.0 { continue; }
            let want = if let Spot::Body(_) = d.to { d.much * NEED } else { d.much }.min(x.much).min(self.lacks(&d)); let (c, rots) = (x.cell, x.rots); let r = self.ratio(i, h, want); let want = want * self.may_take(i, d.from, r, beside(&d), want * self.p[i as usize].worth); if want <= 0.0 || !self.p[i as usize].on { continue; }
            let way = apart(c, cell).max(apart(c, self.where_is(d.to).min((SIDE * SIDE) as u16 - 1))); let done = self.works(i, want / 85.0 * (2.0 * way / WALKS + 0.2)); let got = want * done; let x = &mut self.heaps[h as usize]; x.much -= got; add(&mut x.who, i, 0.0, got); if r <= 0.0 { self.count.took += got; }
            if let Spot::Heap(t) = d.to { let y = &mut self.heaps[t as usize]; y.rots = (y.rots * y.much + rots * got) / (y.much + got).max(1e-3); } self.arrives(i, d.to, m, got, None, &mut had); } }
        // eating, see `meals`
        let meals: Vec<Vec<u32>> = who.iter().map(|i| self.meals(*i, &self.p[*i as usize].life)).collect();
        for round in 0..3 { let mut wants: Vec<(u32, u32, f32)> = vec![]; let mut all = vec![0.0f32; self.heaps.len()];
            for (&i, v) in who.iter().zip(&meals) { let Some(&h) = v.get(round) else { continue }; let left = NEED * self.mouths(i) - had[i as usize]; if !self.p[i as usize].on || left <= 0.01 || !self.heaps[h as usize].on || self.heaps[h as usize].much <= 0.0 { continue; } let want = left * self.may_take(i, Spot::Heap(h), self.ratio(i, h, left), 1.0, left * self.p[i as usize].worth); if self.p[i as usize].on && want > 0.0 { wants.push((i, h, want)); all[h as usize] += want; } }
            for h in 0..all.len() { if all[h] > 0.0 { all[h] = (self.heaps[h].much / all[h]).min(1.0); } }
            for (i, h, want) in wants { let got = want * all[h as usize]; let x = &mut self.heaps[h as usize]; x.much = (x.much - got).max(0.0); add(&mut x.who, i, 0.0, got); had[i as usize] += got; } }
        for h in self.heaps.iter_mut().filter(|h| h.on) { h.much *= (1.0 - h.rots.clamp(0.0, 0.9999)).powf(1.0 / 12.0); h.level[m] = h.much; }
        // bodies
        let ill: Vec<f32> = self.cells.iter().map(|c| self.n.ill(c.people.len() as f32)).collect();
        for &i in &who { if !self.p[i as usize].on { continue; } let need = NEED * self.mouths(i); let short = (1.0 - had[i as usize] / need).max(0.0); let strong = self.strong(i); let cell = self.p[i as usize].cell as usize; let glad = self.p[i as usize].heart[2] * self.p[i as usize].hears.iter().filter(|t| self.told[**t as usize].by == i).map(|t| self.told[*t as usize].yes.len() as f32).sum::<f32>();
            let hungry = self.p[i as usize].hungry * MENDS + short; let bad = self.starving(i, hungry); let alone = self.alone(i, cell as u16); let p = &mut self.p[i as usize]; let h = p.hours / 30.4 / strong; let before = p.feels; p.hungry = hungry; p.feels -= bad + (h / TIRED_AT).powi(2) + alone - glad; p.upset = p.feels - before < p.hopes / 12.0 - UPSET; p.worked += p.hours; p.ate += had[i as usize].min(need);
            let (hungry, age) = (p.hungry, self.month - p.born); let a = age as f32 / 12.0; let kids: Vec<u32> = self.p[i as usize].kids.iter().copied().filter(|k| self.p[*k as usize].on && !self.p[*k as usize].grown).collect(); self.p[i as usize].kids = kids.clone();
            for k in kids { let y = (self.month - self.p[k as usize].born) as f32 / 12.0; let die = if y < 1.0 { 0.15 / 12.0 } else { 0.01 / 12.0 } + ill[cell] * 0.02 + STARVES.2 * (hungry - STARVES.1).max(0.0); if !self.settling && self.l.chance(die) { self.dies(k, if hungry > STARVES.1 { 1 } else { 2 }); } else if self.month - self.p[k as usize].born >= GROWN { self.grows_up(k, i); } }
            if self.p[i as usize].woman && age >= BEARS.0 && age <= BEARS.1 && self.month - self.p[i as usize].bore >= BETWEEN && hungry < 0.4 && !self.settling && self.l.chance(CONCEIVES) { if let Some(f) = self.meets(i) { self.p[i as usize].bore = self.month; let c = self.p[i as usize].cell; self.is_born(i, f, c); self.count.born += 1.0; had.push(0.0); } }
            let die = (0.008 + 0.0002 * (0.085 * a).exp()) / 12.0 + ill[cell] * 0.01 + STARVES.2 * (hungry - STARVES.0).max(0.0); if !self.settling && self.l.chance(die) { self.dies(i, if hungry > STARVES.0 { 1 } else { 3 }); } }
    }
    /// Which man? Whoever is there and not of her kin, the closer to her the sooner; one from around only if there is none.
    fn meets(&mut self, i: u32) -> Option<u32> {
        let cell = self.p[i as usize].cell; for far in [0.5, KNOWS as f32 + 0.5] { let mut men: Vec<(u32, f32)> = vec![]; for (c, x) in self.cells.iter().enumerate() { if x.people.is_empty() || apart(c as u16, cell) > far { continue; } for q in &x.people { let p = &self.p[*q as usize]; if p.grown && !p.woman && !self.kin(i, *q) { men.push((*q, 0.05 + self.dear(i, *q).powi(2))); } } }
            if !men.is_empty() { let mut x = self.l.unit() * men.iter().map(|m| m.1).sum::<f32>(); for m in &men { x -= m.1; if x <= 0.0 { return Some(m.0); } } return Some(men[0].0); } } None
    }
    /// What i put in against what i takes, this year and last.
    pub fn ratio(&self, i: u32, h: u32, more: f32) -> f32 { let a = self.account(i, h); a.0 / (a.1 + more).max(1.0) }
    pub fn account(&self, i: u32, h: u32) -> (f32, f32) { let x = &self.heaps[h as usize]; let (a, b) = (of(&x.who, i), of(&x.was, i)); (a.0 + b.0, a.1 + b.1) }
    /// Grown now: goes on with the life it knows, in the same places.
    fn grows_up(&mut self, k: u32, from: u32) {
        let life: Vec<Deed> = self.p[from as usize].life.iter().filter(|d| matches!(d.when, If::Always | If::Touched) && d.from != Spot::Body(k) && d.to != Spot::Body(k)).map(|d| { let mut d = *d; d.told = 0; if d.to == Spot::Body(from) { d.to = Spot::Body(k); } d }).collect();
        let (hands, grows, bred, skill) = { let q = &self.p[from as usize]; (q.hands, q.grows, q.bred, q.skill) }; let p = &mut self.p[k as usize]; p.grown = true; p.life = life; p.hands = hands; p.grows = grows; p.bred = bred; p.skill = skill.map(|s| s.min(4000.0) * 0.5);
    }
    pub fn dies(&mut self, i: u32, of: usize) {
        if !self.p[i as usize].on { return; } self.count.died[of] += 1.0; let cell = self.p[i as usize].cell; self.p[i as usize].on = false; self.cells[cell as usize].people.retain(|x| *x != i);
        // small children stay with whoever there is closest to them, or else whoever is nearest at hand
        let kids: Vec<u32> = self.p[i as usize].kids.iter().copied().filter(|k| self.p[*k as usize].on && !self.p[*k as usize].grown).collect();
        if !kids.is_empty() { let to = self.p[kids[0] as usize].dear.iter().filter(|d| self.p[d.0 as usize].on && self.p[d.0 as usize].grown && d.0 != i && self.p[d.0 as usize].cell == cell).max_by(|a, b| a.1.total_cmp(&b.1)).map(|d| d.0).or_else(|| self.cells[cell as usize].people.iter().copied().find(|o| self.p[*o as usize].grown)); match to { Some(o) => self.p[o as usize].kids.extend(&kids), None => for k in kids { self.dies(k, 2); } } }
        let p = &mut self.p[i as usize]; p.life = vec![]; p.kids = vec![]; p.flow = vec![]; p.hears = vec![]; p.dear = vec![];
    }
}
