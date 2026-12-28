//! How people judge, foretell, and come by ideas. Blind to what a deed is good for: every deed goes through the same few functions.
use crate::{deed::*, given::*, place::*, world::*};
use earth::{body::*, luck::*, stuff::*};

/// Something that would be different from last year because of others: a deed done so many times over (or no longer, if below 0), or a blow that may come.
#[derive(Clone, Copy)]
pub enum Hyp { Deed(Deed, f32), Blow(u32, f32) }
/// A heap as it goes through somebody's head: what others put in and take each month, and what I do.
struct Pile { id: u32, level: f32, inn: [f32; 12], out: [f32; 12], mine_in: [f32; 12], late: [f32; 12], put: f32, took: f32, part: f32, ready: f32, mouths: f32, fires: f32, worth: f32, rots: f32, rot_w: f32, cell: u16 }

impl World {
    // ---- foretelling ----
    /// What a spot looks like: how many live there, how many of those who press are there at a time, how much lies there, and whether it stands in the open.
    pub fn like(&self, s: Spot, ready: f32, much: f32) -> [f32; 4] { let (c, field) = match s { Spot::Field(f) => (self.fields[f as usize].cell, 2.0), Spot::Heap(h) => (self.heaps[h as usize].cell, 0.0), _ => (0, 0.0) }; self.looks(c, field, ready, much) }
    fn looks(&self, cell: u16, field: f32, ready: f32, much: f32) -> [f32; 4] { [(1.0 + self.cells[cell as usize].grown as f32).ln(), 1.5 * (1.0 + ready).ln(), (1.0 + much / NEED).ln(), field] }
    /// How many of those who press there are there at a time, `but` left out.
    pub fn strength(&self, s: Spot, but: u32) -> f32 { let (own, cell) = match s { Spot::Field(f) if f != NEW => (Some(&self.fields[f as usize].ready), self.fields[f as usize].cell), Spot::Heap(h) if h != NEW => (Some(&self.heaps[h as usize].ready), self.heaps[h as usize].cell), _ => return 0.0 }; own.into_iter().flatten().chain(&self.cells[cell as usize].ready).filter(|r| r.0 != but).map(|r| r.2).sum() }
    /// What came of it when it was like this. The more alike, the more it counts.
    pub fn foretell(&self, cell: u16, x: &[f32; 4]) -> (f32, f32) {
        let (mut w, mut a, mut b) = (BEFORE.1, BEFORE.0 * BEFORE.1, 0.0); for s in &self.cells[cell as usize].seen { let d: f32 = s.x.iter().zip(x).map(|(p, q)| (p - q) * (p - q)).sum(); let k = (-d / (2.0 * ALIKE * ALIKE)).exp(); w += k; a += k * s.gone; b += k * s.tries; } (a / w, b / w)
    }
    pub fn keeps_word(&self, i: u32) -> f32 { let k = self.p[i as usize].kept; (k.0 + KEEPS) / (k.1 + 1.0) }
    pub fn goes_along(&self, i: u32) -> f32 { let k = self.p[i as usize].went; (k.0 + GOES * 2.0) / (k.1 + 2.0) }

    /// i, who has put in `ratio` times what they take, takes something there with so many beside them. How likely do they get it, and what does it hurt?
    pub fn gets(&self, i: u32, s: Spot, ratio: f32, many: f32) -> (f32, f32) {
        let (own, cell, first) = match s { Spot::Field(f) if f != NEW => (&self.fields[f as usize].ready, self.fields[f as usize].cell, self.fields[f as usize].first), Spot::Heap(h) if h != NEW => (&self.heaps[h as usize].ready, self.heaps[h as usize].cell, self.heaps[h as usize].first), _ => return (1.0, 0.0) };
        if !self.way.takes && ratio <= 0.0 && !self.near(i, first) { return (0.0, 0.0); }
        let (mut none, mut arms, mut n) = (1.0, 0.0, 0.0); for r in own.iter().chain(&self.cells[cell as usize].ready) { if r.1 > ratio && !self.near(r.0, i) { none *= 1.0 - r.2; arms += r.2 * self.arm(r.0); n += r.2; } }
        if n <= 0.0 { return (1.0, 0.0); } let met = 1.0 - none; let me = self.arm(i) * many; let win = struggle(many, me / many, n, arms / n); if win < 0.5 { (1.0 - met, 0.0) } else { (1.0 - met * met * (1.0 - win), met * (1.0 - win) * BEATEN) }
    }

    /// What becomes of what each of the others takes there, if I am there in this way instead of as now? What part of it they still get, what fights it may bring me, and what they lose, as far as I feel it.
    fn sent_away(&self, i: u32, s: Spot, life: &[Deed], cell: u16, worth: f32) -> (f32, f32, f32) {
        let (who, at) = match s { Spot::Field(f) if f != NEW => (&self.fields[f as usize].who_does, self.fields[f as usize].cell), Spot::Heap(h) if h != NEW => (&self.heaps[h as usize].who_does, self.heaps[h as usize].cell), _ => return (1.0, 0.0, 0.0) };
        let own = |v: &[Deed], lives: u16| v.iter().filter(|d| d.verb == Verb::Press && d.when == If::Touched && (d.from == s || d.from == Spot::Place(at))).map(|d| d.much).reduce(f32::max).map(|m| (i, m, there(v, s, lives, at))); let p = &self.p[i as usize]; let (was, new) = (own(&p.life, p.cell), own(life, cell)); if was.is_none() && new.is_none() { return (1.0, 0.0, 0.0); }
        let (mut all, mut still, mut pain, mut harm) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        for w in who { if w.0 == i || w.2 <= 0.0 { continue; } let ratio = w.1 / w.2; let a = self.let_in(w.0, s, ratio, i, was).max(0.05); let b = self.let_in(w.0, s, ratio, i, new); all += w.2; still += w.2 * b / a; if b < a { harm += w.2 * (1.0 - b / a) * worth * self.p[w.0 as usize].worth * (p.heart[1] + self.close(i, w.0)); }
            if let Some(n) = new { if n.1 > ratio && !self.near(i, w.0) { let win = struggle(1.0, self.arm(w.0), 1.0, self.arm(i)); if win > 0.5 { pain += n.2 * win * BEATEN; } } } }
        if all <= 0.0 { (1.0, 0.0, 0.0) } else { (still / all, pain, harm) }
    }

