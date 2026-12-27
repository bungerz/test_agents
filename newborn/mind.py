"""The newborn. It holds moments it has lived (what was there, what came of it) and foretells what will come of a new one.
Senses have no names: which is which it finds out from the moments themselves. Its weights stand still after it is raised."""
import torch, torch.nn as nn, torch.nn.functional as F
from worlds import COMES


class Attend(nn.Module):
    def __init__(m, d, h): super().__init__(); m.h = h; m.q, m.kv, m.o = nn.Linear(d, d, bias=False), nn.Linear(d, 2 * d, bias=False), nn.Linear(d, d, bias=False)
    def forward(m, x, y, mask=None):  # x looks at y: (.., n, d), (.., k, d)
        s = lambda z: z.unflatten(-1, (m.h, -1)).transpose(-2, -3)
        k, v = m.kv(y).chunk(2, -1); q, k = F.normalize(s(m.q(x)), dim=-1), F.normalize(s(k), dim=-1); g = (q.shape[-1]) ** .5
        return m.o(F.scaled_dot_product_attention(q * g, k * g, s(v), attn_mask=mask).transpose(-2, -3).flatten(-2))


class Layer(nn.Module):
    def __init__(m, d, h):
        super().__init__(); m.a, m.b = Attend(d, h), Attend(d, h); m.n = nn.ModuleList(nn.RMSNorm(d) for _ in range(3)); m.f, m.g = nn.Linear(d, 6 * d, bias=False), nn.Linear(3 * d, d, bias=False)
    def forward(m, t, n, mask):  # t: world, moment, sense, d. The first n moments are held, the others are new.
        z = m.n[0](t); t = t + m.a(z, z)                                                     # what is there at this moment, together
        z = m.n[1](t).transpose(1, 2); t = t + m.b(z, z[:, :, :n], mask).transpose(1, 2)      # this moment, next to those one holds
        u, v = m.f(m.n[2](t)).chunk(2, -1); return t + m.g(F.silu(u) * v)


def quick(X, Y, Q, upto):
    """the quick guess: weigh up what one senses, learned moment by moment. For each held moment from those before it, for each new one from those it may look at."""
    b, n, s = X.shape; one = lambda z: torch.cat([z, torch.ones_like(z[..., :1])], -1); F_ = one(X); P = torch.eye(s + 1).expand(b, -1, -1).clone(); W = torch.zeros(b, s + 1, COMES); G, all_ = [], [W]
    for i in range(n):
        f = F_[:, i]; g = (f[:, None] @ W)[:, 0]; G.append(g); p = (P @ f[..., None])[..., 0]; k = p / (1 + (f * p).sum(-1, keepdim=True))
        W = W + k[..., None] * (Y[:, i] - g)[:, None]; P = P - k[..., None] * p[:, None]; all_.append(W)
    all_ = torch.stack(all_, 1)[:, upto]; return torch.stack(G, 1), (one(Q)[:, :, None] @ all_)[:, :, 0]


class Newborn(nn.Module):
    def __init__(m, d=64, layers=4, h=4, guess=False):
        super().__init__(); m.d, m.guess = d, guess; m.gone, m.hunch = (nn.Linear(COMES, d), nn.Linear(COMES, d)) if guess else (None, None); m.see, m.came, m.not_yet = nn.Linear(1, d), nn.Linear(COMES, d), nn.Parameter(torch.randn(d) * .02)
        m.layers = nn.ModuleList(Layer(d, h) for _ in range(layers)); m.n = nn.RMSNorm(d); m.out = nn.Linear(d, 2 * COMES)
        nn.init.zeros_(m.out.weight); nn.init.zeros_(m.out.bias)
        for l in m.layers: nn.init.zeros_(l.g.weight); nn.init.zeros_(l.a.o.weight); nn.init.zeros_(l.b.o.weight)
    def forward(m, X, Y, Q, upto=None, names=None, quickly=None):
        """X, Y: moments held, in order. Q: new ones. upto[j]: new moment j may look at the first so many. Gives what comes, and how unsure (log of the square)."""
        b, n, s = X.shape; q = Q.shape[1]; names = torch.randn(b, 1, s, m.d) if names is None else names
        i = torch.arange(n); upto = torch.full((q,), n) if upto is None else upto; c = torch.cat([m.came(Y), m.not_yet.expand(b, q, -1)], 1)
        if m.guess:
            with torch.no_grad(): G, H = quick(X, Y, Q, upto) if quickly is None else quickly
            c = c + torch.cat([m.gone(Y - G), m.hunch(H)], 1)
        t = m.see(torch.cat([X, Q], 1)[..., None]) + names * .5
        t = torch.cat([t, c[:, :, None]], 2)
        mask = torch.cat([i[None] <= i[:, None], i[None] < upto[:, None]], 0)
        for l in m.layers: t = l(t, n, mask)
        o = m.out(m.n(t[:, n:, -1])); return o[..., :COMES] + (H if m.guess else 0), o[..., COMES:].clamp(-8, 4)


def wrong(mean, unsure, y):
    e = (mean - y) ** 2; return e.mean(), (.5 * unsure + .5 * e.detach() * torch.exp(-unsure)).mean()
