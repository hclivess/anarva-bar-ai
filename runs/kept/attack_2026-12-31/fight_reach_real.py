"""Large fights (fight_odds_real.py): per 5 s of the fight, armed mobile metal of each side within 1,200, the share of it with a mobile foe within its own range (+30), its metal-weighed range and what it is ordered to do; mirror given. args: to_minute runs.."""
import sys,sqlite3,collections,bisect
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed,range,air from unitdefs')}
to=float(sys.argv[1])*1800; Q=collections.defaultdict(lambda:collections.Counter()); O=[collections.Counter(),collections.Counter()]; KK=[collections.Counter(),collections.Counter()]
NAME={0:'none',10:'move',16:'fight',20:'attack',25:'guard',40:'repair',15:'patrol'}
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run)
    L=sorted((d[0],d[5],d[6],bool(d[2]),ud[d[4]][0],d[9]) for d in D if d[4] in ud and ud[d[4]][3] and not d[4].endswith('com') and d[7]>=100 and d[0]<to)
    F=[(bool(u[0]),u[2],u[3],[q[0] for q in u[3]]) for u in U.values() if u[3] and u[2] in ud and ud[u[2]][3] and not u[2].endswith('com')]
    p=list(range(len(L)))
    def f(a):
        while p[a]!=a: p[a]=p[p[a]]; a=p[a]
        return a
    for a in range(len(L)):
        for b in range(a+1,len(L)):
            if L[b][0]-L[a][0]>450: break
            if (L[a][1]-L[b][1])**2+(L[a][2]-L[b][2])**2<810000: p[f(b)]=f(a)
    G=collections.defaultdict(list)
    for a,x in enumerate(L): G[f(a)].append(x)
    for g in G.values():
        if sum(x[4] for x in g)<500: continue
        x0=sum(x[1] for x in g)/len(g); z0=sum(x[2] for x in g)/len(g); kind=None
        for t in range(g[0][0]-150,g[-1][0]+1,150):
            N=[[],[]]
            for o,k,P,T in F:
                j=bisect.bisect_right(T,t)-1
                if j>=0 and T[-1]>=t and (P[j][1]-x0)**2+(P[j][2]-z0)**2<1440000: N[0 if o else 1].append((k,P[j]))
            arm=[[(k,q) for k,q in s if ud[k][1] and not ud[k][2]] for s in N]
            m=[sum(ud[k][0] for k,q in s) for s in arm]
            if kind is None: kind='1.25 and more' if m[0]>=1.25*m[1] else 'even 0.8-1.25' if m[0]>=.8*m[1] else 'fewer'
            for s in(0,1):
                for k,q in arm[s]:
                    c=ud[k][0]; r=ud[k][4] or 0; C=Q[kind,s]
                    hit=any((q[1]-e[1])**2+(q[2]-e[2])**2<=(r+30)**2 for _,e in N[1-s])
                    C['all']+=c; C['reach']+=c*hit; C['range']+=c*min(r,1500); C['hp']+=c*q[3]; KK[s][k]+=c
                    if not hit: O[s][NAME.get(q[4],'build' if q[4]<0 else q[4])]+=c
for k in sorted(Q): c=Q[k]; print(k[0],('ours','theirs')[k[1]],f"metal-samples {c['all']:.0f} | with a foe in range {100*c['reach']/c['all']:.0f}% | range {c['range']/c['all']:.0f} | health {c['hp']/c['all']:.0f}%")
for s in(0,1): a=sum(O[s].values()); print(('ours','theirs')[s],'without a foe in range, ordered:',[(k,f'{100*x/a:.0f}%') for k,x in O[s].most_common(6)],'| kinds',[(k,f'{100*x/sum(KK[s].values()):.0f}%') for k,x in KK[s].most_common(9)])
