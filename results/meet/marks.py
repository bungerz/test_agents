"""The marks of README.md from the lines that `try` prints. python3 results/meet/marks.py <files...>"""
import sys, collections
best, kind, d = {}, {}, collections.defaultdict(dict)
for f in sys.argv[1:]:
    for l in open(f):
        p = l.split()
        if len(p) < 4: continue
        s, z, k = int(p[0]), int(p[1]), p[2]
        if k == 'best': best[z, s] = float(p[3])
        elif k == 'together': kind[z, s] = (p[3] == '1', p[4] == '1')
        else: d[z, k][s] = float(p[3])
def way(z, k, base, S):
    """how much of the way from `base` to the best possible `k` goes, added up over the situations S"""
    S = [s for s in S if s in d[z, k] and s in d[z, base]]
    room = sum(best[z, s] - d[z, base][s] for s in S)
    return (sum(d[z, k][s] - d[z, base][s] for s in S) / room, len(S)) if S and room else (float('nan'), 0)
blind = 'nofaces+nolook+nolean'
for z in sorted({k[0] for k in d}):
    S = sorted(d[z, 'all'])
    m1, n1 = way(z, 'all', 'nofaces', S)
    m2, n2 = way(z, 'all', blind, [s for s in S if kind[z, s][0]])
    m2b, n2b = way(z, 'all', blind, [s for s in S if kind[z, s][1]])
    print(f'groups of {z}')
    print(f'  mark 1, half of the way:            {m1:.2f} ({n1} situations)  {"yes" if m1 >= .5 else "NO"}')
    print(f'  mark 2, where it only works together: {m2:.2f} ({n2})  {"yes" if m2 >= .5 else "NO"}      (whatever the reason: {m2b:.2f} ({n2b}))')
    H = [s for s in S if s in d[z, 'small'] and s in d[z, 'large']]
    if H:
        a = way(z, 'all', 'nofaces', H)[0]
        for k in ('small', 'large'):
            b = way(z, k, 'nofaces', H)[0]
            print(f'  mark 3, start ten times too {k}: {b:.2f} against {a:.2f} ({len(H)}), off by {abs(a - b) / a:.0%} of what was gained  {"yes" if abs(a - b) < a / 4 else "NO"}')
    for k, t in (('wrong', 'faces shown to the wrong person'), ('nolook+nolean', 'without looking'), ('nolook', 'nobody kept an eye on')):
        w, n = way(z, k, 'nofaces', S)
        if n: print(f'  {t}: {w:.2f} against {way(z, "all", "nofaces", [s for s in S if s in d[z, k]])[0]:.2f} ({n})')
