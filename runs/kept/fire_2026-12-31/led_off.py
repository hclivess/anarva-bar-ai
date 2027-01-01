"""How much of each side's army is led off by how few: every 10 s, the ground fighters on an attack order on a mobile foe out of their reach + 300; by target, the followers' metal and the target's, whether the target is faster than the follower, and the metal of foes within 900 of the target. Told: the share of fighters' metal-time following, following a faster one, and following a faster one with followers over 3 times all that stands there. args: <from> <to> runs"""
import sys,collections,math,bisect; sys.path.insert(0,'tools'); import watch,live,indicators as I
F=live.deffacts(); a,b=float(sys.argv[1])*1800,float(sys.argv[2])*1800
for run in sys.argv[3:]:
    U,D,last,h=watch.track(run); dead={r[1]:r[0] for r in D}; S=collections.Counter()
    W={u:([p[0] for p in v[3]],v) for u,v in U.items() if v[3] and v[2] in F and not F[v[2]]['static'] and I.cls(v[2],F[v[2]])=='fighters' and not F[v[2]]['air']}
    def at(u,f):
        t,v=W[u]; i=bisect.bisect_right(t,f)-1
        return v[3][i] if i>=0 and dead.get(u,1e9)>f else None
    for f in range(int(a),int(min(b,last)),300):
        P={u:p for u in W for p in [at(u,f)] if p}; by=collections.defaultdict(list)
        for u,p in P.items():
            v=W[u][1]; s='ours' if v[0] else 'BARb'; c=F[v[2]]['cost']; S[s,'all']+=c
            e=str(p[5]); 
            if p[4]==20 and e[:1]=='#':
                e=int(e[1:])
                if e in P and bool(W[e][1][0])!=bool(v[0]) and math.hypot(P[e][1]-p[1],P[e][2]-p[2])>F[v[2]]['range']+300: by[s,e].append(u)
        for (s,e),us in by.items():
            m=sum(F[W[u][1][2]]['cost'] for u in us); S[s,'follows']+=m
            fast=sum(F[W[u][1][2]]['cost'] for u in us if F[W[u][1][2]]['speed']<F[W[e][1][2]]['speed']); S[s,'a faster one']+=fast
            near=sum(F[W[w][1][2]]['cost'] for w,q in P.items() if bool(W[w][1][0])==bool(W[e][1][0]) and math.hypot(q[1]-P[e][1],q[2]-P[e][2])<900)
            if m>3*near: S[s,'faster, over 3 times what is there']+=fast
    for s in('ours','BARb'): print(run,s,{k:f"{100*S[s,k]/max(1,S[s,'all']):.0f}%" for k in('follows','a faster one','faster, over 3 times what is there')})
