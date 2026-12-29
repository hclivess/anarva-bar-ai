# who heals each side's hurt ground fighters and what becomes of them: hands_mend.py <minutes> <run,run>
import sys,collections,sqlite3; sys.path.insert(0,'tools')
import numpy as np, hands_track
D=hands_track.D; T0=float(sys.argv[1])*1800
B={n:(p,s,f) for n,p,s,f in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,buildpower,static,factory from unitdefs where buildpower>0')}
H={s:collections.Counter() for s in (0,1)}; F={s:collections.defaultdict(lambda:np.zeros(6)) for s in (0,1)}; N={s:collections.Counter() for s in (0,1)}
def kind(n):
    p,s,f=B[n]
    return 'lab' if f else 'turret' if s else 'commander' if 'com' in n and D.get(n,(0,))[0]>2000 else 'rez bot' if n in('armrectr','cornecro','legrezbot') else 'constructor'
for g in sys.argv[2].split(','):
    try: u,ds,last,gone=hands_track.track(g)
    except Exception: continue
    T=min(T0,last); dead=gone; at=collections.defaultdict(list); foes=collections.defaultdict(list)
    for i,v in u.items():
        if not v[3] or v[2] not in D: continue
        s=1 if v[0] else 0; d=D[v[2]]
        if d[2]:
            a,b=v[3][0][0]//60,int(min(T,dead.get(i,T)))//60; qs=[(f,v[3][0][1],v[3][0][2]) for f in range(a,b+1)]
        else: qs=[(q[0]//60,q[1],q[2]) for q in v[3] if q[0]<=T]
        if v[2] in B and v[3][0][0]<=T:
            for f,x,z in qs: at[(s,f)].append((x,z,kind(v[2]),i))
            if d[0]: N[s][kind(v[2])]+=1
        if d[4] and not d[3]:
            for f,x,z in qs: foes[(1-s,f)].append((x,z,d[1]))
    A={k:np.array([(x[0],x[1],x[2]) for x in v]) for k,v in foes.items()}
    for i,v in u.items():
        d=D.get(v[2])
        if not d or d[2] or not d[4] or d[3] or d[0]>=2700 or not v[3]: continue
        s=1 if v[0] else 0; qs=[q for q in v[3] if q[0]<=T and q[3] is not None]; hurt=False; seen=set()
        for p,q in zip(qs,qs[1:]):
            if q[3]<p[3]: hurt=True
            elif q[3]>p[3] and hurt:
                w=[k for x,z,k,j in at[(s,q[0]//60)] if j!=i and np.hypot(x-q[1],z-q[2])<=(450 if k in('turret','lab') else 250)]
                b='nobody near' if not w else next(k for k in('turret','rez bot','constructor','commander','lab') if k in w)
                H[s][b]+=(q[3]-p[3])/100*d[0]
            if hurt:  # the first time it is under each health: what follows in 20 s
                for lo in (75,50,25):
                    if q[3]<lo<=p[3] and lo not in seen:
                        seen.add(lo); e=A.get((s,q[0]//60))
                        far=lambda y,E: float((np.hypot(E[:,0]-y[1],E[:,1]-y[2])-E[:,2]).min()) if E is not None and len(E) else 9e9
                        y=next((r for r in qs if r[0]>=q[0]+600),None); dies=dead.get(i,1e9)<=q[0]+600
                        c=F[s][lo]; c[0]+=1; c[1]+=dies
                        if not dies and y is not None:
                            c[2]+=1; f0,f1=far(q,e),far(y,A.get((s,y[0]//60))); c[3]+=f1>50 and f1>f0+100; c[4]+=f1<=0; c[5]+=y[3]>q[3]
for s in (1,0):
    t=sum(H[s].values()); print('OURS' if s else 'THEIRS','healed %d:'%t,', '.join('%s %.0f%%'%(k,100*x/t) for k,x in H[s].most_common()),'| built:',dict(N[s]))
    for lo in (75,50,25):
        c=F[s][lo]; print('   first under %d%% health: n=%d, dead in 20 s %.0f%% | of those alive then: drew off out of reach %.0f%%, still in their reach %.0f%%, health up %.0f%%'%(lo,c[0],100*c[1]/c[0],100*c[3]/c[2],100*c[4]/c[2],100*c[5]/c[2]))
