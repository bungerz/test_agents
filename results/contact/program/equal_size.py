exec(open('iso.py').read().split("print(len(S)")[0])
import math,random
S=range(1701,1717); random.seed(2)
# same number of homes in the region: compare regions of the same map-year class
def rows(v): return [(m,y,math.log(x[0]),x[1],x[2]) for m in S for y in range(200,401,50) for x in D[v,m][0][y][1].values() if x[0]>=20]
R={v:rows(v) for v in V}
edges=[20,50,100,200,400,800,1600]
print('regions by number of homes, years 200 to 400: steps / kinds in use (number of regions)')
for a,b in zip(edges,edges[1:]):
    print(f'{a}-{b}',{v:(lambda q:(round(sum(x[3] for x in q)/len(q),1),round(sum(x[4] for x in q)/len(q),1),len(q)) if q else None)([x for x in R[v] if math.log(a)<=x[2]<math.log(b)]) for v in V[:3]})
# difference at equal size, by map (each map one vote)
def eq(v):
    import collections
    d=[]
    for m in S:
        num=0;wt=0
        for a,b in zip(edges,edges[1:]):
            p=[x[3] for x in R[v] if x[0]==m and math.log(a)<=x[2]<math.log(b)]; q=[x[3] for x in R['open'] if math.log(a)<=x[2]<math.log(b) and x[0]==m]
            if p and q: w=min(len(p),len(q)); num+=w*(sum(p)/len(p)-sum(q)/len(q)); wt+=w
        if wt: d.append(num/wt)
    return d
for v in ('walls','gates'):
    d=eq(v); t=abs(sum(d)); print(v,'at equal number of homes:',round(sum(d)/len(d),2),'steps,',len(d),'maps, luck',sum(abs(sum(x*random.choice((1,-1)) for x in d))>=t-1e-9 for _ in range(20000))/20000)
