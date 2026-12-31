"""Mobile builders (no Commander) finished and lost 8:00-15:00, a player, and the metal of both: winners of recorded team games, ours and BARb's. python -P builders_lost.py <runs>"""
import sqlite3,collections,sys,statistics as S
sys.path.insert(0,'tools')
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
U={n:(m,b,s,air) for n,m,b,s,air in c.execute('select name,cost_m,builder,speed,air from unitdefs where builder=1 and speed>0 and factory=0')}
ok=lambda k:k in U and 'com' not in k[3:6]
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
L=[]
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r)
    if not q: continue
    m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    W=[t for t,v in q.items() if v[1]]
    if not W or (c.execute('select max(f) from d_res where replay_id=?',(r,)).fetchone()[0] or 0)<27000: continue
    x=collections.Counter(); N=len(W)
    for t,k,d,z,kt in c.execute('select team,def,done_f,died_f,killer_team from d_unit where replay_id=? and done_f>0',(r,)):
        if t not in W or not ok(k): continue
        if 14400<=d<=27000: x['made']+=1/N; x['made_m']+=U[k][0]/N
        if z and 14400<=z<=27000: x['gone']+=1/N; x['gone_m']+=U[k][0]/N
        if d<=14400<(z or 9e9): x['had']+=1/N
        if d<=27000<(z or 9e9): x['end']+=1/N
    L.append(x)
print('winners',len(L),{k:round(S.median(x[k] for x in L),1) for k in('had','made','gone','end','made_m','gone_m')})
import watch
for run in sys.argv[1:]:
    X,D,last,H=watch.track(run)
    for s,name in((True,run),(False,'BARb')):
        x=collections.Counter(); K=collections.Counter(); kk=collections.Counter()
        for v in X.values():
            if bool(v[0])!=s or not ok(v[2]): continue
            a,b=v[3][0][0],v[3][-1][0]
            if 14400<a<=27000: x['made']+=.25; x['made_m']+=U[v[2]][0]/4; K[v[2]]+=1
            if a<=14400<b: x['had']+=.25
            if a<=27000<b: x['end']+=.25
        for d in D:
            if bool(d[2])==s and ok(d[4]) and 14400<=d[0]<=27000 and float(d[7] or 0)>=100: x['gone']+=.25; x['gone_m']+=U[d[4]][0]/4; kk[d[9]]+=1
        print(name,{k:round(x[k],1) for k in('had','made','gone','end','made_m','gone_m')},'made',dict(K.most_common(5)),'killed by',dict(kk.most_common(5)))
