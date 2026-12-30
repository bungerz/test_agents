"""The same living and learning as in brain.py and raise.py, done by raised/src/fast.rs: number for number the same, only quicker on a processor. Checked by raised/same.py."""
import ctypes
from brain import *

LAYERS = "deed.0 deed.2 body.0 body.2 key ask asks worth a b c last says hopes.0 hopes.2 expects".split()
REST = "sound.weight runs.weight_ih runs.weight_hh runs.bias_ih runs.bias_hh sharp pales".split()
p = lambda a: a.ctypes.data_as(ctypes.c_void_p)


class Flat:
    """All numbers of a brain in one row, and where each part begins."""
    def __init__(self, brain):
        self.brain = brain; at, z = {}, 0
        for k, v in brain.named_parameters(): at[k] = z; z += v.numel()
        self.many = z; self.at = np.array([at.get(f"{l}.{k}", 0) for l in LAYERS for k in ("weight", "bias")] + [at[k] for k in REST], np.uint64)

    def now(self): return torch.cat([v.detach().reshape(-1) for v in self.brain.parameters()]).numpy()


class FastHeads:
    """As brain.Heads. What is kept in mind also stands here, because learning needs it as it was."""
    def __init__(self, brain, rows, lib, luck=0):
        self.flat = Flat(brain); self.rows = rows; L = self.lib = ctypes.CDLL(os.path.abspath(lib)); L.heads_new.restype = ctypes.c_void_p; self.h = ctypes.c_void_p(L.heads_new(ctypes.c_uint64(rows), ctypes.c_uint64(luck), p(self.flat.now()), ctypes.c_uint64(self.flat.many), p(self.flat.at)))
        self.what = torch.zeros(rows * KEPT, WHAT); self.sound = torch.zeros(rows * KEPT, dtype=torch.long); self.turn = torch.zeros(rows * KEPT); self.there = torch.zeros(rows * KEPT, dtype=torch.bool)

    @property
    def state(self): s = np.zeros((self.rows, S), np.float32); self.lib.heads_mood(self.h, p(s)); return torch.from_numpy(s)

    def again(self): self.lib.heads_again(self.h, p(self.flat.now()), ctypes.c_uint64(self.flat.many), p(self.flat.at))

    def learns(self, c):
        a = [np.ascontiguousarray(c[k], t) for k, t in (("row", np.int64), ("slot", np.int64), ("what", np.float32), ("sound", np.int64), ("turn", np.float32))]; self.lib.heads_learns(self.h, ctypes.c_uint64(len(a[0])), *map(p, a)); t = torch.from_numpy; empty = c["slot"] < 0
        if empty.any(): self.there.view(-1, KEPT)[t(c["row"][empty])] = False
        keep = ~empty; at = t((c["row"] * KEPT + c["slot"])[keep]); what, sound = t(c["what"][keep]), t(c["sound"][keep]); self.what[at] = what; self.sound[at] = sound; self.turn[at] = t(c["turn"][keep]); self.there[at] = True; return at, what, sound

    def decides(self, o, peeks=False):
        n = len(o["row"]); choice, said, lp, hope = np.zeros(n, np.int64), np.zeros(n, np.int64), np.zeros(n, np.float32), np.zeros(n, np.float32)
        if not peeks and (o["new"] > 0).any(): self.there.view(-1, KEPT)[torch.from_numpy(o["row"][o["new"] > 0])] = False
        self.lib.heads_decide(self.h, ctypes.c_uint64(n), *[p(o[k]) for k in ("row", "new", "ideas", "turn", "felt", "looks", "sound")], ctypes.c_uint8(peeks), p(choice), p(said), p(lp), p(hope)); return tuple(map(torch.from_numpy, (choice, said, lp, hope)))

    def close(self):
        if getattr(self, "h", None): self.lib.heads_free(self.h); self.h = None

    def __del__(self): self.close()


class Lived(ctypes.Structure):
    _fields_ = [(k, ctypes.c_uint64) for k in ("n", "rows", "minds")] + [(k, ctypes.c_void_p) for k in "t row new ideas turn felt looks sound choice said lp better aim came mind what heard when start".split()] + [(k, ctypes.c_float) for k in "all spread varies0 varies1 clip hope expect tries".split()]


def change(flat, lib, now, L, M, start, some, better, aim, all, spread, varies, clip, hope, expect, tries):
    """How each number of the brain should change (all in one row), and what raise.py tells about it."""
    a = {k: L[k].contiguous().numpy() for k in "t row new ideas turn felt looks sound choice said lp came mind".split()}; a.update(better=better.numpy(), aim=aim.numpy(), what=M["what"].numpy(), heard=M["sound"].numpy(), when=M["turn"].numpy(), start=start.contiguous().numpy()); want = dict(row=np.int64, t=np.int64, new=np.uint8, ideas=np.int64, mind=np.int32, sound=np.int64, choice=np.int64, said=np.int64, heard=np.int64)
    a = {k: np.ascontiguousarray(v, want.get(k, np.float32)) for k, v in a.items()}; l = Lived(len(L["t"]), len(start), len(M["turn"]), *[a[k].ctypes.data for k, _ in Lived._fields_[3:22]], all, spread, *varies, clip, hope, expect, tries); some = np.ascontiguousarray(some.numpy(), np.int64); out = np.zeros(flat.many, np.float32); told = np.zeros(5)
    lib.learns(ctypes.byref(l), p(some), ctypes.c_uint64(len(some)), p(now), ctypes.c_uint64(flat.many), p(flat.at), p(out), p(told)); return torch.from_numpy(out), told
