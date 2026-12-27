"""The newborn, third design: it thinks in rounds, and it TRIES OUT what it thinks. It joins any two things it can see in many ways, holds each against what it
remembers, varies the best of them a little, tries again, and keeps what would have told it what surprised it. From then on that idea is something it can see, and can be joined again.
In which ways two things can be joined, how far a lucky fit is to be trusted, and how much to lean on ideas is learned before birth; none of it is written here.
What it sees is weighed up by least squares, so nothing has to be learned slowly while it lives."""
import torch, torch.nn as nn, torch.nn.functional as F
import os
from worlds import COMES
BORN = bool(os.environ.get('BORN'))     # only for a new one: afterwards what it was raised with is kept in its file (grow.py)


def weigh(Z, Y, soft):
    """weigh up all one sees (Z: world, moment, seen). Gives the weights, how surprised one would have been by each moment without having lived it, and the spread"""
    A = Z.mT @ Z; A = A + torch.diag_embed(soft); L = torch.linalg.cholesky(A); W = torch.cholesky_solve(Z.mT @ Y, L)
    h = torch.linalg.solve_triangular(L, Z.mT, upper=False).square().sum(1); return W, (Y - Z @ W) / (1 - h.clamp(max=.95))[..., None], L


class Thinker(nn.Module):
    def __init__(m, wide=32, ways=16, rounds=8, ideas=4, short=32, code=8):
        super().__init__(); m.born = BORN; m.shape = (wide, ways, rounds, ideas, short, code); m.h, m.rounds, m.k, m.short = ways, rounds, ideas, short
        m.pair = nn.Sequential(nn.Linear(2, wide), nn.Tanh(), nn.Linear(wide, wide - 3), nn.Tanh()); m.how = nn.Sequential(nn.Linear(code, 2 * wide), nn.SiLU(), nn.Linear(2 * wide, wide + 2)); m.name = nn.Parameter(torch.randn(ways, code))
        with torch.no_grad(): m.pair[0].weight.mul_(2.5); m.how[2].weight.mul_(4)
        m.judge = nn.Sequential(nn.Linear(7 + code, wide), nn.SiLU(), nn.Linear(wide, wide), nn.SiLU(), nn.Linear(wide, 1))
        with torch.no_grad(): m.judge[4].weight.mul_(.1)
        m.doubt = nn.Parameter(torch.tensor([-1., 0., 1., 2., 3., 4.])); m.trust = nn.Parameter(torch.zeros(1)); m.gate = nn.Parameter(torch.tensor([1., 2.]))
        m.settle = nn.Sequential(nn.Linear(5, wide), nn.SiLU(), nn.Linear(wide, 1)); m.sure = nn.Parameter(torch.tensor(2.)); m.honest = nn.Sequential(nn.Linear(5, wide), nn.SiLU(), nn.Linear(wide, 1))

    def both(m, a, b): return torch.cat([m.pair(torch.stack([a, b], -1)), a[..., None], b[..., None], a[..., None] * 0 + 1], -1)     # what can be said of two things at one moment

    def bend(m, t, W, held):
        """t: one weighing of the two for every moment (axis -2). Bent more or less sharply, around some point of what is usual for it. So an idea can never be a thing that is always so"""
        h = t[..., :held, :]; mu = h.mean(-2, keepdim=True); sd = (h - mu).square().mean(-2, keepdim=True).add(1e-6).sqrt()
        return torch.tanh((F.softplus(W[..., 0]) + .3) * ((t - mu) / sd - 1.5 * torch.tanh(W[..., 1])))

    def forward(m, X, Y, Q, rounds=None, came=None):
        """X, Y: moments held; Q: new ones. Gives what it foretells after every round of thinking, and how unsure it is at the end.
        came: what then came of the new ones, only while it is raised: every idea it took up or toyed with is judged by whether it would have told that."""
        b, n, s = X.shape; q = Q.shape[1]; dev = X.device; S = torch.cat([X, Q], 1); out, lesson = [], []; one = torch.ones_like(S[..., :1]); mark = torch.zeros(s, device=dev); all_ = torch.arange(b, device=dev)[:, None]
        rounds = rounds or m.rounds; A = torch.arange(s, device=dev); I, J = (z.flatten() for z in torch.meshgrid(A, A, indexing='ij')); new = (I, J); vary = (.8, .3, .1); full = (s + (rounds - 1) * m.k) ** 2 if rounds else 0; bank, P, have = X.new_empty(b, full * m.h, n), torch.zeros(2, full, dtype=torch.long, device=dev), 0
        name = m.name if not m.born else torch.randn_like(m.name)     # born with ways of joining of one's own
        D = len(m.doubt); logit, says, off = [], [], []; flat = (Y - Y.mean(1, keepdim=True)).square().mean((1, 2)) + 1e-6
        for r in range(rounds + 1):
            # weigh up with little and with much doubt; which of all these to believe, and whether further thinking still helped, is told by what they would have said about each moment held
            c = S.shape[-1]; soft = torch.exp(m.doubt)[:, None] * torch.exp(m.trust * mark); soft = torch.cat([soft, torch.full((D, 1), .1, device=dev)], 1).repeat(b, 1)
            Z = torch.cat([S, one], -1); go = lambda z: z.repeat_interleave(D, 0); W, R, L = weigh(go(Z[:, :n]), go(Y), soft); R = R.unflatten(0, (b, D)); P_ = Z[:, None, n:] @ W.unflatten(0, (b, D)); miss = (R.square().mean((2, 3)) / flat[:, None]).clamp(1e-4, 9).log()
            logit.append(m.settle(torch.stack([miss, m.doubt.expand(b, D), torch.full_like(miss, (c - s) / n), torch.full_like(miss, s / n), torch.full_like(miss, n / 100.)], -1))[..., 0] - F.softplus(m.sure) * 5 * miss); says.append(P_); off.append(R.detach().square().mean(2))
            out.append((torch.softmax(torch.cat(logit, 1), 1)[..., None, None] * torch.cat(says, 1)).sum(1)); w_ = logit[-1].detach().argmax(1); R = R[all_[:, 0], w_]; L = L.unflatten(0, (b, D))[all_[:, 0], w_]
            if r == rounds: break
            with torch.no_grad():       # try out: every pair, every way of joining. What counts is what an idea adds to all that is seen already
                H = S[:, :n].mT; V = m.how(name); z = m.bend(m.both(H[:, new[0]], H[:, new[1]]) @ V[:, 2:].T, V, n).transpose(2, 3).flatten(1, 2); z -= z.mean(-1, keepdim=True); z /= (z.square().sum(-1, keepdim=True) + 1e-3 * n).sqrt(); to = have + len(new[0]); bank[:, have * m.h:to * m.h] = z; P[:, have:to] = torch.stack(new); have = to
                B = bank[:, :have * m.h]; U = torch.linalg.solve_triangular(L, Z[:, :n].mT, upper=False); E = Y - U.mT @ (U @ Y); whole = E.square().sum((1, 2))[:, None] + 1e-6; took, toyed = [], []
                free = 1 - (B @ U.mT).square().sum(-1); lam = .02                                                                                              # how much of an idea is not yet seen in other ways
                for _ in range(m.k):
                    f, w = ((B @ E).square().sum(-1) / (free.clamp(min=0) + lam) / whole).topk(8, 1); pi, pj = P[0][w // m.h], P[1][w // m.h]                     # the eight best as they are
                    N = name[w % m.h]; ha, hb = (H.gather(1, x[..., None].expand(-1, -1, n)) for x in (pi, pj)); T_ = m.both(ha, hb); M = torch.arange(8, device=dev).expand(b, 8); lev = U.square().sum(1)[:, None]
                    for v in vary:                                                                  # varied much, then the best of those a little, then a little less
                        N = N[:, :, None] + torch.randn(b, N.shape[1], 8 * 32 // N.shape[1], N.shape[2], device=dev) * v
                        V = m.how(N); z = m.bend(T_[all_, M] @ V[..., 2:].mT, V[:, :, None], n).mT.flatten(1, 2); z = z - z.mean(-1, keepdim=True); size = (z.square().sum(-1, keepdim=True) + 1e-3 * n).sqrt(); z = z / size
                        y = z - (z @ U.mT) @ U; a = ((z * y).sum(-1, keepdim=True).clamp(min=0) + lam).sqrt(); k = (z / a) @ E; z = y / a       # what is new in it
                        # held against what it remembers, as if each moment had not been lived: one odd moment is no proof
                        e = z.square(); d = 1 / (1 - lev - e).clamp(min=.05).square(); d0 = (E.square() / (1 - lev[:, 0, :, None]).clamp(min=.05).square()).sum((1, 2))[:, None] + 1e-6
                        f = 1 - ((d @ E.square()).sum(-1) - 2 * ((d * z)[:, :, None] @ (E[:, None] * k[:, :, None])).sum((2, 3)) + (d * e).sum(-1) * k.square().sum(-1)) / d0
                        M = M[..., None].expand(-1, -1, N.shape[2]).flatten(1); N = N.flatten(1, 2)
                        if v > vary[-1]: f, w = f.topk(16, 1); M = M.gather(1, w); N = N.gather(1, w[..., None].expand(-1, -1, N.shape[-1]))
                    f, w = f.topk(m.short, 1); M = M.gather(1, w); pi, pj = pi.gather(1, M), pj.gather(1, M); N = N.gather(1, w[..., None].expand(-1, -1, N.shape[-1]))
                    said = torch.stack([f * n / 10, f * 10, torch.full_like(f, n / 100.), mark[pi], mark[pj], torch.full_like(f, c / 30.), size[..., 0].gather(1, w) / n ** .5], -1); best = m.judge(torch.cat([said, N], -1))[..., 0].argmax(1, keepdim=True)
                    pickw = lambda x, i: x.gather(1, i if x.dim() == 2 else i[..., None].expand(-1, -1, x.shape[-1]))
                    took.append([pickw(x, best) for x in (pi, pj, N, said)]); any_ = torch.randint(m.short, (b, 1), device=dev); toyed.append([pickw(x, any_) for x in (pi, pj, N, said)])
                    i = w.gather(1, best)[:, 0]; e = z[all_[:, 0], i][:, None]; U = torch.cat([U, e], 1); E = E - e.mT @ k[all_[:, 0], i][:, None]; free = free - (B @ e.mT)[..., 0].square()
                took, toyed = ([torch.cat(x, 1) for x in zip(*t)] for t in (took, toyed))
            def live(pi, pj, N, said):  # the chosen ones once more, now so that raising can shape them
                x = S.gather(2, pi[:, None].expand(-1, n + q, -1)); y = S.gather(2, pj[:, None].expand(-1, n + q, -1)); V = m.how(N)[:, None]; z = m.bend((m.both(x, y) * V[..., 2:]).sum(-1), V, n)
                return ((z - z[:, :n].mean(1, keepdim=True)) / (z[:, :n].var(1, keepdim=True) + 1e-3).sqrt()).clamp(-6, 6)
            z = live(*took); score = m.judge(torch.cat([took[3], took[2]], -1))[..., 0]
            if came is not None:        # would it have added something to what one sees, in moments it never lived?
                Zh, Zn = Z[:, :n].detach(), Z[:, n:].detach(); G = lambda z: torch.cholesky_solve(Zh.mT @ z, L.detach()); wy = G(Y); r0 = Y - Zh @ wy; left = came - Zn @ wy; base = left.square().sum((1, 2))[:, None] + 1e-3
                Lq = torch.linalg.cholesky(Zn.mT @ Zn + torch.eye(c + 1, device=dev)); own = lambda z: z - Zn @ torch.cholesky_solve(Zn.mT @ z, Lq); rest = own(came); all_rest = rest.square().sum((1, 2))[:, None] + .01 * q
                eh, en, eq = [], [], []; other = live(*toyed); sc = m.judge(torch.cat([toyed[3], toyed[2]], -1))[..., 0]; dot = lambda x, y: (x * y).sum(1, keepdim=True)
                def add(z, keep):       # one idea, judged as it was picked: after those taken before it in this round
                    nonlocal r0, left, rest
                    g = G(z[:, :n]); zh, zn, o = z[:, :n] - Zh @ g, z[:, n:] - Zn @ g, own(z[:, n:])
                    for x, y in zip(eh, en): a = dot(x, z[:, :n]); zh, zn = zh - x * a, zn - y * a
                    for x in eq: o = o - x * dot(x, z[:, n:])
                    size = (dot(zh, z[:, :n]).clamp(min=0) + lam * n).sqrt(); w = dot(z[:, :n], r0) / size; zh, zn = zh / size, zn / size; useful = (2 * (dot(zn, left) * w).sum(-1) - zn.square().sum(1) * w.square().sum(-1)) / base
                    size = (dot(o, z[:, n:]).clamp(min=0) + .02 * q).sqrt(); v = dot(z[:, n:], rest) / size; told = v.square().sum(-1) / all_rest
                    if keep:
                        with torch.no_grad(): eh.append(zh.detach()); en.append(zn.detach()); eq.append((o / size).detach()); r0, left, rest = r0 - eh[-1] * w, left - en[-1] * w, rest - eq[-1] * v
                    return useful, told
                for i in range(m.k):
                    t, h2 = add(other[:, :, i:i + 1], False); g, h1 = add(z[:, :, i:i + 1], True); far = lambda x, y: (x - y[:, 0].detach().clamp(-.5, .5)).square().mean()
                    lesson.append(50 * (far(score[:, i], g) + far(sc[:, i], t)) - 3 * h1.mean() - 3 * h2.mean())
            S = torch.cat([S, z * torch.sigmoid(m.gate[0] * 10 * score[:, None] + m.gate[1])], -1); mark = torch.cat([mark, torch.ones(m.k, device=dev)])
            N = torch.arange(c, c + m.k, device=dev); O = torch.arange(c + m.k, device=dev); i, j = (z.flatten() for z in torch.meshgrid(N, O, indexing='ij')); old = j < c; new = (torch.cat([i, j[old]]), torch.cat([j, i[old]]))
        with torch.no_grad():           # unsure: how wrong it would have been so far, and how much the many ways of weighing it up disagree here
            p = torch.softmax(torch.cat(logit, 1), 1)[..., None, None]; h = (p * (torch.cat(says, 1) - out[-1][:, None]).square()).sum(1); wrong = (p * torch.cat(off, 1)[:, :, None]).sum(1); full_ = lambda x: torch.full_like(h, x)
            t = torch.stack([torch.log(wrong.expand_as(h) + 1e-6), torch.log(h + 1e-6), full_(S.shape[-1] / n), full_(s / n), full_(n / 100.)], -1)
        unsure = torch.log(wrong + h + 1e-4) + m.honest(t)[..., 0]      # it picked its ideas by the same moments, so it thinks too well of itself. By how much is learned before birth
        if came is not None: lesson.append(.1 * len(lesson) * (unsure + (came - out[-1].detach()).square() * torch.exp(-unsure)).clamp(max=50).mean())
        return (out, unsure) if came is None else (out, sum(lesson) / (rounds * m.k))
