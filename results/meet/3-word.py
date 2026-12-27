import numpy as np
from multiprocessing import Pool
from collections import Counter
E=4.;K=.55
def grow(s,r,e): return np.clip(s+r*s*(1-s)-K*e*s*.5,.02,1)
def goods(e,s): return (E-e)*.5+2*e*s
def possible(seed):
    b=0
    for g in np.linspace(.3,4,14):
        for h in (0,.3,.6):
            r=np.random.default_rng(seed);s=.8;w=0;tot=0
            for t in range(800):
                w=.95*w+.31*.5*r.normal();e=min(E,max(0,g*(s-h)/(1-h)*1.5));tot+=np.log1p(goods(e,s));s=grow(s,.6*np.exp(w),e)
            b=max(b,tot/800)
    return b
def run(a):
    N,mode,seed=a;r=np.random.default_rng(seed);C=30
    sight=np.exp(.6*r.normal(size=(C,N)));thumb=np.exp(.6*r.normal(size=(C,N)))*1.2;greed=r.random((C,N))**2*.6
    strong=r.random((C,N));old=r.random((C,N));anger=r.random((C,N))*.6
    S=np.full(C,.8);W=np.zeros(C);deal=[None]*C;val=[{} for _ in range(C)];late=[];kinds=Counter();since=np.zeros(C)
    say=mode in('all','nohit')
    def new(c):
        d=deal[c];x=r.random();o=r.integers(C)
        if d is None or x<.3:
            if deal[o] is not None and x<.5: return deal[o]
            return (round(float(r.random()*4),1),str(r.choice(['none','sharp','strong','old','any'])) if say else 'none',int(r.choice([1,3,9,27])),float(r.choice([0,.5,1.5])),float(r.choice([.5,.75,.95])))
        if x<.55 and deal[o] is not None: return deal[o]
        d=list(d);k=r.integers(5)
        if k==0:d[0]=round(float(np.clip(d[0]+.5*r.normal(),0,4)),1)
        if k==1 and say:d[1]=str(r.choice(['none','sharp','strong','old','any']))
        if k==2:d[2]=int(r.choice([1,3,9,27]))
        if k==3:d[3]=float(r.choice([0,.5,1.5]))
        if k==4:d[4]=float(r.choice([.5,.75,.95]))
        return tuple(d)
    T=700
    for t in range(T):
        for c in range(C):
            W[c]=.95*W[c]+.31*.5*r.normal();s=S[c];d=deal[c];free=E if 2*s>.5 else 0.
            e=np.full(N,free);cost=0.;lead=None;pain=0
            if d is not None:
                lim,who,k,hurt,q=d;k=min(k,N)
                if who!='none':
                    key={'sharp':sight[c],'strong':strong[c],'old':old[c],'any':None}[who]
                    lead=np.argpartition(-key,k-1)[:k] if key is not None else r.integers(0,N,k)
                    see=s*np.exp(.4*r.normal(size=k)/sight[c,lead])
                    lim=float(np.clip(np.median(thumb[c,lead]*see*1.5),0,E));part=float(np.median(greed[c,lead]));cost=.01*k
                if mode=='nohit':hurt=0
                caught=.6*(anger[c]>.15).mean() if hurt>0 else 0
                tempt=np.log1p(goods(free,s))-np.log1p(goods(min(lim,free),s))
                brk=tempt*np.exp(.5*r.normal(size=N))>caught*hurt
                e=np.where(brk,free,min(lim,free));h=brk&(r.random(N)<caught)
                pain=h*hurt+(.1*brk.mean() if hurt>0 else 0)*(anger[c]>.15)
            g=goods(e,s)*(1-cost/4)
            if lead is not None:
                tax=np.where(brk,0,part)*g;g=g-tax;np.add.at(g,lead,tax.sum()/len(lead))
            life=np.log1p(np.maximum(g,0))-pain
            S[c]=grow(s,.6*np.exp(W[c]),e.mean());v=val[c];m=v.get(d);med=np.median(life)
            v[d]=(med,life.copy(),1) if m is None else (m[0]+.08*(med-m[0]),m[1]+.08*(life-m[1]),m[2]+1)
            x=r.random(N)<.01
            if x.any():
                n=x.sum();sight[c,x]=np.exp(.6*r.normal(size=n));greed[c,x]=r.random(n)**2*.6;strong[c,x]=r.random(n);thumb[c,x]=thumb[c,r.integers(0,N,n)]*np.exp(.15*r.normal(size=n))
            if t>=450: late.append(life.mean())
            if mode!='none' and v[d][2]>12 and r.random()<.12:
                p=new(c)
                if p!=d:
                    mine=v[d][1]
                    if p in v: exp=v[p][1]
                    else:
                        o=[val[j][p][0] for j in range(C) if deal[j]==p and p in val[j]]
                        exp=(np.mean(o) if o else np.median(mine))+.25*r.normal(size=N)
                    if (exp>mine).mean()>=(d[4] if d else .5): since[c]=t;deal[c]=p;v.pop(p,None)
                if len(v)>12: v.pop(next(k for k in v if k!=deal[c]))
    for d in deal: kinds['nothing agreed' if d is None else 'a fixed amount' if d[1]=='none' else f'{d[1]}, {"1" if d[2]==1 else "3-9" if d[2]<20 else "27"}']+=1
    return N,mode,np.mean(late),kinds,np.mean([d is not None and d[3]>0 for d in deal]),np.mean(T-since)
if __name__=='__main__':
    jobs=[(N,m,s) for N in(400,25) for m in('all','nohit','fixed','none') for s in(1,2,3)]
    with Pool(4) as p:
        best=np.mean(p.map(possible,range(4)));print('best life one mind could plan %.2f'%best,flush=True)
        res=[]
        for x in p.imap_unordered(run,jobs): res.append(x)
    for N in(25,400):
        for m in('none','fixed','all','nohit'):
            q=[x for x in res if x[:2]==(N,m)];k=sum((x[3] for x in q),Counter());n=sum(k.values())
            print(N,m,'life %.2f (%.2f-%.2f)'%(np.mean([x[2] for x in q]),min(x[2] for x in q),max(x[2] for x in q)),'hurts breakers %.0f%%'%(100*np.mean([x[4] for x in q])),'age %.0f'%np.mean([x[5] for x in q]),{a:'%.0f%%'%(100*b/n) for a,b in k.most_common(7)})
