"""speed.py <library> [countries]: how many turns of one person a second, for nature, living and learning."""
import sys, time, os, torch
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import importlib; R = importlib.import_module("raise")
from brain import *
torch.set_num_threads(4); torch.manual_seed(0); n = int(sys.argv[2]) if len(sys.argv) > 2 else 64
c = Countries(sys.argv[1], n, 32, 100_000); b = Brain(); print("numbers in the brain:", sum(p.numel() for p in b.parameters()))
t = time.time(); m = 0; rng = np.random.default_rng(0)
for _ in range(64): o = c.look(); m += len(o["row"]); c.act((rng.random(len(o["row"])) * (o["ideas"] + 1)).astype(np.int32), np.zeros(len(o["row"]), np.uint8))
print(f"nature alone: {m / (time.time() - t):.0f} a second, {m / 64:.0f} people, {o['ideas'].mean():.1f} ideas")
r = R.Raising(b, c)
for _ in range(3): t = time.time(); L, M, s = r.lives(); a = time.time(); x = r.learns(L, M, s); z = time.time(); m = len(L["t"]); print(f"{m} turns: living {m / (a - t):.0f} a second, learning {m * R.ROUNDS / (z - a):.0f} a second, all {m / (z - t):.0f} a second; good {L['good'].mean():.3f}", {k: round(v, 4) for k, v in x.items()})
