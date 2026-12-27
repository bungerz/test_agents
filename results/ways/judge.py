import csv,glob,os,sys
S='growth/'
def rd(m,t,w):
    p=f'{S}{m}-{t}-{w}.csv'
    if not os.path.exists(p): return None
    return [{k:float(v) for k,v in r.items()} for r in csv.DictReader(open(p))]
def av(v): return sum(v)/len(v) if v else 0
W=range(101,121)
a=b=c=0; alive=0
print('world: people yr10/100/200/400 | last third: camp apart strangers robbed | on_others middle last | best decade strangers')
for w in W:
    r=rd('camps',1,w)
    if not r: continue
    g=lambda y:next((int(x['people']) for x in r if x['year']==y),0)
    L=[x for x in r if x['year']>270 ]; M=[x for x in r if 140<=x['year']<=270]
    camp,ap,st,ro=[av([x[k] for x in L]) for k in('camp','apart','strangers','robbed')]
    left=g(400); ok=left>=20
    m,l=sum(x['on_others'] for x in M),sum(x['on_others'] for x in L)
    p1=ok and camp>=.25 and ap>=.3; p2=ok and st>=.1; p3=m>=1 and l>=1 and l>=.5*m
    a+=p1;b+=p2;c+=p3; alive+=left>=20
    print(w,g(10),g(100),g(200),g(400),f'| {camp:.2f} {ap:.2f} {st:.2f} {ro:.2f} | {m:.0f} {l:.0f} | {max(x["strangers"] for x in r):.2f}',p1,p2,p3)
print('pass of 20:',a,b,c,'alive>=20:',alive)
print('worlds in which strangers ever >=10% in a decade:',sum(max(x['strangers'] for x in rd('camps',1,w))>=.1 for w in W), ' camp>=25% and apart>=30% in year 50:',sum(any(x['year']==50 and x['camp']>=.25 and x['apart']>=.3 for x in rd('camps',1,w)) for w in W))
for m in ['camps','nowider','nojoin','alone','notake']:
    v=[(w,rd(m,1,w)) for w in W]; v=[(w,r) for w,r in v if r]
    if not v: continue
    H=[[x for x in r if x['year']<=100] for _,r in v]
    e=[next((x for x in h if x['year']==100),{'people':0,'camp':0,'apart':0,'strangers':0,'robbed':0}) for h in H]
    q=sorted(x['people'] for x in e)
    print(f"{m:8} n={len(v)} year 100: people mean {av(q):.0f} median {q[len(q)//2]:.0f} died out {sum(x<20 for x in q)} | camp {av([x['camp'] for x in e]):.2f} apart {av([x['apart'] for x in e]):.2f} strangers {av([x['strangers'] for x in e]):.3f} robbed {av([x['robbed'] for x in e]):.2f} | new on others in 100 y {av([sum(x['on_others'] for x in h) for h in H]):.0f} rooted@100 {av([x.get('rooted',0) for x in e]):.0f} loop {av([x.get('loop',0) for x in e]):.0f} kinds {av([x.get('kinds',0) for x in e]):.0f}")
for w in (101,102,103,104):
    r=rd('camps',10,w); s=rd('camps',1,w)
    if r: print('x10',w,'people',int(r[-1]['people']),'year',int(r[-1]['year']),'on others',sum(x['on_others'] for x in r),'vs',sum(x['on_others'] for x in s if x['year']<=100),'rooted',r[-1]['rooted'],'strangers',r[-1]['strangers'],'robbed',r[-1]['robbed'],'loop',r[-1]['loop'],[x['loop'] for x in s if x['year']==100],'kinds',r[-1]['kinds'],[x['kinds'] for x in s if x['year']==100])
print('paired 101-110, year 100: people, strangers  camps | notake')
import statistics as st
P=[]
for w in range(101,111):
    f=lambda m:next(({**x} for x in rd(m,1,w) if x['year']==100),{'people':0,'strangers':0})
    x,y=f('camps'),f('notake'); P.append((x['people'],y['people'],y['strangers'])); print(w,int(x['people']),f"{x['strangers']:.2f}",'|',int(y['people']),f"{y['strangers']:.2f}")
print(st.mean(p[0] for p in P),st.mean(p[1] for p in P),sum(p[2]>=.1 for p in P))
for m in ('nowider','nojoin','alone'):
    print(m,'more people than camps in',sum(next((x['people'] for x in rd(m,1,w) if x['year']==100),0)>next((x['people'] for x in rd('camps',1,w) if x['year']==100),0) for w in range(101,121)),'of 20')
