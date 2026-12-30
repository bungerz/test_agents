"""who.py <library> <brain> <from> <to> <way> : who is alive after a year, by age at the beginning, when the others died, and what became of the food. As raised/examples/who.rs, for the raised brain."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from exam import *
torch.set_num_threads(1); lib, path, a, b, way = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]; brain = Brain(); brain.load_state_dict(torch.load(path)["brain"]); n = b - a + 1; c = Countries(lib, n, 40, a, moments=192, sort=1 if a >= 900_000 else 2, goes_on=0, told=1, **WAYS[way]); h = FastHeads(brain, c.rows, lib, 1); first = [c.told(k)[1] for k in range(n)]; months = []; sums = dict.fromkeys("lived got ate spoiled gave kills bad_food".split(), 0.0)
for m in range(192):
    for _ in range(4):
        o = c.look()
        if not len(o["row"]): c.idles(); continue
        choice, said, _, _ = h.decides(o); _, _, x = c.act(choice.numpy(), said.numpy()); h.learns(x)
    if m % 16 == 15:
        e = c.tells(); months.append(int(e["people"].sum()))
        for k in sums: sums[k] += e[k].sum()
last = [c.told(k)[1] for k in range(n)]; born = np.concatenate([f[:, 2] for f in first]); on = np.concatenate([l[:len(f), 1] for f, l in zip(first, last)]); start = len(born); group = np.where(-born < 60, 0, np.where(-born < 180, 1, 2)); y = sums["lived"]
print(f"{way:>16}:", ", ".join(f"{t} {100 * on[group == g].mean():.0f} (of {(group == g).sum()})" for g, t in enumerate(["alive of 100 under five", "children", "grown"])), "; died by month", (-np.diff([start] + months)).tolist(), "; for each year lived", {k: round(sums[k] / y, 2 if k == "kills" else 0) for k in sums if k != "lived"}, flush=True)
