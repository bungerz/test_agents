"""Can a mind find its own ideas, and do they build on each other? python3 ideas.py <depth> <seeds>
Nature: 24 nameless things one can sense; laws drawn by luck. depth 1: 'if this is more than that, so much changes'. depth 2: two such at once. 3: three at once.
Minds foretell what changes (6 numbers), by least squares over what they see. What they see differs."""
import sys, numpy as np
S, O, LAWS, CAP, MEM = 24, 6, 8, 40, 300
class World:
    def __init__(w, seed, depth):
        r = np.random.default_rng(seed); w.r = r
        w.c = r.integers(0, S, (LAWS, depth, 2)); w.c[..., 1] = (w.c[..., 0] + r.integers(1, S, (LAWS, depth))) % S
        w.th = r.uniform(-1.0, .2, (LAWS, depth)) if depth > 1 else r.uniform(-.5, .5, (LAWS, depth)); w.d = r.normal(0, 1, (LAWS, O))
    def see(w, n, wide=1.): return w.r.normal(0, wide, (n, S))
    def comes(w, X): return np.all(X[:, w.c[..., 0]] - X[:, w.c[..., 1]] > w.th, -1).astype(float) @ w.d
class Mind:
    """ideas: (kind, u, v, th): u and v are what one senses or earlier ideas. 0: u more than v by th. 1: both."""
    def __init__(m, r, how, ideas=()):
        m.r, m.how, m.ideas = r, how, list(ideas); m.mix = r.normal(0, .5, (CAP, S + 1)) if how == 'mixes' else None
        m.X, m.Y = np.zeros((0, S)), np.zeros((0, O)); m.fresh()
    def fresh(m): m.D = m.row(np.zeros((1, S))).shape[1]; m.P = np.eye(m.D); m.W = np.zeros((m.D, O))
    def row(m, X):
        one = np.ones((len(X), 1))
        if m.how == 'mixes': return np.hstack([one, X, np.tanh(np.hstack([one, X]) @ m.mix.T)])
        F = [X[:, i] for i in range(S)]
        for k, u, v, th in m.ideas: F.append((F[u] - F[v] > th).astype(float) if k == 0 else F[u] * F[v])
        return np.hstack([one, np.array(F).T])
    def learn(m, x, y):
        f = m.row(x[None])[0]; p = m.P @ f; d = 1 + f @ p; m.W += np.outer(p / d, y - f @ m.W); m.P -= np.outer(p, p) / d
        m.X = np.vstack([m.X, x])[-MEM:]; m.Y = np.vstack([m.Y, y])[-MEM:]
    def ponder(m, tries=60):
        """What surprised me: is there something I could look at that would have told me? Join two things, keep what explains most."""
        if m.how != 'ideas' or len(m.X) < 30: return
        F = m.row(m.X)[:, 1:]; R = m.Y - m.row(m.X) @ m.W; best = (0, None); n = len(F); q = F.shape[1]
        R = R - R.mean(0)
        for _ in range(tries):
            if q > S and m.r.random() < .5:
                u, v = S + m.r.integers(q - S), m.r.integers(q); kind = 1
                if v < S: # join an idea with a new comparison
                    v2 = m.r.integers(S); th = (F[:, v] - F[:, v2])[m.r.integers(n)]; z = F[:, u] * (F[:, v] - F[:, v2] > th); new = [(0, v, v2, th), (1, u, None, 0)]
                else: z = F[:, u] * F[:, v]; new = [(1, u, v, 0)]
            else:
                u, v = m.r.integers(S, size=2); th = (F[:, u] - F[:, v])[m.r.integers(n)]; z = (F[:, u] - F[:, v] > th) * 1.; new = [(0, u, v, th)]
            s = z.std()
            if s < .1: continue
            g = ((z - z.mean()) @ R / (n * s)); g = (g ** 2).sum() / (R ** 2).mean(0).sum()
            if g > best[0]: best = (g, new)
        if best[1] is None or best[0] < 6 / n: return
        for k, u, v, th in best[1]: m.ideas.append((k, u, S + len(m.ideas) - 1 if v is None else v, th))
        if len(m.ideas) > CAP: m.forget(len(m.ideas) - CAP)
        m.fresh(); f = m.row(m.X); A = f.T @ f + np.eye(m.D); m.P = np.linalg.inv(A); m.W = m.P @ f.T @ m.Y
    def forget(m, k):
        for _ in range(k):
            f = m.row(m.X); A = f.T @ f + np.eye(f.shape[1]); W = np.linalg.solve(A, f.T @ m.Y); use = (W ** 2).sum(1) * f.var(0); used = {x for i in m.ideas for x in i[1:3]}
            c = [i for i in range(len(m.ideas)) if S + i not in used]; i = min(c, key=lambda i: use[1 + S + i]); m.drop(i)
    def drop(m, i):
        g = lambda x: x - (x > S + i); m.ideas = [(k, g(u), g(v), t) for j, (k, u, v, t) in enumerate(m.ideas) if j != i]
    def right(m, X, Y): return 1 - ((Y - m.row(X) @ m.W) ** 2).sum() / ((Y - Y.mean(0)) ** 2).sum()
