"""Who stood at a raided extractor (within 400, and whether for 10 s already), how often it fell, and what the raiders of each side did and died to
where the guard was weaker or nobody. Runs `raid_met.py`'s events, both sides.

python -P -X utf8 tools/guard_at.py <from minute> <to minute> <run,run>"""
import sys,io,contextlib,collections
src=open('tools/raid_met.py',encoding='utf8').read()
with contextlib.redirect_stdout(io.StringIO()): exec(src)
def mk(r):
    P,DE=TR[r] if r in TR else (None,None)
    if P is None:
        t=watch.track(r); P={}
        for uid,u in t[0].items():
            d=D.get(u[2])
            if d and d[4] and not d[5] and not d[2]: P[uid]=(bool(u[0]),d,{s[0]:s for s in u[3]},np.array([s[0] for s in u[3]]))
        DE={x[1]:x[0] for x in t[1]}; TR[r]=(P,DE)
    return P,DE
R2=collections.defaultdict(lambda:[0,0,0,0.]); T1=collections.defaultdict(list)
for (r,q,f,x,z,us,them,tower,fell) in EV:
    P,DE=mk(r)
    def at(u,g):
        k=P[u][3]; i=np.searchsorted(k,g); return P[u][2][k[i]] if i<len(k) and k[i]-g<=60 else None
    near=far=still=0.; E=[]
    for u in P:
        s=at(u,f)
        if not s: continue
        d=np.hypot(s[1]-x,s[2]-z)
        if P[u][0]!=(q==0):
            if d<NEAR: E.append(u)
            continue
        if d<400:
            near+=P[u][1][0]; b=at(u,f-300)
            if b and np.hypot(b[1]-s[1],b[2]-s[2])<60: still+=P[u][1][0]
        elif d<900: far+=P[u][1][0]
    k='stood there (10 s)' if still>=them else 'at it, moving' if near>=them else 'only 400-900 off' if near+far>=them else 'weaker or nobody'
    c=R2[(q,tower,k)]; c[0]+=1; c[1]+=fell; c[2]+=np.mean([DE.get(u,1e9)<=f+1800 for u in E]) if E else 0; c[3]+=them
for q in (0,1):
    for tw in (False,True):
        for k in ('weaker or nobody','only 400-900 off','at it, moving','stood there (10 s)'):
            c=R2[(q,tw,k)]
            if c[0]: print('OURS  ' if q==0 else 'THEIRS','tower' if tw else 'open ','%-20s %3d raids, %2.0f%% fell, raiders dead in 60 s %2.0f%%, raiders %3.0f metal'%(k,c[0],100*c[1]/c[0],100*c[2]/c[0],c[3]/c[0]))
print('---- weak or no guard: what the raiders did in the next 60 s')
STAT={}
for q in (0,1):
    K=collections.Counter(); O=collections.Counter(); own=collections.Counter(); inr=0; n=0; hit=0; sizes=[]; km=collections.Counter()
    for (r,qq,f,x,z,us,them,tower,fell) in EV:
        if qq!=q or us>=them: continue
        P,DE=mk(r); 
        if r not in STAT: STAT[r]={d[1]:d for d in watch.track(r)[1]}
        def at(u,g):
            k=P[u][3]; i=np.searchsorted(k,g); return P[u][2][k[i]] if i<len(k) and k[i]-g<=60 else None
        E=[u for u in P if P[u][0]!=(q==0) and (s:=at(u,f)) and np.hypot(s[1]-x,s[2]-z)<NEAR]
        if not E: continue
        n+=1; sizes.append(len(E)); reach=False
        for u in E:
            for g in range(0,1801,150):
                s=at(u,f+g)
                if s and np.hypot(s[1]-x,s[2]-z)<=P[u][1][1]: reach=True
            s=at(u,f+90); O[s[4] if s else 'dead']+=1
            d=STAT[r].get(u)
            if d and d[0]<=f+1800:
                kk=d[9]; w=D.get(kk); km['tower' if w and w[3] and w[4] else 'commander' if kk.endswith('com') else 'aircraft' if w and w[2] else 'ground fighter' if w and w[4] else 'unknown']+=1; K[kk]+=1
        inr+=reach
    print('raids on OURS  ' if q==0 else 'raids on THEIRS',n,'| units a raid median %d | got the extractor in range %.0f%%'%(np.median(sizes),100*inr/n),'| killed by',km.most_common(5),'|',K.most_common(6),'| orders 3 s on',O.most_common(5))
