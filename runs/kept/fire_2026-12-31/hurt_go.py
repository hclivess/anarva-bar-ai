"""What a hurt ground fighter does, both sides: at its first look (2 s apart) under 60 % health with a foe's fighter or tower within 700: over the next 10 s, how far its distance to the nearest foe grew, which way it walked; then whether it is dead in 30 s, and whether within 2 minutes it is over 90 %, by distance to its own nearest builder/turret when healed. args: <from> <to> runs"""
import sys,collections,math,bisect,statistics as st; sys.path.insert(0,'tools'); import watch,live,indicators as I
F=live.deffacts(); a,b=float(sys.argv[1])*1800,float(sys.argv[2])*1800; R=collections.defaultdict(list)
for run in sys.argv[3:]:
    U,D,last,h=watch.track(run); dead={r[1]:r[0] for r in D}; H=live.history(run)
    T=[[],[]]
    for k in range(len(H['kinds'])): pass
    fr=H['frames']
    def towers(f,theirs):
        S=H['snaps'][bisect.bisect_right(fr,f)-1]; return [(x,z) for k,x,z,hp,bb in S if (int(H['kinds'][k][0])>=4)==theirs and bb>=100 and H['kinds'][k][1] in F and F[H['kinds'][k][1]]['static'] and F[H['kinds'][k][1]]['armed'] and not F[H['kinds'][k][1]]['air']]
    X={u:([p[0] for p in v[3]],v) for u,v in U.items() if v[3] and v[2] in F and not F[v[2]]['static']}
    def at(u,f):
        t,v=X[u]; i=bisect.bisect_right(t,f)-1
        return v[3][i] if i>=0 and dead.get(u,1e9)>f else None
    W=[u for u,(t,v) in X.items() if I.cls(v[2],F[v[2]])=='fighters' and not F[v[2]]['air']]
    for u in W:
        t,v=X[u]; o=bool(v[0])
        for p in v[3]:
            if a<=p[0]<=b and p[3]<60:
                f=p[0]; foes=[w for w in W if bool(X[w][1][0])!=o]
                def near(g,q):
                    d=[math.hypot(z[1]-q[1],z[2]-q[2]) for w in foes for z in [at(w,g)] if z]+[math.hypot(x-q[1],z-q[2]) for x,z in towers(g,o)]
                    return min(d,default=1e9)
                n0=near(f,p)
                if n0<700:
                    s='ours' if o else 'BARb'; R[s,'n'].append(1); q=at(u,f+150)
                    if q: R[s,'walked in 5 s'].append(math.hypot(q[1]-p[1],q[2]-p[2])); R[s,'foe further off by'].append(near(f+150,q)-n0)
                    R[s,'dead in 10 s'].append(dead.get(u,1e9)<=f+300); R[s,'dead in 30 s'].append(dead.get(u,1e9)<=f+900)
                    R[s,'healed over 90 % in 3 min'].append(any(z[3]>90 and f<z[0]<f+5400 for z in v[3])); R[s,'foe at'].append(n0); R[s,'health'].append(p[3])
                break
for s in('ours','BARb'): print(s,{k:(len(v) if k=='n' else round(st.mean(v),2) if isinstance(v[0],bool) else round(st.median(v))) for (x,k),v in R.items() if x==s})
