import re,glob,random
V=['open','walls','gates','fall']; Ys=range(50,401,50); D={}
for v in V:
    for f in glob.glob(f'iso_17*_{v}.txt'):
        m=int(f.split('_')[-2]); t=open(f).read(); d={}
        for y,u,rest in re.findall(r'^REG (\d+) union (\d+) (.*)$',t,re.M):
            reg={int(a):(float(h),float(s),int(k)) for a,h,s,k in (x.split(':') for x in rest.split())}
            d[int(y)]=(int(u),reg)
        ev=dict((int(y),int(e)) for y,e in re.findall(r'^KINDS year (\d+) now \d+ ever (\d+)',t,re.M))
        if 400 in d: D[v,m]=(d,ev)
S=[m for m in range(1701,1717) if all((v,m) in D for v in V)]; print(len(S),'maps')
def per(v,m,y):
    u,r=D[v,m][0][y]; r={k:x for k,x in r.items() if all(k in D[w,m][0][y][1] and k in D[w,m][0][50][1] for w in V)}
    H=sum(x[0] for x in r.values()); n=len(r)
    return (sum(x[1] for x in r.values())/n, sum(x[2] for x in r.values())/n, u, H, D[v,m][1][y])
def luck(d):
    random.seed(1); t=abs(sum(d)); return sum(abs(sum(x*random.choice((1,-1)) for x in d))>=t-1e-9 for _ in range(20000))/20000
print('mean over regions: steps, kinds in one region, kinds in all regions together, homes, kinds ever common')
for y in Ys:
    for v in V: print(y,f'{v:6}',[round(sum(per(v,m,y)[i] for m in S)/len(S),1) for i in range(5)], end='  ')
    print()
for v in V[1:]:
    print(v,'against open, year 400, two-sided luck:',[(round(sum(per(v,m,400)[i]-per('open',m,400)[i] for m in S)/len(S),2),luck([per(v,m,400)[i]-per('open',m,400)[i] for m in S])) for i in range(5)])
