"""Checks with a known answer: python check.py <raised.pt>"""
import sys, numpy as np, torch
from mind import Newborn, quick
from grow import foretell, load
from worlds import many


def main(path):
    m = load(path); r = np.random.default_rng(7); ok = True
    def say(name, good, *what): nonlocal ok; ok &= bool(good); print('ok  ' if good else 'BAD ', name, *what)
    a, b = many(np.random.default_rng(3), 4, 50, 7), many(np.random.default_rng(3), 4, 50, 7); say('same luck, same worlds', all((x == y).all() for x, y in zip(a, b)))
    # the quick guess is what one gets by weighing up all at once
    X, Y = (torch.from_numpy(z).double() for z in a); torch.set_default_dtype(torch.float64); _, h = quick(X[:, :40], Y[:, :40], X[:, 40:], torch.full((10,), 40)); torch.set_default_dtype(torch.float32)
    one = lambda z: torch.cat([z, torch.ones_like(z[..., :1])], -1); f = one(X[:, :40]); w = torch.linalg.solve(f.mT @ f + torch.eye(8), f.mT @ Y[:, :40]); say('quick guess', torch.allclose(h, one(X[:, 40:]) @ w, atol=1e-8))
    # a new moment changes nothing for another new one, and moments that come later are not seen
    X, Y = (torch.from_numpy(z) for z in many(r, 1, 60, 5)); n = torch.randn(1, 1, 5, m.d); go = lambda x, y, q, u: m(x, y, q, torch.tensor(u), names=n)[0].detach()
    say('new ones apart', torch.allclose(go(X[:, :40], Y[:, :40], X[:, 40:42], [40, 40])[:, 0], go(X[:, :40], Y[:, :40], X[:, 40:41], [40])[:, 0], atol=1e-4))
    say('nothing from later', torch.allclose(go(X[:, :40], Y[:, :40], X[:, 40:41], [20]), go(X[:, :20], Y[:, :20], X[:, 40:41], [20]), atol=1e-4))
    # a planted law is found; where there is only chance, it says it isn't sure and claims nothing
    G, U, V = [], [], []
    for _ in range(12):
        x = r.normal(size=(350, 8)); d, e = r.normal(size=(2, 6)); y = np.outer(x[:, 0] > x[:, 1], d) + np.outer(x[:, 2] > .3, e); p = foretell(m, x[:150], y[:150], x[150:]); G.append(1 - ((y[150:] - p) ** 2).sum() / ((y[150:] - y[150:].mean(0)) ** 2).sum())
        z = r.normal(size=(350, 6)); p, u = foretell(m, x[:150], z[:150], x[150:], unsure=True); U.append(np.exp(u).mean()); V.append((p ** 2).mean())
    say('a planted law is found', np.mean(G) > .8, f'{np.mean(G):.2f}'); say('chance: not sure', np.mean(U) > .7, f'{np.mean(U):.2f}'); say('chance: claims nothing', np.mean(V) < .15, f'{np.mean(V):.2f}')
    return ok


if __name__ == '__main__': sys.exit(0 if main(sys.argv[1]) else 1)
