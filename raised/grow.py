"""grow.py <library> <brain> <from> <to> <years> <ways, with commas> : is it easier to begin where others have lived before? Countries that go on, strangers come by where there is room. Of those who grew up there and begin to act (at 42 months) from year 5 on: how many are alive two years later. The same for strangers who come in the same years. People who can't see what others do are the comparison."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from exam import *
MONTH = 64


@torch.no_grad()
def grows(brain, lib, seeds, years, way, luck=0):
    n = seeds[1] - seeds[0] + 1; c = Countries(lib, n, 64, seeds[0], moments=years * 192, sort=2, luck=luck, goes_on=0, comes=1, told=1, **WAYS[way]); h = FastHeads(brain, c.rows, lib, luck + 1); died = [{} for _ in range(n)]; came = [{} for _ in range(n)]; count = []
    for m in range(years * 192):
        for _ in range(4):
            o = c.look()
            if not len(o["row"]): c.idles(); continue
            choice, said, _, _ = h.decides(o); _, _, x = c.act(choice.numpy(), said.numpy()); h.learns(x)
        if m % 192 == 191:
            e = c.tells(); count.append([float(e["people"].sum()), float(e["born"].sum()), round(float(e["kills"].sum() / max(e["grown"].sum(), 1e-9)), 1), round(float(e["gave"].sum() / max(e["grown"].sum(), 1e-9)), 1), int((e["people"] > 0).sum())])
            for k in range(n):
                for t, what, who, _, _ in c.told(k)[0]:
                    if what == 4: died[k][who] = t
                    elif what == 5: came[k][who] = t
    first, last = 5 * 12 * MONTH, (years - 2) * 12 * MONTH; grew, strange = [], []
    for k in range(n):
        for i, p in enumerate(c.told(k)[1]):
            t = came[k].get(i); d = died[k].get(i, 1 << 40)
            if t is not None: at, to = t, strange
            elif p[3] >= 0:
                at, to = (int(p[2]) + 42) * MONTH, grew
                if came[k].get(int(p[3]), 0) > at: continue  # came with their mother, already big: didn't grow up here
            else: continue
            if first <= at < last and d > at: to.append(d > at + 24 * MONTH)
    c.close(); return grew, strange, count


if __name__ == "__main__":
    torch.set_num_threads(int(os.environ.get("THREADS", 1))); lib, path, a, b, years, ways = sys.argv[1], sys.argv[2], *map(int, sys.argv[3:6]), sys.argv[6].split(","); brain = Brain(); brain.load_state_dict(torch.load(path)["brain"])
    for way in ways: torch.manual_seed(0); g, s, count = grows(brain, lib, (a, b), years, way, int(os.environ.get('LUCK', 0))); print(json.dumps(dict(way=way, luck=int(os.environ.get('LUCK', 0)), grew=len(g), alive_two_years_later=round(float(np.mean(g)), 3) if g else None, strangers=len(s), of_these=round(float(np.mean(s)), 3) if s else None, each_year_people_born_kills_gave_countries=count)), flush=True)
