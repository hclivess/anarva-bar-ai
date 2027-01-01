"""Does the fire follow a hurt unit that leaves? Ground fighters first seen under 60 % health with a mobile foe's gun in reach: split by whether 4 s later they are 60 or more from their place and farther from those foes (left) or not (stayed; the dead in 4 s apart). For those guns, as fast as it or slower: the share still having it in reach 4, 8 and 12 s on, and the unit's health lost a second meanwhile (dead = all it had); dead in 20 s; by side. args: <from> <to> runs"""
import sys,collections,math,bisect,statistics as st; sys.path.insert(0,'tools'); import watch,live,indicators as I
F=live.deffacts(); a,b=float(sys.argv[1])*1800,float(sys.argv[2])*1800; R=collections.defaultdict(list)
for run in sys.argv[3:]:
    U,D,last,h=watch.track(run); dead={r[1]:r[0] for r in D}
    W={u:([p[0] for p in v[3]],v) for u,v in U.items() if v[3] and v[2] in F and not F[v[2]]['static'] and I.cls(v[2],F[v[2]])=='fighters' and not F[v[2]]['air']}
    def at(u,f):
        t,v=W[u]; i=bisect.bisect_right(t,f)-1
        return v[3][i] if i>=0 and dead.get(u,1e9)>f else None
    for u,(t,v) in W.items():
        p=next((p for p in v[3] if a<=p[0]<=b and p[3]<60),None)
        if not p: continue
        f=p[0]; s='ours' if v[0] else 'BARb'; sp=F[v[2]]['speed']; G=[]
        for w,(t2,v2) in W.items():
            if bool(v2[0])!=bool(v[0]):
                z=at(w,f)
                if z and math.hypot(z[1]-p[1],z[2]-p[2])<=F[v2[2]]['range']+40: G.append(w)
        if not G: continue
        q=at(u,f+120); d=lambda z,q: math.hypot(z[1]-q[1],z[2]-q[2])
        if not q: k='dead in 4 s'
        else:
            g0=st.mean(d(at(w,f),p) for w in G); g1=[d(at(w,f),q) for w in G]
            k='left' if d(q,p)>=60 and st.mean(g1)>g0+30 else 'stayed'
        R[s,k,'n'].append(1)
        if not q: continue
        R[s,k,'dead in 20 s'].append(dead.get(u,1e9)<=f+600)
        if k!='left': continue
        L=d(q,p); ux,uz=(q[1]-p[1])/L,(q[2]-p[2])/L
        def told(chase):
            out=0
            for w in G:
                y=at(w,f); g=F[W[w][1][2]]; r=g['range']+40; dx,dz=y[1]-p[1],y[2]-p[2]; al,gap=dx*ux+dz*uz,dx*dx+dz*dz-r*r
                vv=min(g['speed']*chase,1e9) if gap<=0 else 0
                if vv>=sp: return 60
                A,B=sp*sp-vv*vv,sp*al+r*vv; ro=B*B-A*gap
                if ro>=0: out=max(out,(B+ro**.5)/A)
            return min(out,60)
        real=0
        for n in range(0,1800,60):
            z=at(u,f+n)
            if not z: break
            if any((y:=at(w,f+n)) and d(y,z)<=F[W[w][1][2]]['range']+40 for w in G): real=n/30+2
            elif n/30-real>=6: break
        R[s,k,'real'].append((real,told(1),told(0),told(.5),dead.get(u,1e9)<=f+600))
import statistics
for s in('ours','BARb'):
    V=[v for (x,k,m),vv in R.items() if x==s and m=='real' for v in vv]; V=[v for v in V if not v[4]]
    print(s,len(V),'alive after 20 s; really in reach, median/mean',statistics.median(v[0] for v in V),round(st.mean(v[0] for v in V),1),*(f"| {n}: median {statistics.median(v[i] for v in V):.1f}, never lost {100*st.mean(v[i]>=60 for v in V):.0f}%, within half to twice {100*st.mean(v[0]/2<=v[i]<=2*v[0] for v in V):.0f}%" for n,i in(('as now (chased)',1),('guns stand',2),('come at half speed',3))))
