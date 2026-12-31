"""For each player who reclaimed finished Solars/Wind/converters: the state at the median reclaim, and what went up on that ground."""
import sqlite3, collections, statistics as S, bisect
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); c2=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
D={r[0]:r[1:] for r in c.execute("select name,cost_m,cost_e,speed,factory,builder,buildtime from unitdefs")}
W={(r,t):w for r,t,w in c2.execute('select replay_id,team,won from teams')}
ids={r for r,_ in W}; deep={r[0] for r in c.execute('select distinct replay_id from d_unit')}
print('deep replays',len(deep),'of them with a known result',len(deep&ids))
rows=c.execute("select u.replay_id,u.team,u.def,u.died_f,u.x,u.z,u.done_f,u.killer_u from d_unit u join unitdefs k on k.name=u.killer_def where u.died_f>0 and u.done_f>0 and u.weapon is null and u.killer_team=u.team and k.builder=1").fetchall()
P=collections.defaultdict(list)
for r in rows:
    if r[2][3:]=='solar': P[r[0],r[1]].append(r)
won=[W.get(k) for k in P if k in W]; print('players',len(P),'known',len(won),'won',sum(1 for x in won if x))
st=[];nxt=collections.Counter();full=0;tot=0;first=[];lagF=[]
for (r,t),L in P.items():
    f=S.median(x[3] for x in L); U=c.execute("select def,x,z,born_f,done_f,died_f from d_unit where replay_id=? and team=?",(r,t)).fetchall()
    alive=lambda k,f:sum(1 for u in U if u[0][3:]==k and u[4] and 0<u[4]<=f and not(u[5] and 0<u[5]<=f))
    e=c.execute("select e_inc,e_cur,e_sto,e_pull,m_inc,m_cur,m_sto,e_exp from d_res where replay_id=? and team=? and f<=? order by f desc limit 1",(r,t,f)).fetchone()
    if not e: continue
    fus=[u[4] for u in U if u[0][3:] in('fus','afus','ckfus') and u[4]]
    if fus: lagF.append((f-min(fus))/1800)
    st.append((f/1800,e[0],e[1]/max(e[2],1),e[3]/max(e[0],1),e[4],e[5]/max(e[6],1),alive('solar',min(x[3] for x in L)-1),len(L),alive('fus',f),alive('afus',f),20*alive('solar',min(x[3] for x in L)-1)/max(e[0],1)))
    for x in L:
        tot+=1
        n=[u for u in U if D.get(u[0]) and D[u[0]][2]==0 and u[3]>x[3]-30 and u[3]<x[3]+5400 and abs(u[1]-x[4])<88 and abs(u[2]-x[5])<88]
        if n: nxt[min(n,key=lambda u:u[3])[0][3:]]+=1
q=lambda i:[round(v,2) for v in S.quantiles([s[i] for s in st],n=4)]
for i,l in enumerate(['minute','energy income','energy store full','energy asked/income','metal income','metal store full','Solars before','Solars reclaimed','Fusions','Adv Fusions','Solars share of energy']): print(f'{l:24}',q(i))
print('minutes after the first Fusion',[round(v,1) for v in S.quantiles(lagF,n=4)],len(lagF),'of',len(st))
print('ground used again within 3 min',sum(nxt.values()),'of',tot,nxt.most_common(9))
