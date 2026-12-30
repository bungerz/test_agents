"""gives.py <library> <brain> <from> <to> <way> : to whom do people give, in a year from the beginning? To their own small child, their own older child, their parents, somebody else's small child, anybody else; as times a year for each such person there is to be given to."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from exam import *
torch.set_num_threads(1); torch.manual_seed(0); lib, path, a, b, way = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]; brain = Brain(); brain.load_state_dict(torch.load(path)["brain"]); n = b - a + 1; c = Countries(lib, n, 64, a, moments=192, sort=1 if a >= 900_000 else 2, goes_on=0, told=1, **WAYS[way]); h = FastHeads(brain, c.rows, lib, 1); KIN = ["own small child", "own older child", "parent", "other's small child", "anybody else"]; times = np.zeros(5); there = np.zeros(5); life = np.zeros(3)
def kin(p, i, q, month):
    small = month - p[q][2] < 42
    if i in (p[q][3], p[q][4]): return 0 if small else 1
    if q in (p[i][3], p[i][4]): return 2
    return 3 if small else 4
for m in range(192):
    for _ in range(4):
        o = c.look()
        if not len(o["row"]): c.idles(); continue
        choice, said, _, _ = h.decides(o); _, _, x = c.act(choice.numpy(), said.numpy()); h.learns(x)
    for k in range(n):
        e, p = c.told(k); month = m // 16; p = p.tolist()
        for t, what, who, q, _ in e.tolist():
            if what == 1: times[kin(p, who, q, month)] += 1
        on = [i for i in range(len(p)) if p[i][1]]
        for i in on:
            if month - p[i][2] >= 42:
                for q in on:
                    if q != i and p[q][6] == p[i][6]: there[kin(p, i, q, month)] += 1 / 192
print(f"{way:>8}:", "; ".join(f"{k} {t:.0f} times ({t / max(y, 1e-9):.1f} a year each)" for k, t, y in zip(KIN, times, there)))
