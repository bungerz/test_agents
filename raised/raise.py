"""Raising: the brain lives, and is changed a little towards what turned out better than it had hoped (PPO, with ordinary settings).

raise.py <library> <where to save> <minutes> [countries] : lives and learns; every so often the brain lives in countries of a kind it was never raised in (seen from the numbers only by `watch`), and the best one there is kept.
"""
import json, os, sys, time
import numpy as np, torch, torch.nn.functional as F
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from brain import *

# fixed before the first raising; ordinary values, never turned on a country that counts
TURNS, NEAR, FAR, RATE, CLIP, HOPE, TRY, ROUNDS, PARTS, NORM = 64, 0.95, 0.99875, 5e-4, 0.2, 0.5, 0.01, 2, 4, 0.5
SCALE = 20.0 * (1.0 - FAR)


class Raising:
    def __init__(self, brain, lands, device="cpu", rate=RATE, tries=TRY, far=FAR):
        self.brain, self.lands, self.dev, self.far, self.tries, self.scale = brain, lands, device, far, tries, 20.0 * (1.0 - far)
        self.heads = Heads(brain, lands.rows, device); self.best = torch.optim.Adam(brain.parameters(), lr=rate, eps=1e-5); self.seen = lands.look(); self.turns = 0

    def lives(self):
        """So many turns, kept as lists: one line for each person and turn, and every memory there was with a number of its own."""
        h = self.heads; R = self.lands.rows; h.again(); w = h.there.nonzero()[:, 0]
        what, sound, turn, owner = [torch.zeros(1, WHAT), h.what[w].clone()], [torch.zeros(1, dtype=torch.long), h.sound[w].clone()], [torch.zeros(1), h.turn[w].clone()], [torch.full((1,), -1), w // KEPT]
        ids = torch.zeros(R * KEPT, dtype=torch.long); ids[w] = torch.arange(1, len(w) + 1); many = len(w) + 1; start = h.state.clone(); L = {k: [] for k in "t row new ideas turn felt looks sound choice said lp hope good done mind".split()}; o = self.seen
        for t in range(TURNS):
            choice, said, lp, hope = h.decides(o); row = torch.from_numpy(o["row"]); new = torch.from_numpy(o["new"])
            if new.any(): ids.view(R, KEPT)[row[new > 0]] = 0
            good, done, c = self.lands.act(choice.numpy(), said.numpy()); f = torch.from_numpy
            for k, v in dict(t=torch.full_like(row, t), row=row, new=new, ideas=f(o["ideas"]), turn=f(o["turn"]), felt=f(o["felt"]), looks=f(o["looks"]), sound=f(o["sound"]), choice=choice, said=said, lp=lp, hope=hope, good=f(good), done=f(done), mind=ids.view(R, KEPT)[row].int()).items(): L[k].append(v)
            gone = f(c["row"][c["slot"] < 0]); at, wh, so = h.learns(c)
            if len(gone): ids.view(R, KEPT)[gone] = 0
            ids[at] = torch.arange(many, many + len(at)); many += len(at); what.append(wh); sound.append(so); turn.append(h.turn[at].clone()); owner.append(at // KEPT); o = self.lands.look()
        self.seen = o; _, _, _, hope = self.peek(o); after = torch.zeros(R); after[torch.from_numpy(o["row"])] = torch.where(torch.from_numpy(o["new"]) > 0, 0.0, hope)
        L = {k: torch.cat(v) for k, v in L.items()}; self.turns += len(L["t"]); L["adv"] = self.gains(L, after); return L, dict(what=torch.cat(what), sound=torch.cat(sound), turn=torch.cat(turn), owner=torch.cat(owner)), start

    @torch.no_grad()
    def peek(self, o):
        h = self.heads; keep = h.state.clone(), h.there.clone(); r = h.decides(o); h.state, h.there = keep; return r

    def gains(self, L, after):
        """How much better it went than hoped (GAE). Whoever's country was over is taken to go on as hoped; for the dead nothing comes."""
        R = self.lands.rows; T = TURNS; at = L["t"] * R + L["row"]; g = lambda v, e=0.0: torch.full((T * R,), e).index_copy(0, at, v.float()).view(T, R)
        hope, good, done, here = g(L["hope"]), g(L["good"]) * self.scale, g(L["done"]), g(torch.ones(len(at))); adv = torch.zeros(T, R); run = torch.zeros(R)
        for t in reversed(range(T)):
            nxt = after if t == T - 1 else hope[t + 1]
            nxt = torch.where(done[t] == 1, 0.0, torch.where(done[t] == 2, hope[t], nxt)); d = good[t] + self.far * nxt - hope[t]; run = (d + self.far * NEAR * torch.where(done[t] > 0, 0.0, run)) * here[t]; adv[t] = run
        return adv.view(-1)[at]

    def learns(self, L, M, start):
        R = self.lands.rows; first = torch.cumsum(L["ideas"], 0) - L["ideas"]; tell = []; adv = L["adv"]; aim = adv + L["hope"]; norm = (adv - adv.mean()) / (adv.std() + 1e-6)
        for _ in range(ROUNDS):
            part = torch.randint(PARTS, (R,)) if PARTS > 1 else torch.zeros(R, dtype=torch.long); part = torch.randperm(R) % PARTS
            for p in range(PARTS):
                i = (part[L["row"]] == p).nonzero()[:, 0]
                if len(i) < 8: continue
                rows = (part == p).nonzero()[:, 0]; num = torch.zeros(R, dtype=torch.long); num[rows] = torch.arange(len(rows)); lp, hope, wide, said = self.thinks(L, M, start, i, rows, num, first)
                r = torch.exp(lp - L["lp"][i]); a = norm[i]; loss = -torch.min(r * a, r.clamp(1 - CLIP, 1 + CLIP) * a).mean(); miss = ((hope - aim[i]) ** 2).mean(); all = loss + HOPE * miss - self.tries * (wide + 0.3 * said).mean()
                self.best.zero_grad(); all.backward(); n = torch.nn.utils.clip_grad_norm_(self.brain.parameters(), NORM); self.best.step(); tell.append([miss.item(), wide.mean().item(), said.mean().item(), (L["lp"][i] - lp).mean().item(), float(n)])
        v = np.mean(tell, 0); return dict(miss=v[0], wide=v[1], said=v[2], moved=v[3], norm=v[4], knew=1 - (adv.var() / aim.var().clamp(min=1e-9)).item())

    def thinks(self, L, M, start, i, rows, num, first):
        """The same turns once more, all at once: only the running state needs one after the other."""
        b = self.brain; n = len(rows); row = num[L["row"][i]]; at = L["t"][i] * n + row
        x = torch.zeros(TURNS * n, 64).index_copy(0, at, b.body(L["felt"][i])).view(TURNS, n, 64); new = torch.zeros(TURNS * n).index_copy(0, at, L["new"][i].float()).view(TURNS, n, 1); here = torch.zeros(TURNS * n).index_fill(0, at, 1.0).view(TURNS, n, 1); s = start[rows]; out = []
        for t in range(TURNS): s = torch.where(here[t] > 0, b.runs(x[t], s * (1 - new[t])), s); out.append(s)
        state = torch.stack(out).view(-1, S)[at]
        mine = torch.zeros(len(num) + 1, dtype=torch.bool); mine[rows] = True; e = mine[M["owner"]]; e[0] = True; e = e.nonzero()[:, 0]; k, v = b.minds(M["what"][e], M["sound"][e]); to = torch.zeros(len(M["owner"]), dtype=torch.long); to[e] = torch.arange(len(e)); ids = L["mind"][i].long(); g = to[ids]
        old = torch.where(ids > 0, L["turn"][i][:, None] - M["turn"][ids], -1.0); count = L["ideas"][i]; of, a = places(count); j = first[i][of] + a - 1
        score, x, s2, hope = b.thinks(state, L["looks"][j], L["sound"][j], of, a, F.embedding(g, k), F.embedding(g, v), old); q = torch.arange(len(i)); lp = F.log_softmax(score, -1); ls = F.log_softmax(b.speaks(s2, x, L["choice"][i]), -1)
        return lp[q, L["choice"][i]] + ls[q, L["said"][i]], hope, -(lp.exp() * lp.clamp(min=-50)).sum(-1), -(ls.exp() * ls).sum(-1)
