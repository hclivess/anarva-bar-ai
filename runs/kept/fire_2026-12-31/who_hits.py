"""Groups of theirs in sight or on radar within 2,500 of a building of ours and not yet razing: what they then destroyed in 60 s, by size, by
how near, by whether they close in; first look of each group only (no member told of in the last 60 s). python -P -X utf8 who_hits.py <run>.."""
import os,sys,sqlite3,bisect,collections; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import live,watch
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,sight,radar,air,speed from unitdefs")}; X=[]
for run in sys.argv[1:]:
    R=live.track_deaths(run); R=R['rows'] if isinstance(R,dict) else R; H=live.history(run); K=H['kinds']; T=watch.track(run)[0]
    W={i:v for i,v in T.items() if not v[0] and v[2] in U and U[v[2]][2] and not U[v[2]][3] and not U[v[2]][6]}; F={i:[p[0] for p in v[3]] for i,v in W.items()}
    D=[(r[0],r[3],r[4],U[r[2]][0]*min(r[5],100)/100) for r in R if r[1]<4 and r[6] is not None and r[6]>=4 and r[2] in U and U[r[2]][1]]; D.sort(); DF=[d[0] for d in D]
    def at(i,f):
        k=bisect.bisect_right(F[i],f)-1
        return None if k<0 or f-F[i][k]>450 else W[i][3][k]
    told={}
    for k in range(0,len(H['frames']),3):
        f=H['frames'][k]
        if not 5*1800<=f<28*1800: continue
        S=H['snaps'][k]; B=[(p[1],p[2]) for p in S if K[p[0]][0]<4 and K[p[0]][1] in U and U[K[p[0]][1]][1]]
        E=[(p[1],p[2],max(U[K[p[0]][1]][4] or 0,(U[K[p[0]][1]][5] or 0) if p[4]>=100 else 0)**2) for p in S if K[p[0]][0]<4 and K[p[0]][1] in U]
        C=[]
        for i in W:
            c=at(i,f)
            if c and B and min((c[1]-u)**2+(c[2]-w)**2 for u,w in B)<2500**2 and any((c[1]-u)**2+(c[2]-w)**2<=e for u,w,e in E): C.append((i,c[1],c[2]))
        while C:
            g=[C.pop()]; j=0
            while j<len(g):
                n=[c for c in C if (c[1]-g[j][1])**2+(c[2]-g[j][2])**2<500**2]; g+=n; C=[c for c in C if c not in n]; j+=1
            new=not any(f-told.get(c[0],-9**9)<1800 for c in g)
            for c in g: told[c[0]]=f
            if not new: continue
            m=sum(U[W[c[0]][2]][0] for c in g); d=lambda P:min(min((a-u)**2+(b-w)**2 for u,w in B)**.5 for a,b in P)
            now=d([(c[1],c[2]) for c in g]); old=[x for c in g if (x:=at(c[0],f-300))]; was=d([(x[1],x[2]) for x in old]) if old else now
            a=bisect.bisect_right(DF,f); b=bisect.bisect_right(DF,f+1800); took=0
            for dd in D[a:b]:
                if any((x:=at(c[0],dd[0])) and (x[1]-dd[1])**2+(x[2]-dd[2])**2<900**2 for c in g): took+=dd[3]
            X.append((m,now,was-now,took))
def line(n,S): 
    if S: print(f'{n:34} groups {len(S):4} their metal {sum(s[0] for s in S):7.0f} took {sum(s[3] for s in S):7.0f} = {sum(s[3] for s in S)/max(sum(s[0] for s in S),1):.2f} each; hit within 60 s {sum(s[3]>0 for s in S)/len(S):.0%}')
line('all',X)
for a,b in((0,300),(300,1000),(1000,2500),(2500,9**9)): line(f'metal {a}-{b}',[s for s in X if a<=s[0]<b])
for a,b in((0,600),(600,1200),(1200,1800),(1800,2500)): line(f'distance {a}-{b}',[s for s in X if a<=s[1]<b])
line('closing 150+ in 10 s',[s for s in X if s[2]>=150]); line('not closing',[s for s in X if s[2]<150])
line('closing and 1000+ metal',[s for s in X if s[2]>=150 and s[0]>=1000]); line('not closing and 1000+ metal',[s for s in X if s[2]<150 and s[0]>=1000])
