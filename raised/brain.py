"""The one small brain everybody is born with. It gets numbers and gives a score for each thing one could do, and a sound.

It never gets told what anything is good for. All it has are its body, what is before it, what it remembers, and a running state.
Nothing in this file knows anything about nature: only how many numbers there are.
"""
import ctypes, math, os
import numpy as np, torch, torch.nn as nn, torch.nn.functional as F

SELF, DEED, CAME, KEPT, IDEAS, SOUNDS = 63, 64, 10, 48, 32, 16
WHAT = DEED + CAME
STANDS = 40  # how somebody's body and surroundings stand, only for the raising (raised/src/batch.rs)
D, S, HEADS = 64, 96, 4


class Brain(nn.Module):
    def __init__(self):
        super().__init__()
        self.sound = nn.Embedding(SOUNDS + 1, 8)
        self.deed = nn.Sequential(nn.Linear(DEED + 8, 96), nn.ReLU(), nn.Linear(96, D))
        self.body = nn.Sequential(nn.Linear(SELF, 96), nn.ReLU(), nn.Linear(96, 64))
        self.runs = nn.GRUCell(64, S)
        self.key, self.ask, self.asks = nn.Linear(D, D, bias=False), nn.Linear(D, D, bias=False), nn.Linear(S, D)
        self.worth = nn.Linear(D + CAME, D)
        self.ask.weight.data.copy_(self.key.weight.data)  # what looks the same is recalled first
        self.sharp = nn.Parameter(torch.tensor([1.5, 2.0, 2.5, 3.0]))
        self.pales = nn.Parameter(torch.tensor([-3.0, -1.5, 0.0, 1.0]))
        self.a, self.b, self.c, self.last = nn.Linear(D, D), nn.Linear(D, D, bias=False), nn.Linear(S + D, 2 * D), nn.Linear(D, 1)
        self.says = nn.Linear(S + 2 * D, SOUNDS + 1)
        self.hopes = nn.Sequential(nn.Linear(S + 2 * D, 64), nn.Tanh(), nn.Linear(64, 1))
        self.expects = nn.Linear(D, 2)  # of each thing one could do: how it will feel, and how much one will get
        for m in (self.last, self.says):
            nn.init.zeros_(m.bias); m.weight.data *= 0.01
        self.c.weight.data *= 0.1

    def looks(self, deed, sound):
        return self.deed(torch.cat([deed, self.sound(sound)], -1))

    def minds(self, what, sound):
        """Things kept in mind -> how to find them again, and what they say."""
        d = self.looks(what[:, :DEED], sound)
        return self.key(d), self.worth(torch.cat([d, what[:, DEED:]], -1))

    def recalls(self, ask, k, v, old):
        """ask [n, q, D], k and v [n, KEPT, D], old [n, KEPT]: turns ago, below 0: nothing there."""
        n, q, _ = ask.shape; h = D // HEADS
        k = torch.cat([k, k.new_zeros(n, 1, D)], 1); v = torch.cat([v, v.new_zeros(n, 1, D)], 1); old = F.pad(old, (0, 1))
        bias = -F.softplus(self.pales)[None, :, None] * torch.log1p(old.clamp(min=0) / 64.0)[:, None, :]
        bias = bias.masked_fill((old < 0)[:, None, :], -1e9)
        a = ask.view(n, q, HEADS, h).transpose(1, 2).reshape(n * HEADS, q, h)
        k = k.view(n, KEPT + 1, HEADS, h).permute(0, 2, 3, 1).reshape(n * HEADS, h, KEPT + 1)
        a = a * (self.sharp.exp().repeat(n)[:, None, None] / (a.norm(dim=-1, keepdim=True) + 1e-3)); k = k / (k.norm(dim=1, keepdim=True) + 1e-3)
        v = v.view(n, KEPT + 1, HEADS, h).transpose(1, 2).reshape(n * HEADS, KEPT + 1, h)
        w = torch.softmax(torch.bmm(a, k) + bias.reshape(n * HEADS, 1, KEPT + 1), -1)
        return torch.bmm(w, v).view(n, HEADS, q, h).transpose(1, 2).reshape(n, q, D)

    def thinks(self, state, looks, sound, of, at, k, v, old):
        """One turn of n people. looks: all their ideas in one row, of whom (of) and which one it is (at, from 1; 0 is doing nothing)."""
        n = state.shape[0]; most = int(at.max()) + 1 if len(at) else 1
        d = self.looks(looks, sound); none = self.looks(looks.new_zeros(1, DEED), sound.new_zeros(1))
        where = of * most + at
        ideas = none.expand(n * most, D).index_copy(0, where, d).view(n, most, D)
        there = torch.zeros(n * most, dtype=torch.bool, device=d.device); there[where] = True; there = there.view(n, most); there[:, 0] = True
        got = self.recalls(torch.cat([self.ask(ideas), self.asks(state)[:, None]], 1), k, v, old); mine, got = got[:, -1], got[:, :-1]
        x = torch.tanh(self.a(ideas) + self.b(got)); s = torch.cat([state, mine], -1); mul, add = self.c(s).chunk(2, -1)
        score = self.last(torch.tanh(x + add[:, None]))[..., 0] + (x * mul[:, None]).sum(-1) / math.sqrt(D)
        score = score.masked_fill(~there, -1e9)
        pool = (x * there[..., None]).sum(1) / there.sum(1, keepdim=True)
        return score, x, s, self.hopes(torch.cat([s, pool], -1))[:, 0]

    def speaks(self, s, x, choice):
        return self.says(torch.cat([s, x[torch.arange(len(choice), device=x.device), choice]], -1))


