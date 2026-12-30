"""check_lines.py : is what counts while raising (lines.py) added up right? A made-up country with births, deaths, a country that ends and one that dies out, once by lines.py and once in the plainest way there is."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lines import *
torch.manual_seed(1); l = np.random.default_rng(1); T, far = 40, 0.97
# country 0 goes on; country 1 is over after turn 20 (then comes 3); in country 2 nobody is left who can act after turn 12 (then comes 4)
K = lambda c, i: (c << 20) + i; people = {K(0, 0): (0, 99, []), K(0, 1): (0, 25, []), K(0, 2): (0, 99, [K(0, 0), K(0, 1)]), K(0, 3): (10, 99, [K(0, 0), K(0, 1)]), K(0, 4): (15, 30, [K(0, 2), K(0, 9), K(0, 0), K(0, 1)]), K(0, 5): (8, 99, []), K(1, 0): (0, 20, []), K(1, 1): (5, 20, [K(1, 0), -1]), K(2, 0): (0, 12, []), K(2, 1): (0, 12, [K(2, 0), -1]), K(3, 0): (21, 99, []), K(3, 1): (21, 99, [K(3, 0), -1]), K(4, 0): (13, 99, [])}
bodies = []
for t in range(T + 1):
    on = [i for i, (a, b, _) in people.items() if a <= t <= b]; n = len(on); line = np.array([list(people).index(i) if l.random() < 0.9 else -1 for i in on]); bodies.append(dict(id=np.array(on), line=line, of=np.array([(people[i][2] + [-1] * 6)[:6] for i in on]), how=l.random((n, STANDS)).astype(np.float32), round=np.array([0, 1 if t <= 20 else 3, 2 if t <= 12 else 4]), ended=np.array([0, t == 21, 2 * (t == 13)])))
hope = torch.rand(T + 1, len(people)); fate = Fate(); fate.w = 0.05 * torch.randn(len(fate.w)); fate.w[0] = 1.5; r = better(fate, bodies, hope, far, 1.0); V = {}
for t, b in enumerate(bodies):
    for k, i in enumerate(b["id"]): V[t, i] = float(fate(torch.from_numpy(b["how"][k:k + 1])) + (hope[t, b["line"][k]] if b["line"][k] >= 0 else 0))
def life(q, t):
    """All that is still to come of somebody's life, seen from turn t."""
    a, b, _ = people[q]; end = T if q >> 20 != 1 else 20; s = sum(far ** (k - t) * 4 * (1 - far) for k in range(t, end) if a <= k + 1 <= b); return s + (far ** (end - t) * V[end, q] if (end, q) in V else 0.0)
most = 0; n = 0
for t in range(T):
    for k, i in enumerate(bodies[t]["id"]):
        line = bodies[t]["line"][k]
        if line < 0: continue
        own = life(i, t) - V[t, i]; mine = own
        for q in people:
            if q >> 20 == i >> 20:
                for j, m in enumerate(people[q][2]):
                    if m == i: mine += PART[j] * (life(q, t) - V.get((t, q), 0.0)) if people[q][1] >= t else 0.0
        at = r.place[t, line]; most = max(most, abs(float(r.own[at]) - own), abs(float(r.mine[at]) - mine)); n += 1
print(f"{n} turns of life, off by at most {most:.1e}"); assert most < 1e-4
