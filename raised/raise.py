"""Raising: the brain lives, and is changed a little towards what turned out better than it had hoped (PPO, with ordinary settings).

What is better? What shaped every brain on Earth: whether oneself and those who come from oneself live on. Each turn somebody lives counts one for themselves, half for their mother and father, a quarter for the parents of these. Nothing else counts, not how it feels, not what anybody does. (lines.py)

raise.py <library> <where to save> <minutes> [countries] : lives and learns; every so often the brain lives in countries of a kind it was never raised in (seen from the numbers only by `watch`), and the best one there is kept.
raise.py <library> <where> <minutes> <countries> <processes> <minutes between looks> - <first> <so many> : only to test the raising itself: always the same few countries.
"""
import json, os, sys, time
import numpy as np, torch, torch.distributed as dist, torch.nn.functional as F
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from brain import *
from lines import *

# fixed before the first raising; ordinary values, never turned on a country that counts
TURNS, NEAR, FAR, RATE, CLIP, HOPE, TRY, ROUNDS, PARTS, NORM = 64, 0.95, 1 - 1 / (4 * 768), 1e-3, 0.2, 0.5, 0.01, 2, 4, 1.0
EXPECT, YEARS = 0.5, 15  # how much it counts to have expected what then came; a country goes on for so many years


def together(x):
    """The sum over all who raise side by side."""
    if dist.is_initialized(): dist.all_reduce(x)
    return x


def came_of(x):
    """What came of a deed, as something to be expected: how it felt, and how much one got."""
    return torch.stack([torch.from_numpy(x[:, 0]).clamp(-3, 3), (torch.from_numpy(x[:, 1]) / 20.0).clamp(max=5.0)], 1)


def spread_of(x):
    n, a, b = together(torch.stack([torch.tensor(float(len(x))), x.sum(), (x * x).sum()])); return a / n, b / n - (a / n) ** 2