# ---------------------------------------------------------------- countries

class Plan(ctypes.Structure):
    _fields_ = [("countries", ctypes.c_uint32), ("lines", ctypes.c_uint32), ("first", ctypes.c_uint64), ("wide", ctypes.c_uint32), ("moments", ctypes.c_uint32), ("sort", ctypes.c_uint32), ("many", ctypes.c_uint32), ("sees", ctypes.c_uint32), ("forgets", ctypes.c_uint32), ("luck", ctypes.c_uint64), ("goes_on", ctypes.c_uint32), ("plain", ctypes.c_uint32), ("grows", ctypes.c_uint32), ("one_place", ctypes.c_uint32), ("beasts", ctypes.c_uint32), ("groups", ctypes.c_uint32), ("told", ctypes.c_uint32), ("stays", ctypes.c_uint32), ("comes", ctypes.c_uint32)]


TELLS = "people act t left_out lived grown good died_blow died_hunger died_beast died_other grown_blow grown_hunger grown_beast grown_other born gave taken blows kills ate bad_food got reaped sown fire ill hours hungry alone cold moved made said spoiled go take put press round came".split()


class Countries:
    """Many countries at once (raised/src/batch.rs)."""
    def __init__(self, lib, countries, lines, first, wide=5, moments=576, sort=0, many=0, sees=1, forgets=0, luck=0, goes_on=1, grows=0, one_place=0, beasts=0, groups=0, told=0, stays=0, comes=0):
        self.lib = L = ctypes.CDLL(os.path.abspath(lib)); L.raised_new.restype = ctypes.c_void_p; L.raised_act.restype = ctypes.c_uint64
        n = np.zeros(6, np.uint32); L.raised_sizes(n.ctypes.data_as(ctypes.c_void_p)); assert tuple(n) == (SELF, DEED, CAME, KEPT, IDEAS, SOUNDS), n
        self.plan = Plan(countries, lines, first, wide, moments, sort, many, sees, forgets, luck, goes_on, 0, grows, one_place, beasts, groups, told, stays, comes); self.b = ctypes.c_void_p(L.raised_new(ctypes.byref(self.plan))); self.rows = countries * lines; self.countries = countries

    def look(self):
        o = np.zeros(2, np.uint64); self.lib.raised_look(self.b, self._p(o)); n, m = int(o[0]), int(o[1])
        r = dict(row=np.empty(n, np.int64), new=np.empty(n, np.uint8), ideas=np.empty(n, np.int64), turn=np.empty(n, np.float32), felt=np.empty((n, SELF), np.float32), looks=np.empty((m, DEED), np.float32), sound=np.empty(m, np.int64))
        self.lib.raised_seen(self.b, *[self._p(v) for v in r.values()]); return r

    def act(self, choice, sound):
        n = len(choice); choice = np.ascontiguousarray(choice, np.int32); sound = np.ascontiguousarray(sound, np.uint8); good = np.zeros(n, np.float32); done = np.zeros(n, np.uint8); self.came = np.zeros((n, 2), np.float32)
        m = int(self.lib.raised_act(self.b, *[self._p(v) for v in (choice, sound, good, done, self.came)]))
        c = dict(row=np.empty(m, np.int64), slot=np.empty(m, np.int64), what=np.empty((m, WHAT), np.float32), sound=np.empty(m, np.int64), turn=np.empty(m, np.float32)); self.lib.raised_minds(self.b, *[self._p(v) for v in c.values()]); return good, done, c

    def lives(self):
        """Everybody who lives, also those who can't act yet: a number of their own, their line, of whom they come, how they stand; and how the last turn ended for each country, and which country it is."""
        self.lib.raised_people.restype = ctypes.c_uint64; n = int(self.lib.raised_people(self.b)); r = dict(id=np.zeros(n, np.int64), line=np.zeros(n, np.int64), of=np.zeros((n, 6), np.int64), how=np.zeros((n, STANDS), np.float32), ended=np.zeros(self.countries, np.uint8), round=np.zeros(self.countries, np.int64)); self.lib.raised_lives(self.b, *[self._p(v) for v in r.values()]); return r

    def idles(self):
        """Nobody can act any more: time goes on all the same for those who are left (small ones)."""
        self.act(np.zeros(0, np.int32), np.zeros(0, np.uint8))

    def tells(self):
        o = np.zeros((self.countries, 44)); self.lib.raised_tells(self.b, self._p(o)); return {k: o[:, j] for j, k in enumerate(TELLS)}

    def told(self, country):
        n = np.zeros(2, np.uint64); self.lib.raised_told(self.b, country, None, None, self._p(n)); a = np.zeros((int(n[0]), 5), np.int32); p = np.zeros((int(n[1]), 7), np.int32); self.lib.raised_told(self.b, country, self._p(a), self._p(p), self._p(n)); return a, p

    def plain(self, moments): self.lib.raised_plain(self.b, ctypes.c_uint32(moments))

    @staticmethod
    def _p(a): return a.ctypes.data_as(ctypes.c_void_p)

    def close(self):
        if self.b: self.lib.raised_free(self.b); self.b = None


