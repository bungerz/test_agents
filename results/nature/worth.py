"""What could living together be worth at most, by the laws in README.md? A calculation, no world and no people: one mind that knows everything and that
everybody follows. So there is no quarrel and no cheating in it: this is a ceiling.
Counted: hours a working person needs a day for the same life (fed, warm, housed). Alone means a family of four, two of them working.

The first run (worth-first-faulty.txt) had a mistake: whoever knew many kinds of work had to do them all, and they brought nothing. So knowing more made life
worse. Now everybody uses as many kinds as pay, and each further kind makes all work a little faster. A ditch is no longer equally large in every land.

Marks, fixed before the second run, all with 100 kinds of work known unless it says otherwise:
1. Together pays: at the best size a day's needs take at most two thirds of the hours of a family alone, in 3 of 4 lands.
2. No size is written in: the best size in the upper fifth of the lands is at least 4 times that in the lower fifth.
3. No single law makes it: none is the largest loss in more than half of the lands when it is taken away.
4. The ladder goes on: from 5 to 20 to 100 to 500 known kinds the gain of living together grows each time by at least a tenth."""
import math, random, statistics as st, sys

NEED = 2200.0                 # kcal a head and day, children and adults together
SIZES = [4 * 2 ** k for k in range(13)]   # 4 to 16,384 people in one place
KINDS = [5, 20, 100, 500]     # so many different kinds of work are known
USED = [5, 10, 20, 50, 100, 200, 500]
LAWS = ["size", "rot", "practice", "works", "luck"]

def land(l):
    ln = lambda m, s: m * math.exp(l.gauss(0, s))
    return dict(
        wild=ln(220, 1.2),            # kcal a day that grow wild on a square km (foragers: 0.01 to 1 person on a square km)
        rate=ln(1200, 0.4),           # kcal an hour of gathering, standing in it
        prey=ln(1.5, 0.5),            # hunting large animals, times gathering
        large=ln(150000, 0.8),        # kcal in one of them
        keeps=l.uniform(4, 10),       # days until meat is spoilt
        dead=l.uniform(0, 0.5),       # part of the year in which nothing wild can be found
        cold=l.uniform(0, 1),
        field=ln(2.0e6, 0.4),         # kcal a hectare and year on sown ground
        dry=l.uniform(0.3, 1.0),      # how much of that without bringing water
        bad=l.uniform(0.15, 0.5),     # how much harvests go up and down
        lasts=ln(0.20, 0.5),          # part of a family's store lost in a year (small farms today: 8 to 36%)
        ditch=ln(20000, 1.0),         # hours for a ditch that brings the water
        tools=l.uniform(0.1, 0.4))    # work gets faster with the number of kinds used, to this power (from hoe to plough and iron: about 800 to 250 hours a hectare)

def speed(L, n, k, off=()):
    # practice: five years of 2,500 hours stay in the hands; three times as fast at the end, two thirds of the way after 1,000 hours of one kind
    each = max(1.0, k / (2 if "practice" in off else n / 2))
    return (k / 5) ** L["tools"] * (1 + 2 * (1 - math.exp(-12500 / each / 1000)))

def hours(L, n, kinds, off=(), guard=False):
    ways = [(raw(L, n, k >= 20, off, guard), speed(L, n, k, off), k) for k in USED if k <= kinds and k in (5, 20)]
    # sowing needs 20 kinds; beyond that only the speed changes
    out = []
    for (x, G, B, F), _, k0 in ways:
        for k in USED:
            if k <= kinds and (k >= 20) == (k0 >= 20): out.append((x / speed(L, n, k, off), G, B, F, k))
    return min(out)

