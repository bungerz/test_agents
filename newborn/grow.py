"""Raise a newborn: python grow.py <name> <hours> <luck>. Its only lesson: foretell what comes, in ever new worlds drawn by luck.
Outside: THREADS, LR, SAY (seconds between exams), SHAPE (wide,ways,rounds,ideas,short,code)."""
import sys, time, os, queue, numpy as np, torch, torch.multiprocessing as mp
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'results', 'ideas'))
from worlds import many
from think import Thinker

TRAINS = 6  # trains of thought in one head; what it foretells is what they say together
HELD = 160  # so many moments at most while it is raised
E_ = os.environ.get


def worker(q, luck, budget):
    torch.set_num_threads(1); r = np.random.default_rng(luck)
    while True:  # small worlds are cheap, large ones dear: each lesson has about the same amount to look at
        s = int(r.choice([3, 4, 6, 8, 12, 16, 24], p=[.04, .06, .1, .15, .2, .2, .25])); n = int(r.integers(24, HELD + 1)); new = 128; b = min(64, max(2, int(budget / (n * (s + 20) ** 2))))
        if E_('ONLY_TO_FIND_FAULTS'):
            from ideas import World
            s, n, b = 24, 150, 16; W = [World(int(r.integers(10**6, 10**9)), int(r.integers(1, 3))) for _ in range(b)]; X = np.stack([w.see(n + new) for w in W]).astype(np.float32); Y = np.stack([w.comes(x) / 1.5 for w, x in zip(W, X)]).astype(np.float32)
        else: X, Y = many(r, b, n + new, s)
        X, Y = torch.from_numpy(X), torch.from_numpy(Y); q.put((X[:, :n], Y[:, :n], X[:, n:], Y[:, n:]))


def exam(m, depths=(1, 2, 3), seeds=range(4001, 4013), tries=150):
    """practice natures of the kind used in results/ideas: how much of what comes it foretells after so many tries"""
    from ideas import World
    m.eval(); out = []
    for d in depths:
        R = []
        for s in seeds: w = World(s, d); T = w.see(200); U = w.comes(T); X = w.see(tries); Y = w.comes(X); R.append(right(m, X, Y, T, U, trains=1))
        out.append(float(np.mean(R)))
    m.train(); return out


def load(path):
    s = torch.load(path); m = Thinker(*s['shape']); m.load_state_dict(s['slow']); m.born, m.faults = s.get('born', m.born), s.get('faults', False); return m.eval()      # files from before 'born' was kept: set BORN as it was then


def lesson_from(q, p):
    """the next lesson; if the one who makes them has died, say so instead of waiting for ever"""
    while True:
        try: return q.get(timeout=30)
        except queue.Empty:
            if not p.is_alive(): raise RuntimeError(f'the maker of worlds has died (exit code {p.exitcode})') from None


def foretell(m, X, Y, T, unsure=False, trains=TRAINS):
    """X, Y as lived, any scale of what comes; T new"""
    a, b = Y.mean(0), Y.std(0).mean() + 1e-6; dev = next(m.parameters()).device; f = lambda z: torch.tensor(np.asarray(z), dtype=torch.float32, device=dev)[None]
    with torch.no_grad(): R = [m(f(X), f((Y - a) / b), f(T)) for _ in range(trains)]
    P = torch.stack([o[-1][0] for o, _ in R]); p = P.mean(0); v = (torch.stack([u[0].exp() for _, u in R]).mean(0) - (P - p).square().mean(0)).clamp(min=1e-4)     # together they are less wrong than each alone, by as much as they differ
    return (p.cpu().numpy() * b + a, v.log().cpu().numpy() + 2 * np.log(b)) if unsure else p.cpu().numpy() * b + a


def right(m, X, Y, T, U, trains=TRAINS): return 1 - ((U - foretell(m, X, Y, T, trains=trains)) ** 2).sum() / ((U - U.mean(0)) ** 2).sum()


