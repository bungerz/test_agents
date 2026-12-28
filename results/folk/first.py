"""Counts the three marks of the first test (results/folk/README.md, "First test: marks"). python3 results/folk/first.py <files>"""
import sys, collections
v = collections.defaultdict(list)
for f in sys.argv[1:]:
    for line in open(f):
        w = line.split()
        if w and w[0] == 'land': v[w[5]].append({'land': int(w[1]), 'luck': int(w[3]), **{w[k]: float(w[k + 1]) for k in range(6, len(w), 2)}})
lands = sorted({r['land'] for r in v['40']}); lucks = len(v['40']) / len(lands)
total = lambda way, k: sum(r[k] for r in v[way])
starve = {w: 100 * total(w, 'starved') / total(w, 'lived') for w in v}; alive = {w: total(w, 'people') for w in v}
def feels(way, land):
    r = [r for r in v[way] if r['land'] == land]; n = sum(x['months'] for x in r)
    return None if all(x['people'] == 0 for x in r) else sum(x['felt'] * x['months'] for x in r) / n
for w in v: print(f"{w:>6}: starve {starve[w]:.2f} in 100 years, alive {alive[w]:.0f}, lived {total(w,'lived'):.0f} years, lands empty at the end {sum(r['people'] == 0 for r in v[w])} of {len(v[w])}, hoped {sum(r['hoped'] for r in v[w])/len(v[w]):.0f} came {sum(r['came'] for r in v[w])/len(v[w]):.0f}")
if '10' in v and '160' in v: print('1. thinking more never makes life worse:', all(starve[w] <= 1.1 * starve['10'] and alive[w] >= 0.9 * alive['10'] for w in ['40', '160']))
if '0' in v:
    better = sum((lambda a, b: a is not None and (b is None or a > b))(feels('40', k), feels('0', k)) for k in lands); print('2. learning is worth something:', better >= 20 * len(lands) / 30, better, 'of', len(lands))
live = [sum(r['people'] for r in v['40'] if r['land'] == k) / lucks for k in lands]; print('3. they live on:', sum(x >= 40 for x in live) >= 20 * len(lands) / 30, sum(x >= 40 for x in live), 'of', len(lands), [round(x) for x in live])
