"""earns.py <library> <brain or -> <rounds> : what each kind of deed brings, by the measure of the raising (lines.py): how much better than hoped it went for oneself and one's own after it. To see whether what one hopes people will find is there to be found."""
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from exam import *; import importlib; R = importlib.import_module("raise")
torch.set_num_threads(1); torch.manual_seed(int(os.environ.get("LUCK",5))); lib,path,rounds=sys.argv[1],sys.argv[2],int(sys.argv[3]); b=Brain(); d=torch.load(path) if path!="-" else {}; b.load_state_dict(d.get("brain",b.state_dict())); l=Countries(lib,12,48,70_000_000+1_000_000*int(os.environ.get("LUCK",5)),moments=192*15,comes=1); r=R.Raising(b,l,quick=lib); tries=float(os.environ.get("TRIES",0)); plain=r.heads.decides
def by_luck(o,peeks=False):
    """Now and then somebody does just anything, only to see what it would bring."""
    c,q,lp,h=plain(o,peeks) if peeks else plain(o); n=torch.from_numpy(o["ideas"]); w=(torch.rand(len(c))<tries)&(n>0); return torch.where(w,(torch.rand(len(c))*n).long()+1,c),q,lp,h
r.heads.decides=by_luck
r.fate.load_state_dict(d.get("fate",r.fate.state_dict())); A={}; std=[]
for n in range(rounds):
    L,M,s=r.lives()
    if n<6: continue
    first=torch.cumsum(L["ideas"],0)-L["ideas"]; c=L["choice"]; w=(c>0).nonzero()[:,0]; x=L["looks"][first[w]+c[w]-1]; a=L["adv"][w]; std.append(float(L["adv"].std())); hungry=L["felt"][w,0]
    verb=x[:,:4].argmax(1); to=x[:,4:15].argmax(1); food=x[:,35]>0
    own=x[:,64]>0; for_small=(verb==2)&(to==7)&(x[:,47]>0)&food
    for name,m in dict(own_small=for_small&own, own_small_hungry=for_small&own&(x[:,61]>0.4), others_small=for_small&~own, others_small_hungry=for_small&~own&(x[:,61]>0.4), own_older=(verb==2)&(to==7)&(x[:,47]==0)&food&own, eats=(verb==2)&(to==0), gives_small=(verb==2)&(to==7)&(x[:,40]<0.25)&(x[:,46]>0.8)&food, gives_small_hungry=(verb==2)&(to==7)&(x[:,40]<0.25)&(x[:,44]>0.5)&(x[:,46]>0.8)&food, gives_small_other=(verb==2)&(to==7)&(x[:,47]>0)&(x[:,46]<0.5)&food, gives_others=(verb==2)&(to==7)&(x[:,40]>=0.25), gathers=(verb==1)&(to==9), goes=(verb==0), carries=(verb==1)&(to==7)).items(): A.setdefault(name,[]).append(a[m])
print("spread",np.mean(std))
for k,v in A.items(): v=torch.cat(v); print(f"{k:>20} {len(v):>7} {v.mean():+.4f} ± {v.std()/max(len(v),1)**.5:.4f}")
