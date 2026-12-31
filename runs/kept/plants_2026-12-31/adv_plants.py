"""When a winning 4v4 side begins and finishes its advanced plants: the minute and the metal the side had finished by then, beside ours (from the recorder, finished only). python -P -X utf8 adv_plants.py <run> .."""
import sqlite3,statistics as st,sys
sys.path.insert(0,'tools'); import watch
D=sqlite3.connect('runs/replays_deep.db'); R=sqlite3.connect('runs/replays.db')
U={r[0]:r[1:] for r in D.execute('select name,cost_m,factory,tl from unitdefs')}
adv=lambda d: d in U and U[d][1] and U[d][0]>1500
have={r[0] for r in D.execute('select distinct replay_id from d_unit')}; W=[]
for (rid,) in R.execute("select id from replays where format='4v4'").fetchall():
    win={t for t,w in R.execute('select team,won from teams where replay_id=?',(rid,)) if w}
    if rid not in have or len(win)!=4: continue
    L=[(d,t,b,dn) for d,t,b,dn in D.execute('select def,team,born_f,done_f from d_unit where replay_id=?',(rid,)) if t in win and d in U and not d.endswith('com')]
    done=lambda f: sum(U[d][0] for d,t,b,dn in L if dn and 0<dn<=f)
    A=sorted((b,dn or 0,t) for d,t,b,dn in L if adv(d)); W.append([(b/1800,dn/1800,done(b)) for b,dn,t in A])
for i in range(4):
    w=[x[i] for x in W if len(x)>i]
    q=lambda j:[round(v,1 if j<2 else None) for v in st.quantiles([x[j] for x in w],n=4)]
    print(f'winners, advanced plant {i+1} ({len(w)} of {len(W)}): begun',q(0),'done',q(1),'side had finished metal',q(2))
for run in sys.argv[1:]:
    seen={}; nt=None; U_=watch.track(run)[0]; nt={str(u[1]) for u in U_.values() if u[0]}; cur=0
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1 and p[0].isdigit(): cur=int(p[0])
        elif len(p)>=7 and adv(p[1]):
            k=(p[0] in nt,p[0],p[1],p[3],p[4]); e=seen.setdefault(k,[cur/1800,0])
            if int(p[6])>=100 and not e[1]: e[1]=cur/1800
    for s in(True,False): print(run,'us' if s else 'BARb',[(k[2],'p'+k[1],round(e[0],1),round(e[1],1)) for k,e in sorted(seen.items(),key=lambda x:x[1]) if k[0]==s][:7])