def raw(L, n, fields, off, guard):
    work = n / 2
    big = 1.0 if "size" in off else (n / 4) ** (-1 / 3)          # surface over volume, a family is 1
    lose = min(0.9, max(0.01, L["lasts"] * big))
    ill = 0.02 * (1 + math.log10(n / 4))                         # more people, more illnesses that never leave
    best = None
    for g in range(11):                                         # tenths of the food from gathering, large animals, fields
        for b in range(11 - g):
            f = 10 - g - b
            if f and not fields: continue
            G, B, F = g / 10, b / 10, f / 10; day = NEED * n; h = 0.0
            keep = 1 / (1 - L["dead"] * lose)                    # what is gathered for the dead season spoils in part
            if G:
                r = math.sqrt(day * G * keep / (math.pi * L["wild"])); one = 6 * L["rate"]
                h += day * G * keep * (1 / L["rate"] + (2 * 2 / 3 * r / 4) / one)
            if B:
                use = 1.0 if "rot" in off else min(1.0, n * NEED * L["keeps"] / L["large"])
                r = math.sqrt(day * B * keep / use / (math.pi * 0.3 * L["wild"])); q = L["rate"] * L["prey"]
                h += day * B * keep / use * (1 / q + (2 * 2 / 3 * r / 4) / (6 * q))
            if F:
                # half the harvest lies for a year on average, and a year's reserve against bad ones; half of the luck is the same for everybody here
                even = L["bad"] * math.sqrt(0.5 + 0.5 / (1 if "luck" in off else max(1, n / 4)))
                more = (1 + even) / (1 - 0.15) / max(0.2, 1 - 1.5 * lose)
                def farm(wet, extra):
                    ha = day * 365 * F * more / (L["field"] * wet); r = math.sqrt(ha / 100 / math.pi)
                    return ha * 800 / 365 + work * F * (2 * 2 / 3 * r / 4) + extra(ha) / 365
                w = farm(L["dry"], lambda ha: 0)
                # a ditch must be dug between two rains (300 hours from each), then a tenth of it a year and 50 hours a hectare
                if "works" not in off and work * 300 >= L["ditch"]: w = min(w, farm(1.0, lambda ha: L["ditch"] / 10 + 50 * ha))
                h += w
            house = 1.0 if "size" in off else (min(n, 40) / 4) ** (-1 / 3)
            h += n / 4 * house * (2 * 0.5 * L["cold"] + 150 / 365)   # firewood in the cold half, building
            # where others take what they find: one watcher for every 50 m of edge, day and night, 150 people live on a hectare. Practice doesn't help here
            x = h / work / (1 - ill)
            if guard: x += 24 * max(1, 2 * math.sqrt(math.pi * n / 150 * 10000) / 50) / work * speed(L, n, 5)
            if best is None or x < best[0]: best = (x, G, B, F)
    return best

if __name__ == "__main__":
    l = random.Random(1); lands = [land(l) for _ in range(300)]
    print("kinds of work | hours a day, family alone, best size | times better: median, lower and upper fifth | best size: lower fifth, median, upper fifth | food then: gathered hunted sown | kinds used alone, best size")
    keep = {}
    for k in KINDS:
        r = []
        for L in lands:
            c = [(hours(L, n, k), n) for n in SIZES]; (b, n) = min(c); r.append((c[0][0][0] / b[0], n, c[0][0][0], b[0], b[1:4], c[0][0][4], b[4]))
        keep[k] = r; g = sorted(x[0] for x in r); s = sorted(x[1] for x in r); q = lambda v, p: v[int(p * (len(v) - 1))]
        print(f"{k:4} | {st.median(x[2] for x in r):5.2f} {st.median(x[3] for x in r):5.2f} | {q(g, .5):5.2f} {q(g, .2):5.2f} {q(g, .8):5.2f} | {q(s, .2):6} {q(s, .5):6} {q(s, .8):6} | " + " ".join(f"{st.mean(x[4][i] for x in r):.2f}" for i in range(3)) + f" | {st.median(x[5] for x in r)} {st.median(x[6] for x in r)}")
    print("\nwithout one of the laws: how much of the gain (in logarithms, median) is lost; and in how many of 100 lands it is the largest loss")
    for k in KINDS:
        most = dict.fromkeys(LAWS, 0); part = {a: [] for a in LAWS}
        for L, full in zip(lands, keep[k]):
            loss = {}
            for a in LAWS:
                c = [hours(L, n, k, (a,))[0] for n in SIZES]; loss[a] = max(0.0, 1 - math.log(c[0] / min(c)) / max(1e-6, math.log(full[0]))) if full[0] > 1.001 else 0.0
                part[a].append(loss[a])
            if max(loss.values()) > 0: most[max(loss, key=loss.get)] += 1
        print(f"{k:4} | " + ", ".join(f"{a} {st.median(part[a]):.2f} ({100 * most[a] // len(lands)})" for a in LAWS))
    r = keep[100]
    print("\nmarks: 1:", sum(x[0] >= 1.5 for x in r), "of 300 lands (225 needed); 2:", sorted(x[1] for x in r)[60], "to", sorted(x[1] for x in r)[239], "; 4:", " ".join(f"{st.median(x[0] for x in keep[k]):.2f}" for k in KINDS))
    print("\nwhere others take what they find: best size, lower fifth, median, upper fifth; hours alone, best size")
    for k in KINDS:
        r = []
        for L in lands:
            c = [(hours(L, n, k, (), True)[0], n) for n in SIZES]; r.append((min(c)[1], c[0][0], min(c)[0]))
        s = sorted(x[0] for x in r); print(f"{k:4} | {s[60]:6} {s[150]:6} {s[239]:6} | {st.median(x[1] for x in r):5.2f} {st.median(x[2] for x in r):5.2f}")
    print("\nhours a day by size, median land"); print("kinds " + " ".join(f"{n:6}" for n in SIZES))
    for k in KINDS: print(f"{k:5} " + " ".join(f"{st.median(hours(L, n, k)[0] for L in lands[:100]):6.2f}" for n in SIZES))
