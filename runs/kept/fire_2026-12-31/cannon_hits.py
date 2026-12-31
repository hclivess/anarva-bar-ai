"""Would a Basilisk's shell find a dear walking unit of theirs where it stood when fired? For each sample of a `kind` that stood (moved <60 since the last), whether it is within the blast after the shell's flight from our nearest cannon. args: kind cannon run from_minute"""
import sys,math,sqlite3; sys.path.insert(0,'tools'); import watch
kind,gun,run,m0=sys.argv[1],sys.argv[2],sys.argv[3],float(sys.argv[4])
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
W=db.execute('select weapon,range,reload,damage,aoe,velocity,edge from weapondefs where unit=?',(gun,)).fetchall(); print(W)
w=max(W,key=lambda x:x[1]); hp,cost,rng=db.execute('select hp,cost_m,range from unitdefs where name=?',(kind,)).fetchone()
U,D,last,h=watch.track(run)
print(kind,'deaths:',[(round(int(d[0])/1800,1),d[9] or '?') for d in D if d[4]==kind and not d[2]])
guns={}
f=None
for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
    p=l.rstrip('\n').split('\t')
    if len(p)<3: 
        try: f=int(p[0].split()[-1])
        except Exception: pass
        continue
    if p[1]==gun and int(p[0])<4 and float(p[6])>=100: guns.setdefault((p[3],p[4]),f)
G=[(float(x),float(z),t) for (x,z),t in guns.items()]; print('guns',len(G))
for aim in ('stood','any'):
    n=hit=0; sh=0; fl=[]
    for u,v in U.items():
        if v[0] or v[2]!=kind: continue
        P=v[3]
        for a,b in zip(P,P[1:]):
            if b[0]<m0*1800 or aim=='stood' and math.dist(a[1:3],b[1:3])>=60: continue
            R=[math.dist(b[1:3],g[:2]) for g in G if g[2] and g[2]<=b[0]]; R=[r for r in R if r<=w[1]]
            if not R: continue
            t=min(R)/w[5]*30; fl.append(t/30)
            q=[p for p in P if p[0]>=b[0]+t]
            if not q: continue
            n+=1; d=math.dist(q[0][1:3],b[1:3]); hit+=d<w[4]; sh+=max(0,1-d/w[4])
    print(aim,'aims',n,'flight s',round(sum(fl)/max(len(fl),1),1),'still in the blast %.0f%%'%(100*hit/max(n,1)),'mean damage share %.0f%%'%(100*sh/max(n,1)))
print('shots to kill',hp/w[3],'reload',w[2])
