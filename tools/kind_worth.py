"""What each kind of ground fighter did for the players of 4v4 replays (deep capture), finished between two minutes: metal killed per metal
built and per metal lost, and how long it lived; all players, winners and losers alike, so no kind is judged by who won.
--forecast <file> sets it against `force/metal` terms (kind, value) and gives the rank agreement. A check of a forecast, never a table for the AI.

python -P -X utf8 tools/kind_worth.py [--from 8] [--to 20] [--forecast <file>]"""
import sys,sqlite3,collections; sys.path.insert(0,'tools')
import numpy as np, fights
D=fights.defs(); a=sys.argv[1:]; opt=lambda k,v:a[a.index(k)+1] if k in a else v
F0,F1=int(opt('--from',8))*1800,int(opt('--to',20))*1800
G=lambda n:n in D and D[n][4] and not D[n][5] and not D[n][3] and not D[n][2] and D[n][0]>=50
d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); r=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
K=collections.defaultdict(lambda:[0,0,0,0,set(),[]])
for i, in d.execute("select replay_id from d_meta where status='done'").fetchall():
    x=r.execute('select format,minutes from replays where id=?',(i,)).fetchone()
    if not x or x[0]!='4v4' or x[1]*1800<F1: continue
    U={u:(n,t,p,q,k) for u,n,t,p,q,k in d.execute('select u,def,team,done_f,died_f,killer_u from d_unit where replay_id=?',(i,))}; al=dict(r.execute('select team,ally from teams where replay_id=?',(i,)))
    for u,(n,t,p,q,k) in U.items():
        if G(n) and p and F0<p<=F1:
            z=K[n]; z[0]+=1; z[1]+=D[n][0]*bool(q); z[4].add(i); z[5].append(((q or p+18000)-p)/30)
        if q and n in D and p is not None and k in U and al.get(U[k][1])!=al.get(t) and G(U[k][0]) and U[k][2] and F0<U[k][2]<=F1: K[U[k][0]][2]+=D[n][0]
W={}
if '--forecast' in a:
    for l in open(opt('--forecast',''),encoding='utf8'):
        q=l.split(); W[q[0]]=float(q[1])
print('kind       tier metal    n games  killed/built killed/lost  lived s  forecast')
rows=[(n,z,z[2]/(z[0]*D[n][0]),z[2]/max(z[1],D[n][0])) for n,z in K.items() if z[0]*D[n][0]>=5000 and len(z[4])>=3]
for n,z,b,l in sorted(rows,key=lambda x:-x[2]): print('%-10s %d %7d %5d %3d %10.2f %11.2f %10d %9s'%(n,D[n][6],D[n][0],z[0],len(z[4]),b,l,np.median(z[5]),W.get(n,'')))
c=[(W[n],b,l) for n,z,b,l in rows if n in W]
if len(c)>4:
    rk=lambda v:np.argsort(np.argsort(v)); print('kinds in both',len(c),'rank agreement (1 = same order): with killed/built %.2f, with killed/lost %.2f'%tuple(np.corrcoef(rk([x[0] for x in c]),rk([x[k] for x in c]))[0,1] for k in(1,2)))
