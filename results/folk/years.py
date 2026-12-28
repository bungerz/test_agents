"""Counts marks A to D of the fourth way (results/folk/README.md). python3 results/folk/years.py"""
import glob, collections
def read(files):
    v = collections.defaultdict(list); less = collections.defaultdict(list)
    for f in sorted(files):
        for line in open(f):
            if line.startswith('  each|'): _, name, x = line.strip().split('|'); v[name] += [float(a) for a in x.split()]
            elif 'less than hoped' in line: less[line.split(':')[0]].append(float(line.split('a change brings ')[1].split()[0]))
    return v, less
here = __file__.rsplit('/', 1)[0] + '/years/'
v, less = read(glob.glob(here + 'fresh-*.txt')); mean = lambda x: sum(x) / len(x); a = {k: mean(x) for k, x in v.items()}
print({k: (round(x, 2), len(v[k])) for k, x in a.items()}); print('less than hoped:', {k: round(mean(x), 2) for k, x in less.items()})
better = lambda p, q: sum(x > y for x, y in zip(v[p], v[q]))
print('A', a['10 ideas'] > a['0 ideas'] and a['40 ideas'] >= a['10 ideas'] and a['160 ideas'] >= a['40 ideas'], '| better one by one:', better('10 ideas', '0 ideas'), better('40 ideas', '10 ideas'), better('160 ideas', '40 ideas'))
print('B', better('40 ideas', '0 ideas') >= 60, better('40 ideas', '0 ideas'), 'of', len(v['40 ideas'])); print('C', better('40 ideas', '40 ideas, alone') >= 50, better('40 ideas', '40 ideas, alone'))
ok = []
for n in ['ALIKE-0.25', 'ALIKE-4', 'NOISE-0.25', 'NOISE-4', 'MIND-0.25', 'MIND-4']:
    w, _ = read(glob.glob(here + n + '.txt')); x, y = mean(w['10 ideas']), mean(w['160 ideas']); ok.append(y >= x); print('  ', n, round(x, 2), round(y, 2), len(w['10 ideas']))
print('D', all(ok) and len(ok) == 6)
