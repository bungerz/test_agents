"""Worlds drawn by luck, to raise a newborn in. A nature is a small random program over nameless senses. Never two the same.
No person and no society is ever in here."""
import numpy as np

COMES = 6  # so many numbers come of what one does


def senses(r, n, s):
    """what one meets: n moments, s senses, each spread in its own way, some going together"""
    x = r.normal(size=(n, s))
    if r.random() < .3:
        k = int(r.integers(1, s + 1)); x = x + r.uniform(.3, 1.5) * r.normal(size=(n, k)) @ (r.normal(size=(k, s)) * (r.random((k, s)) < .3))
    if r.random() < .4:
        for j in range(s):
            u = r.random()
            if u < .2: x[:, j] = r.uniform(-1.7, 1.7, n)
            elif u < .35: x[:, j] = np.where(x[:, j] > r.normal() * .7, 1., -1.)
            elif u < .45: x[:, j] = np.exp(.7 * x[:, j])
    return (x - x.mean(0)) / (x.std(0) + 1e-6)


def step(r, pool):
    """one step of a program: take one to three of what there is, and make something of it"""
    late = r.random() < .5
    pick = lambda: pool[int(r.integers(max(0, len(pool) - 6), len(pool)) if late and r.random() < .7 else r.integers(len(pool)))]
    a, b, u = pick(), pick(), r.random()
    if u < .30: d = a - b if a is not b else a; return (d > np.quantile(d, r.uniform(.15, .85))) * 1.        # comparing
    if u < .42: return (a > np.quantile(a, r.uniform(.15, .85))) * 1.                                       # more than so much
    if u < .62: return a * b                                                                                # both
    if u < .68: return np.maximum(a, b)                                                                     # either
    if u < .80: return a * r.normal() + b * r.normal() + pick() * r.normal()                                # weighing up
    if u < .88: return np.tanh(a * r.uniform(.5, 3) + r.normal())                                           # bending
    if u < .92: return np.sin(a * r.uniform(1, 3) + r.uniform(0, 6))                                        # up and down
    if u < .95: return np.abs(a)                                                                            # cutting off
    return np.where(a > np.median(a), b, pick())                                                            # switching


def nature(r, n, s):
    """n moments in one nature: what was there, and what came of it"""
    x = senses(r, n, s); used = r.permutation(s)[:int(r.integers(1, s + 1))]
    pool = [x[:, j] for j in used]; k = int(np.exp(r.uniform(np.log(2), np.log(32)))); made = []
    for _ in range(k):
        z = step(r, pool); d = z.std()
        if d < 1e-3 or not np.isfinite(d): continue
        if r.random() < .5 and not np.all((z == 0) | (z == 1)): z = (z - z.mean()) / d
        pool.append(np.clip(z, -8, 8)); made.append(pool[-1])
    if not made: made = pool[:1]
    m = r.permutation(len(made))[:int(r.integers(1, 13))] if r.random() < .5 else np.arange(max(0, len(made) - int(r.integers(1, 13))), len(made))
    E = np.stack([made[i] for i in m], 1); D = r.normal(size=(E.shape[1], COMES)) * (r.random((E.shape[1], COMES)) < r.choice([.3, 1., 1.]))
    if r.random() < .3: E = np.hstack([E, x]); D = np.vstack([D, r.normal(size=(s, COMES)) * r.uniform(0, .4)])
    y = E @ D; y = (y - y.mean(0)) / (np.sqrt(y.var(0).mean()) + 1e-6)
    if r.random() < .3: y = y + r.uniform(0, .5) * r.normal(size=y.shape)
    return x.astype(np.float32), np.clip(y, -8, 8).astype(np.float32)


def many(r, b, n, s):
    X, Y = zip(*(nature(r, n, s) for _ in range(b))); return np.stack(X), np.stack(Y)


if __name__ == '__main__':
    import time
    r = np.random.default_rng(1); t = time.time(); X, Y = many(r, 200, 256, 24); print(f'{(time.time() - t) * 5:.2f} ms a nature', np.isfinite(Y).all(), Y.std())
    # how much of it can be foretold by weighing up alone? some, not all
    R = []
    for x, y in zip(X, Y): f = np.hstack([x, np.ones((256, 1))]); w = np.linalg.solve(f[:200].T @ f[:200] + np.eye(25), f[:200].T @ y[:200]); R.append(1 - ((y[200:] - f[200:] @ w) ** 2).sum() / ((y[200:] - y[200:].mean(0)) ** 2).sum())
    print('foretold by weighing up:', np.round(np.quantile(R, [.1, .25, .5, .75, .9]), 2))
