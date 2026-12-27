# only a calculation: how much better could a group live than clever people who each look after themselves? Life: ln(1+goods), as in the engine
import numpy as np
r=np.random.default_rng(1); L=lambda x:np.log1p(np.maximum(x,0))
def best(f,xs): return max(f(x) for x in xs)
for N in(25,400):
    out={}
    # 1 a dam: whatever each puts in keeps the flood from everybody's food. each has 4 pieces of a season; a piece on the own field brings 1
    def dam(e,mine=None):               # e: pieces each gives; the flood takes up to 60%, a dam with 1 piece per head halves that
        def life(own,all_): return L((4-own)*(1-.6/(1+all_*1.0)))
        return life(e if mine is None else mine,e if mine is None else e+(mine-e)/N)
    g=np.linspace(0,3,61); e=0.
    for _ in range(200): e=.7*e+.3*g[np.argmax([dam(e,m) for m in g])]
    out['a dam that protects all']=(dam(e),best(dam,g))
    # 2 fish: a stock that grows back; everybody may take
    def fish(e,mine=None):
        def stock(e): return max(0,1-e*.5)   # long run: per head effort e, stock left
        m=e if mine is None else mine; E=e+(m-e)/N
        return L((4-m)*.5+m*2*stock(E))
    g=np.linspace(0,4,81); e=1.
    for _ in range(300): e=.8*e+.2*g[np.argmax([fish(e,m) for m in g])]
    out['fish that all may take']=(fish(e),best(fish,g))
    # 3 bad luck: one harvest in four fails, each at another time
    x=np.where(r.random(200000)<.25,.2,4.); out['bad luck that hits one at a time']=(L(x).mean(),L(x.mean()))
    # 4 one way for all: which of 5 places to go to; each sees badly; whoever stays alone loses half
    a=b=0
    for _ in range(3000):
        q=2*np.exp(.5*r.normal(size=5)); see=np.log(q)+r.normal(size=(N,5)); c=see.argmax(1); n=np.bincount(c,minlength=5)
        a+=L(q[c]*(.5+.5*n[c]/N)).mean(); b+=L(q[see.mean(0).argmax()])
    out['going one way together']=(a/3000,b/3000)
    # 5 the works in the present engine
    out['works in the present engine']=(None,None)
    print(N,"people")
    for k,(p,q) in out.items():
        if p is not None: print("   %-34s each clever alone %.2f | the best together %.2f | room %+.0f%%"%(k,p,q,100*(q/p-1)))
print("   works in the present engine, by yield: 0.86 -> 1.00, room +16%, talking gets +2%")
