"""Factories by tier and time, ours and BARb's (finished ones standing, a team of four), and fighter metal raised per finished plant and minute; beside the 4v4 winners (built table, plants finished by then, a team). args: runs"""
import sys,collections,sqlite3,statistics as st; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); cols=[r[1] for r in db.execute('pragma table_info(unitdefs)')]
ud={r[0]:dict(zip(cols,r)) for r in db.execute('select * from unitdefs')}
adv={k for k,v in ud.items() if v['factory'] and any(s in k for s in('alab','avp','aap','asy','aplat','aavp','legaab','legadv'))or k in('armalab','coralab','legalab','armavp','coravp','legavp','armasy','corasy','legadvshipyard')}
t3={k for k,v in ud.items() if v['factory'] and any(s in k for s in('gant','shltx'))}
T=lambda k:3 if k in t3 else 2 if k in adv else 1
M=(10,15,20,25,30); R=collections.defaultdict(lambda:collections.defaultdict(list)); mk=collections.defaultdict(lambda:collections.defaultdict(list)); kinds=collections.Counter()
for run in sys.argv[1:]:
    S={}
    f=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6:
            if q[0].strip().isdigit(): f=int(q[0]); S[f]=[collections.Counter(),collections.Counter()]
        elif f is not None:
            k=q[1] if q[1] in ud else q[2]
            if k in ud and ud[k]['factory'] and float(q[6])>=100: s=0 if int(q[0])<4 else 1; S[f][s][T(k)]+=1; kinds[(s,k)]+=1
    for m in M:
        c=[x for x in S if x<=m*1800]
        if c and max(S)>=m*1800-3600:
            for s in(0,1): 
                for t in(1,2,3): R[(s,m)][t].append(S[max(c)][s][t])
for s,n in((0,'ours'),(1,'BARb')): print(n,' | '.join(f"{m} min "+' '.join(f'T{t} {st.mean(R[(s,m)][t]):.1f}' for t in(1,2,3)) for m in M if R[(s,m)][1]))
b=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True); W=collections.defaultdict(lambda:collections.defaultdict(list))
for g,mi in b.execute("select id,minutes from replays where format='4v4'").fetchall():
    won={t for t,w in b.execute('select team,won from teams where replay_id=?',(g,)) if w}
    P=[(f,T(u)) for f,t,u in b.execute('select frame,team,unit from built where replay_id=?',(g,)) if t in won and u in ud and ud[u]['factory']]
    if not P: continue
    for m in M:
        if mi and mi>=m:
            for t in(1,2,3): W[m][t].append(sum(f<=m*1800 and x==t for f,x in P))
print('winners (built, not all still standing)',' | '.join(f"{m} min ({len(W[m][1])} games) "+' '.join(f'T{t} {st.mean(W[m][t]):.1f}' for t in(1,2,3)) for m in M if W[m][1]))
print('kinds counted T2',sorted({k for s,k in kinds if T(k)==2}),'T1',sorted({k for s,k in kinds if T(k)==1})[:16])
# what a finished plant made a minute (metal of everything it makes that moves, by the unit's tier), and the side's income beside it
tl={u:t for u,t in b.execute('select unit,max(tl) from built group by unit')}
for s,n in((0,'ours'),(1,'BARb')):
    O=[]
    for a,z in((600,900),(900,1200),(1200,1500),(1500,1800)):
        m=collections.Counter(); p=collections.Counter(); inc=[]
        for run in sys.argv[1:]:
            U,D,last,h=watch.track(run)
            if last<z*30: continue
            for u,v in U.items():
                if v[3] and (0 if v[0] else 1)==s and v[2] in ud and not ud[v[2]]['factory'] and ud[v[2]]['speed'] and a*30<=v[3][0][0]<z*30 and not v[2].endswith('com'): m[min(tl.get(v[2],1),2)]+=ud[v[2]]['cost_m']
            f=None; c=collections.Counter(); k=0
            for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
                q=l.rstrip('\n').split('\t')
                if len(q)<6:
                    if q[0].strip().isdigit(): f=int(q[0]); k+=a*30<=f<z*30
                elif f is not None and a*30<=f<z*30 and (0 if int(q[0])<4 else 1)==s and q[1] in ud and ud[q[1]]['factory'] and float(q[6])>=100: c[T(q[1])]+=1
            for t in(1,2): p[t]+=c[t]/max(k,1)*(z-a)/60
        O.append(f"{a//60}-{z//60} min: "+' '.join(f'T{t} {m[t]/max(p[t],.1):.0f} a plant-minute ({m[t]:.0f})' for t in(1,2)))
    print(n,' | '.join(O))
