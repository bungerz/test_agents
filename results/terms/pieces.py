import numpy as np, sys
np.random.seed(0)
runs=[]
for n in ('d11','d12','d21','d22'):
    a=np.fromfile(n,dtype='<f4').reshape(-1,15); t=a[:,0].astype(int); i=a[:,1].astype(int); T=t.max()+1; P=i.max()+1
    S=np.full((T,P,12),np.nan,np.float32); F=np.full((T,P),np.nan,np.float32); S[t,i]=a[:,2:14]; F[t,i]=np.minimum(a[:,14],5)
    c=np.loadtxt(n+'.coins'); runs.append((S,F,c))
def phi(s):
    s=s[...,:11]; iu=np.triu_indices(11); q=s[...,iu[0]]*s[...,iu[1]]; return np.concatenate([np.ones(s.shape[:-1]+(1,)),s,q],-1).astype(np.float32)
R=[(phi(S),F,c) for S,F,c in runs]
def fit(pairs,lam=5.):
    A=0;b=0
    for x,y in pairs: A=A+x.T@x; b=b+x.T@y
    return np.linalg.solve(A+lam*np.eye(len(b)),b)
def learn(R,spans):
    W={}
    def pairs(n):
        for X,F,_ in R:
            if n==1: x,y=X[:-1],F[1:]
            else: h=n//2; g=X@W[h]; x,y=X[:-h],g[:-h]+g[h:]
            ok=np.isfinite(x[...,1])&np.isfinite(y); yield x[ok].astype(np.float64),y[ok].astype(np.float64)
    n=1
    while n<=spans: W[n]=fit(pairs(n)); n*=2
    return W
if __name__=='__main__':
    W=learn(R,128); L=128
    for lo,hi in ((-1,.5),(.5,9)):
        print('hunger',lo,hi)
        for k in (0,1,2,4,8,16,32,128):
            r=[[],[]]
            for X,F,c in R:
                T=len(F); csum=np.nancumsum(np.nan_to_num(F),0)
                for t,i,did,h in c:
                    t=int(t);i=int(i)
                    if not lo<=h<hi or t<1 or t+L+1>=T or i>=F.shape[1]: continue
                    if not np.isfinite(F[t+L,i]) : 
                        continue
                    y=(csum[t+k-1,i]-csum[t-1,i]) if k else 0.
                    if k<L:
                        g=X[t+k-1 if k else t,i]; 
                        # rest of the span out of pieces
                        rest=L-k; pos=t+k-1 if k else t; y+=float(g@W[L]) if k==0 else float(g@W[L])*(rest/L)
                    # less what was to be expected beforehand
                    y-=float(X[t-1,i]@W[L]); r[int(did)].append(y/L)
            a,b=map(np.array,r); d=a.mean()-b.mean(); se=np.sqrt(a.var()/len(a)+b.var()/len(b)); v=(a.var()+b.var())/2; print(f'  lived {k:3d}, rest from pieces: going better by {d:+.4f} ({d/se:+.1f}), comparisons {4*2.84**2*v/d**2:.0f}  n {len(a)+len(b)}')
