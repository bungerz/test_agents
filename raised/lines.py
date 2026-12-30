"""What counts while raising: that oneself and those who come from oneself live on. On Earth nothing else ever shaped a brain.

Each turn somebody lives counts for them, half as much for their mother and father, a quarter for the parents of these. Whatever happens to anybody is split up like that among those they come from, also after these are dead. A birth counts for those it comes from; for whoever is born, life simply begins. Whose country's time is over is taken to live on as was to be hoped.
"""
from types import SimpleNamespace
import numpy as np, torch, torch.nn as nn
from brain import STANDS

PART = [0.5, 0.5, 0.25, 0.25, 0.25, 0.25]  # mother, father, and their parents


class Fate(nn.Module):
    """How long somebody will live, as far as one can tell from how they stand. Only the raising uses it; nobody ever gets to know it."""
    def __init__(self):
        super().__init__(); self.f = nn.Sequential(nn.Linear(STANDS, 64), nn.Tanh(), nn.Linear(64, 64), nn.Tanh(), nn.Linear(64, 1))

    def forward(self, how): return self.f(how)[:, 0]


@torch.no_grad()
def better(fate, bodies, hope, far, near):
    """bodies: at each turn everybody who lives, once more at the end. hope[t, line]: how much longer than `fate` says the brain itself thinks to live."""
    T = len(bodies) - 1; ids, at = np.unique(np.concatenate([b["id"] for b in bodies]), return_inverse=True); P = len(ids); at = np.split(at, np.cumsum([len(b["id"]) for b in bodies])[:-1])
    V, here = torch.zeros(T + 1, P), torch.zeros(T + 1, P); rows = hope.shape[1]; place = torch.full((T, rows), -1); whose, part = [], []; seen = np.zeros(P, bool); hows = []; land = ids >> 20; begins = np.zeros(P, int)
    for t, b in enumerate(bodies):
        k = torch.from_numpy(at[t]); v = fate(torch.from_numpy(b["how"])); line = torch.from_numpy(b["line"]); has = line >= 0; v[has] += hope[t][line[has]]; V[t, k] = v; here[t, k] = 1
        if t < T: hows.append(torch.from_numpy(b["how"])); place[t][line[has]] = k[has]
        for j in (~seen[at[t]]).nonzero()[0]:
            i = at[t][j]; seen[i] = True; begins[i] = t
            for q, r in zip(b["of"][j], PART):
                if q >= 0:
                    z = np.searchsorted(ids, q)
                    if z < P and ids[z] == q: whose.append((z, i)); part.append(r)
    alive = 1 - far; size = 4.0; D, ends = torch.zeros(T, P), torch.zeros(T, P)
    for t in range(T):
        now, then = bodies[t]["round"], bodies[t + 1]; over = now[then["ended"] == 1]; cut = torch.from_numpy(np.isin(land, over)); ends[t] = torch.from_numpy(np.isin(land, now[then["ended"] > 0])).float()
        d = here[t] * (here[t + 1] * (size * alive + far * V[t + 1]) - V[t]); d[cut] = 0.0; D[t] = d
    born = torch.zeros(T, P)  # what a birth is worth to those it comes from
    for i in range(P):
        t = begins[i] - 1
        if t >= 0 and land[i] in bodies[t]["round"]: born[t, i] = size * alive + far * V[t + 1, i]
    own = D.clone(); mine = D.clone()
    if whose:
        a, b = torch.tensor(whose).T; mine.index_add_(1, a, (D + born)[:, b] * torch.tensor(part))
    for x in (own, mine):
        run = torch.zeros(P)
        for t in reversed(range(T)): run = x[t] + far * near * (1 - ends[t]) * run; x[t] = run
    went = torch.cat([(own + V[:T])[t, torch.from_numpy(at[t])] for t in range(T)]); how = torch.cat(hows)
    return SimpleNamespace(own=own.view(-1), mine=mine.view(-1), place=torch.where(place >= 0, place + torch.arange(T)[:, None] * P, -1), how=how, went=went, foreseen=1 - ((fate(how) - went).var() / went.var().clamp(min=1e-6)).item())
