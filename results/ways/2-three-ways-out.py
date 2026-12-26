import random, math, multiprocessing as mp
G=8;K=8;U=0.5;sq=math.sqrt
def run(a):
    (differ,care,scenes),seed=a
    R=random.Random(seed);N=60;C=10;T=900
    y=[[math.exp(R.gauss(0,.6)) if differ else 1. for _ in range(G)] for _ in range(N)]
    sl=[list(range(G)) for _ in range(N)];sc=[[] for _ in range(N)];c=[R.random() for _ in range(N)]
    tr=[dict() for _ in range(N)];avg=[5.]*N;trial=[None]*N;log=[]
    def put(L,w):
        if w not in L:
            if len(L)>=6: L.pop(R.randrange(len(L)))
            L.append(w)
    for t in range(T):
        x=[]
        for p in range(N):
            v=[0]*G
            for s in sl[p]:v[s]+=1
            x.append([(k-.5)*y[p][g] if k else 0. for g,k in enumerate(v)])
        inn=out=0.;tot=sum(map(sum,x))
        for r in range(10):
            for A in range(N):
                same=R.random()<.6
                if same: B=A//C*C+R.randrange(C)
                else: B=R.randrange(N)
                if A==B: continue
                same=A//C==B//C
                xa,xb=x[A],x[B]
                # a gift out of care: only between people of one camp
                if care and same:
                    bg=-1;bv=0.
                    for g in range(G):
                        if xa[g]>=U:
                            v=care*(sq(xb[g]+U)-sq(xb[g]))-(sq(xa[g])-sq(xa[g]-U))
                            if v>bv:bv=v;bg=g
                    if bg>=0: xa[bg]-=U;xb[bg]+=U;inn+=U
                    continue
                if not scenes: continue
                su=tr[A].get(B,.5);best=None;bv=0.
                for g,h in sc[A]:
                    if g!=h and xa[g]>=U:
                        v=su*(sq(xa[h]+U)-sq(xa[h]))-(sq(xa[g])-sq(xa[g]-U))
                        if v>bv:bv=v;best=(g,h)
                if not best: continue
                g,h=best;xa[g]-=U;gain=sq(xb[g]+U)-sq(xb[g]);xb[g]+=U;out+=U;done=False
                for g2,h2 in sc[B]:
                    if g2==g and h2!=g and xb[h2]>=U and R.random()<c[B] and gain>sq(xb[h2])-sq(xb[h2]-U):
                        xb[h2]-=U;xa[h2]+=U;out+=U;done=h2==h;break
                tr[A][B]=su+.3*((1. if done else 0.)-su)
        f=[sum(map(sq,v)) for v in x]
        for p in range(N):
            avg[p]+=.2*(f[p]-avg[p])
            if trial[p]:
                old,base,end=trial[p]
                if t>=end:
                    if avg[p]<base: sl[p],sc[p],c[p]=old[0][:],old[1][:],old[2]
                    trial[p]=None
            elif R.random()<.1:
                trial[p]=((sl[p][:],sc[p][:],c[p]),avg[p],t+10)
                q=p//C*C+R.randrange(C) if R.random()<.6 else R.randrange(N);k=R.random()
                if R.random()<.5 and avg[q]>avg[p]:
                    if k<.3: sl[p]=sl[q][:]
                    elif k<.8:
                        if sc[q]: put(sc[p],R.choice(sc[q]))
                    else:c[p]=c[q]
                elif k<.5: sl[p][R.randrange(K)]=R.choice(sl[p]) if R.random()<.5 else R.randrange(G)
                elif k<.85: put(sc[p],(R.randrange(G),R.randrange(G)))
                else:c[p]=R.random()
        if t in(20,300,899): log.append((inn/tot,out/tot,sum(f)/N,sum(len(set(s)) for s in sl)/N))
    return a,log
V={'start: each for himself':(0,0,1),'people/places differ':(1,0,1),'camp that cares':(0,.5,1),'cares + differ':(1,.5,1),'cares + differ, no scenes':(1,.5,0)}
with mp.Pool(4) as P: res=P.map(run,[(v,s) for s in range(3) for v in V.values()],chunksize=1)
for n,v in V.items():
    print(n)
    for a,l in res:
        if a[0]==v: print('   ',' | '.join('camp %.2f outside %.2f felt %.2f kinds %.1f'%z for z in l))
