"""The way the raiders that broke the grower's base came in: the metal-weighted mean place of theirs now within 1300 of it, traced back:
python -P -X utf8 raid_way.py <run> <m:ss>@<x>,<z> ..."""
import sys,sqlite3,bisect; sys.path.insert(0,'tools'); import watch
run=sys.argv[1]; q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,air from unitdefs")}
T=watch.track(run)[0]; W={i:v for i,v in T.items() if v[2] in U and U[v[2]][2] and not U[v[2]][4]}
F={i:[p[0] for p in v[3]] for i,v in W.items()}
def at(i,f):
    k=bisect.bisect_right(F[i],f)-1
    return None if k<0 or f-F[i][k]>900 else W[i][3][k]
for a in sys.argv[2:]:
    t,p=a.split('@'); m,s=t.split(':'); f0=(int(m)*60+int(s)+20)*30; x,z=map(float,p.split(','))
    G=[i for i in W if not W[i][0] and (c:=at(i,f0)) and ((c[1]-x)**2+(c[2]-z)**2)**.5<1300]
    out=[]
    for b in (0,30,60,90,120,180,240):
        P=[(at(i,f0-b*30),U[W[i][2]][0]) for i in G]; P=[(c,u) for c,u in P if c]; 
        if not P: continue
        M=sum(u for _,u in P); cx=sum(c[1]*u for c,u in P)/M; cz=sum(c[2]*u for c,u in P)/M
        ours=sum(U[W[i][2]][0] for i in W if W[i][0] and not U[W[i][2]][3] and (c:=at(i,f0-b*30)) and ((c[1]-cx)**2+(c[2]-cz)**2)**.5<900)
        sp=(sum(((c[1]-cx)**2+(c[2]-cz)**2)*u for c,u in P)/M)**.5
        out.append(f'-{b}s ({cx:.0f},{cz:.0f})±{sp:.0f} theirs {M:.0f} ours near {ours:.0f}')
    print(t,len(G),'units:',' | '.join(out))
