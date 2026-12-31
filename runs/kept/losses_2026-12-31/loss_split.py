"""What we lost between two minutes, in metal: by class; fighters by where they fell (by our buildings, by theirs, between) and by the odds within 900 (metal of mobile and fixed fire, ours over theirs), with what
fell of theirs in the same circle within 10 s. python -P -X utf8 loss_split.py <from> <to> <run> .."""
import sys,sqlite3,bisect,collections,math
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air from unitdefs')}
def cls(k):
    m,a,b,f,s,air=I[k]
    if k.endswith('com'): return 'Commanders'
    if f: return 'plants'
    if s: return 'extractors' if 'mex' in k or 'moho' in k else 'armed buildings' if a else 'other buildings'
    if b: return 'constructors'
    return 'other mobile' if not a else 'aircraft' if air else 'fighters'
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800
for run in sys.argv[3:]:
    U,D=watch.track(run)[:2]; nt={u[1] for u in U.values() if u[0]}
    pos=collections.defaultdict(list)   # frame//60 -> [ours,kind,x,z]
    for u in U.values():
        if u[2] in I:
            for p in u[3]: 
                if lo-600<=p[0]<=hi+600: pos[p[0]//60].append((bool(u[0]),u[2],p[1],p[2]))
    snaps=[]; cur=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1 and p[0].isdigit(): cur=[]; snaps.append((int(p[0]),cur))
        elif len(p)>=7 and p[1] in I and I[p[1]][4]+I[p[1]][3]: cur.append((int(p[0]) in nt,p[1],float(p[3]),float(p[4]),int(p[6])))
    fr=[s[0] for s in snaps]
    A=collections.Counter(); T=collections.Counter(); W=collections.defaultdict(lambda:[0,0]); O=collections.defaultdict(lambda:[0,0]); X=collections.defaultdict(lambda:[0,0])
    R=[r for r in D if r[4] in I and r[7]>=100]; theirs=[r for r in R if not r[2]]
    for r in R:
        if not lo<=r[0]<hi: continue
        c=cls(r[4]); (A if r[2] else T)[c]+=I[r[4]][0]
        if not r[2] or c!='fighters': continue
        m=I[r[4]][0]; f,x,z=r[0],r[5],r[6]
        sn=snaps[max(0,bisect.bisect_right(fr,f)-1)][1]; near=lambda o:min((math.hypot(q[2]-x,q[3]-z) for q in sn if q[0]==o),default=9e9)
        a,b=near(True),near(False); w='by our buildings' if a<700 and a<=b else 'by their buildings' if b<900 else 'between'
        g={True:m,False:0}
        for q in pos.get(f//60,[]) or pos.get(f//60-1,[]):
            if I[q[1]][1] and not I[q[1]][5] and math.hypot(q[2]-x,q[3]-z)<=900: g[q[0]]+=I[q[1]][0]
        for q in sn:
            if I[q[1]][1] and q[4]>=100 and math.hypot(q[2]-x,q[3]-z)<=900: g[q[0]]+=I[q[1]][0]
        od=g[True]/max(g[False],1); o='under half' if od<.5 else 'half to even' if od<1 else 'even to twice' if od<2 else 'over twice'
        k=sum(I[t[4]][0]/max(1,sum(1 for s in R if s[2] and cls(s[4])=='fighters' and abs(s[0]-t[0])<=300 and math.hypot(s[5]-t[5],s[6]-t[6])<=900)) for t in theirs if abs(t[0]-f)<=300 and math.hypot(t[5]-x,t[6]-z)<=900)
        for B,key in((W,w),(O,o),(X,w+', '+o)): B[key][0]+=m; B[key][1]+=k
    print(f'== {run} {sys.argv[1]}:00-{sys.argv[2]}:00 lost {sum(A.values()):.0f}, theirs {sum(T.values()):.0f}'); print('  ours  ',{k:round(v) for k,v in A.most_common()}); print('  theirs',{k:round(v) for k,v in T.most_common()})
    for n,B in(('where',W),('odds',O),('both',X)): print(f'  {n}:',' | '.join(f'{k} {v[0]:.0f} for {v[1]:.0f}' for k,v in sorted(B.items(),key=lambda x:-x[1][0])[:6]))
