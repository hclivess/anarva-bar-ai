"""Advanced constructors a team of four made and lost to 15 and 20 min against the advanced extractors standing then: winners of recorded team games, ours, BARb's. python -P adv_con.py <runs>"""
import sqlite3,collections,sys,statistics as S
sys.path.insert(0,'tools'); import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
A={a+b for a in('arm','cor','leg') for b in('ack','acv','aca')}
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
L=collections.defaultdict(list)
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r)
    if not q: continue
    m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    W=[t for t,v in q.items() if v[1]]; end=c.execute('select max(f) from d_res where replay_id=?',(r,)).fetchone()[0] or 0
    U=[x for x in c.execute('select team,def,done_f,died_f from d_unit where replay_id=? and done_f>0',(r,)) if x[0] in W]
    for mi in(15,20):
        f=mi*1800
        if end>=f and W: L[mi].append((4/len(W)*sum(x[1] in A and x[2]<=f for x in U),4/len(W)*sum(x[1] in A and x[2]<=f<(x[3] or 9e9) for x in U),4/len(W)*sum(x[1][3:]=='moho' and x[2]<=f<(x[3] or 9e9) for x in U),min([x[2] for x in U if x[1] in A] or [9e9])/1800))
for mi in L: print('winners',mi,'min n',len(L[mi]),'made/alive/adv extractors/first at (median)',[round(S.median(x[i] for x in L[mi]),1) for i in range(4)],'all',[(round(a),round(e)) for a,_,e,_ in L[mi]])
for run in sys.argv[1:]:
    X,D,last,H=watch.track(run); snap={}
    f=0
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6: f=int(q[0]) if q[0].isdigit() else f; continue
        mi=round(f/1800)
        if mi in(15,20) and (q[1][3:]=='moho' or q[2][3:]=='moho') and float(q[6])>=100: snap.setdefault((mi,int(q[0])//4,f),0); snap[mi,int(q[0])//4,f]+=1
    for s,n in((True,run),(False,'BARb')):
        for mi in(15,20):
            f=mi*1800; V=[v for v in X.values() if bool(v[0])==s and v[2] in A and v[3][0][0]<=f]
            e=[v for k,v in snap.items() if k[0]==mi and k[1]==(0 if s else 1)]
            print(n,mi,'min made',len(V),'alive',sum(v[3][-1][0]>f for v in V),'adv extractors',e[len(e)//2] if e else 0)
