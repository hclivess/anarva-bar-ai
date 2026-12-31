"""What an early advanced plant brought: advanced constructors out and advanced extractors standing, by minute, ours beside winning 4v4 sides. python -P -X utf8 upgrades_close.py <run> .."""
import sqlite3,statistics as st,sys
sys.path.insert(0,'tools'); import watch
D=sqlite3.connect('runs/replays_deep.db'); R=sqlite3.connect('runs/replays.db')
CON={'armack','armacv','armaca','corack','coracv','coraca','legack','legacv','legaca'}; M=(8,10,12,15,20)
moho=lambda d:'moho' in d
have={r[0] for r in D.execute('select distinct replay_id from d_unit')}; W=[]
for (rid,) in R.execute("select id from replays where format='4v4'").fetchall():
    win={t for t,w in R.execute('select team,won from teams where replay_id=?',(rid,)) if w}
    if rid not in have or len(win)!=4: continue
    L=[(d,dn,dd) for d,t,dn,dd in D.execute('select def,team,done_f,died_f from d_unit where replay_id=?',(rid,)) if t in win and dn and dn>0]
    W.append([(sum(d in CON and dn<=m*1800 for d,dn,_ in L),sum(moho(d) and dn<=m*1800 and not(dd and dd>0 and dd<=m*1800) for d,dn,dd in L)) for m in M])
print('winners (median)'.ljust(18),' | '.join(f'{m}:00 con {st.median(w[i][0] for w in W):.0f} up {st.median(w[i][1] for w in W):.0f}' for i,m in enumerate(M)))
for run in sys.argv[1:]:
    U=watch.track(run)[0]; nt={str(u[1]) for u in U.values() if u[0]}; con=[u[3][0][0] for u in U.values() if u[0] and u[2] in CON and u[3]]
    H={}; cur=0
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1 and p[0].isdigit(): cur=int(p[0]); H[cur]=0
        elif len(p)>=7 and p[0] in nt and moho(p[1]) and int(p[6])>=100: H[cur]+=1
    print(run.ljust(18),' | '.join(f'{m}:00 con {sum(x<=m*1800 for x in con)} up {next((H[f] for f in sorted(H,reverse=True) if f<=m*1800),0)}' for m in M))
