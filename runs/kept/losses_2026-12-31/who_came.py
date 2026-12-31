"""Both sides alike: for each fighter that fell at under half the odds, who closed the distance in the 20 and 10 s before: the way it went towards the foes' middle, and the way they went towards it (medians, elmos),
and the share where it did most of it, where they did, where it stood. python -P -X utf8 who_came.py <from> <to> <run> .."""
import sys,sqlite3,collections,math,bisect,statistics as st
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800; fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4,5))
X={}
for run in sys.argv[3:]:
    U,D=watch.track(run)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}; F=[k for k,u in U.items() if fi(u[2])]
    def where(k,f):
        a,P=at[k]; i=bisect.bisect_right(a,f)-1
        return P[i] if i>=0 and f-a[i]<=90 else None
    for r in D:
        s=bool(r[2]); i=int(r[1])
        if not lo<=r[0]<hi or not fi(r[4]) or r[7]<100 or i not in at: continue
        g=[0,0]; foes=[]
        for k in F:
            p=where(k,r[0]-15)
            if p and math.hypot(p[1]-r[5],p[2]-r[6])<=900: g[0 if bool(U[k][0])==s else 1]+=I[U[k][2]][0]; foes+=[k] if bool(U[k][0])!=s else []
        if g[0]>=.5*g[1]: continue
        for b in(20,10):
            f0=r[0]-b*30; a=where(i,f0); z=where(i,r[0]-15) or (0,r[5],r[6]); q=[(where(k,f0),where(k,r[0]-15)) for k in foes]; q=[(u,v) for u,v in q if u and v]
            if not a or not q: continue
            c0=[sum(u[j] for u,_ in q)/len(q) for j in(1,2)]; c1=[sum(v[j] for _,v in q)/len(q) for j in(1,2)]
            d=lambda p,c:math.hypot(p[0]-c[0],p[1]-c[1]); A=(a[1],a[2]); Z=(z[1],z[2])
            me=d(A,c0)-d(Z,c0); they=d(A,c0)-d(A,c1); T=X.setdefault((s,b),[[],[],collections.Counter()]); T[0].append(me); T[1].append(they); m=I[r[4]][0]
            T[2]['it went' if me>max(they,60) else 'they came, it went away' if they>60 and me<-60 else 'they came' if they>60 else 'already together']+=m
for (s,b),T in sorted(X.items(),reverse=True):
    n=sum(T[2].values()); print('ours' if s else 'BARb',f'{b} s before: {len(T[0])} deaths, it went {st.median(T[0]):.0f} towards them, they {st.median(T[1]):.0f} towards it |',', '.join(f'{k} {100*v/n:.0f}%' for k,v in T[2].most_common()))