if __name__ == '__main__':
    name, hours, luck = sys.argv[1], float(sys.argv[2]), int(sys.argv[3]); torch.manual_seed(luck); torch.set_num_threads(int(E_('THREADS', 4)))
    LR, BUDGET, PATH = float(E_('LR', 2e-3)), int(E_('BUDGET', 600000)), name + '.pt'
    s = torch.load(PATH) if os.path.exists(PATH) else None; faults = bool(E_('ONLY_TO_FIND_FAULTS')) or bool(s and s.get('faults'))      # going on: shape and birth are those of the file, not of what is set outside now
    if s and s.get('luck', luck) != luck: sys.exit(f"{PATH} was raised with luck {s['luck']}, not {luck}. Take another name.")
    if s and s['spent'] >= hours * 3600: sys.exit(f"{PATH} is already raised for {s['spent'] / 3600:.2f} hours, nothing to do. Take another name for a new one, or more hours to go on.")
    m = Thinker(*(s['shape'] if s else (int(x) for x in E_('SHAPE', '32,16,8,4,32,8').split(',')))); m.born = s.get('born', m.born) if s else m.born; o = torch.optim.AdamW(m.parameters(), lr=LR, weight_decay=1e-4)
    slow = {k: v.clone() for k, v in m.state_dict().items()}; at, spent, seen = 0, 0., 0
    if s: m.load_state_dict(s['m']); o.load_state_dict(s['o']); slow, at, spent, seen = s['slow'], s['at'], s['spent'], s['seen']
    q = mp.Queue(12); p = mp.Process(target=worker, args=(q, luck * 1000003 + at, BUDGET), daemon=True); p.start()
    keep = lambda: (torch.save(dict(m=m.state_dict(), o=o.state_dict(), slow=slow, at=at, spent=time.time() - t0, seen=seen, shape=m.shape, born=m.born, faults=faults, luck=luck), PATH + '.new'), os.replace(PATH + '.new', PATH))
    t0 = time.time() - spent; T = hours * 3600; last = said = time.time(); E = []; print(f'{name}: {sum(x.numel() for x in m.parameters())} weights', flush=True)
    while (now := time.time()) - t0 < T:
        lr = float(LR * min(1, (at + 1) / 200) * (.02 + .98 * .5 * (1 + np.cos(np.pi * (now - t0) / T))))
        for g in o.param_groups: g['lr'] = lr
        X, Y, Q, A = lesson_from(q, p); f, lesson = m(X, Y, Q, came=A); var = A.var((1, 2)) + .05; e = torch.stack([((x - A) ** 2).mean((1, 2)) / var for x in f])   # wrong after each round, for each world
        w = torch.arange(1., len(f)); loss = (e[1:].clamp(max=3).mean(1) * w).sum() / w.sum() + float(E_('LESSON', 1)) * lesson; loss.backward()
        big = torch.nn.utils.clip_grad_norm_(m.parameters(), 1.)
        if torch.isfinite(big): o.step()
        o.zero_grad(set_to_none=True); at += 1; seen += len(X); E.append([float(e[0].detach().mean()), float(e[-1].detach().mean()), float(lesson.detach()), float(big)])
        with torch.no_grad(): k = min(.999, at / (at + 50)); [slow[z].lerp_(v, 1 - k) for z, v in m.state_dict().items()]
        if time.time() - said > float(E_('SAY', 120)):
            now_ = {z: v.clone() for z, v in m.state_dict().items()}; m.load_state_dict(slow); x = exam(m); m.load_state_dict(now_); said = time.time()
            print(f'{(said - t0) / 60:6.1f} min, {at} lessons, {seen} worlds: wrong without thinking {np.mean(E, 0)[0]:.3f}, after {np.mean(E, 0)[1]:.3f}, lesson {np.mean(E, 0)[2]:.2f}, push {np.median(E, 0)[3]:.1f} to {np.max(E, 0)[3]:.0f}; practice, one two three at once', *(f'{v:.2f}' for v in x), flush=True); E = []
        if time.time() - last > float(E_('KEEP', 600)): last = time.time(); keep()
    keep(); m.load_state_dict(slow); print('raised:', at, seen, *(f'{v:.2f}' for v in exam(m)), flush=True); p.terminate()
