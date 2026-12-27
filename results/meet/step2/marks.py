"""Counts the four marks of step 2 from the lines of examples/live.rs. python3 marks.py <files>
Fixed before the first full life was looked at:
 1: a world that has died out counts as worse than any that lives; two dead ones as not better.
 2: shares of the nine sorts of deeds in places with at least 3 people in both lives at years 400 and 500; life against twin.
 3: the ways are the shares in the last 100 years of all places with at least 3 people; groups by k-means with 2 to 6 groups, the best by
    silhouette; clearly different is a silhouette of at least 0.4 with every group holding at least 5 in 100 places. The land foretells
    the group: the 5 most similar places of OTHER worlds name it, more often right than in 990 of 1000 shuffles."""
import sys, collections, numpy as np
R = collections.defaultdict(dict); land = {}
for f in sys.argv[1:]:
    for l in open(f):
        a, b = l.rstrip('\n').split(' | '); a = a.split()
        if a[1] == 'land': land[int(a[0])] = np.array([[float(x) for x in p.split(',')] for p in b.split()]); continue
        i = lambda k: float(a[a.index(k) + 1])
        P = [p.split(':') for p in b.split()]
        R[int(a[0]), a[1]][int(a[2])] = dict(pop=i('pop'), feel=i('feel'), deep=i('deep'), ever=i('ever'), made=i('made'), eyed=i('eyed'), full=i('full'), n=np.array([int(p[0]) for p in P]), did=np.array([[float(x) for x in p[1].split(',')] for p in P]) / 1000)
W = sorted({s for s, k in R}); end = max(max(v) for v in R.values()); K = sorted({k for s, k in R})
def last(s, k):
    r = R.get((s, k), {})
    if r.get(end, dict(pop=0))['pop'] == 0: return None
    B = [r[t] for t in range(end - 75, end + 1, 25)]
    n = np.array([b['pop'] for b in B]); return dict(feel=(n * [b['feel'] for b in B]).sum() / n.sum(), pop=n.mean(), deep=B[-1]['ever'], deep0=B[0]['ever'], now=B[-1]['deep'], eyed=B[-1]['eyed'], full=max(b['full'] for b in B))
print(len(W), 'worlds,', end, 'years')
for k in K:
    L = [last(s, k) for s in W]; A = [x for x in L if x]
    if A: print(f"  {k:9} alive {len(A)}/{len(W)}  feeling {np.mean([x['feel'] for x in A]):.3f}  people {np.mean([x['pop'] for x in A]):.0f}  longest chain ever {np.median([x['deep'] for x in A]):.0f}, in use {np.median([x['now'] for x in A]):.0f}, still growing in {sum(x['deep'] > x['deep0'] for x in A)}  most looked at {np.median([x['eyed'] for x in A]):.2f}  full {sum(x['full'] for x in A):.0f}")
yes = lambda b: 'yes' if b else 'NO'
for o in ('nofaces', 'nolook', 'wrong', 'notraces'):
    if o in K:
        D = [(last(s, 'all'), last(s, o)) for s in W]
        b = sum(1 for x, y in D if x and (not y or x['feel'] > y['feel'])); p = sum(1 for x, y in D if x and (not y or x['pop'] > y['pop']))
        print(f"mark 1, feels better than {o}: {b}/{len(W)}  {yes(b * 3 >= 2 * len(W)) if o in ('nofaces', 'nolook') else '(told only)'}   more people: {p}/{len(W)}")
if 'twin' in K:
    c = []
    for s in W:
        x, y = R[s, 'all'], R[s, 'twin']
        if not all(t in r for r in (x, y) for t in (end - 100, end)): c.append(np.nan); continue
        ok = np.all([r[t]['n'] >= 3 for r in (x, y) for t in (end - 100, end)], 0)
        if not ok.any(): c.append(np.nan); continue
        a, b = [(x[t]['did'] - y[t]['did'])[ok].ravel() for t in (end - 100, end)]
        c.append(np.corrcoef(a, b)[0, 1])
    c = np.array(c); print(f"mark 2, a way outlasts its founders: {np.sum(c >= .5)}/{len(W)}  {yes(np.sum(c >= .5) * 2 >= len(W))}   (median {np.nanmedian(c):.2f}, not countable {np.isnan(c).sum()})")
X, Y, S = [], [], []
for s in W:
    r = R.get((s, 'all'), {})
    if end not in r or s not in land: continue
    B = [r[t] for t in range(end - 75, end + 1, 25)]
    for p in range(12):
        if min(b['n'][p] for b in B) >= 3: X.append(np.mean([b['did'][p] for b in B], 0)); Y.append(land[s][p]); S.append(s)
X, Y, S = np.array(X), np.array(Y), np.array(S); g = np.random.default_rng(0)
if len(X) > 30:
    D = np.sqrt(((X[:, None] - X[None]) ** 2).sum(-1)); best = (-1, 0, None)
    for k in range(2, 7):
        m = (np.inf, None)
        for _ in range(20):
            C = X[g.choice(len(X), k, False)]
            for _ in range(50):
                z = ((X[:, None] - C[None]) ** 2).sum(-1).argmin(1); C = np.array([X[z == q].mean(0) if (z == q).any() else X[g.integers(len(X))] for q in range(k)])
            e = ((X - C[z]) ** 2).sum()
            if e < m[0]: m = (e, z)
        z = m[1]; n = np.bincount(z, minlength=k)
        if n.min() < 2: continue
        M = np.stack([D[:, z == q].sum(1) for q in range(k)], 1); a = M[np.arange(len(X)), z] / (n[z] - 1); O = M / n; O[np.arange(len(X)), z] = np.inf; b = O.min(1); q = ((b - a) / np.maximum(a, b)).mean()
        print(f"   {k} groups: silhouette {q:.2f}, smallest {n.min() / len(X):.2f}")
        if n.min() >= .05 * len(X) and q > best[0]: best = (q, k, z)
    q, k, z = best
    if z is not None:
        V = (Y - Y.mean(0)) / Y.std(0); E = ((V[:, None] - V[None]) ** 2).sum(-1); E[S[:, None] == S[None]] = np.inf; N = E.argsort(1)[:, :5]
        hit = lambda z: np.mean([np.bincount(z[N[i]], minlength=k).argmax() == z[i] for i in range(len(z))])
        h = hit(z); sh = [hit(g.permutation(z)) for _ in range(1000)]; lucky = np.mean([x >= h for x in sh])
        print(f"mark 3, ways clearly different: {k} groups, silhouette {q:.2f}; land names it right {h:.2f}, by luck {np.mean(sh):.2f} (chance {lucky:.3f})  {yes(k >= 3 and q >= .4 and lucky < .01)}")
        names = 'food,other wild,make,ground,pick up,give,take,strike,go'.split(',')
        for j in range(k): print('     ', f"{np.mean(z == j):.2f} of places:", ', '.join(f"{names[u]} {100 * v:.0f}" for u, v in enumerate(X[z == j].mean(0)) if v >= .02))
a = sum(1 for s in W if last(s, 'all')); print(f"mark 4, not died out: {a}/{len(W)}  {yes(4 * a >= 3 * len(W))}")