# ---------------------------------------------------------------- living

class Heads:
    """What everybody has in their head right now: the running state, and what they keep in mind."""
    def __init__(self, brain, rows, device="cpu"):
        self.brain, self.dev = brain, device; self.state = torch.zeros(rows, S, device=device)
        self.what = torch.zeros(rows * KEPT, WHAT, device=device); self.sound = torch.zeros(rows * KEPT, dtype=torch.long, device=device); self.turn = torch.zeros(rows * KEPT, device=device); self.there = torch.zeros(rows * KEPT, dtype=torch.bool, device=device)
        self.k = torch.zeros(rows, KEPT, D, device=device); self.v = torch.zeros(rows, KEPT, D, device=device)

    @torch.no_grad()
    def again(self):
        """The brain changed: everything kept in mind is read anew."""
        w = self.there.nonzero()[:, 0]
        for p in w.split(65536):
            k, v = self.brain.minds(self.what[p], self.sound[p]); self.k.view(-1, D)[p] = k; self.v.view(-1, D)[p] = v

    @torch.no_grad()
    def born(self, rows): self.state[rows] = 0; self.there.view(-1, KEPT)[rows] = False

    @torch.no_grad()
    def learns(self, c):
        """c: what changed in memories. Gives back the places that changed."""
        t = lambda a: torch.from_numpy(a).to(self.dev); empty = c["slot"] < 0
        if empty.any(): self.born(t(c["row"][empty]))  # whoever forgets everything also loses the running state
        keep = ~empty; at = t((c["row"] * KEPT + c["slot"])[keep]); what, sound = t(c["what"][keep]), t(c["sound"][keep])
        self.what[at] = what; self.sound[at] = sound; self.turn[at] = t(c["turn"][keep]); self.there[at] = True
        if len(at): k, v = self.brain.minds(what, sound); self.k.view(-1, D)[at] = k; self.v.view(-1, D)[at] = v
        return at, what, sound

    @torch.no_grad()
    def decides(self, o, best=False):
        t = lambda a: torch.from_numpy(a).to(self.dev); row, count = t(o["row"]), t(o["ideas"]); n = len(row)
        if (o["new"] > 0).any(): self.born(row[t(o["new"]) > 0])
        s = self.brain.runs(self.brain.body(t(o["felt"])), self.state[row]); self.state[row] = s
        of, at = places(count); old = torch.where(self.there.view(-1, KEPT)[row], t(o["turn"])[:, None] - self.turn.view(-1, KEPT)[row], -1.0)
        score, x, s2, hope = self.brain.thinks(s, t(o["looks"]), t(o["sound"]), of, at, self.k[row], self.v[row], old)
        lp = F.log_softmax(score, -1); choice = lp.argmax(-1) if best else torch.multinomial(lp.exp(), 1)[:, 0]
        ls = F.log_softmax(self.brain.speaks(s2, x, choice), -1); sound = torch.multinomial(ls.exp(), 1)[:, 0]; i = torch.arange(n, device=self.dev)
        return choice, sound, lp[i, choice] + ls[i, sound], hope


def places(count):
    """count: how many ideas each has. Of whom each idea is, and which one of theirs, from 1."""
    of = torch.repeat_interleave(torch.arange(len(count), device=count.device), count); start = torch.cumsum(count, 0) - count
    return of, torch.arange(len(of), device=count.device) - start[of] + 1
