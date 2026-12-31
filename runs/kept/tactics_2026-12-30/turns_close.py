"""The army's turns on its way to a front (`walk=elsewhere|unpaid` of [ANV-ARMY]), closed: how far the new place lies from the old, and the fighters' metal of theirs that came within 900 of the old and of the new place in the
`s` seconds after (each foe once). python -P -X utf8 turns_close.py <seconds> <run> .."""
import sys,re,math,bisect,sqlite3,collections,statistics as st
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static from unitdefs')}
S=int(sys.argv[1]); fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4))
for run in sys.argv[2:]:
    U,D=watch.track(run)[:2]; F=[(I[u[2]][0],[p[0] for p in u[3]],u[3]) for u in U.values() if not u[0] and fi(u[2])]
    def comes(p,f):
        s=0
        for m,a,P in F:
            i=bisect.bisect_left(a,f); j=bisect.bisect_right(a,f+S*30)
            if any(math.hypot(q[1]-p[0],q[2]-p[1])<=900 for q in P[i:j]): s+=m
        return s
    prev={}; R=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-ARMY\] f=(\d+) (\w+) \((-?\d+),(-?\d+)\) n=(\d+)',l)
        if not m: continue
        t=(re.findall(r'@t(\d)\s*$',l) or ['0'])[0]; f=int(m[1]); p=(int(m[3]),int(m[4])); w=re.search(r'walk=(\w+)@(\d+)',l)
        if w and t in prev and m[2]=='defend': R[w[1]].append((f,prev[t],p,int(m[5])))
        if m[2]=='defend': prev[t]=p
    for k in('on','best','elsewhere','unpaid'):
        v=[x for x in R[k]]; far=[x for x in v if math.dist(x[1],x[2])>800]
        o=[(comes(x[1],x[0]),comes(x[2],x[0])) for x in far]
        print(run,k,len(v),'| place moved over 800:',len(far),'median',round(st.median(math.dist(x[1],x[2]) for x in far)) if far else '-','units',round(st.mean(x[3] for x in far)) if far else '-','| theirs came to old, new: mean',*(round(st.mean(c[i] for c in o)) if o else '-' for i in(0,1)),'| more to the old',sum(a>b for a,b in o),'to the new',sum(b>a for a,b in o),'nobody to the new',sum(b==0 for a,b in o))
