"""Does deciding together bring people anything? python3 made.py <test file(s) of atlas> -- <made_all> [made_hear made_sign ...]"""
import collections, statistics as st, sys
from read import rows, way
def load(f):
    for l in open(f):
        t = list(map(float, l.split()))
        if t[2] >= 100: yield t
def line(G):
    L = [x[7] for x in G if x[7] >= 0]
    m = lambda i: st.mean(x[i] for x in G)
    return dict(looks=len(G), made=m(4), most=m(5), each=m(6), lead=st.mean(L) if L else None, most_done=m(8), own=m(9))
def ways(tests, f):
    k = {(r["w"], r["d"], r["y"]): way(r) for r in rows(tests) if r["c"] == 0}
    g = collections.defaultdict(list)
    for t in load(f):
        x = k.get((int(t[0]), int(t[1]), int(t[2])))
        if x: g[x].append(t)
    return {x: line(v) for x, v in g.items() if len(v) >= 200}
if __name__ == "__main__":
    a = sys.argv[1:]; c = a.index("--")
    show = lambda n, d: print("%-26s %6d seasons | made %.2f | all as most want %.2f | each as they want %.2f | all as the most listened-to wants %.2f | most get their way %.2f" % (n, d["looks"], d["made"], d["most"], d["each"], d["lead"] or -1, d["most_done"]))
    for f in a[c + 1:]: show(f.split("made_")[-1], line(list(load(f))))
    for x, d in sorted(ways(a[:c], a[c + 1]).items(), key=lambda z: -z[1]["made"]): show(x, d)
