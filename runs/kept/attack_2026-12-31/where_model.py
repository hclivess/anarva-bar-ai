"""What of their fighters' metal is at a place now, by what we last saw, under three readings of where an unseen one is; against the truth. Sight and radar of ours by reach alone (no hills, no jammers).
Places: the goals our parties were sent at, at the second they were sent. args: runs"""
import re,sys,sqlite3
import numpy as np
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
EYES='eyes' in sys.argv
ud={n:(m,ar,bu,sp or 0,(s or 0) if EYES else max(s or 0,r or 0)) for n,m,ar,bu,sp,s,r in db.execute('select name,cost_m,armed,builder,speed,sight,radar from unitdefs')}
R=1200.; STEP=150
def tracks(us,f1):
    N=f1//STEP+1; X=np.full((len(us),N,2),np.nan)
    for i,u in enumerate(us):
        A=np.array([p[:3] for p in u[3]],float); g=np.arange(N)*STEP; ok=(g>=A[0,0])&(g<=A[-1,0])
        X[i,ok,0]=np.interp(g[ok],A[:,0],A[:,1]); X[i,ok,1]=np.interp(g[ok],A[:,0],A[:,2])
    return X
ALL=[]; TAU=[]
for run in [a for a in sys.argv[1:] if a!='eyes']:
    U,D,last,H=watch.track(run); last=int(last)
    E=[u for u in U.values() if not u[0] and u[3] and ud.get(u[2],(0,0,0))[1] and not ud[u[2]][2] and not u[2].endswith('com')]
    O=[u for u in U.values() if u[0] and u[3] and u[2] in ud]
    XE,XO=tracks(E,last),tracks(O,last); so=np.array([ud[u[2]][4] for u in O]); me=np.array([ud[u[2]][0] for u in E]); sp=np.array([ud[u[2]][3] for u in E])
    B={}; f=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)<4: f=int(re.search(r'\d+',l)[0]); B[f]=[]
        elif int(c[0])<4 and float(c[6])>=100 and c[1] in ud and ud[c[1]][3]==0: B[f].append((float(c[3]),float(c[4]),ud[c[1]][4]))
    bk=np.array(sorted(B)); N=XE.shape[1]; seen=np.full(len(E),-1); pos=np.zeros((len(E),2)); K=[]
    goals={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) sent n=(\d+) of \d+ to \(([\d.]+),([\d.]+)\)',l)
        if m and int(m[2])>=3: goals.setdefault(int(m[1])//STEP,[]).append((float(m[3]),float(m[4])))
    for t in range(N):
        al=~np.isnan(XE[:,t,0]); lo=~np.isnan(XO[:,t,0]); S=np.column_stack([XO[lo,t],so[lo]])
        b=B[int(bk[max(0,np.searchsorted(bk,t*STEP,'right')-1)])]
        if b: S=np.vstack([S,np.array(b)])
        i=np.nonzero(al)[0]
        if len(i) and len(S):
            d=np.hypot(XE[i,t,0][:,None]-S[:,0],XE[i,t,1][:,None]-S[:,1]); v=i[(d<=S[:,2]).any(1)]
            old=v[(seen[v]>=0)&(seen[v]<t-1)]
            for e in old: T=(t-seen[e])*STEP/30; TAU.append((np.hypot(*(XE[e,t]-pos[e]))/max(sp[e],1),T))
            seen[v]=t; pos[v]=XE[v,t]
        for x,z in goals.get(t,[]):
            k=al&(seen>=0); true=me[al][np.hypot(XE[al,t,0]-x,XE[al,t,1]-z)<=R].sum(); T=(t-seen[k])*STEP/30; d=np.hypot(pos[k,0]-x,pos[k,1]-z)
            def est(u): w=np.where(u>R,(R/np.maximum(u,1))**2,1.)*(d<=R+u); return (w*me[k]).sum()
            ALL.append((true,est(sp[k]*T),est(np.minimum(sp[k]*T,sp[k]*np.sqrt(T*20))),est(0*T),me[al&(seen<0)].sum()))
A=np.array(ALL); print('goals',len(A),'| true metal there, median',np.median(A[:,0]).round(),'mean',A[:,0].mean().round(),'| never seen at all, mean',A[:,4].mean().round())
for i,n in((1,'speed x time (now)'),(2,'sqrt, 20 s'),(3,'where last seen')):
    r=(A[:,i]+100)/(A[:,0]+100); print(f'{n}: mean {A[:,i].mean():.0f}, sum x{A[:,i].sum()/A[:,0].sum():.2f}, median ratio {np.median(r):.2f}, within half to twice {((r>.5)&(r<2)).mean():.0%}, mean miss {abs(A[:,i]-A[:,0]).mean():.0f}')
q=np.array(TAU); print('seen again',len(q),'| 2 x mean of (gone/speed)^2 / T by T:',[(a,b,round(2*np.mean(q[(q[:,1]>=a)&(q[:,1]<b),0]**2/q[(q[:,1]>=a)&(q[:,1]<b),1]),1)) for a,b in((10,30),(30,60),(60,120),(120,300),(300,900)) if ((q[:,1]>=a)&(q[:,1]<b)).any()])
