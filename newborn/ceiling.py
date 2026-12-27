"""How much can be known after n tries, by somebody who knows the FORM of the laws (two comparisons at once) and searches through all of them?"""
import sys, numpy as np; sys.path.insert(0,__file__.rsplit('/',2)[0]+'/results/ideas')
from ideas import World,S
def feats(X,TH):
    D=X[:,:,None]-X[:,None,:]; i,j=np.where(~np.eye(S,dtype=bool)); D=D[:,i,j]; return (D[:,:,None]>TH).reshape(len(X),-1).astype(np.float32)
def search(X,Y,T,depth,steps=16,sweeps=3):
    TH=np.linspace(-1,.2,7) if depth>1 else np.linspace(-.5,.5,7); F=feats(X,TH); G=feats(T,TH); n=len(X); one=np.ones((n,1),np.float32)
    def best(R):
        # gain of adding z to a fit with a constant; R centred
        if depth==1: Z=F; m=Z.mean(0); g=((Z.T@R)**2).sum(1)/(n*m*(1-m)+1); k=int(np.argmax(g)); return (k,)
        m=(F.T@F)/n; g=0
        for o in range(R.shape[1]): g=g+((F*R[:,o:o+1]).T@F)**2
        g=g/(n*m*(1-m)+1); return np.unravel_index(int(np.argmax(g)),g.shape)
    col=lambda A,k: np.prod([A[:,q] for q in k],0)
    K=[]; out=[]
    def fit(K):
        Z=np.stack([one[:,0]]+[col(F,k) for k in K],1); W=np.linalg.solve(Z.T@Z+.1*np.eye(Z.shape[1]),Z.T@Y); return Z,W
    def loo(K):
        Z,W=fit(K); H=Z@np.linalg.solve(Z.T@Z+.1*np.eye(Z.shape[1]),Z.T); return (((Y-Z@W)/(1-np.diag(H))[:,None])**2).mean()
    bestK,bl=[],1e9
    for s in range(steps):
        Z,W=fit(K); R=(Y-Z@W).astype(np.float32); K=K+[best(R-R.mean(0))]
        if s in (3,7,9,11):
            for _ in range(sweeps):
                for i in range(len(K)):
                    Q=K[:i]+K[i+1:]; Z,W=fit(Q); R=(Y-Z@W).astype(np.float32); K=Q[:i]+[best(R-R.mean(0))]+Q[i:]
        l=loo(K)
        if l<bl*.98: bl,bestK=l,list(K)
    Z,W=fit(bestK); return np.stack([np.ones(len(T))]+[col(G,k) for k in bestK],1)@W
d,n,a,b=map(int,sys.argv[1:5]); R=[]
for s in range(a,b):
    w=World(s,d); T=w.see(500); U=w.comes(T); X=w.see(n); Y=w.comes(X); P=search(X.astype(np.float32),Y.astype(np.float32),T,d); R.append(1-((U-P)**2).sum()/((U-U.mean(0))**2).sum())
print('at once',d,'tries',n,np.round(R,2),round(float(np.mean(R)),2),flush=True)
