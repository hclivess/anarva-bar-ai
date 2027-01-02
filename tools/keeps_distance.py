"""Does a kind keep its distance? Each look of it with a ground fighter in reach that it outreaches and outruns: whether that one can hit it, and
whether it backs off, stands or goes nearer by the next look. Ours and theirs, real games.

    python -P -X utf8 tools/keeps_distance.py <unit code> <run>...
"""
import sys,collections,sqlite3
import numpy as np
sys.path.insert(0,'tools'); import live,watch


def main():
    C={n:(m,s,r) for n,m,s,r,a,f in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,range,armed,air from unitdefs') if a and not f and s}
    kind=sys.argv[1]; R,V=C[kind][2],C[kind][1]; A=[collections.Counter(),collections.Counter()]
    for run in sys.argv[2:]:
        t=watch.track(run)
        if not t: continue
        U=t[0]; at=[collections.defaultdict(list),collections.defaultdict(list)]
        for i,u in U.items():
            if u[2] in C:
                for q in u[3]: at[0 if u[0] else 1][q[0]].append((q[1],q[2],i,u[2]))
        for i,u in U.items():
            if u[2]!=kind: continue
            s=0 if u[0] else 1
            for a,b in zip(u[3],u[3][1:]):
                foes=at[1-s].get(a[0])
                if not foes: continue
                x=np.array([(f[0],f[1]) for f in foes]); d=np.hypot(x[:,0]-a[1],x[:,1]-a[2]); j=int(d.argmin()); k=foes[j][3]
                if d[j]>R or C[k][2]>=R or C[k][1]>=V: continue
                zone='foe can hit it' if d[j]<=C[k][2] else 'it hits for free'
                n=next((f for f in at[1-s].get(b[0],()) if f[2]==foes[j][2]),None)
                A[s][zone]+=1
                if n:
                    e=np.hypot(n[0]-b[1],n[1]-b[2]); w=np.hypot(b[1]-a[1],b[2]-a[2])
                    A[s][zone,'stands' if w<15 else 'backs off' if np.hypot(foes[j][0]-b[1],foes[j][1]-b[2])>d[j]+15 else 'goes nearer' if np.hypot(foes[j][0]-b[1],foes[j][1]-b[2])<d[j]-15 else 'sidesteps']+=1
    for s in (0,1):
        t=A[s]['foe can hit it']+A[s]['it hits for free']
        if not t: continue
        print(('ours','BARb')[s],t,f"looks at a slower, shorter foe in reach | inside that foe's reach {A[s]['foe can hit it']/t:.0%}")
        for z in ('foe can hit it','it hits for free'):
            n=sum(v for k,v in A[s].items() if k[0]==z and isinstance(k,tuple)) or 1
            print('   ',z+':',', '.join(f'{w} {A[s][z,w]/n:.0%}' for w in ('stands','backs off','goes nearer','sidesteps')))


if __name__ == "__main__":
    main()