    // ---- living it again ----
    /// How would a year feel with this life, here, everything else as it was last year but for `hyp`? Two years are lived, so that what was saved up is used.
    pub fn relive(&self, i: u32, life: &[Deed], cell: u16, hyp: &[Hyp]) -> f32 { self.relive_months(i, life, cell, hyp).0 }
    /// The same, and how bad each month feels in it.
    pub fn relive_months(&self, i: u32, life: &[Deed], cell: u16, hyp: &[Hyp]) -> (f32, [f32; 12], [f32; 12]) {
        let p = &self.p[i as usize]; let mouths = self.mouths(i); let need = NEED * mouths; let was_eats = self.eats(i); let days = 30.4;
        let (s0, s1) = (self.skilled(i, 0), self.skilled(i, 1)); let dig = self.made[p.hands[0] as usize].digs / s1; let edge = &self.made[p.hands[0] as usize].stuff;
        let mut hours = [days * (ORDER + CHILD * self.small(i)); 12]; let mut mouthful = [0.0f32; 12]; let mut late = [0.0f32; 12]; let mut pain = 0.0; let mut glad = 0.0; let mut piles: Vec<Pile> = Vec::with_capacity(6);
        // what of those who told something, and those I told, would be different if my life were this one?
        let mut others = [Hyp::Blow(i, 0.0); 16]; let mut n = 0; let mut put = |h: Hyp| if n < 16 { others[n] = h; n += 1; }; for h in hyp { put(*h); }
        for t in &p.hears { let x = &self.told[*t as usize]; if !x.open { continue; } let (doing, did) = (life.iter().any(|d| d.told == *t), p.life.iter().any(|d| d.told == *t));
            if x.by == i { glad += 12.0 * p.heart[2] * x.yes.len() as f32 * if doing || !did { 1.0 } else { 0.5 }; if did && !doing { put(Hyp::Deed(x.ask, -0.5 * x.yes.len() as f32)); } }
            else if let Some(m) = x.mine { match m.when { If::Not(_) => if !doing { put(Hyp::Blow(x.by, self.keeps_word(x.by))); }, If::Does(_) => if doing != did { put(Hyp::Deed(m, if doing { 1.0 } else { -1.0 })); }, _ => {} } } }
        let others = &others[..n];
        let mut pile = |piles: &mut Vec<Pile>, id: u32| -> usize { if let Some(k) = piles.iter().position(|q| q.id == id) { return k; }
            piles.push(if id == NEW || !self.heaps[id as usize].on { Pile { id, level: 0.0, inn: [0.0; 12], out: [0.0; 12], mine_in: [0.0; 12], late: [0.0; 12], put: 0.0, took: 0.0, part: 0.0, ready: 0.0, mouths: 0.0, fires: 0.0, worth: 0.0, rots: 0.0, rot_w: 0.0, cell } } else {
                let h = &self.heaps[id as usize]; let (mut inn, mut out) = (h.inn, h.out); if let Some(f) = p.flow.iter().find(|f| f.0 == id) { for m in 0..12 { inn[m] = (inn[m] - f.1[m]).max(0.0); out[m] = (out[m] - f.2[m]).max(0.0); } }
                let eats = was_eats == Some(Spot::Heap(id)); let w = h.inn.iter().sum::<f32>(); Pile { id, level: h.much, inn, out, mine_in: [0.0; 12], late: [0.0; 12], put: 0.0, took: 0.0, part: 0.0, ready: self.strength(Spot::Heap(id), i), mouths: (h.mouths - if eats { mouths } else { 0.0 }).max(0.0), fires: (h.fires - eats as u8 as f32).max(0.0), worth: h.worth, rots: h.rots * (w + 1.0), rot_w: w + 1.0, cell: h.cell } });
            piles.len() - 1 };
        // where a thing goes: into a heap, a mouth, or somebody else's hands
        let arrives = |piles: &mut Vec<Pile>, pile: &mut dyn FnMut(&mut Vec<Pile>, u32) -> usize, mouthful: &mut [f32; 12], glad: &mut f32, to: Spot, m: usize, much: f32, food: Option<&Stuff>, new: bool| match to {
            Spot::Heap(h) => { let k = pile(piles, h); let q = &mut piles[k]; q.mine_in[m] += much; if let Some(food) = food.filter(|_| new) { let hull = if h == NEW { &self.made[p.hands[2] as usize].stuff } else { &self.heaps[h as usize].hull }; q.rots += much * lost(&self.cells[q.cell as usize].c, hull, food, q.level.max(q.rot_w).max(200.0)); q.rot_w += much; } }
            Spot::Body(b) if b == i => mouthful[m] += much,
            Spot::Body(b) => *glad += much * self.p[b as usize].worth * (p.heart[1] + self.close(i, b)),
            _ => {} };
        let hyped = |d: &Deed| -> f32 { others.iter().map(|h| match h { Hyp::Deed(o, k) if o.verb == d.verb && o.from == d.from && o.month == d.month && o.what == d.what => k.max(0.0), _ => 0.0 }).sum::<f32>() };
        let with = |d: &Deed| -> f32 { 1.0 + if let (true, Some(t)) = (d.told != 0, self.told.get(d.told as usize)) { (t.yes.len() as f32 + (t.mine.is_some_and(|m| m.verb == d.verb && m.from == d.from)) as u8 as f32 - 1.0).max(0.0) } else { 0.0 } + hyped(d) };
        // first everything that is put somewhere
        let mut sown: Vec<(u32, u8, f32, f32)> = Vec::new(); let mut moves: Vec<(usize, usize, Deed, f32, f32, f32)> = Vec::new();
        for d in life { match d.verb {
            Verb::Stay => for m in 0..12 { if d.at(m) { hours[m] += d.much * days; } },
            Verb::Press => if let If::Not(t) = d.when { if let Some(t) = self.told.get(t as usize).filter(|t| t.open) { for q in &t.no { let win = struggle(1.0, self.arm(i), 1.0, self.arm(*q)); pain += (1.0 - win) * BEATEN + win * BEATEN * (p.heart[1] + self.close(i, *q)); } } } else if let (If::Always, Spot::Body(q)) = (d.when, d.to) { let win = struggle(1.0, self.arm(i), 1.0, self.arm(q)); pain += (1.0 - win) * BEATEN + win * BEATEN * (p.heart[1] + self.close(i, q)); },
            Verb::Move => { if let If::Does(t) = d.when { if self.told.get(t as usize).is_none_or(|t| t.yes.is_empty()) && !others.iter().any(|h| matches!(h, Hyp::Deed(_, k) if *k > 0.0)) { continue; } }
                match (d.from, d.to) {
                    (Spot::Wild(c), _) => { let Some(w) = self.cells[c as usize].wild.iter().find(|w| w.kind == d.what) else { continue }; let far = roams(c, cell); let part = (1.0 - 2.0 * far / WALKS / 8.0).max(0.0); let h = d.much * part * s0; if h <= 0.0 { continue; }
                        // how many hours go into it besides these: what others do, what else I do there, and those who would come along
                        let at = |v: &[Deed], m: usize| v.iter().filter(|q| q.from == d.from && q.what == d.what && q.at(m)).map(|q| q.much).sum::<f32>() * s0; let was = (1.0 - 2.0 * roams(c, p.cell) / WALKS / 8.0).max(0.0); let many = with(d); let come = h * hyped(d);
                        for m in 0..12 { if d.at(m) && w.open[m] { hours[m] += d.much; let all = (w.last[m] - at(&p.life, m) * was).max(0.0) + at(life, m) * part + come; let much = if w.large { h * thins(w.had, hunts(&self.n.kinds[w.kind as usize], w.had, many, self.arm(i)), all) } else { w.an_hour(all, m) * h }; if much > 0.0 { arrives(&mut piles, &mut pile, &mut mouthful, &mut glad, d.to, m, much, Some(&w.food), !p.life.contains(d)); } } } }
                    (_, Spot::Field(f)) => { let l = d.lasts.max(1) as f32; let now = self.month as usize % 12; let (ripe, stays) = (self.ripe(d.what as usize), self.stays(d.what as usize)); let fits = |m: &usize| d.at(*m) && in_time(*m, ripe, stays); sown.push((f, d.what, d.much * (0..12).filter(fits).count() as f32 / l, d.much * (now..now + (ripe + 12 - now) % 12).map(|m| m % 12).filter(fits).count() as f32 / l)); for m in 0..12 { if fits(&m) { hours[m] += d.much * (400.0 * dig + 20.0 / s1) / l; } } }
                    _ => {} } }
        } }
        // then everything that is taken from where somebody put it
        for d in life { if d.verb != Verb::Move { continue; } match (d.from, d.to) {
            (Spot::Field(f), _) => {
                let kind = d.what as usize; let ripe = self.ripe(kind); let (mut me, mut soon) = (0.0f32, 0.0f32); for s in sown.iter().filter(|s| s.0 == f && s.1 == d.what) { me += s.2; soon += s.3; } let more: f32 = others.iter().map(|h| match h { Hyp::Deed(o, k) if o.to == d.from => o.much * k, _ => 0.0 }).sum();
                let wants = |v: &[Deed]| v.iter().filter(|q| q.from == d.from && q.verb == Verb::Move).map(|q| q.much).sum::<f32>(); let puts = |v: &[Deed]| v.iter().filter(|q| q.to == d.from && q.what == d.what).map(|q| self.sows(q)).sum::<f32>();
                let sent = self.sent_away(i, d.from, life, cell, if f == NEW { 0.0 } else { self.fields[f as usize].grows }); pain += sent.1; glad -= sent.2;
                let (c, ha, rich, bred, their, want, grew) = if f == NEW { (cell, me * 2.0, self.cells[cell as usize].rest, p.bred[kind - SOWN.start], 0.0, wants(life), 0.0) } else { let x = &self.fields[f as usize]; if x.kind != d.what { continue; } (x.cell, x.ha, x.rich + self.cells[x.cell as usize].c.gives, x.bred, (x.plan.0 - puts(&p.life)).max(0.0), (x.plan.1 - of(&x.who_does, i).1).max(0.0) * sent.0 + wants(life), x.grew) };
                let free = if f == NEW { self.cells[c as usize].level - self.cells[c as usize].used } else { ha }.max(0.0); let sum = (me + their + more).max(1e-3); let fits = (free / sum).min(1.0); let per = harvest(&self.n, &self.cells[c as usize].c, kind, bred, rich * (ha / (sum * fits)).max(1.0)); let mine = per * me * fits; let all = per * sum * fits; if all <= 0.0 && grew <= 0.0 { continue; } let all = all.max(1.0);
                let ratio = mine / (d.much * all).max(1e-3); let base = if f == NEW { 0.0 } else { self.strength(d.from, i) }; let own = life.iter().filter(|q| q.verb == Verb::Press && q.when == If::Touched && (q.from == d.from || q.from == Spot::Place(c))).map(|_| there(life, d.from, cell, c)).sum::<f32>() + self.pressing(others, d.from, c);
                let (gone, tries) = self.foretell(c, &self.looks(c, 2.0, base + own, all)); let (ok, hurt) = if me > 0.0 && f == NEW { (1.0, 0.0) } else { self.gets(i, d.from, ratio, with(d)) }; pain += hurt; if own > 0.0 && f == NEW { pain += tries * own.min(1.0) * 0.3 * HURTS; }
                // whoever wants something gets it, or if all together want more than there is, their part of it
                let some = d.much / want.max(1.0) * ok * (1.0 - if f == NEW { gone } else { 0.0 }) / d.lasts.max(1) as f32; let much = some * all; let first = if f == NEW { soon * per * fits } else { let x = &self.fields[f as usize]; let mine: f32 = p.life.iter().filter(|q| q.to == d.from && q.what == d.what).map(|q| self.sows_until(q)).sum(); per * (x.plan.2 - mine + soon + more).clamp(0.0, free) } / all; if ratio < 1.0 { glad -= (d.much * all - mine).max(0.0) * p.worth * p.heart[1]; }
                let now = self.month as usize % 12; let since = (now + 12 - ripe) % 12; let stands = if f == NEW { 0.0 } else { self.fields[f as usize].stands }; let far = apart(c, cell); let left = (0..self.stays(kind)).filter(|e| *e >= since && d.at((ripe + e) % 12)).count().max(1) as f32;
                for e in 0..self.stays(kind) { let m = (ripe + e) % 12; if !d.at(m) { continue; } let much = if far > 0.0 { much.min(2500.0) } else { much }; hours[m] += much * (reaps(&self.n, kind, edge) + grinds(&self.n, kind)) / s1 + 2.0 * far / WALKS * 10.0;
                    // what stands there now is of this year, and what will be sown comes only when its time has come
                    let soon = if e >= since && since < self.stays(kind) { (some * grew).min(d.much / want.max(1.0) * ok * stands / left) } else { much * first };
                    arrives(&mut piles, &mut pile, &mut mouthful, &mut glad, d.to, m, much, Some(&self.n.kinds[kind].food), !p.life.contains(d)); match d.to { Spot::Heap(h) => { let k = pile(&mut piles, h); piles[k].late[m] += much - soon; } Spot::Body(b) if b == i => late[m] += much - soon, _ => {} } } }
            (Spot::Heap(h), Spot::Body(b)) if b == i => { let k = pile(&mut piles, h); piles[k].part += d.much; }
            (Spot::Heap(h), to) if d.to != d.from => { let k = pile(&mut piles, h); let much = if let Spot::Body(_) = to { d.much * NEED } else { d.much }; let mine: f32 = piles[k].mine_in.iter().sum(); let takes = much * d.lasts as f32 + if life.iter().any(|q| q.from == d.from && q.to == Spot::Body(i)) { 12.0 * need } else { 0.0 };
                let (ok, hurt) = self.gets(i, d.from, mine / takes.max(1.0), with(d)); pain += hurt * d.lasts as f32; let way = apart(piles[k].cell, cell).max(apart(piles[k].cell, self.where_is(to).min((SIDE * SIDE) as u16 - 1))); let goes = match to { Spot::Heap(t) => pile(&mut piles, t), _ => 99 }; let feels = match to { Spot::Body(b) => self.p[b as usize].worth * (p.heart[1] + self.close(i, b)), _ => 0.0 }; moves.push((k, goes, *d, much * ok, way, feels)); }
            _ => {} } }
        for h in others { match h { Hyp::Blow(by, k) => pain += k * struggle(1.0, self.arm(*by), 1.0, self.arm(i)) * BEATEN,
            Hyp::Deed(d, k) => { if d.verb == Verb::Move { let kind = d.what as usize; let much = |m: usize| match d.from { Spot::Wild(c) => self.cells[c as usize].wild.iter().find(|w| w.kind == d.what).map_or(0.0, |w| d.much * w.an_hour(w.last[m] + d.much, m)), Spot::Heap(_) => if matches!(d.to, Spot::Body(_)) { d.much * NEED } else { d.much }, Spot::Field(f) if f != NEW => if (m + 12 - self.ripe(kind)) % 12 < self.stays(kind) { d.much / self.fields[f as usize].plan.1.max(1.0) * self.fields[f as usize].grows / d.lasts.max(1) as f32 } else { 0.0 }, _ => 0.0 };
                for m in 0..12 { if !d.at(m) { continue; } let x = much(m) * k; if x == 0.0 { continue; } for q in piles.iter_mut() { if d.to == Spot::Heap(q.id) { q.inn[m] = (q.inn[m] + x).max(0.0); } if d.from == Spot::Heap(q.id) { q.out[m] = (q.out[m] + x).max(0.0); } } if d.to == Spot::Body(i) { mouthful[m] += x; } } } } } }
        // who will take from what lies there, with those who would press for it?
        for k in 0..piles.len() { let q = &piles[k]; let s = Spot::Heap(q.id); let own = life.iter().filter(|d| d.verb == Verb::Press && d.when == If::Touched && (d.from == s || d.from == Spot::Place(q.cell))).map(|_| there(life, s, cell, q.cell)).sum::<f32>() + self.pressing(others, s, q.cell); let inn: f32 = q.inn.iter().chain(&q.mine_in).sum();
            // of a heap that is there one sees who takes from it; of a new one, only how it went with others like it
            if q.id == NEW { let now = self.foretell(q.cell, &self.looks(q.cell, 0.0, q.ready + own, inn)); if own > 0.0 { pain += now.1 * own.min(1.0) * 0.3 * HURTS; } let more = now.0 * inn / 12.0; for m in 0..12 { piles[k].out[m] += more; } }
            else { let sent = self.sent_away(i, s, life, cell, 1.0); pain += sent.1; glad -= sent.2; for m in 0..12 { piles[k].out[m] *= sent.0; } } }
        for q in &piles {
            if q.part > 0.0 { let far = apart(q.cell, cell); for h in hours.iter_mut() { *h += days * (FIRE * q.part.min(1.0) / (q.fires + 1.0) + 2.0 * far / WALKS * 0.5); } } }
        for h in hours.iter_mut() { *h += days * MOUTH * mouths; }
        let strong = self.strong(i); let mut feels = 0.0; let mut bad = [0.0f32; 12]; let mut eats = [0.0f32; 12]; let mut stop = [0.0f32; 8]; let mut hungry = p.hungry;
        for (k, q) in piles.iter().enumerate().take(8) { stop[k] = (1.0 - (q.rots / q.rot_w.max(1e-3)).clamp(0.0, 0.9999)).powf(1.0 / 12.0); }
        let mut eats_guard = [1.0f32; 8]; for (k, q) in piles.iter().enumerate().take(8) { if q.part > 0.0 && q.ready > 0.0 { let g = self.gets(i, Spot::Heap(q.id), q.mine_in.iter().sum::<f32>() / (12.0 * need * q.part).max(1.0), 1.0); eats_guard[k] = g.0; pain += 12.0 * g.1; } }
        for t in 0..24 { let m = (t + self.month as usize) % 12; let mut got = mouthful[m] - if t < 12 { late[m] } else { 0.0 }; let mut work = hours[m];
            for q in piles.iter_mut() { q.level += q.inn[m] + q.mine_in[m] - if t < 12 { q.late[m] } else { 0.0 }; }
            for x in &moves { if x.2.at(m) { let q = &mut piles[x.0]; let much = x.3.min(q.level); if much <= 0.0 { continue; } q.level -= much; q.took += much; work += much / 85.0 * (2.0 * x.4 / WALKS + 0.2); if x.1 < 99 { piles[x.1].level += much; piles[x.1].put += much; } glad += 0.5 * much * x.5; } }
            for (k, q) in piles.iter_mut().enumerate().take(8) { let want = need * q.part.min(1.0) * eats_guard[k]; let all = q.out[m] + want; let f = if all > 0.0 { (q.level / all).min(1.0) } else { 1.0 }; got += want * f; q.took += want * f; q.put += q.mine_in[m]; q.level = (q.level - all * f) * stop[k]; }
            let short = (1.0 - got / need).max(0.0); let h = work / days / strong; hungry = hungry * MENDS + short; let b = self.starving(i, hungry) + (h / TIRED_AT).powi(2) + (h - DAY).max(0.0) * 5.0; feels -= b; bad[m] += b; if t < 12 { eats[m] = got / need; } }
        // what I leave there or take from there, others who eat from it feel, and I with them
        for q in &piles { if q.fires > 0.0 { let net = 0.5 * (q.put - q.took); let room = 6.0 * NEED * q.mouths; let close = if q.id == NEW { 0.0 } else { let first = self.heaps[q.id as usize].first; if self.p[first as usize].on { self.close(i, first) } else { 0.1 * p.heart[0] } }; glad += net.clamp(-room, room) * q.worth * (p.heart[1] + close).min(1.0); } }
        (feels * 0.5 - pain + glad, bad, eats)
    }
    /// How many hectares somebody puts into the ground in a year with this deed.
    pub fn sows(&self, d: &Deed) -> f32 { let (ripe, stays) = (self.ripe(d.what as usize), self.stays(d.what as usize)); d.much * (0..12).filter(|m| d.at(*m) && in_time(*m, ripe, stays)).count() as f32 / d.lasts.max(1) as f32 }
    /// And from now until it is next ripe.
    pub fn sows_until(&self, d: &Deed) -> f32 { let (ripe, stays, now) = (self.ripe(d.what as usize), self.stays(d.what as usize), self.month as usize % 12); d.much * (0..(ripe + 12 - now) % 12).map(|k| (now + k) % 12).filter(|m| d.at(*m) && in_time(*m, ripe, stays)).count() as f32 / d.lasts.max(1) as f32 }
    fn pressing(&self, others: &[Hyp], s: Spot, cell: u16) -> f32 { others.iter().map(|h| match h { Hyp::Deed(d, k) if d.verb == Verb::Press && d.when == If::Touched && (d.from == s || d.from == Spot::Place(cell)) => k * AT_HOME, _ => 0.0 }).sum() }

