"""What a raider met on its way in before it took a finished extractor: over the 60 s before the fall, whether it came within reach
of an armed tower or fighter of the side it raided (that unit's own reach). Both sides, to a minute given. Killers on the ground with
a name only; also where each side's fighters are at each fall: how many could fire on the place, how far the nearest is.

python -P -X utf8 tools/line_leaks.py <minutes> <run,run>"""
import sys,math,bisect,collections; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs(); T=int(sys.argv[1])*1800
def at(tr,ks,f):
    i=bisect.bisect_right(ks,f)-1
    return tr[i] if i>=0 and f-tr[i][0]<=150 else None
R=collections.defaultdict(list)
for r in sys.argv[2].split(','):
    u,ds=watch.track(r)[:2]
    K={k:[q[0] for q in v[3]] for k,v in u.items()}
    S=[];f=None                       # standing armed towers by snapshot
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.split('\t')
        if len(p)==1:
            try:f=int(p[0])
            except: continue
            if f>T: break
            S.append((f,[]))
        elif p[1] in D and D[p[1]][3] and D[p[1]][4] and int(p[6])==100: S[-1][1].append((int(p[0])<4,float(p[3]),float(p[4]),D[p[1]][1]))
    sf=[s[0] for s in S]
    arm=[(k,v) for k,v in u.items() if v[2] in D and D[v[2]][4] and not D[v[2]][3] and not D[v[2]][2] and not D[v[2]][5]]
    for d in ds:
        fr,uid,ours,team,name,x,z,built,kid=d[:9]
        if fr>T or not name.endswith('mex') or built<100: continue
        try: kid=int(kid)
        except: continue
        if kid not in u or u[kid][2] not in D or D[u[kid][2]][2]: continue
        tw=fi=False; path=[at(u[kid][3],K[kid],q) for q in range(max(0,fr-1800),fr-90,60)]
        for q in path:
            if not q: continue
            i=bisect.bisect_right(sf,q[0])-1
            if i>=0 and any(o==ours and math.hypot(q[1]-a,q[2]-b)<=R0 for o,a,b,R0 in S[i][1]): tw=True
            for k,v in arm:
                if v[0]!=ours: continue
                p=at(v[3],K[k],q[0])
                if p and math.hypot(p[1]-q[1],p[2]-q[2])<=D[v[2]][1]: fi=True; break
        near=[math.hypot(p[1]-x,p[2]-z) for k,v in arm if v[0]==ours for p in [at(v[3],K[k],fr)] if p]
        R[ours].append((tw,fi,min(near) if near else 9999,len(near)))
for s,n in ((True,'OURS'),(False,'THEIRS')):
    a=np.array(R[s],float)
    if len(a): print('%-6s %3d taken from the ground | met a tower %2.0f%%, a fighter %2.0f%%, NOTHING on its way %2.0f%% | nearest fighter at the fall, quartiles %s | fighters alive then %.0f'%(n,len(a),100*a[:,0].mean(),100*a[:,1].mean(),100*np.mean((a[:,0]==0)&(a[:,1]==0)),np.percentile(a[:,2],[25,50,75]).round(),np.median(a[:,3])))
