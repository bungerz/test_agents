"""Gate 1. python compare.py <raised.pt> practice   the exam's own kind, natures 4001 to 4012
          python compare.py <raised.pt> test       once, with the finished newborn: natures 5001 to 5060, and the left-out kind 6001 to 6060
Marks and counting: results/newborn/README.md. Each hand-built way gets the same 150 tries and the same 1,000 new cases as the newborn."""
import sys, os, numpy as np, torch, multiprocessing as mp
from grow import load, right
from ideas import World, Mind, look_up, S, O
TRIES, NEW = 150, 1000
HAND = ('plain', 'mixes', 'ideas', 'look up')


class Near:
    """the left-out kind: 12 hidden patterns over 4 of the senses; what comes depends only on which one is nearest. No such thing in worlds.py"""
    def __init__(w, seed): r = np.random.default_rng(seed); w.r = r; w.on = r.permutation(S)[:4]; w.at = r.normal(size=(12, 4)); w.d = r.normal(size=(12, O))
    def see(w, n): return w.r.normal(size=(n, S))
    def comes(w, X): return w.d[((X[:, None, w.on] - w.at[None]) ** 2).sum(-1).argmin(1)]


def one(job):
    path, kind, seed = job; torch.set_num_threads(1); torch.manual_seed(seed); w = Near(seed) if kind == 'nearest' else World(seed, 2)
    T = w.see(NEW); U = w.comes(T); X = w.see(TRIES); Y = w.comes(X); out = [right(load(path), X, Y, T, U)]
    for how in HAND[:3]:
        m = Mind(np.random.default_rng(seed + 99), how)
        for t in range(TRIES):
            m.learn(X[t], Y[t])
            if t % 10 == 9: m.ponder()
        out.append(m.right(T, U))
    return kind, seed, out + [look_up(X, Y, T, U)]           # looking up may even choose the best of five widths by the answers: that helps the hand-built side


if __name__ == '__main__':
    path, what = sys.argv[1:3]; jobs = [(path, 'two at once', s) for s in range(4001, 4013)] if what == 'practice' else [(path, k, s) for k, a in (('two at once', 5001), ('nearest', 6001)) for s in range(a, a + 60)] if what == 'test' else None
    if what == 'test' and load(path).faults: sys.exit('This one was raised on the kind of nature it is tested on (ONLY_TO_FIND_FAULTS). It may not take the test.')
    with mp.get_context('spawn').Pool(int(os.environ.get('CORES', 4))) as p: R = p.map(one, jobs, chunksize=1)
    print('nature', 'newborn', *HAND, sep='\t')
    for k, s, o in R: print(s, *(f'{v:.2f}' for v in o), sep='\t')
    for k in dict.fromkeys(r[0] for r in R):
        A = np.array([r[2] for r in R if r[0] == k]); A_ = A.mean(0); b = 1 + int(A_[1:].argmax()); print(f'\n{k}: on average newborn {A_[0]:.3f}', *(f'{h} {v:.3f}' for h, v in zip(HAND, A_[1:])), sep=', ')
        print(f'best by hand: {HAND[b - 1]}. The newborn is at least as good in {int((A[:, 0] >= A[:, b]).sum())} of {len(A)}')
        if what == 'test': print('MARK 1', 'met' if A_[0] >= .60 else 'missed') if k == 'two at once' else print('MARK 2', 'met' if (A[:, 0] >= A[:, b]).mean() >= .75 else 'missed')
