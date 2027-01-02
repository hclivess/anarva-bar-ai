# Does an army of one kind trade worse? Each side of each 4v4 every 5 minutes from 15:00: the share of its fighting metal in its largest kind, the two armies'
# ratio, and what it killed for each metal it lost in the next 5 minutes (fighters only, true places and deaths). Least squares in logs. Usage: one_kind.py <run>...
import sys,math,collections,sqlite3
import numpy as np
sys.path.insert(0,'tools'); import live,watch
C={n:(m,s,a,f,b) for n,m,s,a,f,b in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,air,builder from unitdefs')}
fit=lambda k:k in C and C[k][1] and C[k][2] and not C[k][4] and 'com' not in k[3:6]
R=[]
for run in sys.argv[1:]:
    h=live.history(run); ks=h['kinds']; fr=h['frames']; D=watch.track(run)[1]
    for T in range(15,200,5):
        i=next((i for i,f in enumerate(fr) if f>=T*1800),None)
        if i is None or fr[-1]<(T+5)*1800: break
        A=[collections.Counter(),collections.Counter()]
        for k,x,z,hp,bt,*_ in h['snaps'][i]:
            if fit(ks[k][1]) and bt>=100: A[ks[k][0]>=4][ks[k][1]]+=C[ks[k][1]][0]
        L=[0,0]
        for d in D:
            if T*1800<=d[0]<(T+5)*1800 and fit(d[4]) and (d[9] in C): L[0 if d[2] else 1]+=C[d[4]][0]
        t=[sum(a.values()) for a in A]
        if min(t)<5000 or min(L)<1500: continue
        for s in (0,1):
            k,m=A[s].most_common(1)[0]; slow=sum(v for q,v in A[s].items() if C[q][0]>=1000)/t[s]
            R.append((math.log(L[1-s]/L[s]),math.log(t[s]/t[1-s]),m/t[s],slow,s,run,T,k))
y=np.array([r[0] for r in R]); X=np.array([[1,r[1],r[2],r[3],r[4]] for r in R],float)
b,res,_,_=np.linalg.lstsq(X,y,rcond=None); e=y-X@b; se=np.sqrt(np.diag(np.linalg.inv(X.T@X))*(e@e)/(len(y)-5))
print(len(R),'side-looks;',' '.join(f'{n} {v:+.2f}+-{1.96*q:.2f}' for n,v,q in zip(('const','army ratio','largest kind share','share in units over 1000','BARb'),b,se)))
for lo,hi in ((0,.2),(.2,.3),(.3,.45),(.45,1)):
    for s in (0,1):
        q=[(r,ee) for r,ee in zip(R,y-X[:,[0,1]]@b[[0,1]]) if lo<=r[2]<hi and r[4]==s]
        if q: print(f'  largest kind {lo:.0%}-{hi:.0%} {"BARb" if s else "ours"}: {len(q)} looks, kills a metal lost {math.exp(np.mean([r[0] for r,_ in q])):.2f}, army ratio {math.exp(np.mean([r[1] for r,_ in q])):.2f}')
print(collections.Counter(live.hum(r[7]) for r in R if r[2]>=.45).most_common(8))