    // ---- ideas ----
    fn heap_near(&self, l: &mut Luck, i: u32, cell: u16) -> Spot {
        if l.chance(0.4) { if let Some(s) = self.eats(i) { return s; } } if l.chance(0.15) { return Spot::Heap(NEW); }
        let c = if l.chance(0.7) { cell } else { step(l, cell, KNOWS) }; let h = &self.cells[c as usize].heaps; if h.is_empty() { Spot::Heap(NEW) } else { Spot::Heap(h[l.below(h.len())]) }
    }
    /// A deed drawn by luck out of the one form, among what i knows of. Every form comes equally often. Sowing and reaping come as one, for whoever has seen it grow.
    pub fn any_deed(&self, l: &mut Luck, i: u32, cell: u16, bad: &[f32; 12]) -> ([Option<Deed>; 2], usize) {
        let p = &self.p[i as usize]; let c = &self.cells[cell as usize]; let k = l.below(8);
        let m = if l.chance(0.25) { l.below(12) } else { let mut x = l.unit() * bad.iter().sum::<f32>(); let mut m = 0; while m < 11 && x > bad[m] { x -= bad[m]; m += 1; } m };
        match k {
            0 | 1 => { let at = stretch_of(if l.chance(0.6) { cell } else { step(l, cell, 4) }); let w = &self.cells[at as usize].wild; if w.is_empty() { return ([None; 2], k); } let w = &w[l.below(w.len())]; let n = 1 + l.below(12); let m = (m + 12 - l.below(n)) % 12;
                ([Some(Deed::new(Verb::Move, w.kind, Spot::Wild(at), self.heap_near(l, i, cell), m, n, 20.0 * 12f32.powf(l.unit()))), None], k) }
            2 | 3 => { let knows: Vec<usize> = SOWN.filter(|k| p.grows >> (k - SOWN.start) & 1 == 1).collect(); if knows.is_empty() { return ([None; 2], k); } let kind = knows[l.below(knows.len())]; let mut ha = 0.1 * 20f32.powf(l.unit()); let mut f = Spot::Field(NEW);
                if l.chance(0.3) && !c.fields.is_empty() { let x = c.fields[l.below(c.fields.len())]; if self.fields[x as usize].kind as usize == kind { f = Spot::Field(x); } } else if c.level - c.used < 0.05 { return ([None; 2], k); } if f == Spot::Field(NEW) { ha = ha.min(c.level - c.used); }
                let before = 3 + l.below((10 - self.stays(kind)).min(4)); let lasts = 1 + l.below((before - 2).min(3)); ([Some(Deed::new(Verb::Move, kind as u8, Spot::None, f, (self.ripe(kind) + 12 - before) % 12, lasts, ha)), Some(Deed::new(Verb::Move, kind as u8, f, self.heap_near(l, i, cell), self.ripe(kind), self.stays(kind), if l.chance(0.7) { 1.0 } else { l.unit() }))], k) }
            4 => { let to = if l.chance(0.2) && c.people.len() > 1 { Spot::Body(c.people[l.below(c.people.len())]) } else { self.heap_near(l, i, cell) }; let from = if l.chance(0.3) && !c.fields.is_empty() { Spot::Field(c.fields[l.below(c.fields.len())]) } else { self.heap_near(l, i, cell) }; if from == to { return ([None; 2], k); }
                if let Spot::Field(f) = from { let kind = self.fields[f as usize].kind; return ([Some(Deed::new(Verb::Move, kind, from, to, self.ripe(kind as usize), self.stays(kind as usize), l.unit())), None], k); }
                let own = matches!(to, Spot::Body(_)); ([Some(Deed::new(Verb::Move, 0, from, to, m, 1 + l.below(12), if own { 0.3 + 0.7 * l.unit() } else { 5.0 * 40f32.powf(l.unit()) })), None], k) }
            5 => ([Some(Deed::new(Verb::Move, 0, self.heap_near(l, i, cell), Spot::Body(i), 0, 12, 1.0)), None], k),
            6 => { let s = self.spot_here(l, i, cell); ([Some(Deed::new(Verb::Stay, 0, Spot::None, s, m, if l.chance(0.5) { 12 } else { 1 + l.below(12) }, 0.5 * 20f32.powf(l.unit()))), None], k) }
            _ => { let s = self.spot_here(l, i, cell); let mut d = Deed::new(Verb::Press, 0, s, Spot::None, 0, 12, 0.1 * 100f32.powf(l.unit())); d.when = If::Touched; ([Some(d), None], k) }
        }
    }
    fn spot_here(&self, l: &mut Luck, i: u32, cell: u16) -> Spot { let c = &self.cells[cell as usize]; match l.below(4) { 0 => Spot::Place(cell), 1 if !c.fields.is_empty() => { let own: Vec<Spot> = self.p[i as usize].life.iter().filter(|d| matches!(d.from, Spot::Field(_))).map(|d| d.from).collect(); if !own.is_empty() && l.chance(0.5) { own[l.below(own.len())] } else { Spot::Field(c.fields[l.below(c.fields.len())]) } } 2 if !c.heaps.is_empty() => Spot::Heap(c.heaps[l.below(c.heaps.len())]), _ => self.eats(i).unwrap_or(Spot::Place(cell)) } }
    /// Put a deed into a life: what was there for the same purpose (what I eat from; the same deed) makes room.
    pub fn with(life: &[Deed], i: u32, d: Deed) -> Vec<Deed> {
        let mut v: Vec<Deed> = life.iter().copied().filter(|o| !(o.verb == d.verb && o.what == d.what && o.from == d.from && o.to == d.to && o.month == d.month && (o.told == 0 || o.told == d.told)) && !(d.verb == Verb::Move && matches!(d.from, Spot::Heap(_)) && d.to == Spot::Body(i) && matches!(o.from, Spot::Heap(_)) && o.to == Spot::Body(i))).collect(); v.push(d); v
    }
    /// Somebody's life as one's own: their own heap and fields become ones of mine, or are the same ones, as luck will have it.
    fn as_mine(&self, l: &mut Luck, i: u32, o: u32, life: &[Deed], from: u16, to: u16) -> Vec<Deed> {
        let same = from == to && l.chance(0.5); let mut v = vec![]; let eaten = life.iter().find(|d| d.to == Spot::Body(o) && matches!(d.from, Spot::Heap(_))).map(|d| d.from); let sows = |f: u32| life.iter().any(|d| d.to == Spot::Field(f));
        for d in life { let mut d = *d; if d.when != If::Always && d.when != If::Touched { continue; } d.told = 0; let mut ok = true;
            for s in [&mut d.from, &mut d.to] { *s = match *s { Spot::Body(b) if b == o => Spot::Body(i), Spot::Body(b) if b == i => { ok = false; *s } Spot::Heap(h) if !same && Some(*s) == eaten && h != NEW && (from != to || self.heaps[h as usize].fires <= 1.0) => Spot::Heap(NEW), Spot::Field(f) if !same && f != NEW && sows(f) => { d.what = self.fields[f as usize].kind; Spot::Field(NEW) } Spot::Place(c) if c == from => Spot::Place(to),
                Spot::Wild(c) if from != to => { let at = ((to as i32 % SIDE as i32 + c as i32 % SIDE as i32 - from as i32 % SIDE as i32).clamp(0, SIDE as i32 - 1) + (to as i32 / SIDE as i32 + c as i32 / SIDE as i32 - from as i32 / SIDE as i32).clamp(0, SIDE as i32 - 1) * SIDE as i32) as u16; let at = stretch_of(at); let w = &self.cells[at as usize].wild; if !w.iter().any(|w| w.kind == d.what) { match w.iter().filter(|w| w.open[d.month as usize] && !w.large).max_by(|a, b| a.had.total_cmp(&b.had)) { Some(w) => d.what = w.kind, None => ok = false } } Spot::Wild(at) } s => s }; }
            if d.from == Spot::Heap(NEW) && d.to == Spot::Heap(NEW) { ok = false; } if ok { v.push(d); } }
        v
    }
    /// Something that comes to mind: a life with one thing changed in it, and where.
    pub fn idea(&self, l: &mut Luck, i: u32, life: &[Deed], cell: u16, bad: &[f32; 12]) -> (Vec<Deed>, u16, usize) {
        let mut life = life.to_vec(); let n = life.len(); let c = &self.cells[cell as usize];
        match l.below(6) {
            0 if n > 0 => { let k = l.below(n); life.remove(k); (life, cell, 8) }
            1 if n > 0 => { let k = l.below(n); if l.chance(0.75) { life[k].much *= 2f32.powf(l.bell()); if matches!(life[k].to, Spot::Body(_)) || matches!(life[k].from, Spot::Field(_)) { life[k].much = life[k].much.min(1.0); } } else { let d = self.any_deed(l, i, cell, bad).0; if let Some(d) = d[0] { if l.chance(0.5) && d.verb == Verb::Move && life[k].verb == Verb::Move && !matches!(d.to, Spot::Field(_)) && !matches!(life[k].to, Spot::Field(_) | Spot::Body(_)) { life[k].to = d.to; } else { life[k].month = d.month; } } } (life, cell, 9) }
            2 if c.people.len() > 1 => { let o = c.people[l.below(c.people.len())]; let q = &self.p[o as usize]; if o == i || q.life.is_empty() { return (life, cell, 10); } let d = self.as_mine(l, i, o, &q.life, cell, cell); if d.is_empty() { return (life, cell, 10); } let d = d[l.below(d.len())]; let mut v = Self::with(&life, i, d);
                // whoever does the first half of something that belongs together does the other half too
                if let Spot::Field(_) = d.to { if let Some(r) = self.as_mine(l, i, o, &q.life, cell, cell).into_iter().find(|r| r.verb == Verb::Move && matches!(r.from, Spot::Field(_)) && r.what == d.what) { let mut r = r; r.from = d.to; if let Spot::Heap(_) = r.to { r.to = self.eats(i).unwrap_or(r.to); } v.push(r); } } life = v; (life, cell, 10) }
            3 => { let at = if l.chance(0.3) { cell } else { step(l, cell, KNOWS) }; let q = &self.cells[at as usize].people; let grown: Vec<u32> = q.iter().copied().filter(|o| *o != i && self.p[*o as usize].grown).collect(); if grown.is_empty() || l.chance(0.3) { return (self.as_mine(l, i, i, &life, cell, at), at, 11); } let o = grown[l.below(grown.len())]; (self.as_mine(l, i, o, &self.p[o as usize].life, at, at), at, 12) }
            _ => { let (d, k) = self.any_deed(l, i, cell, bad); for d in d.into_iter().flatten() { life = Self::with(&life, i, d); } (life, cell, k) }
        }
    }

