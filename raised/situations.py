"""situations.py <library> <brain> <from> <to> <years> <grows, hundredths> <out.json> : small lands, the same people and luck, one thing different (results/raised/README.md, step 2). Counts, no marks: those are read by `judge`."""
import json, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from brain import *
USUAL = dict(many=40, groups=1, one_place=0, beasts=1)
LIVES = {"usual": {}, "one place": dict(one_place=1), "ten": dict(many=10), "hundred": dict(many=100), "beasts": dict(beasts=401), "strangers": dict(groups=2), "blind": dict(sees=0)}
YEAR, MONTH = 768, 64


class Story:
    """Where everybody was when, put together from what was written down."""
    def __init__(self, told, people):
        self.goes = told[told[:, 1] == 0]; self.born = people[:, 2]; self.mother = people[:, 3]; self.end = {int(d[2]): int(d[0]) for d in told[told[:, 1] == 4]}; self.last = {int(p[0]): int(p[6]) for p in people}; self.first = dict(self.last)
        for g in self.goes[::-1]: self.first[int(g[2])] = int(g[3])

    def grown(self, q, t): return t // MONTH - self.born[q] >= 180
    def lives(self, q, t): return self.born[q] * MONTH <= t < self.end.get(q, 1 << 40)


def follows(s, l, drawn=100):
    """Who comes after whom within a month. Which part of all following goes to the most followed tenth, and the same with those who went first drawn by luck from all grown people of their camp."""
    at = dict(s.first); firsts, camps, came, last = [], [], [], {}
    for t, _, q, a, b in s.goes.tolist():
        if s.grown(q, t):
            k = last.get((a, b))
            if k and t - k[0] <= MONTH and k[1] != q: came.append(k[2])
            else: last[(a, b)] = (t, q, len(firsts)); firsts.append(q); camps.append([p for p, c in at.items() if c == a and s.grown(p, t) and s.lives(p, t)] or [q])
        at[q] = b
    if len(came) < 10: return None
    came = np.array(came); heads = max(1, round(len({p for c in camps for p in c}) / 10))
    def part(names): n = np.sort(np.unique(np.asarray(names)[came], return_counts=True)[1])[::-1]; return n[:heads].sum() / n.sum()
    real = part(firsts); luck = [part([c[l.integers(len(c))] for c in camps]) for _ in range(drawn)]; return dict(part=float(real), luck=float(np.mean(luck)), above=int(sum(real > x for x in luck)), times=len(came))


def near_by(s, years):
    """How many others are where somebody is: the mean over all people and months."""
    at = dict(s.first); j = 0; v = []
    for t in range(0, years * YEAR, MONTH):
        while j < len(s.goes) and s.goes[j, 0] <= t: at[int(s.goes[j, 2])] = int(s.goes[j, 4]); j += 1
        c = [at[p] for p in at if s.lives(p, t)]
        if c: n = np.bincount(c); v.append((n * (n - 1)).sum() / len(c))
    return float(np.mean(v)) if v else 0.0


def apart(s, years):
    """Two groups that never met: how many of the pairs who share a camp in the last year are from both ends, against how many of all pairs are. 1: as by luck, 0: never. Children belong to where their mother is from."""
    half = {}
    for p in sorted(s.first): m = int(s.mother[p]); half[p] = half[m] if m in half else s.first[p]
    at = dict(s.last); t = years * YEAR - 1; on = [p for p in at if s.lives(p, t)]; ends = {half[p] for p in on}
    if len(ends) < 2 or len(on) < 4: return None
    both = same = 0; mix = 0; all = 0
    for x in range(len(on)):
        for y in range(x): d = half[on[x]] != half[on[y]]; all += 1; mix += d; c = at[on[x]] == at[on[y]]; same += c; both += c and d
    return float((both / same) / (mix / all)) if same and mix else None


@torch.no_grad()
def lives(brain, lib, a, b, years, grows, kind, luck=0):
    n = b - a + 1; v = dict(USUAL, **LIVES[kind]); c = Countries(lib, n, 3 * v["many"] + 10, a, wide=7, moments=years * 192, sort=2, luck=luck, goes_on=0, grows=grows, told=1, **v); h = Heads(brain, c.rows); first = c.tells()["people"]; alive = []; total = None
    for m in range(years * 192):
        for _ in range(4):
            o = c.look()
            if not len(o["row"]): c.idles(); continue
            choice, said, _, _ = h.decides(o); _, _, x = c.act(choice.numpy(), said.numpy()); h.learns(x)
        if m % 16 == 15:
            e = c.tells(); total = {k: e[k] + (total[k] if total else 0) for k in e}; alive.append(e["people"])
    if e["left_out"].any(): print(f"{kind}: no line of the brain was free for somebody, so often in each country:", e["left_out"].astype(int).tolist(), file=sys.stderr, flush=True)
    out = []; l = np.random.default_rng(1)
    for k in range(n):
        told, people = c.told(k); g = max(total["grown"][k], 1e-9); s = Story(told, people)
        r = dict(country=a + k, kind=kind, first=float(first[k]), last=float(alive[-1][k]), alive=[float(x[k]) for x in alive[11::12]], **{w: float(total[w][k] / g) for w in "gave taken blows moved said fire hours hungry".split()}, follows=follows(s, l)); r["fights"] = r["taken"] + r["blows"]; r["near"] = near_by(s, years)
        if v["groups"] == 2: r["apart"] = apart(s, years)
        out.append(r)
    c.close(); return out


if __name__ == "__main__":
    torch.set_num_threads(4); lib, path, a, b, years, grows, out = sys.argv[1], sys.argv[2], *map(int, sys.argv[3:7]), sys.argv[7]; brain = Brain(); brain.load_state_dict(torch.load(path)["brain"]); torch.manual_seed(0); r = []
    for kind in LIVES: t = time.time(); r += lives(brain, lib, a, b, years, grows, kind); json.dump(r, open(out, "w")); print(kind, round(time.time() - t), "seconds", flush=True)
