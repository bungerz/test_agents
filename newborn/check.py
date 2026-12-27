"""Checks with a known answer: python check.py <raised.pt>"""
import sys, numpy as np, torch
from think import weigh
from grow import foretell, load
from worlds import many


def main(path):
    torch.set_num_threads(1)
    m = load(path); r = np.random.default_rng(7); ok = True
    def say(name, good, *what): nonlocal ok; ok &= bool(good); print('ok  ' if good else 'BAD ', name, *what)
    a, b = many(np.random.default_rng(3), 4, 50, 7), many(np.random.default_rng(3), 4, 50, 7); say('same luck, same worlds', all((x == y).all() for x, y in zip(a, b)))
    # being surprised "without having lived it" is what one gets by really leaving that moment out
    X, Y = (torch.from_numpy(z).double() for z in many(r, 1, 30, 5)); Z = X[:, :, :]; soft = torch.ones(1, 5).double(); _, R, _ = weigh(Z, Y, soft); k = [i for i in range(30) if i != 7]
    w = torch.linalg.solve(Z[0, k].T @ Z[0, k] + torch.eye(5), Z[0, k].T @ Y[0, k]); say('surprise', torch.allclose(R[0, 7], Y[0, 7] - Z[0, 7] @ w, atol=1e-8))
    # a new moment changes nothing for another new one; the order in which one lived, and of the senses, is no matter
    X, Y = (torch.from_numpy(z) for z in many(r, 1, 60, 5)); go = lambda x, y, q: (torch.manual_seed(0), m(x, y, q))[1][0][-1].detach(); p = torch.randperm(40); c = torch.randperm(5); H, G, Q = X[:, :40], Y[:, :40], X[:, 40:]
    say('new ones apart', torch.allclose(go(H, G, Q)[:, :1], go(H, G, Q[:, :1]), atol=1e-3)); say('order is no matter', torch.allclose(go(H, G, Q), go(H[:, p], G[:, p], Q), atol=1e-2) and torch.allclose(go(H, G, Q), go(H[..., c], G, Q[..., c]), atol=1e-2))
    # a planted law is found; where there is only chance, it says it isn't sure and claims nothing
    G, U, V = [], [], []
    for _ in range(12):
        x = r.normal(size=(350, 8)); d, e = r.normal(size=(2, 6)); y = np.outer(x[:, 0] > x[:, 1], d) + np.outer(x[:, 2] > .3, e); p = foretell(m, x[:150], y[:150], x[150:]); G.append(1 - ((y[150:] - p) ** 2).sum() / ((y[150:] - y[150:].mean(0)) ** 2).sum())
        z = r.normal(size=(350, 6)); p, u = foretell(m, x[:150], z[:150], x[150:], unsure=True); U.append(np.exp(u).mean()); V.append((p ** 2).mean())
    say('a planted law is found', np.mean(G) > .8, f'{np.mean(G):.2f}'); say('chance: not sure', np.mean(U) > .7, f'{np.mean(U):.2f}'); say('chance: claims nothing', np.mean(V) < .15, f'{np.mean(V):.2f}')
    return ok


if __name__ == '__main__': sys.exit(0 if main(sys.argv[1]) else 1)
