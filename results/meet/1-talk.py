# only a calculation: what could talking bring? People are given perfect knowledge of how the yield depends on hands; whom they hear is fixed by us.
import numpy as np
def world(r):
    return np.exp(r.uniform(np.log(3),np.log(300),3)), np.exp(r.uniform(0,np.log(6),3))
def run(N,how,rounds,share_view,r,T=60,ears=1,cost=.05):
    tot=[];best=[];agree=[]
    need,tog=world(r)
    sight=np.exp(.5*r.normal(size=N))
    usual=np.full((N,3),1/3)            # how many usually come
    for t in range(T):
        good=np.exp(.5*r.normal(size=3)); taste=np.exp(.5*r.normal(size=(N,3)))
        eye=.5*r.normal(size=(N,3))/sight[:,None]            # what each misjudges
        view=np.log(good)+eye; est=usual.copy(); w=np.ones(N)
        def choose():
            n=est*N+1
            return (np.exp(view)*taste*tog*n/(n+need)).argmax(1)
        a=choose(); used=0
        lead=np.argsort(-sight)[:max(1,N//50)]
        for k in range(rounds):
            if how=='all': est=np.bincount(a,minlength=3)[None,:].repeat(N,0)/N; v=view.mean(0)[None,:].repeat(N,0) if share_view else view
            else:
                if how=='random': j=r.integers(0,N,(N,ears))
                elif how=='one': j=np.zeros((N,ears),int)                         # all listen to one, who hears so many as fit
                elif how=='sharp': j=lead[r.integers(0,len(lead),(N,ears))]       # everybody listens to somebody sharp-eyed
                one=np.eye(3)[a]
                heard=(est[j]*.7+one[j]*.3).mean(1)
                est=.5*est+.5*heard
                v=(view+view[j].mean(1))/2 if share_view else view
            view=v; a=choose(); used+=ears*cost
        n=np.bincount(a,minlength=3)
        made=(good*tog*n/(n+need)*n).sum(); b=max(good*tog*N/(N+need)*N)
        tot.append(made/b*(1-used/4)); agree.append(n.max()/N)
        usual=.9*usual+.1*n/N
    return np.mean(tot[20:]),np.mean(agree[20:])
print("people | each alone | hears everybody (3 rounds) | random talk 1,4,16 rounds, only plans | the same, also what they see | all listen to one, 4 | listen to sharp-eyed, 4 | (part of the possible, talk time taken off)")
for N in(25,100,400,1600):
    row=[]
    for how,k,s in(('all',0,0),('all',3,0),('random',1,0),('random',4,0),('random',16,0),('random',1,1),('random',4,1),('random',16,1),('one',4,1),('sharp',4,1)):
        z=[run(N,how,k,s,np.random.default_rng(q)) for q in range(24)]
        row.append("%.2f"%np.mean([x[0] for x in z]))
    print(N,row)