    // ---- a year's thinking ----
    /// Who thinks their life over this month: everybody once a year in their own month, and whoever finds it worse than they thought.
    pub fn think_now(&mut self) {
        let mut who: Vec<u32> = (0..self.p.len() as u32).filter(|i| { let p = &self.p[*i as usize]; p.on && p.grown && (p.upset || (self.month - p.born) % 12 == 0) }).collect(); let mut l = self.l.clone(); l.mixup(&mut who); self.l = l;
        for i in who { self.p[i as usize].upset = false; self.think(i); }
    }
    fn think(&mut self, i: u32) {
        let mut l = self.l.clone(); let p = &self.p[i as usize]; let (now, mut bad, _) = self.relive_months(i, &p.life, p.cell, &[]);
        // what one thinks about is mostly the time that feels worst;
        // one thought leads to the next: what feels better is what one goes on thinking from
        let mut best = now; let mut at: Option<(Vec<Deed>, u16)> = None; let mut from = vec![];
        for _ in 0..IDEAS { let (life, cell) = match &at { Some(a) => (&a.0, a.1), None => (&p.life, p.cell) }; let (new, to, k) = self.idea(&mut l, i, life, cell, &bad); if new.is_empty() || new.len() > DEEDS { continue; } let (v, b, _) = self.relive_months(i, &new, to, &[]); let v = v - if to != p.cell { 1.0 } else { 0.0 }; if v > best + 0.02 { best = v; bad = b; at = Some((new, to)); from.push(k); } }
        let worth = self.more(i, now); let mut say = None;
        if self.way.tells { for _ in 0..TELLS { if let Some((v, t)) = self.tells(&mut l, i, now, &bad) { if v > best { best = v; say = Some(t); } } } }
        self.l = l; self.p[i as usize].worth = worth; self.p[i as usize].hopes = best;
        if let Some(t) = say { self.say(i, t); } else if let Some((life, cell)) = at { for k in from { self.count.ideas[k] += 1.0; } self.lives(i, life, cell); }
    }
    /// How much better a year feels with one month's food more in it, for each thousand kcal.
    fn more(&self, i: u32, now: f32) -> f32 { let p = &self.p[i as usize]; let Some(s @ Spot::Heap(_)) = self.eats(i) else { return 0.05 }; let d = Deed::new(Verb::Move, 0, Spot::Heap(NEW - 1), s, 0, 12, NEED / 12.0); ((self.relive(i, &p.life, p.cell, &[Hyp::Deed(d, 1.0)]) - now) / NEED).clamp(0.0, 0.5) + 0.002 }

