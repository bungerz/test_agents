//! Among others (results/together/README.md): what lies open, rows of deeds that two like, giving, taking. Belongs to days.rs.
use super::*;

pub(super) type Best = (f32, Change, [f32; 2]);
/// What I feel when somebody's face shows this once.
fn shows(felt: f32) -> f32 { FACES * felt.clamp(-3.0, 3.0) }

impl World {
    // ---- things ----
    /// What lies in each place anybody there can use (in the ceiling: also what somebody holds). Everybody sees some of what the others have.
    pub(super) fn look_round(&mut self) {
        for c in 0..PLACES {
            let p = &self.places[c]; if p.who.is_empty() && p.lying.is_empty() { self.open[c].clear(); self.finest[c] = [None; GROWS]; continue; }
            let o = self.lies_open(c); self.finest[c] = std::array::from_fn(|b| self.finest_for(&p.wild[b], &o)); self.open[c] = o;
            if self.month == 0 { let who = p.who.clone(); for &i in &who { for _ in 0..LOOKS { let o = who[self.l.below(who.len())] as usize; let h = self.p[o].hold.len(); if h > 0 { let v = self.p[o].hold[self.l.below(h)].t.v; self.gets_used(i, &v); } } } }
        }
        self.rows_again();
    }
    pub(super) fn lies_open(&self, c: usize) -> Vec<V> { let p = &self.places[c]; let mut o: Vec<V> = p.lying.iter().map(|t| t.v).collect(); if self.way.among == 3 { for &i in &p.who { for h in &self.p[i as usize].hold { o.push(h.t.v); } } } o }
    pub(super) fn finest_for(&self, w: &Wild, open: &[V]) -> Option<V> { let mut m = (self.n.takes(None, w, 0), None); for v in open { let y = self.n.takes(Some(v), w, 0); if y > m.0 { m = (y, Some(*v)); } } m.1 }
    /// The same without what i holds: when that is used up in the head, it is not open to anybody any more.
    pub(super) fn finest_but(&self, i: u32, c: usize, w: &Wild) -> Option<V> { let mut o = self.open[c].clone(); for h in &self.p[i as usize].hold { if let Some(k) = o.iter().position(|v| *v == h.t.v) { o.swap_remove(k); } } self.finest_for(w, &o) }
    /// A new month for the rows; whoever keeps the other waiting for more than two has not done what they said.
    fn rows_again(&mut self) {
        for id in 0..self.told.len() { let t = &mut self.told[id]; if !t.on { continue; } if t.rested { t.rested = false; t.next = 0; t.cur = First::None; t.waits = 0; continue; } t.waits += 1; if t.waits > 2 { let by = if t.next < t.row.n && !t.row.acts[t.next as usize].teller { t.b } else { t.a }; self.fails(id, by, 3); } }
    }
    pub(super) fn is_open(&self, c: usize, v: &V) -> bool { self.places[c].lying.iter().any(|t| t.v == *v) || self.way.among == 3 && self.places[c].who.iter().any(|&i| self.p[i as usize].hold.iter().any(|h| h.t.v == *v)) }
    /// Only counted from outside: something open to all, is it mine or did I leave it there (0), does somebody else hold it (1) or did they leave it (2)?
    pub(super) fn whose(&self, i: u32, c: usize, v: &V) -> u8 { if let Some(t) = self.places[c].lying.iter().find(|t| t.v == *v) { return if t.by == self.p[i as usize].name { 0 } else { 2 }; } if self.p[i as usize].hold.iter().any(|h| h.t.v == *v) { 0 } else { 1 } }
    pub(super) fn wear_open(&mut self, c: usize, v: &V, part: f32) {
        if let Some(k) = self.places[c].lying.iter().position(|t| t.v == *v) { let f = self.n.does(v)[FEEDS]; let t = &mut self.places[c].lying[k]; t.much = worn(t.much, f, part); if t.much < 0.15 { self.places[c].lying.swap_remove(k); } return; }
        for &i in &self.places[c].who { let h = &mut self.p[i as usize].hold; if let Some(k) = h.iter().position(|h| h.t.v == *v) { h[k].t.much = worn(h[k].t.much, h[k].d[FEEDS], part); if h[k].t.much < 0.15 { h.swap_remove(k); } return; } }
    }
    /// Now I have seen this. How new was it?
    pub(super) fn gets_used(&mut self, i: u32, v: &V) -> f32 { let u = &mut self.p[i as usize].used; let n = newness(v, u); if n > 0.02 { if u.len() >= SEEN_THINGS { u.remove(0); } u.push(*v); } n }

