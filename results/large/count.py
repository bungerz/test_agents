"""count.py <file>...: the marks of the first test, counted as results/large/README.md says. Reads the lines of folk/examples/first.rs."""
import sys, collections
rows = collections.defaultdict(dict); years = 0; info = {}
for f in sys.argv[1:]:
    for line in open(f):
        w = line.split()
        if not w or w[0] != 'country': continue
        d = dict(zip(w[::2], w[1::2])); years = max(years, int(d['year'])); rows[int(d['country'])].setdefault(d['life'], {})[int(d['year'])] = d; info[int(d['country'])] = float(d['best'])
def end(c, life):
    v = rows[c].get(life)
    if not v: return None
    y = max(v); n = int(v[y]['people'])
    return n if y == years or n == 0 else None  # not finished yet
lives = sorted({l for c in rows for l in rows[c]}, key=['all', 'nopull', 'noideas', 'weak', 'strong', 'untold'].index)
print('country best', *lives)
for c in sorted(rows): print(f'{c:7} {info[c]:4.1f}', *(f'{end(c, l) if end(c, l) is not None else "-":>7}' for l in lives), '| camps, largest, starved, in lean:', *(rows[c]['all'][max(rows[c]['all'])][k] for k in ['camps', 'largest', 'starved', 'lean']) if 'all' in rows[c] else '')
done = [c for c in rows if all(end(c, l) is not None for l in lives)]; tot = {l: sum(end(c, l) for c in done) for l in lives}; n = len(done)
print(f'year {years}, {n} countries finished in every life; all together:', tot)
if 'all' in lives: print('A. at least 150 people:', sum(end(c, 'all') >= 150 for c in done), 'of', n)
if 'nopull' in lives: print('B. more than without the pull:', sum(end(c, 'all') > end(c, 'nopull') for c in done), 'of', n)
if 'noideas' in lives: print('C. against nobody having ideas:', round(tot['all'] / max(tot['noideas'], 1), 2))
for l in ['weak', 'strong']:
    if l in lives: print(f'the pull {l}:', round(tot[l] / max(tot['all'], 1), 2))