    /// Something to tell: a deed for one of them or for all who hear it, and perhaps one of mine: the same, or another, always, or if they do it, or a blow if they don't.
    /// To see whether they would, i puts itself in the place of one of them.
    fn tells(&self, l: &mut Luck, i: u32, now: f32, bad: &[f32; 12]) -> Option<(f32, (Told, Vec<Deed>, Vec<u32>))> {
        let p = &self.p[i as usize]; let cell = p.cell; let near: Vec<u32> = self.cells[cell as usize].people.iter().copied().filter(|o| *o != i && self.p[*o as usize].grown).collect(); if near.is_empty() || p.hears.len() > 6 { return None; }
        let one = near[l.below(near.len())]; let mut hear = vec![one]; if l.chance(0.5) { let mut n = near.clone(); l.mixup(&mut n); hear.extend(n.into_iter().filter(|o| *o != one).take(EARS - 1)); }
        // what one could ask is what one could do oneself, or what one does already
        let ask = if l.chance(0.3) && !p.life.is_empty() { p.life[l.below(p.life.len())] } else { let of = if l.chance(0.5) { i } else { one }; self.any_deed(l, of, cell, bad).0[0]? }; let fits = |d: &Deed| ![d.from, d.to].iter().any(|s| matches!(s, Spot::Heap(NEW) | Spot::Field(NEW)) || matches!(s, Spot::Body(b) if hear.len() > 1 && *b != i)); if !fits(&ask) || ask.to == Spot::Body(i) && matches!(ask.from, Spot::Heap(_)) && ask.much >= 1.0 && self.eats(i) == Some(ask.from) { return None; }
        let id = self.told.len() as u32; let mut ask = ask; ask.told = id; ask.when = if ask.when == If::Touched { If::Touched } else { If::Always };
        let mine = match l.below(4) { 0 => None, 1 => { let mut d = ask; d.told = id; if d.to == Spot::Body(i) { return None; } Some(d) } 2 => { let mut d = self.any_deed(l, i, cell, bad).0[0]?; if !fits(&d) { return None; } d.told = id; if d.when == If::Always && d.verb == Verb::Move && !matches!(d.to, Spot::Field(_)) { d.when = If::Does(id); } Some(d) } _ => { let mut d = Deed::new(Verb::Press, 0, Spot::None, Spot::Body(one), l.below(12), 1, 1.0); d.when = If::Not(id); d.told = id; Some(d) } };
        // would they?
        let q = &self.p[one as usize]; if q.life.len() >= DEEDS || p.life.len() >= DEEDS { return None; } let theirs = self.relive(one, &q.life, q.cell, &self.if_not(i, mine)); let with = self.relive(one, &Self::with(&q.life, one, ask), q.cell, &self.if_so(i, &ask, mine, 0.0)); if with <= theirs + 0.02 { return None; }
        let k = 1.0 + self.goes_along(i) * (hear.len() as f32 - 1.0); let life = match mine { Some(d) => Self::with(&p.life, i, d), None => p.life.clone() };
        let v = self.relive(i, &life, cell, &[Hyp::Deed(ask, k)]) + 12.0 * p.heart[2] * k; if v <= now + 0.02 { return None; }
        Some((v, (Told { by: i, since: self.month, ask, mine, yes: vec![], no: vec![], open: true }, life, hear)))
    }
    fn if_not(&self, by: u32, mine: Option<Deed>) -> [Hyp; 1] { [Hyp::Blow(by, if matches!(mine, Some(Deed { when: If::Not(_), .. })) { self.keeps_word(by) } else { 0.0 })] }
    fn if_so(&self, by: u32, ask: &Deed, mine: Option<Deed>, others: f32) -> [Hyp; 2] { let none = Hyp::Blow(by, 0.0); [if others > 0.0 { Hyp::Deed(*ask, others) } else { none }, match mine { Some(d) if !matches!(d.when, If::Not(_)) => Hyp::Deed(d, self.keeps_word(by)), _ => none }] }
    /// Each who hears it lives their year again with it, and with as many beside them as have said yes by then, or as usually go along with this one.
    fn say(&mut self, i: u32, (mut t, life, hear): (Told, Vec<Deed>, Vec<u32>)) {
        self.count.says += 1.0; let id = self.told.len() as u32; let usual = self.goes_along(i) * (hear.len() as f32 - 1.0); let n = hear.len() as f32;
        for o in hear { self.count.heard += 1.0; let q = &self.p[o as usize]; let new = Self::with(&q.life, o, t.ask); let yes = if new.len() > DEEDS { false } else { let without = self.relive(o, &q.life, q.cell, &self.if_not(i, t.mine)); self.relive(o, &new, q.cell, &self.if_so(i, &t.ask, t.mine, (t.yes.len() as f32).max(usual))) > without + 0.02 };
            if yes { self.count.yes += 1.0; let c = q.cell; self.lives(o, new, c); t.yes.push(o); self.p[o as usize].hears.push(id); } else if matches!(t.mine, Some(Deed { when: If::Not(_), .. })) { t.no.push(o); self.p[o as usize].hears.push(id); } }
        let w = &mut self.p[i as usize].went; w.0 += t.yes.len() as f32; w.1 += n; let said = !t.yes.is_empty() || !t.no.is_empty(); t.open = said;
        if said { self.p[i as usize].hears.push(id); if t.mine.is_some() { let c = self.p[i as usize].cell; self.lives(i, life, c); } } self.told.push(t);
    }
}
/// A place not further than so many steps away.
pub fn step(l: &mut Luck, cell: u16, far: i32) -> u16 { let (x, y) = (cell as i32 % SIDE as i32, cell as i32 / SIDE as i32); let d = |l: &mut Luck| l.below(2 * far as usize + 1) as i32 - far; let (x, y) = ((x + d(l)).clamp(0, SIDE as i32 - 1), (y + d(l)).clamp(0, SIDE as i32 - 1)); (x + y * SIDE as i32) as u16 }
/// Whether somebody's food comes ready.
pub fn feeds(s: &Stuff) -> f32 { s.get(FEEDS) }
