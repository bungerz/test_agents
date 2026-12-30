"""exam.py <library> <brain> <from> <to> <years> <lucks> [strangers wide] : the same people in the same countries with the same luck, four ways: the raised brain; the same brain that forgets every month; the same brain that neither sees nor hears; inborn feelings only. One line a country and life: people alive, the mean over the last quarter of the years."""
import json, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from brain import *
from fast import FastHeads
WAYS = {"raised": {}, "forgets": dict(forgets=1), "blind": dict(sees=0), "plain": {}}


@torch.no_grad()
def lives(brain, lib, seeds, years, way, luck, many, wide, sort, tell=None):
    n = seeds[1] - seeds[0] + 1; c = Countries(lib, n, 60 if many == 0 else 2 * many, seeds[0], wide=wide, moments=years * 192, sort=sort, many=many, luck=luck, goes_on=0, **WAYS[way]); first = c.tells()["people"]; alive = []; h = FastHeads(brain, c.rows, lib, luck + 1) if way != "plain" else None
    for m in range(years * 192):
        if way == "plain": c.plain(1)
        else:
            for _ in range(4):
                o = c.look()
                if not len(o["row"]): c.idles(); continue
                choice, said, _, _ = h.decides(o); _, _, x = c.act(choice.numpy(), said.numpy()); h.learns(x)
        if m % 16 == 15: e = c.tells(); alive.append(e["people"]); tell and tell(m // 16, e)
    if e["left_out"].any(): print(f"{way}, luck {luck}: no line of the brain was free for somebody, so often in each country:", e["left_out"].astype(int).tolist(), file=sys.stderr, flush=True)
    c.close(); a = np.array(alive); return first, a


if __name__ == "__main__":
    torch.set_num_threads(4); lib, path, a, b, years, lucks = sys.argv[1], sys.argv[2], *map(int, sys.argv[3:7]); many, wide = (int(sys.argv[7]), int(sys.argv[8])) if len(sys.argv) > 8 else (150, 15); sort = int(sys.argv[9]) if len(sys.argv) > 9 else 2; brain = Brain(); brain.load_state_dict(torch.load(path)["brain"]); torch.manual_seed(0)
    for luck in range(lucks):
        for way in WAYS:
            t = time.time(); first, alive = lives(brain, lib, (a, b), years, way, luck, many, wide, sort)
            print(json.dumps(dict(way=way, luck=luck, seconds=round(time.time() - t), first=first.tolist(), people=np.round(alive[-years * 3:].mean(0), 2).tolist(), years=alive[11::12].mean(1).round(1).tolist())), flush=True)
