"""Does inventing go on by itself? A small calculation, no part of any society yet.
Things have K nameless properties. Using thing a on thing b may give a new thing c. Which law does what is drawn by luck: a law works
if a has more of property p than b has of q (something harder scratches something softer); then b gets more of q and changes otherwise too.
So whoever wants to get further needs a better thing first, made with an earlier one. Nothing is said about what is good for what.
People: remember so many things, foretell what a joining gives (least squares, like in meet/), try, tell each other, die.
python3 inventing.py <variant> <first luck> <last luck> <seasons>"""
import sys, numpy as np
K, LAWS, NEEDS, RAW, HEAD, LIFE = 6, 9, 4, 8, 40, 80
class Nature:
    def __init__(n, seed):
        r = np.random.default_rng(seed)
        n.p, n.q = r.integers(0, K, LAWS), r.integers(0, K, LAWS)
        n.th = r.uniform(-.4, .4, LAWS)
        n.d = r.normal(-.1, .3, (LAWS, K)); n.d[np.arange(LAWS), n.q] = r.uniform(.3, .9, LAWS)
        n.raw = r.normal(0, .5, (RAW, K))
        n.w = r.normal(-.2, .4, (NEEDS, K)); n.w[np.arange(NEEDS), r.integers(0, K, NEEDS)] = 1
    def join(n, a, b):
        on = a[n.p] - b[n.q] > n.th
        return b + on @ n.d if on.any() else None
def row(a, b):
    diff = (a[..., :, None] - b[..., None, :]).reshape(*a.shape[:-1], K * K)
    return np.concatenate([np.ones((*a.shape[:-1], 1)), diff > 0, np.tanh(2 * diff)], -1)
D = 1 + 2 * K * K
class Mind:
    def __init__(m, mother=None):
        if mother is None: m.B, m.P = np.zeros((D, K)), np.eye(D) * 10; m.off = .3
        else: m.B, m.P, m.off = mother.B.copy(), mother.P * 4, mother.off
        m.know = {}          # thing -> when last of use
    def learn(m, x, y):
        px = m.P @ x; d = 1 + x @ px; e = y - x @ m.B
        m.off += .02 * (np.sqrt((e ** 2).mean() / d) - m.off)
        m.B += np.outer(px / d, e); m.P -= np.outer(px, px) / d
