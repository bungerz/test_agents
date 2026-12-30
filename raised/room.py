"""The tiny room: can this brain try, remember and choose right, and does it learn from watching? Marks (results/raised/README.md): in the last quarter of a life 90 of 100 choices feed where a guess gives 50; clearly better first own tries after watching.

Six things that look different, three feed and three hurt, drawn anew for every life. Each turn one of each kind of both is there. In half of all lives one first sees somebody else eat each of the six.
"""
import sys, time, os, importlib
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from brain import *
R = importlib.import_module("raise"); LIFE, KINDS = 32, 6


class Room:
    def __init__(self, rows, seed):
        self.rows = rows; self.l = np.random.default_rng(seed); self.at = np.zeros(rows, np.int64); self.life = np.full(rows, LIFE); self.life[:] = self.l.integers(4, LIFE + 1, rows); self.now = 0
        self.feeds = np.zeros((rows, KINDS), bool); self.look_of = np.zeros((rows, KINDS, 8), np.float32); self.times = np.zeros((rows, KINDS), int); self.watch = np.zeros(rows, bool); self.new = np.ones(rows, np.uint8); self.starts(np.arange(rows)); self.score = np.zeros((2, LIFE + 1, 2))

    def starts(self, w):
        n = len(w); self.feeds[w] = self.l.random((n, KINDS)).argsort(1) < KINDS // 2; self.look_of[w] = self.l.random((n, KINDS, 8)) * 2 - 1; self.times[w] = 0; self.watch[w] = self.l.random(n) < 0.5; self.at[w] = 0; self.new[w] = 1

    def deed(self, w, kind):
        v = np.zeros((len(w), DEED), np.float32); v[:, 2] = 1; v[:, 4] = 1; v[:, 23:31] = self.look_of[w, kind]; v[:, 35] = 1; v[:, 39] = 1; return v

    def look(self):
        r = np.arange(self.rows); f = np.where(self.feeds, self.l.random((self.rows, KINDS)), -1).argmax(1); b = np.where(self.feeds, -1, self.l.random((self.rows, KINDS))).argmax(1); swap = self.l.random(self.rows) < 0.5; self.pair = np.stack([np.where(swap, f, b), np.where(swap, b, f)], 1)
        acts = self.at > 0; w = np.repeat(r[acts], 2); looks = self.deed(w, self.pair[acts].reshape(-1))
        return dict(row=r, new=self.new.copy(), ideas=np.where(acts, 2, 0).astype(np.int64), turn=np.full(self.rows, self.now, np.float32), felt=np.zeros((self.rows, SELF), np.float32), looks=looks, sound=np.zeros(len(w), np.int64))

    def act(self, choice, said):
        r = np.arange(self.rows); acts = (self.at > 0) & (choice > 0); kind = self.pair[r, np.maximum(choice, 1) - 1]; fed = self.feeds[r, kind]; good = np.where(acts, np.where(fed, 0.9, 0.1), 0.4).astype(np.float32)
        for w in range(2): m = (self.watch == w) & (self.at > 0); np.add.at(self.score[w, :, 0], self.at[m], (acts & fed)[m]); np.add.at(self.score[w, :, 1], self.at[m], 1)
        w = r[acts]; k = kind[acts]; self.times[w, k] += 1; what = np.zeros((len(w), WHAT), np.float32); what[:, :DEED] = self.deed(w, k); what[:, DEED] = np.where(fed[acts], 1.0, -1.0); what[:, DEED + 2] = np.log1p(self.times[w, k]); what[:, DEED + 3] = 1
        # those who watch: somebody else eats each of them, and how it looked is only rough
        s = r[(self.at == 0) & self.watch]; sw, sk = np.repeat(s, KINDS), np.tile(np.arange(KINDS), len(s)); seen = np.zeros((len(sw), WHAT), np.float32); seen[:, :DEED] = self.deed(sw, sk); seen[:, DEED] = np.where(self.feeds[sw, sk], 1.0, -1.0) * np.exp(0.5 * self.l.standard_normal(len(sw))); seen[:, DEED + 2] = np.log1p(1); seen[:, DEED + 7] = 1
        c = dict(row=np.concatenate([w, sw]), slot=np.concatenate([k, KINDS + sk]), what=np.concatenate([what, seen]), sound=np.zeros(len(w) + len(sw), np.int64), turn=np.full(len(w) + len(sw), self.now, np.float32))
        self.came = np.stack([np.where(acts, np.where(fed, 1.0, -1.0), 0.0), np.zeros(self.rows)], 1).astype(np.float32); self.new[:] = 0; self.at += 1; self.now += 1; over = self.at > self.life; done = over.astype(np.uint8); keep = ~over[c["row"]]; c = {a: b[keep] for a, b in c.items()}; self.life[over] = LIFE; self.starts(r[over]); return good, done, c


if __name__ == "__main__":
    torch.set_num_threads(4); torch.manual_seed(int(sys.argv[2]) if len(sys.argv) > 2 else 0); room = Room(256, 1); b = Brain(); r = R.Raising(b, room, far=0.9); t = time.time(); until = float(sys.argv[1]) if len(sys.argv) > 1 else 90; n = 0
    while time.time() - t < until:
        L, M, s = r.lives(); x = r.learns(L, M, s); n += 1
        if n % 20 == 0: p = room.score[..., 0] / room.score[..., 1].clip(1); print(f"{time.time() - t:4.0f}s {r.turns} turns, first four tries: alone {p[0, 1:5].mean():.2f}, watched {p[1, 1:5].mean():.2f}; last quarter: alone {p[0, 25:].mean():.2f}, watched {p[1, 25:].mean():.2f}; hoped right {x['knew']:.2f} width {x['wide']:.2f}", flush=True); room.score[:] = 0
    torch.save(b.state_dict(), sys.argv[3]) if len(sys.argv) > 3 else None
