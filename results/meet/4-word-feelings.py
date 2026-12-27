import numpy as np
from multiprocessing import Pool
from collections import Counter
E=4.;K=.55
def grow(s,r,e): return np.clip(s+r*s*(1-s)-K*e*s*.5,.02,1)
def goods(e,s): return (E-e)*.5+2*e*s
def longrun(d,r,th):            # what would life be if all kept to it for long, given how fast one believes fish grow
    if d is None: e=np.full_like(r,4.);s=np.maximum(.25,1-K*.5*e/r);e=np.where(s<=.25,(1-.25)*r/(K*.5),4.)
    elif d[1]=='none': e=np.full_like(r,d[0]);s=1-K*.5*e/r;b=s<.25;s=np.where(b,.25,s);e=np.where(b,np.minimum(e,(.75)*r/(K*.5)),e)
    else: g=th*1.5;s=1/(1+K*.5*g/r);e=np.minimum(4,g*s)
    return np.log1p(goods(e,s))
def run(a):
    F,seed=a;N=100;r=np.random.default_rng(seed);C=30
    shame=.3*r.random((C,N)) if 'S' in F else np.zeros((C,N))
    even=.6*r.random((C,N)) if 'E' in F else np.zeros((C,N))      # hurt when treated worse
    care=.6*r.random((C,N)) if 'C' in F else np.zeros((C,N))      # feels with others
    sight=np.exp(.6*r.normal(size=(C,N)));thumb=np.exp(.6*r.normal(size=(C,N)))*1.2;greed=r.random((C,N))**2*.6
    bel=.6*np.exp(.4*r.normal(size=(C,N)))
    strong=r.random((C,N));old=r.random((C,N));anger=r.random((C,N))*.6
    S=np.full(C,.8);W=np.zeros(C);deal=[None]*C;val=[{} for _ in range(C)];late=[];kinds=Counter();since=np.zeros(C);bk=[]
    say='W' in F;who_=['none','sharp','strong','old','any']
    def new(c):
        d=deal[c];x=r.random();o=r.integers(C)
        if d is None or x<.3:
            if deal[o] is not None and x<.5: return deal[o]
            return (round(float(r.random()*4),1),str(r.choice(who_)) if say else 'none',int(r.choice([1,3,9,27])),float(r.choice([0,.5,1.5])),float(r.choice([.5,.75,.95])))
        if x<.55 and deal[o] is not None: return deal[o]
        d=list(d);k=r.integers(5)
        if k==0:d[0]=round(float(np.clip(d[0]+.5*r.normal(),0,4)),1)
        if k==1 and say:d[1]=str(r.choice(who_))
        if k==2:d[2]=int(r.choice([1,3,9,27]))
        if k==3:d[3]=float(r.choice([0,.5,1.5]))
        if k==4:d[4]=float(r.choice([.5,.75,.95]))
        return tuple(d)
    T=700
    for t in range(T):
        for c in range(C):
            W[c]=.95*W[c]+.31*.5*r.normal();s=S[c];d=deal[c];free=E if 2*s>.5 else 0.
            e=np.full(N,free);cost=0.;lead=None;pain=0;brk=np.zeros(N,bool)
            if d is not None:
                lim,who,k,hurt,q=d;k=min(k,N)
                if who!='none':
                    key={'sharp':sight[c],'strong':strong[c],'old':old[c],'any':None}[who]
                    lead=np.argpartition(-key,k-1)[:k] if key is not None else r.integers(0,N,k)
                    see=s*np.exp(.4*r.normal(size=k)/sight[c,lead])
                    lim=float(np.clip(np.median(thumb[c,lead]*see*1.5),0,E))
                    part=float(np.median(np.maximum(0,greed[c,lead]-care[c,lead]-shame[c,lead])));cost=.01*k
                caught=.6*(anger[c]>.15).mean() if hurt>0 else 0
                tempt=np.log1p(goods(free,s))-np.log1p(goods(min(lim,free),s))
                brk=tempt*np.exp(.5*r.normal(size=N))>caught*hurt+shame[c]+.3*care[c]
                e=np.where(brk,free,min(lim,free));h=brk&(r.random(N)<caught)
                pain=h*hurt+(.1*brk.mean() if hurt>0 else 0)*(anger[c]>.15)
            g=goods(e,s)*(1-cost/4)
            if lead is not None:
                tax=np.where(brk,0,part)*g;g=g-tax;np.add.at(g,lead,tax.sum()/len(lead))
            life=np.log1p(np.maximum(g,0))-pain
            felt=life-even[c]*np.maximum(0,life.mean()+life.std()-life)*(life.std()>.02)+care[c]*life.mean()
            S[c]=grow(s,.6*np.exp(W[c]),e.mean());v=val[c];m=v.get(d);med=np.median(felt)
            v[d]=(med,felt.copy(),1) if m is None else (m[0]+.08*(med-m[0]),m[1]+.08*(felt-m[1]),m[2]+1)
            x=r.random(N)<.01
            if x.any():
                n=x.sum();sight[c,x]=np.exp(.6*r.normal(size=n));greed[c,x]=r.random(n)**2*.6;strong[c,x]=r.random(n);thumb[c,x]=thumb[c,r.integers(0,N,n)]*np.exp(.15*r.normal(size=n))
            if t>=450: late.append(life.mean());bk.append(brk.mean())
            if d is not None or F!='':
              if v[d][2]>12 and r.random()<.12:
                p=new(c)
                if p!=d:
                    mine=v[d][1]
                    if p in v: exp=v[p][1]
                    elif 'T' in F: exp=mine+longrun(p,bel[c],thumb[c].mean())-longrun(d,bel[c],thumb[c].mean())+.05*r.normal(size=N)
                    else:
                        o=[val[j][p][0] for j in range(C) if deal[j]==p and p in val[j]]
                        exp=(np.mean(o) if o else np.median(mine))+.25*r.normal(size=N)
                    if (exp>mine).mean()>=(d[4] if d else .5): since[c]=t;deal[c]=p;v.pop(p,None)
                if len(v)>12: v.pop(next(k for k in v if k!=deal[c]))
    for d in deal: kinds['nothing' if d is None else 'fixed amount' if d[1]=='none' else f'{d[1]} {"1" if d[2]==1 else "few" if d[2]<20 else "many"}']+=1
    return F,np.mean(late),np.mean(bk),kinds,np.mean([d is not None and d[3]>0 for d in deal])
if __name__=='__main__':
    names={'':'nothing agreed','A':'agreements, selfish','AT':'+ thinks ahead','ASEC':'+ feelings','ATSEC':'+ feelings + thinks ahead','ATSECW':'... and may let somebody say how much','ATW':'the same without feelings'}
    jobs=[(F,s) for F in names for s in(1,2,3)]
    with Pool(4) as p: res=p.map(run,jobs,chunksize=1)
    print('possible about 1.28')
    for F in names:
        q=[x for x in res if x[0]==F];k=sum((x[3] for x in q),Counter());n=sum(k.values())
        print('%-40s life %.3f (%.3f-%.3f) break it %2.0f%% hurt breakers %2.0f%%'%(names[F],np.mean([x[1] for x in q]),min(x[1] for x in q),max(x[1] for x in q),100*np.mean([x[2] for x in q]),100*np.mean([x[4] for x in q])),{a:'%.0f%%'%(100*b/n) for a,b in k.most_common(6)})
