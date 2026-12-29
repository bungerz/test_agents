"""Counts the marks of the first test (README.md). Usage: count.py first.txt [checks.txt]"""
import re, sys
from collections import defaultdict
runs = defaultdict(dict)
for f in sys.argv[1:]:
    for line in open(f):
        c, life, y = int(re.search(r'country (\d+)', line)[1]), re.search(r'life (\S+)', line)[1], int(re.search(r'year (\d+)', line)[1])
        runs[c, life][y] = {k: float(v) for k, v in re.findall(r'(\w+) (-?[\d.]+)', line)}
def people(c, life, y=120): r = runs[c, life]; return r[y]['people'] if y in r else (0 if r[max(r)]['people'] == 0 else None)
def late(c, life): r = runs[c, life].values(); good = sum(x['good'] * x['lived'] for x in r); return sum(x['late'] * x['good'] * x['lived'] for x in r) / max(good, 1e-9)
countries = sorted(c for c in {c for c, _ in runs} if all((c, l) in runs and people(c, l) is not None for l in ('all', 'fixed', 'time', 'alone'))); A = B = C = D = 0
print('country | people: all, fixed, time, alone | quick year 20 -> 120 | late good: all, time')
for c in countries:
    p = [people(c, l) for l in ('all', 'fixed', 'time', 'alone')]; r = runs[c, 'all']; q = [r[y]['quick'] if y in r and r[y]['people'] else None for y in (20, 120)]; t = [late(c, l) for l in ('all', 'time')]
    a, b, cc, d = p[0] > p[1], None not in q and q[1] >= q[0], t[0] > t[1], p[0] > p[3]; A += a; B += b; C += cc; D += d
    print(c, '|', *[int(x) for x in p], '|', *q, '|', *['%.4f' % x for x in t], '|', *[n for n, x in zip('ABCD', (a, b, cc, d)) if x])
n = len(countries); print(f'A {A}, B {B}, C {C}, D {D} of {n} (needed: 15 of 20)')
mean = lambda l: sum(people(c, l) for c in countries) / n
print('people on average:', {l: round(mean(l), 1) for l in ('all', 'fixed', 'time', 'alone', 'weak', 'strong') if all((c, l) in runs for c in countries)})
