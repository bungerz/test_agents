from pieces import *
ev=[]  # coin events: before/after standings and what really came
L=128
for k,(X,F,c) in enumerate(R):
    T=len(F); cs=np.nancumsum(np.nan_to_num(F),0)
    for t,i,did,h in c:
        t=int(t);i=int(i)
        if t<1 or t+L+1>=T or i>=F.shape[1] or not np.isfinite(F[t+L,i]): continue
        ev.append((k,did,h,X[t-1,i],X[t,i],cs[t+L-1,i]-cs[t-1,i]))
K=np.array([e[0] for e in ev]);D=np.array([e[1] for e in ev]);H=np.array([e[2] for e in ev]);B=np.array([e[3] for e in ev]);A=np.array([e[4] for e in ev]);Y=np.array([e[5] for e in ev])
rows=[]
for k,(X,F,_) in enumerate(R):
    T,P=F.shape; t,i=np.nonzero(np.isfinite(F[:-300])); rows.append((t,i))
def learnfew(k,m,lam):
    X,F,_=R[k]; W={}; n=1
    while n<=L:
        j=np.random.choice(len(rows[k][0]),m); t,i=rows[k][0][j],rows[k][1][j]; x=X[t,i]
        if n==1: y=F[t+1,i]
        else: h=n//2; y=x@W[h]+X[t+h,i]@W[h]
        ok=np.isfinite(y); W[n]=fit([(x[ok].astype(float),y[ok].astype(float))],lam); n*=2
    return W[L]
for lam in (3.,30.):
  for m in (100,300,1000,3000,10000,50000):
    sg=[];s=[];cor=[]
    for rep in range(12):
        k=rep%4; W=learnfew(k,m,lam); o=K!=k; g=(A[o]-B[o])@W/L; d=D[o]==1; h=H[o]
        f=lambda q:g[q&d].mean()-g[q&~d].mean()
        sg.append(f(h<.5)); s.append(f(h>=.5)); cor.append(np.corrcoef(B[o]@W,Y[o])[0,1])
    print(f'ridge {lam} stories {m*8:6d}: more badness from going when fed {np.mean(sg):+.4f} (makes life worse in {np.mean(np.array(sg)>0):.2f}), when hungry {np.mean(s):+.4f} (worse in {np.mean(np.array(s)>0):.2f}); foreseen against what came {np.mean(cor):.2f}')
