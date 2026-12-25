"""Packs what `lab see` wrote into the one file the page reads. Every thing people have is kept once.
Use: python3 page/iso/pack.py OUT.json SEEN.json [SEEN.json ...]"""
import json, sys
out, made, place = None, [], {}
def number(r):
    k = json.dumps(r, sort_keys=True)
    if k not in place:
        place[k] = len(made); made.append(r)
    return place[k]
for f in sys.argv[2:]:
    try: d = json.load(open(f))
    except ValueError: print("not ready:", f); continue
    if out is None: out = {"land": d["land"], "years": []}
    have = {y["year"] for y in out["years"]}
    for y in d["years"]:
        if y["year"] in have: continue
        for h in y["homes"]:
            h[6] = number(y["things"][h[6]]) if h[6] >= 0 else -1
        del y["things"]
        y["show"] = [{"r": number(t["r"]), "homes": t["homes"], "storey": t["storey"]} for t in y["show"]]
        out["years"].append(y)
out["years"].sort(key=lambda y: y["year"])
out["made"] = made
json.dump(out, open(sys.argv[1], "w"), separators=(",", ":"))
print([y["year"] for y in out["years"]], len(made), "things")
