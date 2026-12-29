"""What a guard at an extractor is worth: each time enemy ground fighters come within 900 of a finished extractor that had none within 900
in the 30 s before, the defender's ground fighters within 900 at that moment (metal) against the raiders', and whether that extractor
stood no more a minute later. Both sides. Towers in reach are told apart.

python -P -X utf8 tools/raid_met.py <from minute> <to minute> <run,run>"""
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, fights
D=fights.defs(); a,b=int(sys.argv[1])*1800,int(sys.argv[2])*1800; NEAR=900
R=collections.defaultdict(lambda:[0,0,0.]); EV=[]
mex=lambda n:n.endswith('mex') or n.endswith('moho')
for r in sys.argv[3].split(','):
    F=[]
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1:
            try: f=int(p[0])
            except ValueError: continue
            if f>b+2000: break
            F.append((f,[],[]))
        elif F and p[1] in D: F[-1][1 if int(p[6])==100 else 2].append((0 if int(p[0])<4 else 1,p[1],float(p[3]),float(p[4])))
    S=[]
    for f,U,Y in F:
        X={(q,x,z) for q,n,x,z in U if mex(n)}
        G={s:np.array([(x,z,D[n][0]) for q,n,x,z in U if q==s and D[n][4] and not D[n][3] and not D[n][2] and not D[n][5]] or [(-1e9,-1e9,0)]) for s in (0,1)}
        T={s:[(x,z,D[n][1]) for q,n,x,z in U if q==s and D[n][3] and D[n][4] and D[n][1]>0] for s in (0,1)}
        # an upgrade under way stands on its extractor's place: not fallen
        S.append((f,X,G,T,X|{(q,x,z) for q,n,x,z in Y if mex(n)}))
    seen={}
    for i,(f,X,G,T,_) in enumerate(S):
        if f>b: break
        for (q,x,z) in X:
            e=G[1-q]; d=np.hypot(e[:,0]-x,e[:,1]-z)<NEAR
            if not d.any(): continue
            was=seen.get((q,x,z),-9999); seen[(q,x,z)]=f
            if f-was<=900 or f<a: continue
            o=G[q]; them=e[d,2].sum(); us=o[np.hypot(o[:,0]-x,o[:,1]-z)<NEAR,2].sum()
            tower=any(np.hypot(x-c,z-g)<=R0 for c,g,R0 in T[q])
            j=next((k for k in range(i,len(S)) if S[k][0]>=f+1800),None)
            if j is None: continue
            EV.append((r,q,f,x,z,us,them,tower,(q,x,z) not in S[j][4]))
            k='nobody' if us==0 else 'weaker' if us<them/1.5 else 'about even' if us<them*1.5 else 'stronger'
            c=R[(q,k,tower)]; c[0]+=1; c[1]+=(q,x,z) not in S[j][4]; c[2]+=them
for q,n in ((0,'OURS'),(1,'THEIRS')):
    for k in ('nobody','weaker','about even','stronger'):
        print('%-6s guard %-10s'%(n,k),' | '.join('%s: %4d raids, %3.0f%% fell, raiders %4.0f metal'%(w,c[0],100*c[1]/max(c[0],1),c[2]/max(c[0],1)) for w,c in (('open',R[(q,k,False)]),('tower',R[(q,k,True)]))))
# what the stronger guards at an open extractor do: their nearest to the raiders, and what fell, by seconds since the raid was seen
import watch
print('STRONGER GUARD, OPEN: seconds since seen: guards that are within their own reach of a raider, guard metal nearer than at first; raiders dead at 60 s')
TR={}
for q,n in ((0,'OURS'),(1,'THEIRS')):
    C=collections.defaultdict(list); dead=[]; O=collections.Counter(); fast=[]
    for (r,qq,f,x,z,us,them,tower,fell) in EV:
        if qq!=q or tower or us<them*1.5: continue
        if r not in TR:
            t=watch.track(r); P={}
            for uid,u in t[0].items():
                d=D.get(u[2])
                if d and d[4] and not d[5] and not d[2]: P[uid]=(bool(u[0]),d,{s[0]:s for s in u[3]},np.array([s[0] for s in u[3]]))
            TR[r]=(P,{x[1]:x[0] for x in t[1]})
        P,DE=TR[r]
        def at(u,g):
            k=P[u][3]; i=np.searchsorted(k,g)
            return P[u][2][k[i]] if i<len(k) and k[i]-g<=60 else None
        G=[u for u in P if P[u][0]==(q==0) and (s:=at(u,f)) and np.hypot(s[1]-x,s[2]-z)<NEAR]
        E=[u for u in P if P[u][0]!=(q==0) and (s:=at(u,f)) and np.hypot(s[1]-x,s[2]-z)<NEAR]
        if not G or not E: continue
        for u in G: O[at(u,f+150)[4] if at(u,f+150) else 'dead']+=1
        for sec in (0,10,20,30,45):
            e=[at(u,f+sec*30) for u in E]; e=[s for s in e if s]
            if not e: continue
            g=[(u,at(u,f+sec*30)) for u in G]; g=[(u,s) for u,s in g if s]
            C[sec].append(any(min(np.hypot(s[1]-w[1],s[2]-w[2]) for w in e)<=P[u][1][1] for u,s in g))
        dead.append(np.mean([DE.get(u,1e9)<=f+1800 for u in E]))
    print('%-6s %3d raids | a guard has a raider in reach: %s | raiders dead in 60 s %.0f%% | guards\' orders after 5 s %s'%(n,len(dead),' '.join('%ds %.0f%%'%(s,100*np.mean(v)) for s,v in sorted(C.items())),100*np.mean(dead),O.most_common(5)))
