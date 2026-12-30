"""same.py <library> [brain] : holds raised/src/fast.rs against brain.py and raise.py, number for number: what everybody would do, and how every number of the brain should change."""
import importlib, sys, time, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fast import *
R = importlib.import_module("raise"); torch.set_num_threads(1); torch.manual_seed(0)
lib = sys.argv[1]; b = Brain()
if len(sys.argv) > 2: b.load_state_dict(torch.load(sys.argv[2])["brain"], strict=False)
lands = Countries(lib, 4, 32, 7_000_000, moments=192 * 6, comes=1); r = R.Raising(b, lands)
if len(sys.argv) <= 2:
    for _ in range(4): r.learns(*r.lives())  # away from the beginning, where many numbers are nought
for q in b.parameters(): q.data += 0.02 * torch.randn_like(q) * q.std() if q.numel() > 1 else 0
L, M, start = r.lives(); R_ = lands.rows; first = torch.cumsum(L["ideas"], 0) - L["ideas"]; adv = L["adv"] / L["adv"].std(); aim = L["adv"] + L["hope"]; L["lp"] = L["lp"] + 0.1 * torch.randn(len(L["lp"])); some = torch.arange(0, R_, 2); num = torch.zeros(R_, dtype=torch.long); num[some] = torch.arange(len(some)); mine = torch.zeros(R_, dtype=torch.bool); mine[some] = True; i = mine[L["row"]].nonzero()[:, 0]; all, spread, varies = float(len(i)), 0.7, (0.3, 0.2)
t = time.time(); lp, hope, wide, said, e = r.thinks(L, M, start, i, some, num, first); q = torch.exp(lp - L["lp"][i]); a = adv[i]; loss = -torch.min(q * a, q.clamp(0.8, 1.2) * a).sum() / all + 0.5 * ((hope - aim[i]) ** 2).sum() / spread / all + 0.5 * (((e - L["came"][i]) ** 2).sum(0) / torch.tensor(varies)).sum() / all - 0.01 * (wide + 0.3 * said).sum() / all
g = torch.autograd.grad(loss, r.all, allow_unused=True); g = torch.cat([(x if x is not None else torch.zeros_like(p_)).reshape(-1) for x, p_ in zip(g, r.all)]); slow = time.time() - t
f = Flat(b); now = f.now(); L["mind"] = L["mind"].contiguous(); L["choice"] = L["choice"].contiguous(); clib = ctypes.CDLL(os.path.abspath(lib)); t = time.time(); g2, told = change(f, clib, now, L, M, start, some, adv, aim, all, spread, varies, 0.2, 0.5, 0.5, 0.01); quick = time.time() - t
z = 0; worst = 0
for k, v in b.named_parameters(): x, y = g[z:z + v.numel()], g2[z:z + v.numel()]; z += v.numel(); off = float((x - y).norm() / (x.norm() + 1e-9)); worst = max(worst, off if x.norm() > 1e-7 else float(y.norm())); print(f"{k:>16} {float(x.norm()):.2e} off by {off:.1e}")
print(f"told {told.round(4)} against {((hope - aim[i]) ** 2).sum().item() / spread / all:.4f} {wide.sum().item() / all:.4f} {said.sum().item() / all:.4f}"); print(f"learning from {len(i)} turns: {slow:.2f} s before, {quick:.2f} s now"); assert worst < 2e-3, worst
# living: the same people in front of the same things
h = FastHeads(b, R_, lib, 5); h2 = Heads(b, R_); c = Countries(lib, 4, 32, 8_000_000, moments=192 * 6, comes=1); ts = [0.0, 0.0]; far = 0
for k in range(300):
    o = c.look(); t = time.time(); choice, said, lp, hope = h.decides(o); ts[1] += time.time() - t; t = time.time()
    if (o["new"] > 0).any(): h2.born(torch.from_numpy(o["row"][o["new"] > 0]))
    s = b.runs(b.body(torch.from_numpy(o["felt"])), h2.state[o["row"]]).detach(); h2.state[o["row"]] = s; of, at = places(torch.from_numpy(o["ideas"])); row = torch.from_numpy(o["row"]); old = torch.where(h2.there.view(-1, KEPT)[row], torch.from_numpy(o["turn"])[:, None] - h2.turn.view(-1, KEPT)[row], -1.0); score, x, s2, hope2 = b.thinks(s, torch.from_numpy(o["looks"]), torch.from_numpy(o["sound"]), of, at, h2.k[row], h2.v[row], old); j = torch.arange(len(row)); lp2 = F.log_softmax(score, -1)[j, choice] + F.log_softmax(b.speaks(s2, x, choice), -1)[j, said]; ts[0] += time.time() - t
    far = max(far, float((lp - lp2).abs().max()), float((hope - hope2).abs().max())); _, _, m = c.act(choice.numpy(), said.numpy()); h.learns(m); h2.learns(m)
print(f"living: off by at most {far:.1e}; {ts[0]:.2f} s before, {ts[1]:.2f} s now"); assert far < 5e-3
