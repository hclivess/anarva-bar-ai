"""Each attack party's march deaths: for every fighter of ours that fell on a raid_walk order at under half the odds, how long before the foes' metal within 1,200 was already twice ours there, whether those
foes were in our side's sight (within a unit's or building's sight of ours), and the party mates' distance. python -P -X utf8 party_met.py <from> <to> <order dir> <run> .."""
import sys,sqlite3,collections,math,bisect,re,statistics as st
sys.path.insert(0,'tools'); import watch
C=sqlite3.connect('runs/replays_deep.db'); I={r[0]:r[1:] for r in C.execute('select name,cost_m,armed,builder,factory,static,air,sight from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800; RAID={5596,5600,6912}; HUNT={5497,8077}
fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4,5))
for name,SET in(('raid',RAID),('hunt',HUNT)):
    W=[]; Sd=[]; mates=[]; far=[]; out=[]; ahead=[]
    for run in sys.argv[4:]:
        U,D=watch.track(run)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}; F=[k for k,u in U.items() if fi(u[2])]; S=collections.defaultdict(list)
        for t in range(4):
            for l in open(f'{sys.argv[3]}/ord_{run}_{t}.txt',encoding='utf8',errors='replace'):
                m=re.match(r'\[f=0*(-?\d+)\] (\d+) (\d+) .*?~(\S+?):(\d+)',l)
                if m and 'game.rs' not in m[4]: S[int(m[3])].append((int(m[1]),m[4].split('/')[-1],int(m[5])))
        def where(k,f):
            a,P=at[k]; i=bisect.bisect_right(a,f)-1
            return P[i] if i>=0 and f-a[i]<=90 else None
        def on(k,f):
            s=S.get(k,[]); j=bisect.bisect_left([q[0] for q in s],f)-1
            return j>=0 and f-s[j][0]<900 and s[j][1]=='army.rs' and s[j][2] in SET
        def odds(x,z,f,R):
            g=[0,0]; seen=0
            mine=[]; foes=[]
            for k in F:
                p=where(k,f)
                if not p: continue
                d=math.hypot(p[1]-x,p[2]-z)
                if U[k][0]:
                    if d<=2200: mine.append((p,I[U[k][2]][6]))
                    if d<=R: g[0]+=I[U[k][2]][0]
                elif d<=R: g[1]+=I[U[k][2]][0]; foes.append((p,I[U[k][2]][0]))
            seen=sum(m for p,m in foes if any(math.hypot(p[1]-q[1],p[2]-q[2])<=s for q,s in mine))
            return g,seen
        for r in D:
            i=int(r[1])
            if not r[2] or not lo<=r[0]<hi or not fi(r[4]) or r[7]<100 or not on(i,r[0]) : continue
            g,_=odds(r[5],r[6],r[0]-15,900)
            if g[0]>=.5*g[1]: continue
            b=None
            for back in range(0,46):
                f=r[0]-15-back*30; p=where(i,f)
                if not p: break
                g,se=odds(p[1],p[2],f,1200)
                if g[1]>=2*g[0] and se>=2*g[0]: b=back
                elif back>b+2 if b is not None else back>6: break
            W.append(b if b is not None else -1)
            near=[math.hypot(p[1]-r[5],p[2]-r[6]) for k in F if U[k][0] and k!=i and on(k,r[0]) for p in[where(k,r[0]-15)] if p]
            mates.append(sum(d<=900 for d in near)); far.append(sum(900<d<=3000 for d in near))
    q=lambda x:[round(v,1) for v in st.quantiles(x,n=4)] if len(x)>1 else x
    print(name,'deaths outnumbered 2:1',len(W),'| seconds twice our metal had been in sight within 1,200 before it fell',q(W),'(never',sum(w<0 for w in W),') | mates of the same errand within 900',q(mates),'900-3000 away',q(far))