def look_up(X, Y, T, U):
    D = ((T[:, None] - X[None]) ** 2).sum(-1); b = -9
    for h in (1, 2, 4, 8, 16): w = np.exp(-(D - D.min(1, keepdims=True)) / h); b = max(b, 1 - ((U - w @ Y / w.sum(1, keepdims=True)) ** 2).sum() / ((U - U.mean(0)) ** 2).sum())
    return b
if __name__ == '__main__':
    depth, seeds = int(sys.argv[1]), int(sys.argv[2]); at = (100, 300, 1000); T = {}
    for s in range(seeds):
        for how in ('plain', 'mixes', 'ideas'):
            w = World(s, depth); m = Mind(np.random.default_rng(s + 99), how); Xt = w.see(1000, 1.); Yt = w.comes(Xt)
            for t in range(1, max(at) + 1):
                x = w.see(1)[0]; m.learn(x, w.comes(x[None])[0])
                if t % 10 == 0: m.ponder()
                if t in at: T.setdefault((how, t), []).append(m.right(Xt, Yt))
        w = World(s, depth); Xt = w.see(1000); Yt = w.comes(Xt); X = w.see(1000); Y = w.comes(X)
        for t in at: T.setdefault(('look up', t), []).append(look_up(X[:t], Y[:t], Xt, Yt))
        # generations: 150 tries a life. Handed on: the ideas only; or (mixes) all one knows
        for how, n in (('ideas', 1), ('ideas', 8), ('mixes', 1)):
            w = World(s, depth); M = [Mind(np.random.default_rng(s + 7 + i), how) for i in range(n)]; Xt = w.see(1000); Yt = w.comes(Xt)
            for g in range(12):
                for m in M:
                    for t in range(1, 151):
                        x = w.see(1)[0]; m.learn(x, w.comes(x[None])[0])
                        if t % 10 == 0: m.ponder()
                T.setdefault((f'{how}, {n} a generation', f'life {g + 1}'), []).append(np.mean([m.right(Xt, Yt) for m in M]))
                if how == 'mixes': 
                    for m in M: m.P *= 4
                    continue
                N = []
                for i in range(n): # a child takes ideas from two grown-ups, as wholes: with all that they are made of
                    k = Mind(M[i].r, how); r = k.r
                    for o in {i, int(r.integers(n))}:
                        at_ = {}
                        for j, (kd, u, v, th) in enumerate(M[o].ideas):
                            u, v = at_.get(u, u), at_.get(v, v); same = [q for q, z in enumerate(k.ideas) if z[:3] == (kd, u, v) and abs(z[3] - th) < 1e-9]
                            if same: at_[S + j] = S + same[0]
                            else: k.ideas.append((kd, u, v, th)); at_[S + j] = S + len(k.ideas) - 1
                    k.X, k.Y = M[i].X[-60:], M[i].Y[-60:]; k.forget(max(0, len(k.ideas) - CAP)); k.X, k.Y = k.X[:0], k.Y[:0]; k.fresh(); N.append(k)
                M = N
    for k in T:
        if not isinstance(k[1], str) or k[1] in ('life 1', 'life 3', 'life 6', 'life 12'): print(depth, k[0], k[1], f'{np.mean(T[k]):.2f}', flush=True)
