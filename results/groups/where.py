"""In which kind of world do all count alike? python3 where.py <files>: for each world as drawn, how often its groups are 'all alike' in the last 200 years, against what the land is like."""
import collections, math, statistics as st, sys
from read import rows, way
def land(files):
    L = {}
    for f in files:
        for l in open(f):
            if l[0] == "W":
                t = l.split()
                if t[2] != "0": continue
                x = list(map(float, t[4:7] + t[8:11]))
                # the work that is best with a hundred hands
                v = [x[3 + o] * 100 / (100 + x[o]) for o in range(3)]
                s = sorted(v)
                g = lambda k: float(t[t.index(k) + 1])
                L[int(t[1])] = dict(best=max(v), hands=x[v.index(max(v))], choice=s[1] / s[2], third=s[0] / s[2], need=math.exp(st.mean(map(math.log, x[:3]))), spill=g("spill"), move=g("move"), carry=g("carry"), way=g("way"), room=g("room"), food=g("food"))
    return L
def rank(v):
    o = sorted(range(len(v)), key=lambda i: v[i]); r = [0] * len(v)
    for k, i in enumerate(o): r[i] = k
    return r
def cor(a, b):
    a, b = rank(a), rank(b); ma, mb = st.mean(a), st.mean(b)
    return sum((x - ma) * (y - mb) for x, y in zip(a, b)) / math.sqrt(sum((x - ma) ** 2 for x in a) * sum((y - mb) ** 2 for y in b))
def shares(files, c=0):
    n = collections.defaultdict(collections.Counter)
    for r in rows(files):
        if r["c"] == c and r["y"] > 300 and sum(r["did"]) >= 2: n[r["w"]][way(r)] += 1
    return n
if __name__ == "__main__":
    f = sys.argv[1:]
    L, n = land(f), shares(f)
    W = [w for w in n if sum(n[w].values()) >= 10 and w in L]
    a = {w: n[w]["all alike"] / sum(n[w].values()) for w in W}
    h = collections.Counter(min(4, int(5 * a[w])) for w in W)
    print(len(W), "worlds; part of looks that are all alike, in fifths:", [h[k] for k in range(5)])
    for k in next(iter(L.values())): print("  %-7s rank correlation %+.2f" % (k, cor([L[w][k] for w in W], [a[w] for w in W])))
    print("  (by chance up to +-%.2f)" % (2 / math.sqrt(len(W))))
    for k in ("spill", "best", "choice", "hands", "move"):
        q = sorted(W, key=lambda w: L[w][k]); m = len(q) // 4
        print("  by", k, " ".join("%.2f:%.2f" % (st.median(L[w][k] for w in q[i * m:(i + 1) * m]), st.mean(a[w] for w in q[i * m:(i + 1) * m])) for i in range(4)))
