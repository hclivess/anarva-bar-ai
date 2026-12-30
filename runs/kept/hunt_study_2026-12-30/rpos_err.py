import sys,re,collections,bisect,math,statistics as st; sys.path.insert(0,'tools')
import watch,fights
K=fights.defs(); G=collections.defaultdict(list); W=collections.Counter(); ex=[]
def ok(k):
    b=K.get(k); return b and not b[5] and not b[2] and b[4] and not b[3]
for run in sys.argv[1:]:
    tr=watch.track(run)
    if not tr: continue
    U,D=tr[:2]; P=collections.defaultdict(list)
    for i,(o,tm,k,p) in U.items():
        ii=i[0] if isinstance(i,tuple) else i; P[ii].append((bool(o),k,[q[0] for q in p],[(q[1],q[2]) for q in p]))
    foes=[(k,fs,ps) for v in P.values() for (o,k,fs,ps) in v if not o and ok(k)]
    def at(fs,ps,f):
        j=bisect.bisect_right(fs,f)-1; return ps[j] if j>=0 and f-fs[j]<=90 else None
    seen=set()
    for l in open('runs/%s/g00/infolog.txt'%run,errors='replace'):
        m=re.search(r'\[ANV-HUNT\] f=(\d+) (\w+) #(\d+) at \((-?\d+),(-?\d+)\) n=(\d+) .*? t=(\d+) us=(\d+) them=(\d+).*@t(\d)',l)
        if not m: continue
        f,kind,rid,x,z,n,w,a,b,T=m.groups(); f,rid,x,z,n,w,a,b=map(int,(f,rid,x,z,n,w,a,b))
        if (rid,f//300,T) in seen: continue
        seen.add((rid,f//300,T))
        r=next(((k,fs,ps) for (o,k,fs,ps) in P.get(rid,[]) if not o and fs[0]<=f<=fs[-1]+90),None)
        if not r: W['not alive or not found']+=1; continue
        p=at(r[1],r[2],f)
        if not p: continue
        e=math.dist(p,(x,z)); W['kind right' if r[0]==kind else 'kind wrong']+=1
        def near(q): return sum(K[k][0] for k,fs,ps in foes if (lambda c:c and math.dist(c,q)<700)(at(fs,ps,f)))
        G[0 if e<100 else 1 if e<300 else 2 if e<700 else 3].append((e,near((x,z)),near(p),n,r[0]!=kind))
print(dict(W)); tot=sum(map(len,G.values()))
for g,nm in((0,'under 100 off'),(1,'100-300'),(2,'300-700'),(3,'over 700')):
    v=G[g]
    if v: print('%-14s %4d hunts (%2d%%), units sent %d, kind wrong %d%% | foe metal within 700 of the told place %d, of the true place %d (means)'%(nm,len(v),100*len(v)/tot,sum(x[3] for x in v),100*st.mean(x[4] for x in v),st.mean(x[1] for x in v),st.mean(x[2] for x in v)))
