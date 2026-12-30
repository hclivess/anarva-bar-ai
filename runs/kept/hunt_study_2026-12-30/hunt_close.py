# every hunt sent (one per raider and 30 s, all players' units on it): told against what its hunters lost and killed in walk + 40 s
import sys,re,collections,bisect,math,statistics as st; sys.path.insert(0,'tools')
import watch,fights
K=fights.defs(); R=[]
def g(k):
    b=K.get(k); return b and b[4] and not b[5] and not b[2] and not b[3]
for run in sys.argv[1:]:
    tr=watch.track(run)
    if not tr: continue
    U,D=tr[:2]; Dk=collections.defaultdict(list); De=collections.defaultdict(list)
    for d in D:
        De[d[1]].append(d)
        if not d[2] and str(d[8]).isdigit(): Dk[int(d[8])].append(d)
    lines=open('runs/%s/g00/infolog.txt'%run,errors='replace').read().split('\n'); last={}
    pos=collections.defaultdict(list)
    for i,(o,tm,k,p) in U.items():
        ii=i[0] if isinstance(i,tuple) else i; pos[ii].append((bool(o),k,[q[0] for q in p],[(q[1],q[2]) for q in p]))
    foes=[(k,fs,ps) for v in pos.values() for (o,k,fs,ps) in v if not o and g(k)]
    def at(fs,ps,f):
        j=bisect.bisect_right(fs,f)-1; return ps[j] if j>=0 and f-fs[j]<=90 else None
    called={}
    for l in lines:
        m=re.search(r'\[ANV-TEAM\] f=(\d+) joint #(\d+) .*?called=([\d,]+)',l)
        if m: called[int(m[1]),int(m[2])]=[int(x) for x in m[3].split(',')]
        m=re.search(r'\[ANV-STANCE\] f=(\d+) squad=#(\d+) n=(\d+) at=\((-?\d+),(-?\d+)\) hunt to=\((-?\d+),(-?\d+)\) #(\d+) .*?walk=(\d+)s .*?ours=(\d+) theirs=(\d+) lost=(\d+) killed=(\d+)',l)
        if not m: continue
        f,sq,n,ax,az,x,z,rid,w,a,b,lo,ki=map(int,m.groups())
        if f-last.get(rid,-9999)<900: continue
        last[rid]=f; T=f+w*30
        joint=called.get((f,rid),[])
        # hunters: the called, and ours nearest the squad's place (n of them)
        near=sorted((math.dist(q,(ax,az)),ii,k) for ii,v in pos.items() for (o,k,fs,ps) in v if o and g(k) for q in [at(fs,ps,f)] if q)[:n]
        H=[(ii,k) for _,ii,k in near]+[(ii,v[0][1]) for ii in joint for v in [pos.get(ii)] if v]
        there=dead=0; tot=sum(K[k][0] for _,k in H) or 1
        for ii,k in H:
            for (o,kk,fs,ps) in pos[ii]:
                q=at(fs,ps,T)
                if o and q and math.dist(q,(x,z))<900: there+=K[k][0]
            # one that fell before the arrival isn't a missing one: left out of both
            if any(f<d[0]<=T and d[2] for d in De[ii]): dead+=K[k][0]
        lost=sum(K[k][0] for ii,k in H if any(f<d[0]<=T+1200 and d[2] for d in De[ii])); kl=sum((K.get(d[4]) or (0,))[0] for ii,k in H for d in Dk[ii] if f<d[0]<=T+1200)
        R.append((bool(joint),a/max(b,1),tot,lo,lost,ki,kl,min(1,there/max(tot-dead,1)) if tot>dead else -1,w,dead/tot))
print('hunts',len(R))
for j in(False,True):
    for lo,hi in((0,1.1),(1.1,1.5),(1.5,3),(3,1e9)):
        v=[r for r in R if r[0]==j and lo<=r[1]<hi]
        if v: print('%-6s told odds %.1f-%-4s n %4d | hunters %5d | lost told %5d true %5d | killed told %5d true %5d | near the goal at arrival %2d%% | walk %d s'%('JOINT' if j else 'own',lo,hi if hi<99 else 'up',len(v),*[st.mean(r[i] for r in v) for i in(2,3,4,5,6)],100*st.mean(r[7] for r in v),st.mean(r[8] for r in v)))
print('all: sent %d, told lost %d, truly lost %d, told killed %d, truly killed %d'%tuple(sum(r[i] for r in R) for i in(2,3,4,5,6)))
print('-- by the share of the hunters near the goal at arrival, and by told odds')
for j in(False,True):
    for a,b in((0,.2),(.2,.6),(.6,.9),(.9,1.01)):
        v=[r for r in R if r[0]==j and a<=r[7]<b]
        if v: print('%-6s there %.1f-%.1f n %4d hunters %5d walk %2d | lost told %5d true %5d (x%.2f) killed told %5d true %5d (x%.2f) | killed a metal lost %.2f'%('JOINT' if j else 'own',a,min(b,1),len(v),st.mean(r[2] for r in v),st.mean(r[8] for r in v),*(lambda lo,tl,ki,tk:(lo,tl,tl/lo,ki,tk,tk/ki,tk/max(tl,1)))(*[st.mean(r[i] for r in v) for i in(3,4,5,6)])))
for a,b in((0,1.1),(1.1,1.5),(1.5,1e9)):
    v=[r for r in R if a<=r[1]<b and r[7]>=.8]
    if v: print('at least 80%% there, told odds %.1f-%.1f: n %d lost %d killed %d a metal lost %.2f'%(a,min(b,9),len(v),*(lambda l,k:(l,k,k/max(l,1)))(st.mean(r[4] for r in v),st.mean(r[6] for r in v))))

print('-- controlled: the fallen on the way left out of the share; by walk')
for a0,b0 in((0,15),(15,30),(30,50),(50,200)):
    for a,b in((0,.2),(.2,.6),(.6,1.01)):
        v=[r for r in R if a0<=r[8]<b0 and a<=r[7]<b]
        if len(v)>7: l,k=st.mean(r[4] for r in v),st.mean(r[6] for r in v); print('walk %3d-%-3d there %.1f-%.1f n %4d hunters %5d fell on the way %2d%% | lost %5d killed %5d | killed a metal lost %.2f'%(a0,b0,a,min(b,1),len(v),st.mean(r[2] for r in v),100*st.mean(r[9] for r in v),l,k,k/max(l,1)))
v=[r for r in R if r[7]<0]; print('all fell on the way: n',len(v))
