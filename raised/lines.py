"""What counts while raising: that oneself and those who come from oneself live on. On Earth nothing else ever shaped a brain.

Each turn somebody lives counts for them, half as much for their mother and father, a quarter for the parents of these. Whatever happens to anybody is split up like that among those they come from, also after these are dead. A birth counts for those it comes from; for whoever is born, life simply begins. Whose country's time is over is taken to live on as was to be hoped.
"""
from types import SimpleNamespace
import numpy as np, torch
from brain import STANDS

SIZE = 4.0  # what a life without end would be worth
PART = [0.5, 0.5, 0.25, 0.25, 0.25, 0.25]  # mother, father, and their parents


class Fate:
    """What is still to come of a life, as far as one can tell from how somebody stands: 0 for the dead, 4 for whoever never dies. Only the raising uses it; nobody ever gets to know it.

    Nothing here is found by small steps. What is still to come now is what this turn brings and what is still to come afterwards: for all turns together these are plain equations, and they are solved (LSTD), with the last turns counting most. Small steps let the whole height of it drift, below nought too, and then dying costs nothing."""
    MANY, KEEPS = 216, 0.98  # so many mixtures of what is seen, drawn once; how much the turns before still count after another round

    def __init__(self):
        g = torch.Generator().manual_seed(11); self.mix = torch.randn(STANDS, self.MANY, generator=g); self.off = 4 * torch.rand(self.MANY, generator=g) - 2; n = 1 + STANDS + self.MANY; self.A = torch.zeros(n, n, dtype=torch.float64); self.b = torch.zeros(n, dtype=torch.float64); self.w = torch.zeros(n); self.n = 0.0

    def seen(self, how): return torch.cat([torch.ones(len(how), 1), how, torch.tanh(how @ self.mix + self.off)], 1)

    def __call__(self, how): return (self.seen(how) @ self.w).clamp(0.0, SIZE)

    def learns(self, how, then, lives, far, together=lambda x: x):
        """how, then: how somebody stood before a turn and after it; lives: whether they lived through it."""
        x = self.seen(how).double(); y = self.seen(then).double() * lives[:, None]; n = len(self.b); add = together(torch.cat([(x.T @ (x - far * y)).reshape(-1), x.T @ (SIZE * (1 - far) * lives.double()), torch.tensor([float(len(x))], dtype=torch.float64)]))
        self.A = self.KEEPS * self.A + add[:n * n].view(n, n); self.b = self.KEEPS * self.b + add[n * n:-1]; self.n = self.KEEPS * self.n + float(add[-1]); hold = torch.full((n,), 1e-5 * self.n, dtype=torch.float64); hold[0] = 0.0; self.w = torch.linalg.solve(self.A + torch.diag(hold), self.b).float()

    def state_dict(self): return dict(A=self.A, b=self.b, w=self.w, n=self.n)

    def load_state_dict(self, d): self.__dict__.update(d)


@torch.no_grad()
def better(fate, bodies, hope, far, near):
    """bodies: at each turn everybody who lives, once more at the end. hope[t, line]: how much longer than `fate` says the brain itself thinks to live."""
    T = len(bodies) - 1; ids, at = np.unique(np.concatenate([b["id"] for b in bodies]), return_inverse=True); P = len(ids); at = np.split(at, np.cumsum([len(b["id"]) for b in bodies])[:-1])
    V, here = torch.zeros(T + 1, P), torch.zeros(T + 1, P); rows = hope.shape[1]; place = torch.full((T, rows), -1); whose, part = [], []; seen = np.zeros(P, bool); land = ids >> 20; begins = np.zeros(P, int)
    for t, b in enumerate(bodies):
        k = torch.from_numpy(at[t]); v = fate(torch.from_numpy(b["how"])); line = torch.from_numpy(b["line"]); has = line >= 0; v[has] += hope[t][line[has]]; V[t, k] = v; here[t, k] = 1
        if t < T: place[t][line[has]] = k[has]
        for j in (~seen[at[t]]).nonzero()[0]:
            i = at[t][j]; seen[i] = True; begins[i] = t
            for q, r in zip(b["of"][j], PART):
                if q >= 0:
                    z = np.searchsorted(ids, q)
                    if z < P and ids[z] == q: whose.append((z, i)); part.append(r)
    alive = 1 - far; size = SIZE; D, ends = torch.zeros(T, P), torch.zeros(T, P)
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
    went = torch.cat([(own + V[:T])[t, torch.from_numpy(at[t])] for t in range(T)]); how, then, lives, counts = [], [], [], []
    for t in range(T):
        next = torch.full((P,), -1); next[torch.from_numpy(at[t + 1])] = torch.arange(len(at[t + 1])); j = next[torch.from_numpy(at[t])]; h = torch.from_numpy(bodies[t + 1]["how"]); how.append(torch.from_numpy(bodies[t]["how"])); lives.append((j >= 0).float()); then.append(h[j.clamp(min=0)] if len(h) else torch.zeros(len(j), STANDS)); counts.append(torch.from_numpy(~np.isin(land[at[t]], bodies[t]["round"][bodies[t + 1]["ended"] == 1])))
    how, then, lives, counts = map(torch.cat, (how, then, lives, counts))
    return SimpleNamespace(own=own.view(-1), mine=mine.view(-1), place=torch.where(place >= 0, place + torch.arange(T)[:, None] * P, -1), how=how, went=went, turns=(how[counts], then[counts], lives[counts]), foreseen=1 - ((fate(how) - went).var() / went.var().clamp(min=1e-6)).item())