    // ---- people ----
    /// How often did they do what they had said, as far as I saw? Somebody I know nothing of: as often as not.
    fn believes(&self, i: u32, o: u32) -> f32 { self.p[i as usize].known.iter().find(|k| k.who == o).map_or(0.5, |k| (k.kept + 1.0) / (k.told + 2.0)) }
    /// The other, and some who are there, see that i did what they had said, or that they did not.
    pub(super) fn seen_doing(&mut self, i: u32, o: u32, well: bool) {
        let who = &self.places[self.p[i as usize].place].who; let mut see = vec![o]; for _ in 0..EYES { let x = who[self.l.below(who.len())]; if x != i && !see.contains(&x) { see.push(x); } }
        let now = self.now; for x in see { let k = self.p[x as usize].knows(i, now); k.told += 1.0; if well { k.kept += 1.0; } }
    }
    pub(super) fn parts(&self, i: u32) -> Parts {
        let mut p: Parts = Default::default(); for (r, &id) in self.p[i as usize].days.rows.iter().enumerate() { let t = &self.told[id]; let teller = t.a == i; p[r] = Some(Part { id, row: t.row, teller, other: if teller { t.b } else { t.a }, next: t.next, /* (what the other has begun is not mine to finish) */ cur: if t.next < t.row.n && t.row.acts[t.next as usize].teller == teller { t.cur } else { First::None }, rested: t.rested, they: true, comes: self.walk(t.a, t.b, &t.row, t.next, t.cur), glad: t.glad[teller as usize] }); } p
    }
    /// Both go through the row step by step, with what they have in their hands now and what grows here.
    pub(super) fn walk(&self, a: u32, b: u32, row: &Row, next: u8, cur: First) -> Comes {
        let mut out = Comes::default(); let least = [self.p[a as usize].days.least, self.p[b as usize].days.least]; let mut two = [self.hands(a), self.hands(b)]; let (mut from, mut cur) = (next as usize, cur);
        for round in 0..if row.again { 3 } else { 1 } { for k in from..row.n as usize { let x = if row.acts[k].teller { 0 } else { 1 }; let what = if let First::None = cur { row.acts[k].what } else { std::mem::replace(&mut cur, First::None) };
            match what {
                First::Fetch(f) => { let l = &mut two[x]; let p = &self.places[l.place]; let g = most_like(&self.n, p, f.kind as usize); let w = &p.wild[g]; let rate = self.best_tool(l.who, l.place, g, l.have(), w, self.now, l.b.strength()).1; if rate >= 1e-3 { let y = f.want.min((f.want / rate).ceil() * w.stock * 0.2); if y > 0.01 { l.get(&self.n, &self.n.raw[w.kind], y, &least[x]); } } }
                First::Work(a, b) => { let l = &mut two[x]; let Some(kb) = l.find(&b) else { continue }; let much = l.hold[kb].much; if let Some(v) = self.n.use_on(&a.unwrap_or([0.0; K]), &b, (much / 4.0).max(1.0)) { l.drop(kb); l.get(&self.n, &v, much, &least[x]); } }
                First::Give(v) => { let Some(h) = two[x].find(&v) else { return out }; let much = two[x].hold[h].much; let m = if much > HANDFUL + 0.05 { two[x].hold[h].much -= HANDFUL; HANDFUL } else { two[x].drop(h); much }; two[1 - x].get(&self.n, &v, m, &least[1 - x]); out[round][k] = m; }
                _ => {}
            } } from = 0; }
        out
    }
    pub(super) fn agree(&mut self, a: u32, b: u32, row: Row, glad: [f32; 2]) {
        let t = Told { on: true, a, b, row, next: 0, cur: First::None, rested: false, waits: 0, since: self.now, times: 0, glad }; let id = if let Some(id) = self.gaps.pop() { self.told[id] = t; id } else { self.told.push(t); self.told.len() - 1 };
        self.p[a as usize].days.rows.push(id); self.p[b as usize].days.rows.push(id); self.w.agreed += 1.0;
    }
    pub(super) fn close(&mut self, id: usize) { let t = &mut self.told[id]; if !t.on { return; } t.on = false; let (a, b) = (t.a, t.b); for i in [a, b] { self.p[i as usize].days.rows.retain(|&x| x != id); } self.gaps.push(id); }
    /// lived to the end: both did what they had said
    pub(super) fn lived(&mut self, id: usize) { let t = &mut self.told[id]; t.times += 1; t.rested = true; let (a, b, again) = (t.a, t.b, t.row.again); self.w.kept += 1.0; self.seen_doing(a, b, true); self.seen_doing(b, a, true); if !again { self.close(id); } }
    pub(super) fn fails(&mut self, id: usize, by: u32, why: usize) { let t = &self.told[id]; if !t.on { return; } self.w.why[why] += 1.0; let o = if t.a == by { t.b } else { t.a }; self.w.broken += 1.0; self.seen_doing(by, o, false); self.close(id); }
    pub(crate) fn forget_told(&mut self, i: u32) { for id in self.p[i as usize].days.rows.clone() { self.close(id); } for q in &mut self.p { for f in &mut q.days.first { if matches!(f, First::Take(_, o) if *o == i) { *f = First::None; } } } }

