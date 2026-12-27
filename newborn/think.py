"""The newborn, second design: it thinks in rounds. What surprised it is laid next to every pair of things it can see; from the best pairs it makes
ideas, and an idea is something it can see from then on. How to judge a pair and what to make of it is learned before birth; nothing says which.
What it sees is weighed up by least squares, so nothing has to be learned slowly while it lives."""
import torch, torch.nn as nn, torch.nn.functional as F
from worlds import COMES


def weigh(Z, Y, soft):
    """weigh up all one sees (Z: world, moment, seen). Gives the weights, how surprised one would have been by each moment without having lived it, and the spread"""
    A = Z.mT @ Z; A = A + torch.diag_embed(soft); L = torch.linalg.cholesky(A); W = torch.cholesky_solve(Z.mT @ Y, L)
    h = torch.linalg.solve_triangular(L, Z.mT, upper=False).square().sum(1); return W, (Y - Z @ W) / (1 - h.clamp(max=.95))[..., None], L


class Thinker(nn.Module):
    def __init__(m, d=32, wide=64, rounds=6, ideas=6, code=16):
        super().__init__(); m.shape = (d, wide, rounds, ideas, code); m.rounds, m.k = rounds, ideas
        m.u = nn.Sequential(nn.Linear(1, wide), nn.SiLU(), nn.Linear(wide, 2 * d)); m.mix = nn.Linear(d, wide, bias=False); m.flat = nn.Linear(d, wide, bias=False)
        m.judge = nn.Sequential(nn.Linear(2 * wide + 3, 2 * wide), nn.SiLU(), nn.Linear(2 * wide, 2 * wide), nn.SiLU(), nn.Linear(2 * wide, 1 + code))
        m.make = nn.Sequential(nn.Linear(2 + code, wide), nn.SiLU(), nn.Linear(wide, wide), nn.SiLU(), nn.Linear(wide, 1)); m.trust = nn.Parameter(torch.zeros(2))

    def forward(m, X, Y, Q, rounds=None):
        """X, Y: moments held; Q: new ones. Gives what it foretells after every round of thinking, and how unsure it is at the end."""
        b, n, s = X.shape; q = Q.shape[1]; S = torch.cat([X, Q], 1); out = []; one = torch.ones_like(S[..., :1]); size = torch.full((b, 1, 1), n / 100., dtype=X.dtype, device=X.device); mark = torch.zeros(s, device=X.device)
        for r in range((rounds or m.rounds) + 1):
            c = S.shape[-1]; soft = torch.cat([F.softplus(m.trust[0]) * 1.5 * (1 - mark) + F.softplus(m.trust[1]) * 1.5 * mark, torch.full((1,), .1, device=X.device)]).expand(b, -1)
            Z = torch.cat([S, one], -1); W, R, L = weigh(Z[:, :n], Y, soft); out.append(Z[:, n:] @ W)
            if r == (rounds or m.rounds): break
            R = R - R.mean(1, keepdim=True); R = R / (R.square().mean((1, 2), keepdim=True).sqrt() + 1e-3)
            u, v = m.u(S[:, :n, :, None]).chunk(2, -1); u, v = u.permute(0, 3, 2, 1), v.permute(0, 3, 2, 1)         # world, d, seen, moment
            g = torch.stack([(u * R[:, None, None, :, o]) @ v.mT for o in range(COMES)], -1) / n ** .5                 # surprise, laid next to every pair
            p = m.mix(g.permute(0, 2, 3, 4, 1)).square().sum(3); e = m.flat((u @ v.mT / n).permute(0, 2, 3, 1))
            t = torch.cat([torch.log1p(p), e, size[:, None].expand(b, c, c, 1), mark.view(1, c, 1, 1).expand(b, c, c, 1), mark.view(1, 1, c, 1).expand(b, c, c, 1)], -1)
            j = m.judge(t).flatten(1, 2); best = j[..., 0].detach().topk(min(m.k, c * c), 1).indices; J = j.gather(1, best[..., None].expand(-1, -1, j.shape[-1]))
            xa = S.gather(2, (best // c)[:, None].expand(-1, n + q, -1)); xb = S.gather(2, (best % c)[:, None].expand(-1, n + q, -1))
            z = m.make(torch.cat([xa[..., None], xb[..., None], J[:, None, :, 1:].expand(-1, n + q, -1, -1)], -1))[..., 0]
            mu, sd = z[:, :n].mean(1, keepdim=True), z[:, :n].std(1, keepdim=True); z = ((z - mu) / (sd + .05)).clamp(-6, 6) * torch.sigmoid(J[:, None, :, 0])
            S = torch.cat([S, z], -1); mark = torch.cat([mark, torch.ones(z.shape[-1], device=X.device)])
        with torch.no_grad(): h = torch.linalg.solve_triangular(L, Z[:, n:].mT, upper=False).square().sum(1); unsure = torch.log(R.square().mean(1, keepdim=True) * (1 + h[..., None]) + 1e-6)
        return out, unsure
