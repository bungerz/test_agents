"""where.py <library> <brain> <from> <to> <ways, with commas> : of 100 first people alive after a year, country by country. Averages hide that some countries can't feed anybody."""
import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from exam import *
torch.set_num_threads(1); lib, path, a, b = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4]); brain = Brain(); brain.load_state_dict(torch.load(path)["brain"]); n = b - a + 1
for way in sys.argv[5].split(","):
    torch.manual_seed(0); c = Countries(lib, n, 40, a, moments=192, sort=2, goes_on=0, told=1, **WAYS[way]); first = [c.told(k)[1] for k in range(n)]
    if way == "plain": c.plain(192)
    else:
        h = FastHeads(brain, c.rows, lib, 1)
        for m in range(768):
            o = c.look()
            if not len(o["row"]): c.idles(); continue
            choice, said, _, _ = h.decides(o); _, _, x = c.act(choice.numpy(), said.numpy()); h.learns(x)
    last = [c.told(k)[1] for k in range(n)]; print(f"{way:>8}", [int(round(100 * l[:len(f), 1].mean())) for f, l in zip(first, last)], "grown", [int(round(100 * l[:len(f), 1][f[:, 2] <= -180].mean())) for f, l in zip(first, last)], flush=True)