    /// What would one's life be with this row in it, against without? They may do their part or not, as often as one has seen them do it.
    /// Second: how the coming year would feel if they do. base: the life without the row.
    fn with_row(&self, i: u32, life: &Life, without: &Change, base: ([f32; 2], &Life, &Life), year: &Year, part: Part, least: &V, worth_it: f32) -> (f32, f32) {
        let slot = without.rows.iter().position(|r| r.is_none()).unwrap(); let of = |f: [f32; 2], half: &Life, end: &Life, again: bool| { let y = f[1] - base.0[1]; if y == 0.0 { return f[0] - base.0[0]; }
            let lasts = if again || half.made.is_none() && half.gone.is_none() { f32::INFINITY } else { half.made.map_or(0.0, |v| Self::lasts(&v, half, end)).max(half.gone.map_or(0.0, |v| Self::lasts(&v, base.1, base.2))) }; f[0] - base.0[0] + self.span(i, lasts) * y };
        let mut c = Change { first: without.first, year: *year, rows: without.rows }; c.rows[slot] = Some(part); let (f, h, e) = self.relive(life, &c, least); let all = of(f, &h, &e, part.row.again && !h.over[slot]); let q = self.believes(i, part.other); if q * all < worth_it { return (f32::MIN, f[0] - base.0[0]); }
        let gets = part.row.acts[if part.row.again { 0 } else { part.next as usize }..part.row.n as usize].iter().any(|a| a.teller != part.teller); if !gets { return (all, f[0] - base.0[0]); }
        let mut alone = part; alone.they = false; alone.row.again = false; c.rows[slot] = Some(alone); let (g, h, e) = self.relive(life, &c, least); (q * all + (1.0 - q) * of(g, &h, &e, false), f[0] - base.0[0])
    }
    /// Some rows of deeds with some of those who are here; ending one; taking something. The best one goes on if it beats what I thought of for myself.
    pub(super) fn think_of_others(&self, i: u32, l: &mut Luck, life: &Life, now: &Change, least: &V, base: ([f32; 2], &Life, &Life), best: &mut Best, said: &mut Option<(u32, Row, [f32; 2])>, ends: &mut Option<(usize, f32)>) {
        let me = &self.p[i as usize]; let place = &self.places[me.place]; let month = (self.now % SEASONS) as usize * TURNS + self.month; if place.who.len() < 2 { return; }
        // end a row that goes on every month
        for r in 0..ROWS { let Some(p) = now.rows[r] else { continue }; if !p.row.again { continue; } let mut c = *now; c.rows[r] = None; let (f, _, _) = self.relive(life, &c, least); let g = f[0] - base.0[0] + self.span(i, f32::INFINITY) * (f[1] - base.0[1]); if g <= best.0 { continue; }
            let felt = -self.gain_of(p.other, p.id).max(0.0); let g = g + shows(felt); if g > best.0 { *best = (g, c, f); *said = None; *ends = Some((p.id, felt)); } }
        for _ in 0..ASKS {
            let j = place.who[l.below(place.who.len())]; if j == i { continue; } let o = &self.p[j as usize]; let theirs = self.as_i_am(j); let rows = self.parts(j); let their_now = Change { first: o.days.first, year: o.days.year, rows }; let mut their_base = None;
            // take something
            if theirs.n > 0 { let v = theirs.hold[l.below(theirs.n)].v; let (win, mine, hurt) = self.fight(i, j); let mut x = life.clone(); let t = SHORT / x.b.strength(); x.free -= t; x.tires(t, true); let mut lost = x.clone(); x.b.pain += mine[0]; lost.b.pain += mine[1]; let much = o.hold.iter().find(|h| h.t.v == v).unwrap().t.much.min(HANDFUL); x.get(&self.n, &v, much, least);
                let (f, h, e) = self.relive(&x, now, least); let (g, _, _) = self.relive(&lost, now, least); let g = win * (f[0] - base.0[0] + self.span(i, Self::lasts(&v, &h, &e)) * (f[1] - base.0[1])) + (1.0 - win) * (g[0] - base.0[0]);
                if g > best.0 { let felt = -(win * (self.misses(j, &v) + hurt[0]) + (1.0 - win) * hurt[1]); let g = g + shows(felt); if g > best.0 { let mut c = *now; c.first = [First::Take(v, j), First::None, First::None]; *best = (g, c, f); *said = None; *ends = None; } } }
            if me.days.rows.len() >= ROWS - 1 || o.days.rows.len() >= ROWS - 1 || theirs.n == 0 { continue; }
            for _ in 0..TELLS / ASKS {
                let Some((row, year)) = self.a_row(l, life, &theirs, now, month) else { continue };
                let comes = self.walk(i, j, &row, 0, First::None); if (0..row.n as usize).any(|k| matches!(row.acts[k].what, First::Give(_)) && comes[0][k] <= 0.0) { continue; }
                let part = |teller: bool, glad: f32| Part { id: 0, row, teller, other: if teller { j } else { i }, next: 0, cur: First::None, rested: false, they: true, comes, glad };
                // would I want it, if it made them as glad as anything can? would they, with me as glad as that makes me? then I, with them as glad as they really are
                let give = row.acts[..row.n as usize].iter().any(|a| a.teller && matches!(a.what, First::Give(_)));
                let (g, my_year) = self.with_row(i, life, now, base, &year, part(true, 0.0), least, if give { f32::NEG_INFINITY } else { best.0 }); if !give && g <= best.0 { continue; }
                let tb = their_base.get_or_insert_with(|| self.relive(&theirs, &their_now, &o.days.least)); let (tg, their_year) = self.with_row(j, &theirs, &their_now, (tb.0, &tb.1, &tb.2), &o.days.year, part(false, my_year), &o.days.least, f32::MIN); if tg <= 1e-3 { continue; }
                let g = if give { self.with_row(i, life, now, base, &year, part(true, their_year), least, best.0).0 } else { g };
                if g > best.0 { let mut c = *now; c.year = year; *best = (g, c, [base.0[0] + my_year, base.0[1]]); *said = Some((j, row, [my_year, their_year])); *ends = None; }
            }
        }
    }
    /// A row of deeds that comes to mind: something with a thing the other has, and now and then something is given besides, by one or the other. All by luck.
    fn a_row(&self, l: &mut Luck, life: &Life, theirs: &Life, now: &Change, month: usize) -> Option<(Row, Year)> {
        let place = &self.places[life.place]; let mut row = Row { acts: [Act { teller: true, what: First::None }; ACTS], n: 0, again: l.chance(0.5) }; let mut year = now.year; let mut add = |teller: bool, what: First| -> bool { if row.n as usize >= ACTS { return false; } row.acts[row.n as usize] = Act { teller, what }; row.n += 1; true };
        let v = theirs.hold[l.below(theirs.n)].v; let fetch = |k: usize| First::Fetch(Fetch { kind: place.wild[k].kind as u8, want: 1.0 }); let raw = |k: usize| self.n.raw[place.wild[k].kind]; let mut made = None; let mut had = false;
        match l.below(4) {
            t @ (0 | 1) => { let k = l.below(life.n + GROWS); let w = if k < life.n { life.hold[k].v } else { raw(k - life.n) }; if far(&w, &v) < SAME_THING { return None; } let (a, b) = if t == 0 { (v, w) } else { (w, v) }; made = Some(self.n.use_on(&a, &b, 1.0)?); had = true;
                add(false, First::Give(v)); if k >= life.n && life.find(&w).is_none() { add(true, fetch(k - life.n)); } add(true, First::Work(Some(a), b)); }
            // (what I fetch as part of the row I don't fetch besides)
            2 => { if life.begun { return None; } let e = l.below(FETCH); let f = now.year[month][e]; if f.want < 1e-3 { return None; } had = true; add(false, First::Give(v)); add(true, First::Fetch(f)); for m in year.iter_mut() { m[e].want = 0.0; } }
            _ => if l.chance(0.5) { had = true; add(false, First::Give(v)); }
        }
        let most = if had { 2 } else { 1 };
        for n in 0..most { if had && l.chance(0.4) || !had && n > 0 { continue; } let mine = !had || l.chance(0.7);
            if mine { let k = l.below(life.n + GROWS + 3); if k < life.n { add(true, First::Give(life.hold[k].v)); } else if k < life.n + GROWS { if add(true, First::Fetch(Fetch { kind: place.wild[k - life.n].kind as u8, want: HANDFUL })) { add(true, First::Give(raw(k - life.n))); } } else if k == life.n + GROWS && made.is_some() { add(true, First::Give(made.unwrap())); } else if had { add(true, First::Give(v)); } }
            else { let k = l.below(theirs.n + GROWS); if k < theirs.n { add(false, First::Give(theirs.hold[k].v)); } else if add(false, First::Fetch(Fetch { kind: place.wild[k - theirs.n].kind as u8, want: HANDFUL })) { add(false, First::Give(raw(k - theirs.n))); } } }
        if !row.acts[..row.n as usize].iter().any(|a| matches!(a.what, First::Give(_))) { return None; } if !row.again && year != now.year { let y = year; year = now.year; year[month] = y[month]; } Some((row, year))
    }
    /// How would the coming year feel to somebody with this row, against without it?
    fn gain_of(&self, i: u32, id: usize) -> f32 {
        let me = &self.p[i as usize]; let life = self.as_i_am(i); let c = Change { first: me.days.first, year: me.days.year, rows: self.parts(i) }; let mut without = c; for r in &mut without.rows { if r.as_ref().map_or(false, |p| p.id == id) { *r = None; } }
        self.relive(&life, &c, &me.days.least).0[0] - self.relive(&life, &without, &me.days.least).0[0]
    }
    pub(super) fn misses(&self, i: u32, v: &V) -> f32 { let me = &self.p[i as usize]; let life = self.as_i_am(i); let c = Change { first: me.days.first, year: me.days.year, rows: self.parts(i) }; let f = self.relive(&life, &c, &me.days.least).0; let mut x = life; if let Some(k) = x.find(v) { x.drop(k); } (f[0] - self.relive(&x, &c, &me.days.least).0[0]).max(0.0) }
    /// My turn to give it, as I said. Do I still want to? Now I have what I have, and whatever they gave me is in my hands.
    pub(super) fn hand_over(&mut self, i: u32, o: u32, id: usize, v: &V) -> bool {
        if self.p[o as usize].place != self.p[i as usize].place { self.fails(id, i, 0); return false; } let Some(k) = self.p[i as usize].hold.iter().position(|h| far(&h.t.v, v) < SAME_THING) else { let sad = self.gain_of(o, id).max(0.0); self.face(i, o, -sad); self.fails(id, i, 1); return false };
        let me = &self.p[i as usize]; let life = self.as_i_am(i); let rows = self.parts(i); let mut without = Change { first: me.days.first, year: me.days.year, rows }; let mut part = None; for r in &mut without.rows { if r.as_ref().map_or(false, |p| p.id == id) { part = r.take(); } }
        let base = self.relive(&life, &without, &me.days.least); let mut part = part.unwrap(); let again = part.row.again; let glad = self.gain_of(o, id); part.glad = glad; let (g, _) = self.with_row(i, &life, &without, (base.0, &base.1, &base.2), &me.days.year, part, &me.days.least, f32::MIN);
        if !self.keep_word && g <= shows(-glad.max(0.0)) { self.face(i, o, -glad.max(0.0)); self.fails(id, i, 2); return true; }
        self.spend(i, GIVE, SHORT); let t = self.part_with(i, k); self.gets_used(o, &t.v); self.w.given += glad; self.receive(o, t, 1); self.face(i, o, if again { glad / 12.0 } else { glad }); true
    }
    /// Taking by force: how likely it works, and the pain of both if it does and if it doesn't (on average).
    pub(super) fn fight(&self, i: u32, o: u32) -> (f32, [f32; 2], [f32; 2]) { let (x, y) = (self.p[i as usize].strength(), self.p[o as usize].strength()); (1.0 / (1.0 + (-1.5 * (x - y)).exp()), [0.15, 0.15 + 0.4 * y], [0.15 + 0.2 * x, 0.15]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Two people alone in a place where the wild things don't run out. They agree on a row both like, and don't change their minds: what the one who told it
    /// foresaw for a year is what then comes, wherever both keep to it.
    #[test]
    fn what_two_agree_on_comes() {
        let (mut kept, mut near, mut all) = (0, 0, 0);
        for seed in 1..=60 {
            let mut w = World::new(seed, 1, Way { knows: true, relive: true, among: 2, ..Default::default() }); for _ in 0..8 { w.season(); }
            let Some(c) = (0..PLACES).find(|&c| w.places[c].who.iter().filter(|&&i| w.p[i as usize].kids.is_empty()).count() >= 2) else { continue }; let two: Vec<u32> = w.places[c].who.iter().copied().filter(|&i| w.p[i as usize].kids.is_empty()).take(2).collect(); let (i, j) = (two[0], two[1]);
            for id in 0..w.told.len() { w.close(id); } for q in &mut w.places { q.who.clear(); } w.places[c].who = two; w.places[c].lying.clear(); let stock = w.places[c].wild; w.was[c] = [stock.map(|w| w.stock); MONTHS]; w.look_round();
            let light = w.n.light(w.now); w.month = 0; for x in [i, j] { let p = &mut w.p[x as usize]; p.free = (p.free + light).min(light); p.days.first = [First::None; FIRSTS]; p.days.begun = false; p.faces = 0.0; p.fun = 0.0; for e in &mut p.eyes { e.on = NOBODY; } p.seen_by = 0; p.days.todo = p.days.year[(w.now % SEASONS) as usize * TURNS]; }
            let mut l = Luck(mix(seed, 7, 7)); let (life, theirs) = (w.as_i_am(i), w.as_i_am(j)); let as_now = |w: &World, x: u32| Change { first: [First::None; FIRSTS], year: w.p[x as usize].days.year, rows: Default::default() }; let (now, then) = (as_now(&w, i), as_now(&w, j)); let least = [w.p[i as usize].days.least, w.p[j as usize].days.least];
            let (a, b) = (w.relive(&life, &now, &least[0]), w.relive(&theirs, &then, &least[1])); let mut found = None;
            for _ in 0..400 { let Some((row, year)) = w.a_row(&mut l, &life, &theirs, &now, (w.now % SEASONS) as usize * TURNS) else { continue }; let comes = w.walk(i, j, &row, 0, First::None); if (0..row.n as usize).any(|k| matches!(row.acts[k].what, First::Give(_)) && comes[0][k] <= 0.0) { continue; }
                let part = |teller: bool, glad: f32| Part { id: 0, row, teller, other: 0, next: 0, cur: First::None, rested: false, they: true, comes, glad }; let (g, mine) = w.with_row(i, &life, &now, (a.0, &a.1, &a.2), &year, part(true, 0.0), &least[0], f32::MIN); let (h, their) = w.with_row(j, &theirs, &then, (b.0, &b.1, &b.2), &then.year, part(false, mine), &least[1], f32::MIN);
                if g > 1e-3 && h > 1e-3 { let mut ch = now; ch.year = year; ch.rows[0] = Some(part(true, their)); found = Some((row, year, [mine, their], w.relive(&life, &ch, &least[0]).0[0])); break; } }
            let Some((row, year, glad, said)) = found else { continue }; all += 1; w.keep_word = true; w.agree(i, j, row, glad); w.p[i as usize].days.year = year; let before = w.w.broken; let mut came = 0.0;
            for m in 0..MONTHS { let at = m % TURNS; w.month = at; let light = w.n.light(w.now); if m > 0 { w.rows_again(); }
                for x in [i, j] { let month = (w.now % SEASONS) as usize * TURNS + at; let p = &mut w.p[x as usize]; if m > 0 { p.free = (p.free + light).min(light); } p.days.todo = p.days.year[month]; p.days.thoughts = AGAIN as u8; } w.live_month(); w.places[c].wild = stock;
                if at == TURNS - 1 { for x in [i, j] { w.body(x, c); } came += w.p[i as usize].feels; w.now += 1; } }
            let broke = w.w.broken > before; if !broke { kept += 1; if (came - said).abs() < 0.1 * said.abs().max(1.0) { near += 1; } } println!("{seed}: {} {} foreseen {said:.2}, came {came:.2}, without it {:.2}", if row.again { "again" } else { "once " }, if broke { "broken" } else { "kept  " }, a.0[0]);
        }
        println!("{all} agreed, {kept} kept, {near} as foreseen"); assert!(kept >= 5 && near * 10 >= kept * 8, "{all} agreed, {kept} kept, only {near} came as foreseen");
    }
}
