"""Packs the records of worlds into the small files the page reads.
Use: python3 page/build.py OUT_DIR RECORD.json [RECORD.json ...]"""
import json, os, re, sys

NAMES = ["Storing food", "Farming", "Herding", "Village", "Town", "City", "Living from a craft", "Trade over distance", "Money",
         "Respect for what others have", "Law", "Tribute", "Common work", "Army", "State", "Counting with marks", "Writing", "Company"]

def words(s):
    """The words the records use, as a reader would say them."""
    s = re.sub(r" #\d+", "", s)
    for a, b in [("hearths", "families"), ("hearth", "family"), ("stone-hard baked clay", "stoneware"), ("baked clay", "pottery"), ("hammered carbon iron", "steel"), ("carbon iron", "steel"), ("bast fibre", "bast")]:
        s = s.replace(a, b)
    return s

def pack(r):
    years = []
    run = [0] * len(r["names"])
    for y in r["years"]:
        h = y["height"]
        held = []
        for i, (fits, how) in enumerate(y["names"]):
            run[i] = run[i] + 1 if fits else 0
            held.append([1 if run[i] >= 3 else 0, words(how)])   # looked at every 25 years: three times in a row is 50 years
        years.append({
            "y": h["year"], "p": h["people"], "levels": h["storeys"], "top": h["top"], "ways": h["ways"], "layers": h["layers"], "one": h["as_one"], "energy": round(h["energy"]),
            "hearths": y["hearths"], "born": y["born"], "died": y["died"], "hungry": y["starved"], "killed": y["killed"], "facts": y["facts"], "food": y["food"], "byothers": y["fed_by_others"],
            "land": [[int(v) for v in s] for s in y["land"]], "names": held,
            "things": y["things"][:8], "pays": y["pays"][:3], "habits": y["habits"], "count": y["group_count"],
            "groups": [{"id": g["id"], "born": g["born"], "people": g["people"], "hearths": g["hearths"], "inside": len(g["inside"]), "above": len(g["above"]), "forced": g["forced"], "words": g["words"]} for g in y["groups"][:6]],
        })
    return {"seed": r["seed"], "names": NAMES[:len(r["names"])], "land": r["land"], "years": years, "facts": r["facts"], "ideas": r["ideas"], "tops": r["tops"][:24], "ills": r.get("ills", []), "marks": r.get("marks", [-1] * 3)}

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
index = []
for f in sys.argv[2:]:
    w = pack(json.load(open(f)))
    json.dump(w, open(f"{out}/world-{w['seed']}.json", "w"), separators=(",", ":"))
    index.append({"seed": w["seed"], "years": w["years"][-1]["y"], "people": w["years"][-1]["p"]})
json.dump(index, open(f"{out}/worlds.json", "w"))
for x in index:
    print(x, os.path.getsize(f"{out}/world-{x['seed']}.json") // 1000, "KB")
