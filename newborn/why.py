"""After gate 1: what is learned before birth, and what is only the way of thinking I built? python why.py born1,raw1 two,near,own 24
raw1, raw2: heads never raised (NB: folder with the .pt files). own: new worlds of the kind they are raised in. Practice natures only."""
import sys, os, numpy as np, torch, multiprocessing as mp
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "results", "ideas"))
from grow import load, right
from compare import Near
from ideas import World
from think import Thinker
from worlds import nature
def get(p):
    if p.startswith('raw'):
        torch.manual_seed(int(p[3:])); m=Thinker(); m.born=True; return m.eval()
    return load(p)
def one(j):
    path,kind,seed=j; torch.set_num_threads(1); m=get(path); torch.manual_seed(seed)
    if kind=='own':
        r=np.random.default_rng(90000+seed); x,y=nature(r,150+300,24); X,Y,T,U=x[:150],y[:150],x[150:],y[150:]
    else:
        w=Near(seed) if kind=='near' else World(seed,2); T=w.see(500); U=w.comes(T); X=w.see(150); Y=w.comes(X)
    return path,kind,seed,max(-1,right(m,X,Y,T,U))
if __name__=='__main__':
    nb=os.environ['NB']; ps=sys.argv[1].split(','); ks=sys.argv[2].split(','); n=int(sys.argv[3])
    pp=[p if p.startswith('raw') else f'{nb}/{p}.pt' for p in ps]
    J=[(p,k,s) for p in pp for k in ks for s in range(4001,4001+n)]
    with mp.get_context('spawn').Pool(4) as P: R=P.map(one,J,chunksize=2)
    for k in ks:
        b=np.array([r[3] for r in R if r[1]==k and r[0]==pp[0]])
        for p,q in zip(ps,pp):
            a=np.array([r[3] for r in R if r[1]==k and r[0]==q]); print(k,p,'%.3f'%a.mean(),'middle %.3f'%np.median(a),'against first %+.3f ± %.3f'%((a-b).mean(),(a-b).std()/len(a)**.5),flush=True)
