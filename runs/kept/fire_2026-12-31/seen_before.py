"""Raids on our side's buildings (400 metal and more lost, 40 s and 1500 apart): how long before the first hit half the raiders' metal was on
radar or in sight of ours, and our fighters within 2500 then: python -P -X utf8 seen_before.py <run> <from min> <to min>"""
import os,sys,sqlite3,bisect; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import live,watch
run,a,b=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,sight,radar from unitdefs")}
R=live.track_deaths(run); R=R['rows'] if isinstance(R,dict) else R; H=live.history(run); K=H['kinds']; T=watch.track(run)[0]
W={i:v for i,v in T.items() if v[2] in U and U[v[2]][2] and not U[v[2]][3]}; F={i:[p[0] for p in v[3]] for i,v in W.items()}
def at(i,f):
    k=bisect.bisect_right(F[i],f)-1
    return None if k<0 or f-F[i][k]>600 else W[i][3][k]
ev=sorted((r for r in R if r[1]<4 and r[6] is not None and r[6]>=4 and a*1800<=r[0]<b*1800 and r[2] in U and U[r[2]][1]),key=lambda r:r[0]); G=[]
for r in ev:
    for g in reversed(G):
        if r[0]-g[-1][0]<1200 and (r[3]-g[-1][3])**2+(r[4]-g[-1][4])**2<1500**2: g.append(r); break
    else: G.append([r])
out=[]
for g in G:
    lost=sum(U[r[2]][0] for r in g)
    if lost<400: continue
    f0=g[0][0]; x,z=g[0][3],g[0][4]
    I=[i for i in W if not W[i][0] and (c:=at(i,f0)) and (c[1]-x)**2+(c[2]-z)**2<1000**2]
    M=sum(U[W[i][2]][0] for i in I)
    if not M: continue
    first=0
    for s in range(5,181,5):
        f=f0-s*30; k=max(bisect.bisect_right(H['frames'],f)-1,0)
        E=[(p[1],p[2],max(U[K[p[0]][1]][4] or 0,(U[K[p[0]][1]][5] or 0) if p[4]>=100 else 0)) for p in H['snaps'][k] if K[p[0]][0]<4 and K[p[0]][1] in U]
        seen=sum(U[W[i][2]][0] for i in I if (c:=at(i,f)) and any((c[1]-u)**2+(c[2]-w)**2<=e*e for u,w,e in E))
        if seen*2<M: break
        first=s
    f=f0-first*30; ours=sum(U[W[i][2]][0] for i in W if W[i][0] and (c:=at(i,f)) and (c[1]-x)**2+(c[2]-z)**2<2500**2)
    out.append((first,lost,M,ours)); print(f'{f0//1800}:{f0//30%60:02d} T{g[0][1]} ({x:.0f},{z:.0f}) lost {lost:.0f} to {M:.0f} metal; seen {first}s before; ours within 2500 then {ours:.0f}')
S=sorted(o[0] for o in out); print(len(out),'raids, lost',round(sum(o[1] for o in out)),'; seen before, median',S[len(S)//2] if S else '-','s; 30 s and more:',sum(s>=30 for s in S),'; of those ours near were the heavier:',sum(o[0]>=30 and o[3]>o[2] for o in out),'lost there',round(sum(o[1] for o in out if o[0]>=30 and o[3]>o[2])))
