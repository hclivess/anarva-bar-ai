import sys,re,collections,bisect,math,statistics as st; sys.path.insert(0,'tools')
import watch,fights
K=fights.defs(); R=[]
def ok(k):
    b=K.get(k); return b and not b[5] and not b[2] and b[4] and not b[3]
for run in sys.argv[1:]:
    tr=watch.track(run)
    if not tr: continue
    U,D=tr[:2]; P={}
    for i,(o,tm,k,p) in U.items():
        ii=i[0] if isinstance(i,tuple) else i
        P.setdefault(ii,[]).append((bool(o),k,[q[0] for q in p],[(q[1],q[2]) for q in p]))
    foes=[(k,fs,ps) for v in P.values() for (o,k,fs,ps) in v if not o and ok(k)]
    def at(fs,ps,f):
        j=bisect.bisect_right(fs,f)-1
        return ps[j] if j>=0 and f-fs[j]<=90 else None
    seen=set()
    for l in open('runs/%s/g00/infolog.txt'%run,errors='replace'):
        m=re.search(r'\[ANV-STANCE\] f=(\d+) squad=#\d+ n=(\d+) at=\((-?\d+),(-?\d+)\) hunt to=\((-?\d+),(-?\d+)\) #(\d+) .*?walk=(\d+)s .*?ours=(\d+) theirs=(\d+) lost=(\d+)',l); sent=1
        if m: f,n,_,_,x,z,rid,w,a,b,_=map(int,m.groups())
        else:
            m=re.search(r'\[ANV-HUNT\] f=(\d+) left \S+ #(\d+) at \((-?\d+),(-?\d+)\) no win with \d+ of \d+: nearest n=(\d+) t=(\d+) us=(\d+) them=(\d+)',l); sent=0
            if not m: continue
            f,rid,x,z,n,w,a,b=map(int,m.groups())
        if w<5 or w>90 or (rid,f//600,sent) in seen: continue
        seen.add((rid,f//600,sent)); T=f+w*30
        r=next(((k,fs,ps) for (o,k,fs,ps) in P.get(rid,[]) if not o and fs[0]<=f<=fs[-1]+90),None)
        if not r: continue
        later=at(r[1],r[2],T) or at(r[1],r[2],r[1][-1]); now=at(r[1],r[2],f); old=at(r[1],r[2],f-300)
        if not later or not now: continue
        v=((now[0]-old[0])/10,(now[1]-old[1])/10) if old else (0,0)
        S=dict(truth=0,now700=0,now1500=0,drift=0,could=0)
        for k,fs,ps in foes:
            c=K[k][0]; q=at(fs,ps,T)
            if q and math.dist(q,later)<700: S['truth']+=c
            q=at(fs,ps,f)
            if not q: continue
            d=math.dist(q,now)
            if d<700: S['now700']+=c
            if d<1500: S['now1500']+=c
            o=at(fs,ps,f-300); u=((q[0]-o[0])/10,(q[1]-o[1])/10) if o else (0,0)
            # who reaches the raider's place by then, walking on as it walked the last 10 s
            t=max(0,min(w,(-( (q[0]-now[0])*u[0]+(q[1]-now[1])*u[1])/((u[0]**2+u[1]**2) or 1))))
            if math.dist((q[0]+u[0]*t,q[1]+u[1]*t),now)<700: S['drift']+=c
            if d<700+75*w: S['could']+=c
        R.append((run,sent,w,a,b,S))
for sent in(1,0):
    X=[r for r in R if r[1]==sent]; print('SENT' if sent else 'REFUSED (no win)',len(X))
    for lo,hi in((5,20),(20,40),(40,90)):
        Y=[r for r in X if lo<=r[2]<hi]
        if not Y: continue
        print('  walk %d-%d s: %d cases, truly there then: mean %d'%(lo,hi,len(Y),st.mean(r[5]['truth'] for r in Y)))
        for k in('now700','now1500','drift','could'):
            z=[r for r in Y if r[5]['truth']>0]
            print('    %-8s mean %6d | within half to twice %2d%% | under half %2d%% | over twice %2d%% | mean error %d'%(k,st.mean(r[5][k] for r in Y),100*st.mean(.5<=(r[5][k]/r[5]['truth'])<=2 for r in z),100*st.mean(r[5][k]<.5*r[5]['truth'] for r in z),100*st.mean(r[5][k]>2*r[5]['truth'] for r in Y),st.mean(abs(r[5][k]-r[5]['truth']) for r in Y)))
