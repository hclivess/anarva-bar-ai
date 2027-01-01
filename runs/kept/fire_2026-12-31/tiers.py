"""Fighter metal raised by tier and 5 minutes (ground, no anti-air kinds), ours, BARb's and the 4v4 winners'; and what a metal raised in that window killed, by tier and side. Tier from the built table (tl). args: runs"""
import sys,collections,sqlite3; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed,range,air,builder from unitdefs')}
b=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True); tl={u:t for u,t in b.execute('select unit,max(tl) from built group by unit')}
AA={'armjeth','corcrash','armyork','armaak','coraak','corsent','armsam','cormist','legaa'}
mob=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not ud[k][4] and not ud[k][5] and not k.endswith('com') and k not in AA
win=lambda f:min(f//9000,8)
R=[collections.defaultdict(collections.Counter) for _ in(0,1)];K=[collections.defaultdict(collections.Counter) for _ in(0,1)];miss=collections.Counter()
for run in sys.argv[1:]:
    U,D,last,h=watch.track(run); born={}
    for u,v in U.items():
        if mob(v[2]) and v[3]:
            if v[2] not in tl: miss[v[2]]+=ud[v[2]][0]; continue
            s=0 if v[0] else 1; w=win(v[3][0][0]); R[s][w][tl[v[2]]]+=ud[v[2]][0]; born[u]=w
    for d in D:
        if d[4] not in ud or d[7]<100: continue
        try: k=int(d[8])
        except: continue
        if k in born and d[9] in tl: K[1 if d[2] else 0][born[k]][tl[d[9]]]+=ud[d[4]][0]
W=collections.defaultdict(collections.Counter)
for g,_ in b.execute("select id,map from replays where format='4v4'").fetchall():
    won={t for t,w in b.execute('select team,won from teams where replay_id=?',(g,)) if w}
    for f,t,u,m,l in b.execute('select frame,team,unit,metal,tl from built where replay_id=?',(g,)):
        if t in won and mob(u): W[win(f)][l]+=m
sh=lambda c:' '.join(f'T{t} {100*v/max(sum(c.values()),1):.0f}%' for t,v in sorted(c.items()))
for w in range(9): print(f'{5*w:2}+ min | ours {sh(R[0][w])} | BARb {sh(R[1][w])} | winners {sh(W[w])} || killed a metal: ours',{f'T{t}':round(K[0][w][t]/v,2) for t,v in sorted(R[0][w].items())},'BARb',{f'T{t}':round(K[1][w][t]/v,2) for t,v in sorted(R[1][w].items())})
for s,n in((0,'ours'),(1,'BARb')): print(n,'all:',{f'T{t}':(round(sum(x[t] for x in R[s].values())),round(sum(x[t] for x in K[s].values())/max(sum(x[t] for x in R[s].values()),1),2)) for t in(1,2,3)})
print('no tier known',dict(miss.most_common(8)))