class Raising:
    def __init__(self, brain, lands, device="cpu", rate=RATE, tries=TRY, far=FAR, quick=None, luck=0):
        self.brain, self.lands, self.dev, self.far, self.tries, self.scale = brain, lands, device, far, tries, 4.0 * (1.0 - far)
        self.quick = quick and __import__("fast"); self.heads = self.quick.FastHeads(brain, lands.rows, quick, luck) if quick else Heads(brain, lands.rows, device); self.best = torch.optim.Adam(brain.parameters(), lr=rate, eps=1e-5); self.seen = lands.look(); self.turns = 0; self.all = list(brain.parameters()); self.fate = Fate() if hasattr(lands, "lives") else None
        if self.fate and dist.is_initialized():  # all who raise side by side begin with the same one, and change it together
            for q in self.fate.parameters(): dist.broadcast(q.data, 0)
        self.fits = torch.optim.Adam(self.fate.parameters(), lr=rate) if self.fate else None

    def lives(self):
        """So many turns, kept as lists: one line for each person and turn, and every memory there was with a number of its own."""
        h = self.heads; R = self.lands.rows; h.again(); w = h.there.nonzero()[:, 0]
        what, sound, turn, owner = [torch.zeros(1, WHAT), h.what[w].clone()], [torch.zeros(1, dtype=torch.long), h.sound[w].clone()], [torch.zeros(1), h.turn[w].clone()], [torch.full((1,), -1), w // KEPT]
        ids = torch.zeros(R * KEPT, dtype=torch.long); ids[w] = torch.arange(1, len(w) + 1); many = len(w) + 1; start = h.state.clone(); bodies = []; L = {k: [] for k in "t row new ideas turn felt looks sound choice said lp hope good done came mind".split()}; o = self.seen
        for t in range(TURNS):
            if self.fate: bodies.append(self.lands.lives())
            choice, said, lp, hope = h.decides(o); row = torch.from_numpy(o["row"]); new = torch.from_numpy(o["new"])
            if new.any(): ids.view(R, KEPT)[row[new > 0]] = 0
            good, done, c = self.lands.act(choice.numpy(), said.numpy()); f = torch.from_numpy
            for k, v in dict(t=torch.full_like(row, t), row=row, new=new, ideas=f(o["ideas"]), turn=f(o["turn"]), felt=f(o["felt"]), looks=f(o["looks"]), sound=f(o["sound"]), choice=choice, said=said, lp=lp, hope=hope, good=f(good), done=f(done), came=came_of(self.lands.came), mind=ids.view(R, KEPT)[row].int()).items(): L[k].append(v)
            gone = f(c["row"][c["slot"] < 0]); at, wh, so = h.learns(c)
            if len(gone): ids.view(R, KEPT)[gone] = 0
            ids[at] = torch.arange(many, many + len(at)); many += len(at); what.append(wh); sound.append(so); turn.append(h.turn[at].clone()); owner.append(at // KEPT); o = self.lands.look()
        self.seen = o; _, _, _, hope = self.peek(o); after = torch.zeros(R); after[torch.from_numpy(o["row"])] = hope if self.fate else torch.where(torch.from_numpy(o["new"]) > 0, 0.0, hope)  # by lines, whoever is new on one is somebody else; lines.py knows everybody by their own number
        L = {k: torch.cat(v) for k, v in L.items()}; self.turns += len(L["t"]); 
        if self.fate: L["adv"], L["own"], self.told = self.lines(L, bodies + [self.lands.lives()], after)
        else: L["adv"] = L["own"] = self.gains(L, after)
        return L, dict(what=torch.cat(what), sound=torch.cat(sound), turn=torch.cat(turn), owner=torch.cat(owner)), start

    @torch.no_grad()
    def peek(self, o):
        h = self.heads
        if self.quick: return h.decides(o, peeks=True)
        keep = h.state.clone(), h.there.clone(); r = h.decides(o); h.state, h.there = keep; return r

    def lines(self, L, bodies, after):
        """How much better it went for oneself and one's own than was to be hoped."""
        T = TURNS; hope = torch.zeros(T + 1, self.lands.rows); hope[L["t"], L["row"]] = L["hope"]; hope[T] = after; r = better(self.fate, bodies, hope, self.far, NEAR); at = r.place[L["t"], L["row"]]; assert (at >= 0).all()
        for _ in range(ROUNDS * PARTS):  # to foresee how long somebody lives, from how they stand
            miss = ((self.fate(r.how) - r.went) ** 2).sum(); n = together(torch.tensor(float(len(r.went)))); g = torch.autograd.grad(miss, list(self.fate.parameters())); flat = together(torch.cat([x.reshape(-1) for x in g])) / n; z = 0
            for q in self.fate.parameters(): q.grad = flat[z:z + q.numel()].view_as(q).clone(); z += q.numel()
            torch.nn.utils.clip_grad_norm_(self.fate.parameters(), NORM); self.fits.step()
        return r.mine[at], r.own[at], r

    def gains(self, L, after):
        """How much better it went than hoped (GAE). Whoever's country was over is taken to go on as hoped; for the dead nothing comes."""
        R = self.lands.rows; T = TURNS; at = L["t"] * R + L["row"]; g = lambda v, e=0.0: torch.full((T * R,), e).index_copy(0, at, v.float()).view(T, R)
        hope, good, done, here = g(L["hope"]), g(L["good"]) * self.scale, g(L["done"]), g(torch.ones(len(at))); adv = torch.zeros(T, R); run = torch.zeros(R)
        for t in reversed(range(T)):
            nxt = after if t == T - 1 else hope[t + 1]
            nxt = torch.where(done[t] == 1, 0.0, torch.where(done[t] == 2, hope[t], nxt)); d = good[t] + self.far * nxt - hope[t]; run = (d + self.far * NEAR * torch.where(done[t] > 0, 0.0, run)) * here[t]; adv[t] = run
        return adv.view(-1)[at]

    def learns(self, L, M, start):
        R = self.lands.rows; first = torch.cumsum(L["ideas"], 0) - L["ideas"]; here = torch.zeros(R, dtype=torch.bool); here[L["row"]] = True; tell = []; adv = L["adv"]; aim = L["own"] + L["hope"]; mean, var = spread_of(adv); norm = (adv - mean) / (var.sqrt() + 1e-6); spread = spread_of(aim)[1].clamp(min=0.02); varies = torch.stack([spread_of(L["came"][:, k])[1] for k in (0, 1)]).clamp(min=1e-3)
        for _ in range(ROUNDS):
            part = torch.randperm(R) % PARTS
            for p in range(PARTS):
                rows = (part == p).nonzero()[:, 0]; all = float(together((part[L["row"]] == p).sum().float()))
                if all < 8: continue
                def one(some):
                    num = torch.zeros(R, dtype=torch.long); num[some] = torch.arange(len(some)); mine = torch.zeros(R, dtype=torch.bool); mine[some] = True; i = mine[L["row"]].nonzero()[:, 0]
                    if not len(i): return None
                    lp, hope, wide, said, e = self.thinks(L, M, start, i, some, num, first); r = torch.exp(lp - L["lp"][i]); a = norm[i]; loss = -torch.min(r * a, r.clamp(1 - CLIP, 1 + CLIP) * a).sum() / all; miss = ((hope - aim[i]) ** 2).sum() / spread / all; off = (((e - L["came"][i]) ** 2).sum(0) / varies).sum() / all
                    g = torch.autograd.grad(loss + HOPE * miss + EXPECT * off - self.tries * (wide + 0.3 * said).sum() / all, self.all, allow_unused=True); return g, np.array([miss.item(), wide.sum().item() / all, said.sum().item() / all, (L["lp"][i] - lp).sum().item() / all, off.item() / 2])
                if self.quick: g, told = self.quick.change(self.heads.flat, self.heads.lib, self.heads.flat.now(), L, M, start, rows[here[rows]], norm, aim, all, float(spread), varies.tolist(), CLIP, HOPE, EXPECT, self.tries); flat = together(torch.cat([g, torch.from_numpy(told).float()]))
                else:
                    got = [g for g in map(one, rows[here[rows]].split(16)) if g]
                    flat = together(torch.cat([sum([g[0][k] for g in got if g[0][k] is not None], torch.zeros_like(q)).reshape(-1) for k, q in enumerate(self.all)] + [torch.from_numpy(sum([g[1] for g in got], np.zeros(5))).float()]))
                z = 0
                for q in self.all: q.grad = flat[z:z + q.numel()].view_as(q).clone(); z += q.numel()
                n = torch.nn.utils.clip_grad_norm_(self.all, NORM); self.best.step(); tell.append(flat[z:].tolist() + [float(n)])
        v = np.mean(tell, 0); return dict(miss=v[0], wide=v[1], sounds=v[2], moved=v[3], off=v[4], norm=v[5], knew=1 - (spread_of(L["own"])[1] / spread).item())

    def thinks(self, L, M, start, i, rows, num, first):
        """The same turns once more, all at once: only the running state needs one after the other."""
        b = self.brain; n = len(rows); row = num[L["row"][i]]; at = L["t"][i] * n + row
        x = torch.zeros(TURNS * n, 64).index_copy(0, at, b.body(L["felt"][i])).view(TURNS, n, 64); new = torch.zeros(TURNS * n).index_copy(0, at, L["new"][i].float()).view(TURNS, n, 1); here = torch.zeros(TURNS * n).index_fill(0, at, 1.0).view(TURNS, n, 1); s = start[rows]; out = []
        for t in range(TURNS): s = torch.where(here[t] > 0, b.runs(x[t], s * (1 - new[t])), s); out.append(s)
        state = torch.stack(out).view(-1, S)[at]
        mine = torch.zeros(len(num) + 1, dtype=torch.bool); mine[rows] = True; e = mine[M["owner"]]; e[0] = True; e = e.nonzero()[:, 0]; k, v = b.minds(M["what"][e], M["sound"][e]); to = torch.zeros(len(M["owner"]), dtype=torch.long); to[e] = torch.arange(len(e)); ids = L["mind"][i].long(); g = to[ids]
        old = torch.where(ids > 0, L["turn"][i][:, None] - M["turn"][ids], -1.0); count = L["ideas"][i]; of, a = places(count); j = first[i][of] + a - 1
        score, x, s2, hope = b.thinks(state, L["looks"][j], L["sound"][j], of, a, F.embedding(g, k), F.embedding(g, v), old); q = torch.arange(len(i)); lp = F.log_softmax(score, -1); ls = F.log_softmax(b.speaks(s2, x, L["choice"][i]), -1)
        return lp[q, L["choice"][i]] + ls[q, L["said"][i]], hope, -(lp.exp() * lp.clamp(min=-50)).sum(-1), -(ls.exp() * ls).sum(-1), b.expects(x[q, L["choice"][i]])


def watch(brain, lib, rank, size, moments=192, best=False, same=None):
    """How good a year is in 48 countries of a kind nobody was raised in: goodness lived by all, for each who was there at first."""
    n = 48 // size; c = Countries(lib, n, 40, same[0], sort=2, moments=moments, goes_on=0, stays=same[1], luck=10**9 + rank * n) if same else Countries(lib, n, 40, 900_000 + rank * n, sort=1, moments=moments, goes_on=0); h = Heads(brain, c.rows); first = c.tells()["people"]
    for _ in range(moments * 4):
        o = c.look()
        if not len(o["row"]): c.idles(); continue
        choice, said, _, _ = h.decides(o, best); _, _, m = c.act(choice.numpy(), said.numpy()); h.learns(m)
    e = c.tells(); c.close(); x = together(torch.tensor([float((e["good"] / first).sum()), float((e["people"] / first).sum()), float(len(first))])); return (x[0] / x[2]).item(), (x[1] / x[2]).item()


def one(rank, size, lib, out, minutes, countries, every, begin, same=None):
    os.environ["RAYON_NUM_THREADS"] = "1"; torch.set_num_threads(1); torch.manual_seed(1000 + rank); dist.init_process_group("gloo", init_method="tcp://127.0.0.1:29511", rank=rank, world_size=size)
    torch.manual_seed(7); brain = Brain(); torch.manual_seed(1000 + rank)
    old = torch.load(begin) if begin else {}; used = old.get("used", 0)  # so many countries each has already lived in: nobody lives in one twice
    if begin: brain.load_state_dict(old["brain"])
    lands = Countries(lib, countries // size, 48, same[0], sort=2, stays=same[1], luck=rank * 10_000_000) if same else Countries(lib, countries // size, 48, 100_000 + rank * 10_000_000 + used, moments=192 * YEARS, comes=1); r = Raising(brain, lands, quick=lib, luck=7919 * rank + used); t0 = time.time(); last, top, n, was = -1e9, -1.0, 0, 0
    if begin and "fate" in old: r.best.load_state_dict(old["best"]); r.fate.load_state_dict(old["fate"]); r.fits.load_state_dict(old["fits"])
    if begin and os.path.exists(out + ".best"): top = torch.load(out + ".best")["line"]["left_out_alive"]
    while True:
        go = together(torch.tensor(float(time.time() - t0 < minutes * 60))) == size; now = together(torch.tensor(float(time.time() - last > every * 60 and rank == 0))) > 0
        if now or not go:
            g, alive = watch(brain, lib, rank, size, same=same); e = lands.tells(); far = torch.tensor(used + (int(e["round"].max()) + 1) * lands.countries); dist.all_reduce(far, op=dist.ReduceOp.MAX); turns = float(together(torch.tensor(float(r.turns)))); keys = "lived grown good died_blow died_hunger died_beast died_other grown_hunger grown_beast born gave taken blows kills ate bad_food got ill hours hungry alone cold fire said came".split(); v = dict(zip(keys, together(torch.tensor([e[k].sum() for k in keys])).tolist()))
            if rank == 0:
                last = time.time(); y, a = v["lived"] + 1e-9, v["grown"] + 1e-9; line = dict(minutes=round((time.time() - t0) / 60, 1), turns=int(turns), left_out_good=round(g, 4), left_out_alive=round(alive, 3), good=round(v["good"] / y, 4), die=round(sum(v[k] for k in keys if k.startswith("died")) / y, 3), hungry=round(v["hungry"] / a, 3), hours=round(v["hours"] / a, 2), bad_food=round(v["bad_food"] / max(v["ate"], 1e-9), 3), **{k: round(v[k] / a, 2) for k in "gave taken blows kills fire said came".split()}, **{k: round(float(x[k]), 3) for k in x} if n else {})
                print(json.dumps(line), flush=True); open(out + ".log", "a").write(json.dumps(line) + "\n"); keep = dict(brain=brain.state_dict(), best=r.best.state_dict(), line=line, used=int(far), fate=r.fate.state_dict(), fits=r.fits.state_dict()); torch.save(keep, out + ".last")
                if alive > top: top = alive; torch.save(keep, out + ".best")
        if not go: break
        L, M, s = r.lives(); x = r.learns(L, M, s); x["foreseen"] = r.told.foreseen; n += 1
    dist.destroy_process_group()


if __name__ == "__main__":
    import torch.multiprocessing as mp
    lib, out, minutes = sys.argv[1], sys.argv[2], float(sys.argv[3]); countries = int(sys.argv[4]) if len(sys.argv) > 4 else 128; size = int(sys.argv[5]) if len(sys.argv) > 5 else 4; every = float(sys.argv[6]) if len(sys.argv) > 6 else 15; mp.spawn(one, (size, lib, out, minutes, countries, every, sys.argv[7] if len(sys.argv) > 7 and sys.argv[7] != "-" else None, tuple(map(int, sys.argv[8:10])) if len(sys.argv) > 9 else None), size)
