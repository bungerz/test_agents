"""The newborn, third design: it thinks in rounds, and it TRIES OUT what it thinks. It joins any two things it can see in many ways, holds each against what it
remembers, and keeps what would have told it what surprised it. From then on that idea is something it can see, and can be joined again.
In which ways two things can be joined, how far a lucky fit is to be trusted, and how much to lean on ideas is learned before birth; none of it is written here.
What it sees is weighed up by least squares, so nothing has to be learned slowly while it lives."""
import torch, torch.nn as nn, torch.nn.functional as F
from worlds import COMES


def weigh(Z, Y, soft):
    """weigh up all one sees (Z: world, moment, seen). Gives the weights, how surprised one would have been by each moment without having lived it, and the spread"""
    A = Z.mT @ Z; A = A + torch.diag_embed(soft); L = torch.linalg.cholesky(A); W = torch.cholesky_solve(Z.mT @ Y, L)
    h = torch.linalg.solve_triangular(L, Z.mT, upper=False).square().sum(1); return W, (Y - Z @ W) / (1 - h.clamp(max=.95))[..., None], L


class Thinker(nn.Module):
    def __init__(m, wide=32, ways=16, rounds=8, ideas=4, short=32):
        super().__init__(); m.shape = (wide, ways, rounds, ideas, short); m.h, m.rounds, m.k, m.short = ways, rounds, ideas, short
        m.join = nn.Sequential(nn.Linear(2, wide), nn.Tanh(), nn.Linear(wide, wide), nn.SiLU(), nn.Linear(wide, ways)); m.sharp = nn.Parameter(torch.zeros(ways) + .5)
        with torch.no_grad(): m.join[0].weight.mul_(2.5); m.join[4].weight.mul_(3)
        m.name = nn.Parameter(torch.randn(ways, 6)); m.judge = nn.Sequential(nn.Linear(6 + 6, wide), nn.SiLU(), nn.Linear(wide, wide), nn.SiLU(), nn.Linear(wide, 1))
        with torch.no_grad(): m.judge[4].weight.mul_(.1)
        m.doubt = nn.Parameter(torch.tensor([-1., 0., 1., 2., 3., 4.])); m.trust = nn.Parameter(torch.zeros(1)); m.gate = nn.Parameter(torch.tensor([1., 2.]))
        m.settle = nn.Sequential(nn.Linear(5, wide), nn.SiLU(), nn.Linear(wide, 1)); m.sure = nn.Parameter(torch.tensor(2.))

    def ways(m, a, b): return torch.tanh(m.join(torch.stack([a, b], -1)) * F.softplus(m.sharp) * 2)     # one more axis: every way of joining the two

    def forward(m, X, Y, Q, rounds=None, came=None):
        """X, Y: moments held; Q: new ones. Gives what it foretells after every round of thinking, and how unsure it is at the end.
        came: what then came of the new ones, only while it is raised: every idea it took up or toyed with is judged by whether it would have told that."""
        b, n, s = X.shape; q = Q.shape[1]; dev = X.device; S = torch.cat([X, Q], 1); out, lesson = [], []; one = torch.ones_like(S[..., :1]); mark = torch.zeros(s, device=dev); all_ = torch.arange(b, device=dev)[:, None]
        rounds = rounds or m.rounds; A = torch.arange(s, device=dev); I, J = (z.flatten() for z in torch.meshgrid(A, A, indexing='ij')); new = (I, J); full = (s + (rounds - 1) * m.k) ** 2 if rounds else 0; bank, P, have = X.new_empty(b, full * m.h, n), torch.zeros(2, full, dtype=torch.long, device=dev), 0
        D = len(m.doubt); logit, says = [], []; flat = (Y - Y.mean(1, keepdim=True)).square().mean((1, 2)) + 1e-6
        for r in range(rounds + 1):
            # weigh up with little and with much doubt; which of all these to believe, and whether further thinking still helped, is told by what they would have said about each moment held
            c = S.shape[-1]; soft = torch.exp(m.doubt)[:, None] * torch.exp(m.trust * mark); soft = torch.cat([soft, torch.full((D, 1), .1, device=dev)], 1).repeat(b, 1)
            Z = torch.cat([S, one], -1); go = lambda z: z.repeat_interleave(D, 0); W, R, L = weigh(go(Z[:, :n]), go(Y), soft); R = R.unflatten(0, (b, D)); P_ = Z[:, None, n:] @ W.unflatten(0, (b, D)); miss = (R.square().mean((2, 3)) / flat[:, None]).clamp(1e-4, 9).log()
            logit.append(m.settle(torch.stack([miss, m.doubt.expand(b, D), torch.full_like(miss, (c - s) / n), torch.full_like(miss, s / n), torch.full_like(miss, n / 100.)], -1))[..., 0] - F.softplus(m.sure) * 5 * miss); says.append(P_)
            out.append((torch.softmax(torch.cat(logit, 1), 1)[..., None, None] * torch.cat(says, 1)).sum(1)); R = (torch.softmax(logit[-1], 1)[..., None, None] * R).sum(1)
            if r == rounds: break
            with torch.no_grad():       # try out: every pair, every way of joining, against what surprised it
                H = S[:, :n].mT; z = m.ways(H[:, new[0]], H[:, new[1]]).transpose(2, 3).flatten(1, 2); z -= z.mean(-1, keepdim=True); z /= (z.square().sum(-1, keepdim=True) + .05 * n).sqrt(); to = have + len(new[0]); bank[:, have * m.h:to * m.h] = z; P[:, have:to] = torch.stack(new); have = to
                B = bank[:, :have * m.h]; E = (R - R.mean(1, keepdim=True)).clone(); whole = E.square().sum((1, 2))[:, None] + 1e-6; took = []; toyed = []; told = []
                for _ in range(m.k):
                    fit = B @ E; fit = fit.square().sum(-1) / whole; f, w = fit.topk(m.short, 1); pi, pj, way = P[0][w // m.h], P[1][w // m.h], w % m.h
                    said = torch.stack([torch.log(f * n + 1e-3), f * 10, torch.full_like(f, n / 100.), mark[pi], mark[pj], torch.full_like(f, c / 30.)], -1); score = m.judge(torch.cat([said, m.name[way]], -1))[..., 0]
                    best = score.argmax(1, keepdim=True); took.append(w.gather(1, best)[:, 0]); told.append((said, way, best)); toyed.append(w.gather(1, torch.randint(m.short, (b, 1), device=dev))[:, 0])
                    e = B[all_[:, 0], took[-1]][..., None]; E = E - e @ (e.mT @ E)
            def live(w):                # the chosen ones once more, now so that raising can shape them
                x = S.gather(2, P[0][w // m.h][:, None].expand(-1, n + q, -1)); y = S.gather(2, P[1][w // m.h][:, None].expand(-1, n + q, -1)); z = m.ways(x, y).gather(-1, (w % m.h)[:, None, :, None].expand(-1, n + q, -1, 1))[..., 0]
                return ((z - z[:, :n].mean(1, keepdim=True)) / (z[:, :n].var(1, keepdim=True) + .05).sqrt()).clamp(-6, 6)
            took = torch.stack(took, 1); z = live(took); score = torch.cat([m.judge(torch.cat([a, m.name[y]], -1))[..., 0].gather(1, x) for a, y, x in told], 1)
            if came is not None:
                left = came - out[-1].detach(); base = left.square().sum((1, 2))[:, None] + 1e-3; H = R.detach()
                good = lambda z: (2 * ((z[:, n:].mT @ left) * (z[:, :n].mT @ H / n)).sum(-1) - (z[:, n:].square().sum(1) * (z[:, :n].mT @ H / n).square().sum(-1))) / base     # how much less wrong it alone would have made it
                g = good(z); t = good(live(torch.stack(toyed, 1))); lesson.append(100 * (score - g.detach().clamp(-.5, .5)).square().mean() - g.mean() - t.mean())
            S = torch.cat([S, z * torch.sigmoid(m.gate[0] * 10 * score[:, None] + m.gate[1])], -1); mark = torch.cat([mark, torch.ones(m.k, device=dev)])
            N = torch.arange(c, c + m.k, device=dev); O = torch.arange(c + m.k, device=dev); i, j = (z.flatten() for z in torch.meshgrid(N, O, indexing='ij')); old = j < c; new = (torch.cat([i, j[old]]), torch.cat([j, i[old]]))
        with torch.no_grad():           # unsure: how wrong it would have been so far, and how much the many ways of weighing it up disagree here
            p = torch.softmax(torch.cat(logit, 1), 1)[..., None, None]; h = (p * (torch.cat(says, 1) - out[-1][:, None]).square()).sum(1); unsure = torch.log(R.square().mean(1, keepdim=True) + h + 1e-6)
        return (out, unsure) if came is None else (out, sum(lesson) / len(lesson))
