"""How long an extractor within 700 of the start, up by 1:30, stood: recorded 1v1s (both players) and our real ones; and what our prices told of it (safe=, kept= share, arr=) at 0:15-1:30."""
import sqlite3,re,math,statistics as S,sys
sys.path.insert(0,'tools'); import watch
w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True); c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
A=[]
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    if r.startswith('ours'): continue
    T=[t for t, in c.execute('select distinct team from d_start where replay_id=?',(r,))]
    U=c.execute("select team,def,x,z,done_f,died_f,killer_team from d_unit where replay_id=? and (def like '___com' or (def like '___mex' and done_f between 1 and 2700))",(r,)).fetchall()
    teams={u[0] for u in U if u[1].endswith('com')}
    if len(teams)!=2: continue
    st={u[0]:u[2:4] for u in U if u[1].endswith('com')}; end=c.execute('select max(f) from d_res where replay_id=?',(r,)).fetchone()[0] or 0
    for t,k,x,z,d,x2,kt in U:
        if k.endswith('mex') and t in st and math.hypot(x-st[t][0],z-st[t][1])<700:
            fell=x2 is not None and kt is not None and kt!=t and kt>=0
            A.append(((x2 if fell else end)-d>=0 and ((x2 if fell else end)-d)/30, fell))
def tell(n,A):
    for s in(60,180,300):
        q=[a for a in A if a[0]>=s or a[1]]
        if q: print(n,len(A),f'stood {s} s: {100*sum(a[0]>=s for a in q)/len(q):.0f}% of {len(q)}')
tell('players',A)
B=[];P=[]
for r in sys.argv[1:]:
    X,D,last,H=watch.track(r); c0=[(v[3][0][1],v[3][0][2]) for v in X.values() if v[0] and 'com' in v[2][3:6]][0]
    fell={(int(d[5]),int(d[6])):d[0] for d in D if d[2] and d[4].endswith('mex')}
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-PICK\] f=(\d+) ',l)
        if m and 450<=int(m[1])<=2700:
            for x,z,s,k0,k1,sf,arr in re.findall(r'mex:\w+mex@(\d+),(\d+) v=(-?\d+) .*?kept=(\d+)/(\d+) safe=(\d+).*?arr=(\w+)',l):
                if math.hypot(int(x)-c0[0],int(z)-c0[1])<700: P.append((r,f'{int(m[1])//1800}:{int(m[1])//30%60:02d}',f'{x},{z}','v',s,'kept',round(int(k0)/max(int(k1),1),2),'safe',sf,'arr',arr))
    g=set()
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)<6: f=int(p[0]) if p[0].isdigit() else 0; continue
        k=p[1] if p[1].endswith('mex') else p[2]
        if k.endswith('mex') and int(p[0])==0 and float(p[6])>=100 and f<=2700 and math.hypot(float(p[3])-c0[0],float(p[4])-c0[1])<700: g.add((int(float(p[3])),int(float(p[4])),))
    for q in g:
        f=next((v for k,v in fell.items() if abs(k[0]-q[0])+abs(k[1]-q[1])<20),None); B.append((((f or last))/30-30,f is not None)); print(r,q,'fell',f and f'{f//1800}:{f//30%60:02d}','game to',f'{last//1800}:{last//30%60:02d}')
tell('ours',B); [print(*p) for p in P[:16]]
