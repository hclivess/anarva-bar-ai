# How a kind is used by each side: over its looks with a foe's fighter or armed building within 1.3 of its reach: standing or walking, its order, where the nearest foe is, its health at the start
import sys,collections,sqlite3,bisect
import numpy as np
sys.path.insert(0,'tools'); import live,watch
C={n:(m,s,a,r) for n,m,s,a,r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,range from unitdefs')}
kind=sys.argv[1]; W=C[kind][3]; A={0:collections.Counter(),1:collections.Counter()}; Dn={0:[],1:[]}; Lf={0:[],1:[]}
for run in sys.argv[2:]:
    U,D=watch.track(run)[:2]; at={0:collections.defaultdict(list),1:collections.defaultdict(list)}; dead={(d[1]):d[0] for d in D}
    for i,u in U.items():
        if u[2] in C and C[u[2]][2]:
            for q in u[3]: at[0 if u[0] else 1][q[0]].append((q[1],q[2]))
    at={s:{f:np.array(v) for f,v in a.items()} for s,a in at.items()}
    for i,u in U.items():
        if u[2]!=kind: continue
        s=0 if u[0] else 1; first=None
        for a,b in zip(u[3],u[3][1:]):
            e=at[1-s].get(a[0])
            if e is None: continue
            d=np.hypot(e[:,0]-a[1],e[:,1]-a[2]).min()
            if d>1.3*W: continue
            first=first or a[0]; step=((a[1]-b[1])**2+(a[2]-b[2])**2)**.5
            A[s]['n']+=1; A[s]['stands']+=step<8; A[s]['foe inside half reach']+=d<W/2; A[s]['foe at the edge 0.8-1.0']+=.8*W<d<=W; A[s]['none in reach']+=d>W; A[s]['order '+str(a[4])]+=1; A[s]['hp under half']+=a[3]<50
        if first and i in dead: Lf[s].append((dead[i]-first)/30)
for s in (0,1):
    n=max(A[s]['n'],1); print(('ours','BARb')[s],A[s]['n'],'looks;',', '.join(f'{k} {v/n:.0%}' for k,v in A[s].most_common(10) if k!='n'),'| seconds from first contact to death, median',np.median(Lf[s]) if Lf[s] else None,len(Lf[s]))
