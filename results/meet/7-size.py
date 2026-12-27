import os
os.environ['OMP_NUM_THREADS']='1'
import numpy as np,time
from multiprocessing import Pool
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
    return look,step
def run(j):
    kind,N,K,W,mode,seed=j;C={25:12,100:6,400:3}[N];T=700;r=np.random.default_rng(seed);n=C*N;ga=.95;mem=.995
    look,step=nature(kind,C,N,r);B=r.normal(size=(n,D,3))*.01;B[:,1,2]=1.;P=np.tile(np.eye(D)*3,(n,1,1));p=np.full((n,5),.2);V=np.zeros((n,len(G)))
    base=np.repeat(np.arange(C)*N,N);idx=np.arange(n);last=None;late=[]
    def worth(z): z=np.clip(z,0,1)*(len(G)-1);k=np.minimum(z.astype(int),len(G)-2);return k,z-k
    def val(who,z): k,f=worth(z);return V[who,k]*(1-f)+V[who,k+1]*f
    def Qs(s):
        q=[]
        for k in range(5):
            y=np.einsum('ij,ijk->ik',feats(s,np.full(n,k),p),B);q.append(np.clip(y[:,0]+K*y[:,1],-5,5)+ga*val(idx,y[:,2]))
        return np.stack(q,1)
    for t in range(T):
        s=look().reshape(n)
        if last is not None:
            X,y0,y1=last;Y=np.stack([y0,y1,s],1)
            for who in (idx,np.where(r.random(n)<.2,r.integers(0,n,n),base+r.integers(0,N,n))):
                Xw,Yw=X[who],Y[who];PX=np.einsum('ijk,ik->ij',P,Xw);k=PX/(mem+np.einsum('ij,ij->i',Xw,PX))[:,None]
                B+=k[:,:,None]*(Yw-np.einsum('ij,ijk->ik',Xw,B))[:,None,:];P=(P-k[:,:,None]*PX[:,None,:])/mem
            tr=np.einsum('ijj->i',P);big=tr>D*30;P[big]*=(D*30/tr[big])[:,None,None]
        if t%2==0:
            for q in range(len(G)): V[:,q]=np.clip(Qs(np.full(n,G[q])).max(1),-60,60)
        Q=Qs(s);a=(Q+1e-6*r.random((n,5))).argmax(1);x=r.random(n)<.05;a[x]=r.integers(0,5,x.sum())
        g=np.log1p(step(a.reshape(C,N))).reshape(n)
        d=a[base[:,None]+r.integers(0,N,(n,W))];pn=np.stack([(d==k).mean(1) for k in range(5)],1)
        k_,_f=worth(np.einsum('ij,ij->i',feats(s,a,p),B[:,:,2]));slope=np.clip((V[idx,k_+1]-V[idx,k_])*(len(G)-1),-20,20)
        E=B[:,8:13]+s[:,None,None]*B[:,18:23];E=E[:,:,0]+ga*slope[:,None]*E[:,:,2]
        w=base[:,None]+r.integers(0,N,(n,6));mine=a[:,None]
        re=np.clip(E[w,mine]+B[w,23,0]*(a[w]==mine)-((E*p).sum(1)+B[:,23,0]*p[idx,a])[w],-3,3).mean(1)
        if mode=='wrong': re=re[base+r.integers(0,N,n)]
        last=(feats(s,a,pn),g,re);p=.7*p+.3*pn
        if t>=450: late.append(g.mean())
    return j,np.mean(late)
if __name__=='__main__':
    kinds=['fish','dam','luck','way'];M=((0,''),(1,''),(1,'wrong'))
    jobs=[(k,400,K,24,'',11) for k in('fish','dam') for K in(1,0)]+[(k,100,K,24,'',s) for k in kinds for K in(0,1) for s in(11,12)]
    jobs+=[(k,25,K,W,m,s) for k in kinds for W in(6,24) for K,m in M for s in(11,12,13)]
    t0=time.time()
    with Pool(4) as p: res=dict(p.map(run,jobs,chunksize=1))
    print('took %.0f s'%(time.time()-t0));b=dict(fish=1.29,dam=1.14,luck=1.31,way=1.53)
    for k in kinds:
        print(k,'best',b[k])
        for N,W in((25,6),(25,24),(100,24),(400,24)):
            o=[]
            for K,m in M:
                q=[v for j,v in res.items() if j[0]==k and j[1]==N and j[2]==K and j[3]==W and j[4]==m]
                if q:o.append('%s %.3f (%s)'%('no reactions' if K==0 else 'reactions' if not m else 'to the wrong one',np.mean(q),' '.join('%.2f'%x for x in q)))
            if o:print('   people %-4d sees %-3d'%(N,W),' | '.join(o))
