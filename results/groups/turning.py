import collections,statistics as st,sys
"""What changes in a place when a lasting word about robbers comes to stand there? python3 turning.py <files>"""
from read import *
g=collections.defaultdict(dict)
for r in rows(sys.argv[1:]):
    if r['c']==0: g[(r['w'],r['d'])][r['y']]=r
al=collections.defaultdict(list); n=0
for k,v in g.items():
    for y in sorted(v):
        if y-20 in v and v[y-20]['said']<1 and v[y]['said']>=1.9 and y+20 in v and v[y+20]['said']>=1.5 and y-40 in v and v[y-40]['said']<1:
            n+=1
            for z in range(-60,81,20):
                if y+z in v: al[z].append(v[y+z])
            break
print(n,"places where a word about robbers came to stand for good")
for z in sorted(al): G=al[z]; print("%+4d years: %4d | spread %.2f deciders/people %.2f first %.2f | robbed %.2f made %.2f hits %.2f people %.0f"%(z,len(G),st.mean(spread(r) for r in G),st.mean(r['dec']/r['n'] for r in G),st.mean(r['first'][1] for r in G),st.mean(r['took'] for r in G),st.mean(r['made'] for r in G),st.mean(r['hits'] for r in G),st.mean(r['n'] for r in G)))
