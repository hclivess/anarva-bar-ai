# Where do fighters die, ours and BARb's, and among how many? At each fighter's death (from 15:00): the metal of both sides' finished fighters and armed buildings
# within 1,200 of it in the last look (every 150 frames, so up to 5 s old). By metal lost. Usage: where_lost.py <run>...
import sys,bisect,sqlite3
import numpy as np
sys.path.insert(0,'tools'); import live,watch
C={n:(m,s,a,f,st) for n,m,s,a,f,st in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,air,static from unitdefs')}
fit=lambda k:k in C and C[k][1] and C[k][2] and not C[k][3] and 'com' not in k[3:6]
tow=lambda k:k in C and C[k][2] and not C[k][1]
Z=[[],[]]
for run in sys.argv[1:]:
    h=live.history(run); ks=h['kinds']; fr=h['frames']; S={}
    def snap(i):
        if i not in S:
            S.clear(); S[i]=np.array([(x,z,ks[k][0]>=4,C[ks[k][1]][0]*fit(ks[k][1]),C[ks[k][1]][0]*bool(tow(ks[k][1]))) for k,x,z,hp,bt,*_ in h['snaps'][i] if bt>=100 and (fit(ks[k][1]) or tow(ks[k][1]))],float).reshape(-1,5)
        return S[i]
    for d in watch.track(run)[1]:
        if d[0]<27000 or not fit(d[4]) or d[9] not in C: continue
        i=bisect.bisect_left(fr,d[0])-1
        if i<0: continue
        a=snap(i); a=a[np.hypot(a[:,0]-d[5],a[:,1]-d[6])<1200]; own=a[:,2]==(0 if d[2] else 1)
        Z[0 if d[2] else 1].append((C[d[4]][0],a[own,3].sum(),a[~own,3].sum(),a[own,4].sum(),a[~own,4].sum(),bool(tow(d[9]))))
for n,z in zip(('ours','BARb'),Z):
    z=np.array(z,float); w=z[:,0]; W=w.sum(); r=(z[:,1]+1)/(z[:,2]+1)
    p=lambda m:f'{w[m].sum()/W:.0%}'
    print(f'{n}: {len(z)} deaths, {W:,.0f} metal | own fighters near under half of theirs {p(r<.5)}, half to even {p((r>=.5)&(r<1))}, even to twice {p((r>=1)&(r<2))}, over twice {p(r>=2)} | enemy towers near {p(z[:,4]>0)}, own towers near {p(z[:,3]>0)}, killed by a tower {p(z[:,5]>0)} | mean near: own {np.average(z[:,1],weights=w):,.0f}, theirs {np.average(z[:,2],weights=w):,.0f}, own towers {np.average(z[:,3],weights=w):,.0f}, their towers {np.average(z[:,4],weights=w):,.0f}')
