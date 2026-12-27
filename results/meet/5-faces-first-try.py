import os
os.environ['OMP_NUM_THREADS']='1'
import numpy as np
from multiprocessing import Pool
# One learner, four natures. Five deeds nobody knows the meaning of. A person learns only: when things look like this, I do this and others do that, so well I feel over the next seasons.
# Reaction: whoever sees your deed judges it by their own experience ("when people do this, I end up better/worse") and shows it. You feel K times the mean of what the few who saw you show.
D=24;H=10
def feats(s,a,p):              # s (n), a (n) own deed, p (n,5) what others were seen doing
    n=len(s);o=np.eye(5)[a];X=np.empty((n,D));X[:,0]=1;X[:,1]=s;X[:,2]=s*s;X[:,3:8]=o;X[:,8:13]=p;X[:,13:18]=s[:,None]*o;X[:,18:23]=s[:,None]*p;X[:,23]=p[np.arange(n),a];return X
def nature(kind,C,N,r):
    st={}
    if kind=='fish': st=dict(s=np.full(C,.8),w=np.zeros(C))
    if kind=='way': st=dict(q=r.normal(size=(C,5))*.5)
    def look():
        if kind=='fish': return np.repeat(st['s'][:,None],N,1)
        if kind=='luck': st['h']=np.where(r.random((C,N))<.25,.2,4.);return (st['h']>1)*1.
        return np.zeros((C,N))
    def step(a):
        if kind=='fish':
            s=st['s'][:,None];g=(4-a)*.5+2*a*s;st['w']=.95*st['w']+.155*r.normal(size=C)
            st['s']=np.clip(st['s']+.6*np.exp(st['w'])*st['s']*(1-st['s'])-.275*a.mean(1)*st['s'],.02,1);return g
        if kind=='dam': return (4-a)*(1-.6/(1+a.mean(1,keepdims=True)))
        if kind=='luck':
            h=st['h'];to=r.integers(0,N,(C,N));give=h*a*.12*(np.take_along_axis(h,to,1)<h);g=h-give
            for c in range(C): np.add.at(g[c],to[c],give[c])
            return g
        if kind=='way':
            st['q']=.99*st['q']+.07*r.normal(size=(C,5));p=np.stack([(a==k).mean(1) for k in range(5)],1)
            return 2*np.exp(np.take_along_axis(st['q'],a,1))*(.5+.5*np.take_along_axis(p,a,1))
    return look,step
def best(kind):                # the best common habit, found by trying (each deed or a mix; for luck: the lucky give, the others don't)
    b=-9;r=np.random.default_rng(5)
    if kind=='way': return None
    for m in np.linspace(0,4,17):
        look,step=nature(kind,40,60,np.random.default_rng(5));t=0
        for k in range(500):
            s=look();x=m*(s if kind!='dam' else 1)*(1.3 if kind=='fish' else 1);a=np.clip(np.floor(x+r.random((40,60))),0,4).astype(int)
            t+=np.log1p(step(a)).mean()
        b=max(b,t/500)
    return b
def run(j):
    kind,N,K,mem,mode,seed=j;C=12;T=900;r=np.random.default_rng(seed);n=C*N;W=6
    look,step=nature(kind,C,N,r);B=r.normal(size=(n,D))*.01;P=np.tile(np.eye(D)*3,(n,1,1));p=np.full((n,5),.2);hist=[];late=[];top=[]
    base=np.repeat(np.arange(C)*N,N);idx=np.arange(n)
    for t in range(T):
        s=look().reshape(n)
        Q=np.stack([np.einsum('ij,ij->i',B,feats(s,np.full(n,k),p)) for k in range(5)],1)
        a=(Q+1e-6*r.random((n,5))).argmax(1);x=r.random(n)<.05;a[x]=r.integers(0,5,x.sum())
        g=np.log1p(step(a.reshape(C,N))).reshape(n)
        see=base[:,None]+r.integers(0,N,(n,W))                      # whom each sees; also who sees them (same number)
        d=a[see];pn=np.stack([(d==k).mean(1) for k in range(5)],1)
        # those who see me judge my deed by what they have learned: if people do like that instead of as usual, how do I fare?
        E=B[:,8:13]+s[:,None]*B[:,18:23]
        w=base[:,None]+r.integers(0,N,(n,W));mine=a[:,None]
        jud=E[w,mine]+B[w,23]*(a[w]==mine)-(E*p).sum(1)[w]-(B[:,23]*p[idx,a])[w]
        re=np.clip(jud,-3,3).mean(1)
        if mode=='wrong': re=re[base+r.integers(0,N,n)]               # the same faces, but shown to the wrong person
        hist.append((feats(s,a,pn),g+K*re));p=.7*p+.3*pn
        if len(hist)>H:
            X,_=hist[0];wt=.8**np.arange(H);y=sum(z*hist[k][1] for k,z in enumerate(wt))/wt.sum();hist.pop(0)
            for who in ((idx,) if N>150 else (idx,np.where(r.random(n)<.2,r.integers(0,n,n),base+r.integers(0,N,n)))):   # what I lived; what somebody told me
                Xw,yw=X[who],y[who];PX=np.einsum('ijk,ik->ij',P,Xw);k=PX/(mem+np.einsum('ij,ij->i',Xw,PX))[:,None]
                B+=k*(yw-np.einsum('ij,ij->i',B,Xw))[:,None];P=(P-k[:,:,None]*PX[:,None,:])/mem
                if t%50==0: P=np.clip((P+P.transpose(0,2,1))/2,-30,30)
        if t>=600: late.append(g.mean());top.append(np.bincount(a,minlength=5)/n)
    return j,np.mean(late),np.mean(top,0)
if __name__=='__main__':
    kinds=['fish','dam','luck','way'];jobs=[]
    for k in kinds:
        for s in(1,2): 
            jobs+=[(k,25,K,.995,'',s) for K in(0,.1,1,10)]+[(k,25,1,.995,'wrong',s)]
    with Pool(4) as p: b=dict(zip(kinds,p.map(best,kinds)));res=p.map(run,jobs,chunksize=1)
    for k in kinds:
        print(k,'best common habit',b[k] and round(b[k],2))
        for K,m in((0,''),(.1,''),(1,''),(10,''),(1,'wrong')):
            q=[x for x in res if x[0][0]==k and x[0][2]==K and x[0][4]==m]
            print('   feels reactions x%-4s %-6s life %s deeds %s'%(K,m,' '.join('%.2f'%x[1] for x in q),np.round(q[0][2],2)))
