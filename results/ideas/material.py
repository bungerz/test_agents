"""Does it stall because a life offers too little to learn from? 8 people, 150 own tries a life, and R moments of others they can look at in a life,
out of everything that anybody here ever left. python3 material.py <depth> <R> <hand on ideas 0/1> <people> <seeds>"""
import sys, numpy as np
from ideas import *
depth, R, hand, n, seeds = map(int, sys.argv[1:6]); G = 10; out = np.zeros((seeds, G)); deep = np.zeros((seeds, G))
for s in range(seeds):
    w = World(s, depth); M = [Mind(np.random.default_rng(s + 7 + i), 'ideas') for i in range(n)]; Xt = w.see(1000); Yt = w.comes(Xt); LX, LY = np.zeros((0, S)), np.zeros((0, O))
    for g in range(G):
        for m in M:
            X = w.see(150); Y = w.comes(X); r = m.r
            if len(LX): q = r.choice(len(LX), min(R, len(LX)), False); A, B = LX[q], LY[q]
            else: A, B = X[:0], Y[:0]
            for k in range(1, 16):
                e = k * 10; f = len(A) * k // 15; m.X, m.Y = np.vstack([X[:e], A[:f]]), np.vstack([Y[:e], B[:f]])
                F = m.row(m.X); m.fresh(); m.W = np.linalg.solve(F.T @ F + np.eye(m.D), F.T @ m.Y); m.ponder(40)
            m.own = (X, Y)
        for m in M: LX, LY = np.vstack([LX, m.own[0]]), np.vstack([LY, m.own[1]])
        out[s, g] = np.mean([m.right(Xt, Yt) for m in M])
        def level(m):
            L = [0] * S
            for kd, u, v, th in m.ideas: L.append(1 + max(L[u], L[v]))
            return max(L)
        deep[s, g] = np.mean([level(m) for m in M])
        N = []
        for i in range(n):
            k = Mind(M[i].r, 'ideas')
            for o in ({i, int(k.r.integers(n))} if hand else ()):
                a = {}
                for j, (kd, u, v, th) in enumerate(M[o].ideas):
                    u, v = a.get(u, u), a.get(v, v); same = [q for q, z in enumerate(k.ideas) if z[:3] == (kd, u, v) and abs(z[3] - th) < 1e-9]
                    if same: a[S + j] = S + same[0]
                    else: k.ideas.append((kd, u, v, th)); a[S + j] = S + len(k.ideas) - 1
            k.X, k.Y = M[i].X, M[i].Y; k.forget(max(0, len(k.ideas) - CAP)); k.fresh(); N.append(k)
        M = N
print(f'laws {depth} deep, material {R:5}, ideas handed on {hand}, people {n}: right', *(f'{x:.2f}' for x in out.mean(0)[[0, 1, 3, 6, 9]]), ' ideas stacked', *(f'{x:.1f}' for x in deep.mean(0)[[0, 9]]))
