"""Makes the data for docs/public/groups from what `atlas` wrote. python3 page.py <out folder> <test files...> -- <hear> <sign> <hit> <mixed>"""
import collections, json, math, statistics as st, sys
from read import rows, way, spread
import made

out, rest = sys.argv[1], sys.argv[2:]
cut = rest.index("--")
tests, causes = rest[:cut], rest[cut + 1:]
KEY = {"all alike": "A", "those often right": "R", "those most listen to": "L", "the poor": "P", "whoever wears the band": "B", "the old": "O", "the strong": "S", "one person": "1", "a few, by no one sign": "f", "nothing together": "n", "each by their own word": "w"}
key = lambda k: KEY.get(k, "x")  # x: the young, the rich, masters, who holds the source
R = list(rows(tests))
for r in R: r["way"] = way(r)

cells = collections.defaultdict(lambda: [["."] * 25, ["."] * 25])
for r in R:
    z = cells[(r["w"], r["c"], r["d"])]
    z[0][r["y"] // 20 - 1] = key(r["way"])
    z[1][r["y"] // 20 - 1] = chr(97 + min(25, int(2.5 * math.log2(r["n"] / 10))))
with open(out + "/worlds.csv", "w") as f:
    f.write("world,change,place,ways,sizes\n")
    for (w, c, d), z in sorted(cells.items()): f.write(f"{w},{c},{d},{''.join(z[0])},{''.join(z[1])}\n")

later = collections.defaultdict(dict)
for r in R: later[(r["w"], r["c"], r["d"])][r["y"]] = r["way"]
def table(G):
    n = collections.Counter(r["way"] for r in G)
    t = []
    for k, v in n.most_common():
        S = [r for r in G if r["way"] == k]
        l = [later[(r["w"], r["c"], r["d"])] for r in S]
        o = [(a.get(r["y"] + 80) == k) for a, r in zip(l, S) if r["y"] <= 420]
        q = sorted(r["n"] for r in S)
        t.append(dict(way=k, key=key(k), part=v / len(G), people=q[len(q) // 2], low=q[len(q) // 10], high=q[len(q) * 9 // 10], decide=st.median(r["dec"] / r["n"] for r in S), life=st.mean(r["life"] for r in S), worst=st.mean(r["worst"] for r in S), took=st.mean(r["took"] for r in S), made=st.mean(r["made"] for r in S), most=st.mean(r["most"][0] for r in S), want=st.mean(r["most"][1] for r in S), lasts=st.mean(o) if o else None, worlds=len({r["w"] for r in S})))
    return t
D = {"ways": {c: table([r for r in R if r["c"] == c and r["y"] >= 100]) for c in range(4)}}
B = [(10, 40), (40, 80), (80, 160), (160, 320), (320, 640), (640, 1280), (1280, 10**6)]
D["size"] = []
for a, b in B:
    G = [r for r in R if r["c"] == 0 and r["y"] >= 100 and a <= r["n"] < b]
    if len(G) < 20: continue
    n = collections.Counter(key(r["way"]) for r in G)
    D["size"].append(dict(low=a, high=b, looks=len(G), ways={k: v / len(G) for k, v in n.items()}, deciders=st.median(r["dec"] for r in G), part=st.median(r["dec"] / r["n"] for r in G), first=st.mean(r["first"][1] for r in G), top=st.mean(r["by"][0][0] + r["by"][1][0] - r["by"][0][1] - r["by"][1][1] for r in G), made=st.mean(r["made"] for r in G), life=st.mean(r["life"] for r in G), most=st.mean(r["most"][0] for r in G), want=st.mean(r["most"][1] for r in G), office=sum(r["off"][1] for r in G) / max(1, sum(r["off"][0] for r in G))))
# by age of the world
D["time"] = []
for y in range(20, 501, 40):
    G = [r for r in R if r["c"] == 0 and r["y"] in (y, y + 20)]
    n = collections.Counter(key(r["way"]) for r in G)
    D["time"].append(dict(year=y, ways={k: v / len(G) for k, v in n.items()}))
# what it is due to: the same first worlds with one thing taken away
D["cause"] = {}
W = None
for name, f in zip(("hear", "sign", "hit", "mixed"), causes):
    C = list(rows([f]))
    for r in C: r["way"] = way(r)
    W = W or {r["w"] for r in C}
    for x, G in ((name, C), ("all", [r for r in R if r["c"] == 0 and r["w"] in W])):
        if x in D["cause"]: continue
        G = [r for r in G if r["y"] >= 100]
        n = collections.Counter(key(r["way"]) for r in G)
        ends = collections.defaultdict(int)
        for r in G:
            if r["y"] == 500: ends[r["w"]] += r["n"]
        D["cause"][x] = dict(looks=len(G), ways={k: v / len(G) for k, v in n.items()}, spread=st.mean(spread(r) for r in G), life=st.mean(r["life"] for r in G), took=st.mean(r["took"] for r in G), people=st.mean(ends[w] for w in W), most=st.mean(r["most"][0] for r in G))
# the turning point: a lasting word about robbers comes to stand
g = collections.defaultdict(dict)
for r in R:
    if r["c"] == 0: g[(r["w"], r["d"])][r["y"]] = r
al = collections.defaultdict(list)
for v in g.values():
    for y in sorted(v):
        if all(y + z in v for z in (-40, -20, 20)) and v[y - 40]["said"] < 1 and v[y - 20]["said"] < 1 and v[y]["said"] >= 1.9 and v[y + 20]["said"] >= 1.5:
            for z in range(-60, 81, 20):
                if y + z in v: al[z].append(v[y + z])
            break
D["turn"] = [dict(at=z, places=len(G), spread=st.mean(spread(r) for r in G), part=st.mean(r["dec"] / r["n"] for r in G), first=st.mean(r["first"][1] for r in G), took=st.mean(r["took"] for r in G), made=st.mean(r["made"] for r in G)) for z, G in sorted(al.items())]
# where do all count alike? By how much of the common yield falls to everybody, last 200 years
spill = {}
for f in tests:
    for l in open(f):
        if l[0] == "W":
            t = l.split(); spill[int(t[1])] = float(t[t.index("spill") + 1])
D["where"] = []
for a, b in ((0, .2), (.2, .4), (.4, .6), (.6, .8)):
    G = [r for r in R if r["c"] == 0 and r["y"] > 300 and a <= spill[r["w"]] < b + 1e-6]
    if G:
        n = collections.Counter(key(r["way"]) for r in G)
        D["where"].append(dict(name=f"{round(a * 100)} to {round(b * 100)}% to all", side=f"{len({r['w'] for r in G})} worlds, life {st.mean(r['life'] for r in G):.1f}", ways={k: v / len(G) for k, v in n.items()}))
# what deciding together brings (`made`)
import os
folder = os.path.dirname(causes[0])
for k in D["cause"]: D["cause"][k]["gain"] = made.line(list(made.load(f"{folder}/made_{k}.txt")))
G = made.ways(tests, folder + "/made_all.txt")
for t in D["ways"][0]: t["gain"] = G[t["way"]]["made"] if t["way"] in G else None
json.dump(D, open(out + "/data.json", "w"), indent=1)
