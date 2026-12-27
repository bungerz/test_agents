"""Raise a newborn: python grow.py <name> <hours> <luck> [d] [layers]. Its only lesson: foretell what comes, in ever new worlds drawn by luck."""
import sys, time, os, numpy as np, torch, torch.multiprocessing as mp
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'results', 'ideas'))
from worlds import many
from mind import Newborn, wrong, quick

HELD = 160  # so many moments at most while it is raised


def worker(q, luck, budget, guess):
    torch.set_num_threads(1); r = np.random.default_rng(luck)
    while True:  # small worlds are cheap, large ones dear: each lesson has about the same amount to look at
        s = int(r.choice([3, 4, 6, 8, 12, 16, 24], p=[.06, .1, .16, .2, .2, .14, .14])); n = int(r.integers(24, HELD + 1)); new = max(16, n // 2); b = max(1, int(budget / ((n + new) * (s + 1))))
        X, Y = many(r, b, n + new, s); X, Y = torch.from_numpy(X), torch.from_numpy(Y)
        upto = torch.from_numpy(r.integers(5, n + 1, new)); upto[:new // 4] = n; z = X[:, :n], Y[:, :n], X[:, n:]; q.put((*z, Y[:, n:], upto, quick(*z, upto) if guess else None))


def exam(m, depths=(1, 2, 3), seeds=range(4001, 4013), tries=150):
    """practice natures of the kind used in results/ideas: how much of what comes it foretells after so many tries"""
    from ideas import World
    m.eval(); out = []
    with torch.no_grad():
        for d in depths:
            R = []
            for s in seeds:
                w = World(s, d); T = w.see(200); U = w.comes(T); X = w.see(tries); Y = w.comes(X); R.append(right(m, X, Y, T, U))
            out.append(float(np.mean(R)))
    m.train(); return out


def load(path):
    s = torch.load(path); m = Newborn(*s['shape'], guess=s.get('guess', False)); m.load_state_dict(s['slow']); return m.eval()


def foretell(m, X, Y, T, looks=1, unsure=False):
    """X, Y as lived, any scale of what comes; T new. looks: go over it so many times, with other names for the senses"""
    a, b = Y.mean(0), Y.std(0).mean() + 1e-6; f = lambda z: torch.tensor(np.asarray(z), dtype=torch.float32)[None]
    with torch.no_grad(): o = [m(f(X), f((Y - a) / b), f(T)) for _ in range(looks)]
    p = sum(x[0][0].numpy() for x in o) / looks * b + a; return (p, sum(x[1][0].numpy() for x in o) / looks + 2 * np.log(b)) if unsure else p


def right(m, X, Y, T, U, looks=1): return 1 - ((U - foretell(m, X, Y, T, looks)) ** 2).sum() / ((U - U.mean(0)) ** 2).sum()


if __name__ == '__main__':
    name, hours, luck = sys.argv[1], float(sys.argv[2]), int(sys.argv[3]); d, L = (int(x) for x in (sys.argv[4:6] or (64, 4))); torch.manual_seed(luck); torch.set_num_threads(int(os.environ.get('THREADS', 4)))
    LR = float(os.environ.get('LR', 3e-3)); BUDGET = int(os.environ.get('BUDGET', 24000)); PATCH = name + '.pt'
    GUESS = os.environ.get('GUESS', '0') == '1'; m = Newborn(d, L, guess=GUESS); big = [p for k, p in m.named_parameters() if p.ndim == 2 and k.startswith('layers')]; rest = [p for k, p in m.named_parameters() if not (p.ndim == 2 and k.startswith('layers'))]
    opts = [torch.optim.Muon(big, lr=LR, weight_decay=.01), torch.optim.AdamW(rest, lr=LR, weight_decay=0.)]
    slow = {k: v.clone() for k, v in m.state_dict().items()}; at, spent, seen = 0, 0., 0
    if os.path.exists(PATCH): s = torch.load(PATCH); m.load_state_dict(s['m']); [o.load_state_dict(x) for o, x in zip(opts, s['o'])]; slow, at, spent, seen = s['slow'], s['at'], s['spent'], s['seen']
    q = mp.Queue(12); p = mp.Process(target=worker, args=(q, luck * 1000 + at, BUDGET, GUESS), daemon=True); p.start()
    t0 = time.time() - spent; T = hours * 3600; last = said = time.time(); E = []; print(f'{name}: {sum(x.numel() for x in m.parameters())} weights', flush=True)
    while (now := time.time()) - t0 < T:
        u = (now - t0) / T; lr = float(LR * min(1, (at + 1) / 200) * (.02 + .98 * .5 * (1 + np.cos(np.pi * u))))
        for o in opts:
            for g in o.param_groups: g['lr'] = lr
        X, Y, Q, A, upto, z = q.get(); a, c = m(X, Y, Q, upto, quickly=z); e, l = wrong(a, c, A); (e + .2 * l).backward()
        torch.nn.utils.clip_grad_norm_(m.parameters(), 1.); [o.step() for o in opts]; m.zero_grad(set_to_none=True); at += 1; seen += len(X); E.append(float(e.detach()) / float(A.var()))
        with torch.no_grad(): k = min(.999, at / (at + 50)); [slow[z].lerp_(v, 1 - k) for z, v in m.state_dict().items()]
        if time.time() - said > float(os.environ.get('SAY', 120)):
            now_ = {z: v.clone() for z, v in m.state_dict().items()}; m.load_state_dict(slow); x = exam(m); m.load_state_dict(now_); said = time.time()
            print(f'{(said - t0) / 60:6.1f} min, {at} lessons, {seen} worlds: wrong {np.mean(E):.3f}; practice, one two three at once', *(f'{v:.2f}' for v in x), flush=True); E = []
        if time.time() - last > 600 or time.time() - t0 >= T:
            last = time.time(); torch.save(dict(m=m.state_dict(), o=[o.state_dict() for o in opts], slow=slow, at=at, spent=last - t0, seen=seen, shape=(d, L), guess=GUESS), PATCH + '.new'); os.replace(PATCH + '.new', PATCH)
    torch.save(dict(slow=slow, shape=(d, L), guess=GUESS, at=at, seen=seen, m=m.state_dict(), o=[o.state_dict() for o in opts], spent=time.time() - t0), PATCH)
    m.load_state_dict(slow); print('raised:', at, seen, *(f'{v:.2f}' for v in exam(m)), flush=True); p.terminate()
