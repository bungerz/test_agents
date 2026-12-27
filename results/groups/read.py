"""Reads what `atlas` wrote and counts the marks of step 2. python3 read.py <file> [more files]"""
import collections, math, statistics as st, sys

BY = ["TOP", "SOME", "STRONG", "OLD", "YOUNG", "RIGHT", "BIG", "RICH", "POOR", "MASTER", "B1", "B2", "B3"]
# signs that say the same thing
GROUP = {"TOP": "those most listen to", "SOME": "those most listen to", "STRONG": "the strong", "OLD": "the old", "YOUNG": "the young", "RIGHT": "those often right", "BIG": "who holds the source", "RICH": "the rich", "POOR": "the poor", "MASTER": "the masters", "B1": "whoever wears the band", "B2": "whoever wears the band", "B3": "whoever wears the band"}
NOT_A_WAY = ("nothing together", "each by their own word", "a few, by no one sign")
CHANGE = ["as drawn", "leaving is easy", "things can be hidden", "a source to sit on"]


def rows(files):
    for f in files:
        for l in open(f):
            if l[0] != "G":
                continue
            p = l.split("|")
            a, first = p[0].split(), p[2].split()
            b, g, h, o, be, do, mo = [list(map(float, p[k].split())) for k in (1, 3, 4, 5, 7, 8, 9)]
            yield dict(w=int(a[1]), c=int(a[2]), y=int(a[3]), d=int(a[4]), n=int(a[5]), dec=float(a[6]), own=float(a[7]), by=[(b[2 * i], b[2 * i + 1]) for i in range(13)], first=(int(first[0]), float(first[1]), int(first[2])),
                       life=g[0], worst=g[1], rich=g[2], took=h[0], back=h[1], hits=h[2], made=h[3], work=h[4], joint=h[5], starved=h[6], came=h[7], off=o, said=float(p[6]), because=be[:13], known=be[13], did=do[0::2], hands=do[1::2], most=mo)


def way(r):
    """Whose word counts in this group? Written down before the 300 worlds were lived."""
    if sum(r["did"]) < 2:
        return "nothing together"
    if r["own"] > 0.5:
        return "each by their own word"
    lift = [x - y for x, y in r["by"]]
    m = max(lift)
    # one person can bear two signs: then what stands in people's heads decides which of them it is
    sign = BY[max((i for i in range(13) if lift[i] >= m - 0.05), key=lambda i: r["because"][i])]
    if r["first"][1] >= 0.4:
        return GROUP[sign] if sign in ("B1", "B2", "B3", "BIG") else "one person"
    if m < 0.15:
        return "all alike" if r["dec"] / r["n"] >= 0.4 else "a few, by no one sign"
    return GROUP[sign]


def spread(r):
    """0: one decides, 1: all alike."""
    return math.log(max(1.0, r["dec"])) / math.log(r["n"])


def main(files):
    R = list(rows(files))
    lives = collections.defaultdict(dict)
    for f in files:
        for l in open(f):
            if l[0] == "Y":
                t = l.split()
                lives[(int(t[1]), int(t[2]))][int(t[3])] = int(t[4])
    worlds = sorted({w for w, c in lives})
    print(len(worlds), "worlds,", len(lives), "lives,", len(R), "looks at groups of ten or more")
    print("\nMARK 1: how many decide (0 one, 1 all alike), last 200 years, the same world with one thing changed")
    per = collections.defaultdict(list)
    for r in R:
        if r["y"] > 300 and sum(r["did"]) >= 2:
            per[(r["w"], r["c"])].append(spread(r))
    good = bad = 0
    for c, want in ((1, 1), (2, 1), (3, -1)):
        d = [st.mean(per[(w, c)]) - st.mean(per[(w, 0)]) for w in worlds if per.get((w, c)) and per.get((w, 0))]
        if len(d) < 3:
            continue
        m, s = st.mean(d), st.stdev(d) / math.sqrt(len(d))
        clear = abs(m) > 2 * s
        good += clear and m * want > 0
        bad += clear and m * want < 0
        print("  %-22s %+.3f +- %.3f in %d worlds: %s" % (CHANGE[c], m, s, len(d), ("clear, as on Earth" if m * want > 0 else "clear, THE WRONG WAY") if clear else "not clear"))
    print("  =>", "PASSED" if good >= 2 and bad == 0 else "NOT passed")
    g = collections.defaultdict(dict)
    for r in R:
        g[(r["w"], r["c"], r["d"])][r["y"]] = way(r)
    has, holds = collections.defaultdict(set), collections.defaultdict(set)
    for (w, c, d), v in g.items():
        for y, k in v.items():
            if k in NOT_A_WAY:
                continue
            has[c].add(w)
            if v.get(y + 80) == k and sum(v.get(y + z) == k for z in (20, 40, 60)) >= 2:
                holds[c].add(w)
    print("\nMARK 2: worlds with an organisation, and with one that is still there 80 years later")
    for c in sorted(has):
        print("  %-22s %d of %d" % (CHANGE[c], len(holds[c]), len(has[c])))
    print("  =>", "PASSED" if len(holds[0]) * 2 >= len(has[0]) else "NOT passed")
    print("\nMARK 3: at the end at least 70% as many people as at the best time (the beginning counts as well)")
    for c in sorted({c for w, c in lives}):
        L = [v for (w, k), v in lives.items() if k == c]
        ok = sum(v.get(500, 0) >= 0.7 * max(200, max(v.values())) for v in L)
        print("  %-22s %d of %d (%.0f%%); died out: %d; people at the end, median %d, most %d" % (CHANGE[c], ok, len(L), 100 * ok / len(L), sum(v.get(500, 0) == 0 for v in L), st.median(v.get(500, 0) for v in L), max(v.get(500, 0) for v in L)))
        if c == 0:
            three = ok >= 0.75 * len(L)
    print("  =>", "PASSED" if three else "NOT passed")
    print("\nMARK 4: ways to organise, year 100 to 500, worlds as drawn")
    for c in sorted({r["c"] for r in R}):
        G = [r for r in R if r["y"] >= 100 and r["c"] == c]
        n = collections.Counter(way(r) for r in G)
        k = [x for x in n if x not in NOT_A_WAY and n[x] >= 0.03 * len(G)]
        if c == 0:
            four = len(k) >= 5
            for x, v in n.most_common():
                S = [r for r in G if way(r) == x]
                print("  %5.1f%% %-24s people %4.0f (middle), decide %3.0f%% of them; life %.2f, worst-off %.2f; robbed %.2f, made to obey %.2f; what most want gets done %.0f%%" % (100 * v / len(G), x, st.median(r["n"] for r in S), 100 * st.median(r["dec"] / r["n"] for r in S), st.mean(r["life"] for r in S), st.mean(r["worst"] for r in S), st.mean(r["took"] for r in S), st.mean(r["made"] for r in S), 100 * st.mean(r["most"][0] for r in S)))
        print("  %-22s ways with 3%% or more: %d" % (CHANGE[c], len(k)))
    print("  =>", "PASSED" if four else "NOT passed")


if __name__ == "__main__":
    main(sys.argv[1:])
