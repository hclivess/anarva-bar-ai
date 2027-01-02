# How many others of theirs stand within a blast of one of their walking units, by their true places, beside what `splash` takes: blast area over the squared
# median distance to the nearest neighbour. Usage: crowd_check.py <run>...
import sys,math,statistics as st,sqlite3
import numpy as np
sys.path.insert(0,'tools'); import live
c={n:(m,s,a,r) for n,m,s,a,r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,air from unitdefs')}
for run in sys.argv[1:]:
    h=live.history(run); ks=h['kinds']
    R=(50,65,110,140); T={r:[] for r in R}; M={r:[] for r in R}
    for i,snap in enumerate(h['snaps']):
        if i%8 or h['frames'][i]<18000: continue
        for side in (0,1):
            p=np.array([(x,z) for k,x,z,*q in snap if (ks[k][0]>=4)==bool(side) and (u:=c.get(ks[k][1])) and u[1] and u[2] and not u[3]],dtype=float)
            if len(p)<12: continue
            d=np.sqrt(((p[:,None]-p[None])**2).sum(-1)); np.fill_diagonal(d,1e9); s=max(float(np.median(d.min(1))),16)
            for r in R: T[r].append((d<r).sum(1).mean()); M[r].append(max(0,math.pi*r*r/s/s-1))
    print(run,' '.join(f'blast {r}: truly {st.mean(T[r]):.1f} others, taken {st.mean(M[r]):.1f};' for r in R))
