"""Their army truly in the field against what one of ours held known and forecast (their plain metal), by minute. args: runs"""
import re,sys,sqlite3,bisect,collections,statistics as st
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={n:(m,ar,bu) for n,m,ar,bu in db.execute('select name,cost_m,armed,builder from unitdefs')}
for run in sys.argv[1:]:
    U=watch.track(run)[0]; E=[(ud[u[2]][0],u[3][0][0],u[3][-1][0]) for u in U.values() if not u[0] and u[3] and ud.get(u[2],(0,0,0))[1] and not ud[u[2]][2] and not u[2].endswith('com')]
    R=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-ARMY\] f=(\d+)',l)
        if not m: continue
        g=lambda k:(re.search(r'\b'+k+r'=(-?[\d.]+)',l) or [0,'nan'])[1]
        R[int(m[1])//5400].append(tuple(float(g(k)) for k in('fs','fe','budget','unplaced','seen_m','shown')))
    for k in sorted(R)[1:12]:
        f=k*5400+2700; true=sum(c for c,a,b in E if a<=f<=b); q=R[k]
        print(run,round(f/1800,1),'true',round(true),'| median fs/fe',*(round(st.median(x[i] for x in q)) if q[0][i]==q[0][i] else '-' for i in range(2)),'| budget, unplaced, seen, shown:',*(round(st.median(x[i] for x in q)) if q[0][i]==q[0][i] else '-' for i in range(2,6)))
