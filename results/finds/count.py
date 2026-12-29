#!/usr/bin/env python3
"""count.py <file>...: counts the three marks of results/finds/README.md from the lines of finds/examples/first.rs (last ten years, so run it with a line every ten years)."""
import re, sys, collections
last = collections.defaultdict(dict)
for f in sys.argv[1:]:
    for l in open(f):
        m = re.match(r'country (\d+) (\S+) year (\d+) people (\d+)', l)
        if m: last[int(m[1])][m[2]] = (int(m[3]), int(m[4]), {k: float(v) for k, v in re.findall(r'(\w+) (-?[\d.]+)', l)})
lives = sorted({k for v in last.values() for k in v}, key=lambda k: (k != 'none', k != 'finds', k)); print('country', *lives, sep='\t'); good = 0
for c, v in sorted(last.items()):
    print(c, *(f"{v[k][1]} people" + (f", {100*v[k][2]['byhand']:.1f}% own food, {100*v[k][2]['knowplant']:.0f}% know, {v[k][2]['blows']:.0f} killed" if k != 'none' else f", {v[k][2]['blows']:.0f} killed") + f" (year {v[k][0]})" if k in v else '-' for k in lives), sep='\t')
    if 'finds' in v and 'none' in v: a = v['finds']; m = [a[2]['byhand'] >= 0.05, a[2]['knowplant'] >= 0.5, a[1] >= v['none'][1]]; good += all(m); print('   marks', *('holds' if x else 'missed' for x in m))
print('all three in the same country:', good)
