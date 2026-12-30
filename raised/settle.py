"""settle.py <library> <brain> <from> <to> <years> <ways, with commas> : does it get easier to live where others already live? Countries that go on, strangers come by where there is room. Of those who come in each year, how many are alive a year later; and how many large animals people bring down.

If what people find out stays among them, whoever comes later finds a country that is known, and lives better than whoever came first. Those who can't see what others do are in the same country with the same room, so the difference to them is what is learned from others."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from exam import *


@torch.no_grad()
def settles(brain, lib, seeds, years, way, luck=0):
    n = seeds[1] - seeds[0] + 1; c = Countries(lib, n, 40, seeds[0], moments=years * 192, sort=2, luck=luck, goes_on=0, comes=1, told=1, **WAYS[way]); h = FastHeads(brain, c.rows, lib, luck + 1); came = [{} for _ in range(n)]; died = [{} for _ in range(n)]; count = []
    for k in range(n):
        for i, p in enumerate(c.told(k)[1]): came[k][i] = 0 if p[2] <= -15 * 12 else None
    for m in range(years * 192):
        for _ in range(4):
            o = c.look()
            if not len(o["row"]): c.idles(); continue
            choice, said, _, _ = h.decides(o); _, _, x = c.act(choice.numpy(), said.numpy()); h.learns(x)
        if m % 192 == 191:
            e = c.tells(); count.append((e["people"].sum(), e["kills"].sum() / e["grown"].sum(), e["born"].sum(), e["bad_food"].sum() / e["ate"].sum()))
            for k in range(n):
                for t, what, who, _, _ in c.told(k)[0]:
                    if what == 5: came[k][who] = t
                    elif what == 4: died[k][who] = t
    c.close(); year = 768; out = []
    for y in range(years - 1):
        who = [(k, i, t) for k in range(n) for i, t in came[k].items() if t is not None and y * year <= t < (y + 1) * year and (t > 0 or y == 0)]; out.append((len(who), sum(died[k].get(i, 1 << 30) > t + year for k, i, t in who)))
    return out, count


if __name__ == "__main__":
    torch.set_num_threads(int(os.environ.get("THREADS", 1))); lib, path, a, b, years, ways = sys.argv[1], sys.argv[2], *map(int, sys.argv[3:6]), sys.argv[6].split(","); brain = Brain(); brain.load_state_dict(torch.load(path)["brain"])
    for way in ways: torch.manual_seed(0); out, count = settles(brain, lib, (a, b), years, way); print(json.dumps(dict(way=way, came=[x[0] for x in out], alive_a_year_later=[int(x[1]) for x in out], people=[float(x[0]) for x in count], kills=[round(float(x[1]), 2) for x in count], born=[float(x[2]) for x in count], bad_food=[round(float(x[3]), 3) for x in count])), flush=True)
