"""Who destroyed the grower's (team 0's) buildings, by minute and place, and where its guards' fighters stood then:
python -P -X utf8 who_broke.py <run> <from min> <to min>"""
import sys,sqlite3,collections; sys.path.insert(0,'tools'); import live,watch
run,a,b=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed from unitdefs")}
D=live.track_deaths(run); R=D['rows'] if isinstance(D,dict) else D
ev=[r for r in R if r[1]==0 and r[6] is not None and r[6]>=4 and a*1800<=r[0]<b*1800 and r[2] in U and U[r[2]][1]]
kind=collections.Counter();kil=collections.Counter()
for r in ev: kind[live.hum(r[2])]+=U[r[2]][0]; kil[live.hum(str(r[7]).strip('~'))]+=U[r[2]][0]
print(run,f'{a}-{b} min, metal lost by kind:',kind.most_common(9)); print('by killer:',kil.most_common(9))
# raids: losses less than 40 s and 1500 apart
ev.sort(key=lambda r:r[0]); G=[]
for r in ev:
    for g in reversed(G):
        if r[0]-g[-1][0]<1200 and (r[3]-g[-1][3])**2+(r[4]-g[-1][4])**2<1500**2: g.append(r); break
    else: G.append([r])
T=watch.track(run); W=T[1]
own=next(r for r in R) 
for g in sorted(G,key=lambda g:-sum(U[r[2]][0] for r in g))[:9]:
    f=g[0][0]; x=sum(r[3] for r in g)/len(g); z=sum(r[4] for r in g)/len(g)
    print(f"{f//1800}:{f//30%60:02d}-{g[-1][0]//1800}:{g[-1][0]//30%60:02d} at ({x:.0f},{z:.0f}) lost {sum(U[r[2]][0] for r in g):.0f} in {len(g)} by",dict(collections.Counter(live.hum(str(r[7]).strip('~')) for r in g).most_common(4)))
print('unit record sample', (list(T[0].items())[0] if isinstance(T[0],dict) else T[0][0]).__repr__()[:300])
