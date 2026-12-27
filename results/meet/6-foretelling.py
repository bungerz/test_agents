import os
os.environ['OMP_NUM_THREADS']='1'
import numpy as np,time
from multiprocessing import Pool
# One learner, four natures. A person only learns to foretell what comes next: how it will feel, how others will look at me, how things will look then. They do what they foresee to feel best.
D=24;G=np.linspace(0,1,6)
def feats(s,a,p):
    n=len(s);o=np.eye(5)[a];return np.concatenate([np.ones((n,1)),s[:,None],s[:,None]**2,o,p,s[:,None]*o,s[:,None]*p,p[np.arange(n),a][:,None]],1)
def nature(kind,C,N,r):
    st=dict(s=np.full(C,.8),w=np.zeros(C),q=r.normal(size=(C,5))*.5,h=None)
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
        st['q']=.99*st['q']+.07*r.normal(size=(C,5));p=np.stack([(a==k).mean(1) for k in range(5)],1)
        return 2*np.exp(np.take_along_axis(st['q'],a,1))*(.5+.5*np.take_along_axis(p,a,1))
    return look,step,st
def best(kind):
    b=-9
    for m in ([0] if kind=='way' else np.linspace(0,4,17)):
        look,step,st=nature(kind,40,60,np.random.default_rng(5));r=np.random.default_rng(6);t=0
        for k in range(400):
            s=look();x=m*(s if kind!='dam' else 1)*(1.3 if kind=='fish' else 1);a=np.clip(np.floor(x+r.random((40,60))),0,4).astype(int)
            if kind=='way': a=np.repeat(st['q'].argmax(1)[:,None],60,1)
            t+=np.log1p(step(a)).mean()
        b=max(b,t/400)
    return b
def run(j):
    kind,N,K,mem,mode,seed=j;C=12 if N<200 else 5;T=700;r=np.random.default_rng(seed);n=C*N;W=6;t0=time.time();ga=.95
    look,step,_=nature(kind,C,N,r);B=r.normal(size=(n,D,3))*.01;B[:,1,2]=1.;P=np.tile(np.eye(D)*3,(n,1,1));p=np.full((n,5),.2);V=np.zeros((n,len(G)))
    base=np.repeat(np.arange(C)*N,N);idx=np.arange(n);last=None;late=[];top=[]
    def worth(z): z=np.clip(z,0,1)*(len(G)-1);k=np.minimum(z.astype(int),len(G)-2);return k,z-k
    def val(who,z): k,f=worth(z);return V[who,k]*(1-f)+V[who,k+1]*f
    def Qs(s):
        q=[]
        for k in range(5):
            y=np.einsum('ij,ijk->ik',feats(s,np.full(n,k),p),B);q.append(np.clip(y[:,0]+K*y[:,1],-5,5)+ga*val(idx,y[:,2]))
        return np.stack(q,1)
    for t in range(T):
        s=look().reshape(n)
        if last is not None:                                       # now I see what came next: learn from how far off I was
            X,y0,y1=last;Y=np.stack([y0,y1,s],1)
            for who in (idx,np.where(r.random(n)<.2,r.integers(0,n,n),base+r.integers(0,N,n))):   # what I lived; what somebody told me
                Xw,Yw=X[who],Y[who];PX=np.einsum('ijk,ik->ij',P,Xw);k=PX/(mem+np.einsum('ij,ij->i',Xw,PX))[:,None]
                B+=k[:,:,None]*(Yw-np.einsum('ij,ijk->ik',Xw,B))[:,None,:];P=(P-k[:,:,None]*PX[:,None,:])/mem
            tr=np.einsum('ijj->i',P);big=tr>D*30;P[big]*=(D*30/tr[big])[:,None,None]
        for q in range(len(G)): V[:,q]=np.clip(Qs(np.full(n,G[q])).max(1),-60,60)
        Q=Qs(s);a=(Q+1e-6*r.random((n,5))).argmax(1);x=r.random(n)<.05;a[x]=r.integers(0,5,x.sum())
        g=np.log1p(step(a.reshape(C,N))).reshape(n)
        d=a[base[:,None]+r.integers(0,N,(n,W))];pn=np.stack([(d==k).mean(1) for k in range(5)],1)
        # whoever sees me judges my deed by what they themselves foresee if people do like that rather than as usual
        k_,_f=worth(np.einsum('ij,ij->i',feats(s,a,p),B[:,:,2]));slope=np.clip((V[idx,k_+1]-V[idx,k_])*(len(G)-1),-20,20)
        E=B[:,8:13]+s[:,None,None]*B[:,18:23];E=E[:,:,0]+ga*slope[:,None]*E[:,:,2]
        w=base[:,None]+r.integers(0,N,(n,W));mine=a[:,None]
        re=np.clip(E[w,mine]+B[w,23,0]*(a[w]==mine)-((E*p).sum(1)+B[:,23,0]*p[idx,a])[w],-3,3).mean(1)
        if mode=='wrong': re=re[base+r.integers(0,N,n)]
        last=(feats(s,a,pn),g,re);p=.7*p+.3*pn
        if t>=450: late.append(g.mean());top.append(np.bincount(a,minlength=5)/n)
    return j,np.mean(late),np.mean(top,0),time.time()-t0
if __name__=='__main__':
    kinds=['fish','dam','luck','way'];jobs=[(k,25,K,.995,m,s) for s in(1,2) for k in kinds for K,m in((0,''),(.1,''),(1,''),(10,''),(1,'wrong'))]
    with Pool(4) as p: 
        b=dict(zip(kinds,p.map(best,kinds)));res=p.map(run,jobs,chunksize=1)
    print('seconds per run',np.mean([x[3] for x in res]))
    for k in kinds:
        print(k,'best common habit %.2f'%b[k])
        for K,m in((0,''),(.1,''),(1,''),(10,''),(1,'wrong')):
            q=[x for x in res if x[0][0]==k and x[0][2]==K and x[0][4]==m]
            print('   feels reactions x%-4s %-6s life %s deeds %s'%(K,m,' '.join('%.2f'%x[1] for x in q),np.round(np.mean([x[2] for x in q],0),2)))
