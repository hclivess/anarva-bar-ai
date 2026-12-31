"""What each side's fighters trade at the same odds on the spot: each death put in a band by ours : theirs within 700 (metal of fighters), whether armed buildings of ours / theirs stand within 900, and what killed it (tower, fighter, Commander, air). Only while our whole army outweighs theirs. args: runs"""
import sys,collections,math,sqlite3,bisect; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed,air,range from unitdefs')}
mob=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not k.endswith('com')
band=lambda a,b:'under 1/2' if a<b/2 else '1/2-1' if a<b else '1-2' if a<2*b else 'over 2'
B=collections.defaultdict(lambda:[0,0]);W=collections.defaultdict(lambda:[0,0]);K=[collections.Counter(),collections.Counter()];KK=[collections.Counter(),collections.Counter()]
for run in sys.argv[1:]:
    U,D,last,h=watch.track(run); dead={int(d[1]):d[0] for d in D}; snap=collections.defaultdict(lambda:[[],[]])
    for u,v in U.items():
        if mob(v[2]):
            for p in v[3]:
                if p[0]<dead.get(u,1e9): snap[p[0]//60][0 if v[0] else 1].append((p[1],p[2],ud[v[2]][0]))
    F=[];T=[]
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6:
            if q[0].strip().isdigit(): F.append(int(q[0])); T.append([])
        elif T and q[1] in ud and ud[q[1]][1] and ud[q[1]][2]==0 and float(q[6])>=100: T[-1].append((int(q[0])<4,float(q[3]),float(q[4])))
    for d in D:
        if not mob(d[4]): continue
        s=snap.get((d[0]-30)//60)
        if not s or sum(c for *_,c in s[0])<=sum(c for *_,c in s[1]): continue
        L=[sum(c for x,z,c in s[i] if math.dist((x,z),(d[5],d[6]))<700) for i in(0,1)]
        j=bisect.bisect_right(F,d[0])-1; tw=[0,0]
        for o,x,z in (T[j] if j>=0 else []):
            if math.dist((x,z),(d[5],d[6]))<900: tw[0 if o else 1]=1
        c=ud[d[4]][0]; me=0 if d[2] else 1
        B[band(*L)][me]+=c; W[('our towers' if tw[0] else '')+('+' if tw[0] and tw[1] else '')+('their towers' if tw[1] else '') or 'no tower'][me]+=c
        k=d[9]; k='unnamed' if not k or k=='-' else 'Commander' if k.endswith('com') else 'aircraft' if k in ud and ud[k][3] else 'tower' if k in ud and ud[k][2]==0 else 'long guns (700+)' if k in ud and ud[k][4]>=700 else 'fighters'
        K[me][k]+=c; KK[me][d[9]]+=c
f=lambda x:f'ours {x[0]:.0f} theirs {x[1]:.0f} = {x[0]/max(x[1],1):.2f} lost per kill'
for k in ('under 1/2','1/2-1','1-2','over 2'): print('odds',k,f(B[k]))
for k,x in sorted(W.items(),key=lambda t:-sum(t[1])): print(k,f(x))
for i,n in enumerate(('OURS killed by','THEIRS killed by')):
    t=sum(K[i].values()); print(n,{k:f'{100*v/t:.0f}%' for k,v in K[i].most_common()},'|',[(k,f'{100*v/t:.0f}%') for k,v in KK[i].most_common(8)])
