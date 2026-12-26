import random, math, multiprocessing as mp, statistics as st
G=8;K=8;U=0.25
def felt(x): return sum(math.sqrt(v) for v in x)
def make(sl):
    c=[0]*G
    for s in sl:c[s]+=1
    return [k-0.5 if k else 0. for k in c]
def run(a):
    mode,seed=a
    R=random.Random(seed);N=100;T=2500
    # everybody starts making a bit of everything, no habits with others
    sl=[list(range(G)) for _ in range(N)]
    st_=[[] for _ in range(N)]   # start: (give g, expect h)
    an=[[] for _ in range(N)]    # answer: (when handed g, hand h)
    c=[R.random() for _ in range(N)]
    tr=[dict() for _ in range(N)]
    avg=[5.6]*N; trial=[None]*N
    log=[]
    def rs(): return (R.randrange(G),R.randrange(G))
    def snap(p): return (sl[p][:],st_[p][:],an[p][:],c[p])
    def put(L,w):
        if w not in L:
            if len(L)>=6: L.pop(R.randrange(len(L)))
            L.append(w)
    for t in range(T):
        x=[make(sl[p]) for p in range(N)]; got=[0.]*N
        for r in range(8):
            o=list(range(N));R.shuffle(o)
            for i in range(0,N-1,2):
                A,B=o[i],o[i+1]
                for A,B in ((A,B),(B,A)):
                    xa,xb=x[A],x[B];su=tr[A].get(B,0.5);best=None;bv=0.
                    for g,h in st_[A]:
                        if g!=h and xa[g]>=U:
                            v=su*(math.sqrt(xa[h]+U)-math.sqrt(xa[h]))-(math.sqrt(xa[g])-math.sqrt(xa[g]-U))
                            if v>bv: bv=v;best=(g,h)
                    if not best: continue
                    g,h=best
                    xa[g]-=U;gain=math.sqrt(xb[g]+U)-math.sqrt(xb[g]);xb[g]+=U;got[B]+=U
                    done=False
                    for g2,h2 in an[B]:
                        if g2==g and h2!=g and xb[h2]>=U and R.random()<c[B] and gain>math.sqrt(xb[h2])-math.sqrt(xb[h2]-U):
                            xb[h2]-=U;xa[h2]+=U;got[A]+=U;done=(h2==h);break
                    tr[A][B]=su+0.3*((1. if done else 0.)-su)
        f=[felt(x[p]) for p in range(N)]
        for p in range(N): avg[p]+=0.2*(f[p]-avg[p])
        for p in range(N):
            if trial[p]:
                old,base,end=trial[p]
                if t>=end:
                    if avg[p]<base: sl[p],st_[p],an[p],c[p]=old[0][:],old[1][:],old[2][:],old[3]
                    trial[p]=None
            elif R.random()<0.1:
                trial[p]=(snap(p),avg[p],t+10)
                q=R.randrange(N)
                if mode!='alone' and R.random()<0.7 and avg[q]>avg[p]:
                    k=R.random()
                    if k<.3: sl[p]=sl[q][:]
                    elif k<.8:
                        if mode=='whole':
                            L=st_[q]+an[q]
                            if L: w=R.choice(L);put(st_[p],w);put(an[p],w)
                        else:
                            s,d=(st_[q],st_[p]) if R.random()<.5 else (an[q],an[p])
                            if s: put(d,R.choice(s))
                    else: c[p]=c[q]
                else:
                    k=R.random()
                    if k<.4: sl[p][R.randrange(K)]=R.choice(sl[p]) if R.random()<.5 else R.randrange(G)
                    elif k<.8:
                        w=rs()
                        if mode=='whole': put(st_[p],w);put(an[p],w)
                        elif R.random()<.5: put(st_[p],w)
                        else: put(an[p],w)
                    else: c[p]=R.random()
        if t%500==499:
            log.append((round(sum(got)/(N*4+0.),3), round(sum(f)/N,2), round(sum(len(set(s)) for s in sl)/N,1), round(sum(c)/N,2)))
        # a death now and then: a child takes over the ways of one parent, trust forgotten
        if R.random()<0.5:
            p=R.randrange(N);q=R.randrange(N)
            sl[p],st_[p],an[p],c[p]=sl[q][:],st_[q][:],an[q][:],c[q];tr[p]={};trial[p]=None;avg[p]=avg[q]
            for z in tr: z.pop(p,None)
    return mode,seed,log
print("self-sufficient 5.66, best possible %.2f"%(8*math.sqrt(7.5/8)))
with mp.Pool(4) as P:
    res=P.map(run,[(m,s) for s in range(4) for m in ('alone','parts','whole')],chunksize=1)
for m in ('alone','parts','whole'):
    for r in res:
        if r[0]==m: print(m,r[1],' | '.join('from others %.2f felt %.2f kinds made %.1f finish %.2f'%l for l in r[2][::2]))
