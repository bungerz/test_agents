"""check_fate.py <library> <brain> <fate, as saved> : is what the raising takes a life to be worth true? Everybody in 40 countries, half a year in, against how long they then really lived."""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fast import *
from lines import *
torch.set_num_threads(1); torch.manual_seed(3); lib = sys.argv[1]; b = Brain(); b.load_state_dict(torch.load(sys.argv[2])["brain"]); d = torch.load(sys.argv[3]); fate = Fate(); fate.load_state_dict(d.get("fate", d)); c = Countries(lib, 40, 48, 60_000_000, moments=192 * 8, comes=1, goes_on=0, sort=2); h = FastHeads(b, c.rows, lib, 3); far = 1 - 1 / 3072; begin, end = 128, 128 + 640
for m in range(end):
    for _ in range(4):
        if m == begin and _ == 0: x = c.lives(); who = x["id"]; guess = fate(torch.from_numpy(x["how"])).numpy(); real = np.zeros(len(who)); w = 1.0
        o = c.look()
        if len(o["row"]): choice, said, _z, _y = h.decides(o); _a, _b, k = c.act(choice.numpy(), said.numpy()); h.learns(k)
        else: c.idles()
    if m >= begin:
        real += np.isin(who, c.lives()["id"]) * SIZE * (1 - far ** 4) * w; w *= far ** 4
q = np.argsort(guess); print(f"{len(who)} people: taken to be worth {guess.mean():.2f}, really {real.mean():.2f}; together {np.corrcoef(guess, real)[0, 1]:.2f}; from the worst off to the best, guess and truth:", "  ".join(f"{guess[p].mean():.2f} {real[p].mean():.2f}" for p in np.array_split(q, 5)))