def live(seed, var, T):
    # divided: a thing that is used has to be made, and whoever made it last makes it again. So everybody stays good at something else.
    # marks: what somebody here has made can be read off the thing itself, or from marks, for so many seasons after it was last used
    var, *more = var.split('+'); divided, marks = 'divided' in more, 'marks' in more
    n = Nature(seed); r = np.random.default_rng(seed + 10 ** 6)
    size, camps, far = {'alone': (1, 25, 0.), 'apart': (25, 4, .03), 'one': (100, 1, 0.), 'never': (25, 4, 0.), 'ten': (10, 1, 0.), 'fifty': (50, 1, 0.)}.get(var, (25, 1, 0.))
    things = [t for t in n.raw]; made = [None] * RAW; key = {}; steps = [frozenset()] * RAW
    N = size * camps; camp = np.repeat(np.arange(camps), size)
    M = [Mind() for _ in range(N)]
    for m in M: m.know = {i: 0 for i in range(RAW)}
    use = lambda i: n.w @ things[i]
    curve, deep = [], []
    seen = [dict() for _ in range(camps)]
    for t in range(T):
        # a thing can only be had if all it is made from is known here, down to what lies about
        if t % 2 == 0:
            for c in range(camps):
                who = np.flatnonzero(camp == c); here = set().union(*(M[i].know for i in who)); can = set(range(RAW))
                if marks:
                    for i in who:
                        for x, z in M[i].know.items(): seen[c][x] = max(seen[c].get(x, 0), z)
                    seen[c] = {x: z for x, z in seen[c].items() if t - z < 400}; here |= set(seen[c])
                for x in sorted(here):
                    if x >= RAW and made[x][0] in can and made[x][1] in can: can.add(x)
                for i in who:
                    for x in [x for x in M[i].know if x not in can]: del M[i].know[x]
                if divided or marks:
                    used = set()
                    for i in who:
                        h = list(M[i].know); used |= {h[k] for k in (np.array([things[j] for j in h]) @ n.w.T).argmax(0)}
                    tree = set().union(*(steps[x] for x in used))
                    if marks:
                        for x in tree: seen[c][x] = t
                    if divided:
                        for x in tree:
                            can_do = [i for i in who if x in M[i].know]
                            if can_do: M[max(can_do, key=lambda i: M[i].know[x])].know[x] = t + .5
        for i in r.permutation(N):
            m = M[i]
            have = list(m.know)
            A = np.array([things[j] for j in have]); U = A @ n.w.T; best = U.max(0)
            for j in {have[k] for k in U.argmax(0)}:      # what one lives with is not forgotten, nor what one makes it from
                m.know[j] = t
                if not divided:
                    for y in made[j] or (): m.know[y] = t
            # think of some joinings, and do the one that promises most
            pick = r.integers(0, len(have), (40, 2))
            if var == 'raw': pick[:, 0] = [have.index(k) for k in r.integers(0, RAW, 40)]
            if var == 'blind': k = 0
            else:
                X = row(A[pick[:, 0]], A[pick[:, 1]])
                doubt = m.off * np.sqrt(np.maximum((X @ m.P * X).sum(1), 0))
                C = A[pick[:, 1]] + X @ m.B + doubt[:, None] * r.normal(size=(40, K)) * (var != 'sure')
                gain = np.maximum(C @ n.w.T - best, 0).sum(1)
                # new for me at all? then it may serve as a tool: more of something than all I have
                tool = np.maximum(C - A.max(0), 0).sum(1) * (var != 'useonly')
                k = int((gain + tool).argmax())
            a, b = have[pick[k, 0]], have[pick[k, 1]]
            if (a, b) not in key:
                c = n.join(things[a], things[b])
                if c is None: key[a, b] = None
                else: things.append(c); made.append((a, b)); key[a, b] = len(things) - 1; steps.append(steps[a] | steps[b] | {len(things) - 1})
            c = key[a, b]
            if var != 'blind': m.learn(row(things[a], things[b]), np.zeros(K) if c is None else things[c] - things[b])
            if c is not None:
                m.know[a] = m.know[b] = t
                if (things[c] > A.max(0)).any() or (use(c) > best).any(): m.know[c] = t
            # somebody shows me something they use: from here, now and then from elsewhere
            if N > 1:
                o = camp == camp[i]
                if r.random() < far: o = ~o
                j = r.choice(np.flatnonzero(o)); s = M[j].know
                if j != i and s:
                    k = max(s, key=lambda x: (s[x] + r.random() * 10)); m.know[k] = t
                    if made[k] and var != 'blind': a, b = made[k]; m.learn(row(things[a], things[b]), things[k] - things[b])
            while len(m.know) > HEAD: del m.know[min((x for x in m.know if x >= RAW), key=m.know.get)]
            if r.random() < 1 / LIFE:
                mates = [q for q in np.flatnonzero(camp == camp[i]) if q != i]
                mo = M[r.choice(mates)] if mates else m
                k = Mind(mo); k.know = dict(sorted(mo.know.items(), key=lambda z: -z[1])[:HEAD // 2]) | {x: 0 for x in range(RAW)}
                M[i] = k
        if t % (T // 20) == T // 20 - 1:
            curve.append(np.mean([np.maximum(np.array([use(x) for x in m.know]).max(0), 0).sum() for m in M]))
            deep.append(max(len(steps[x]) for m in M for x in m.know))
    return curve, deep, len(things)
if __name__ == '__main__':
    v, a, b, T = sys.argv[1], *map(int, sys.argv[2:5])
    for s in range(a, b + 1):
        c, d, k = live(s, v, T)
        print(v, s, 'life', *(f'{x:.1f}' for x in c[1::3]), '| steps', *d[1::3], '| tried things', k, flush=True)
