"""The last minutes of a Commander in a deep capture: place, health, its orders, armed units of both sides near it. args: <replay id> <u> <death frame> [seconds before]"""
import sqlite3,sys,math,collections
sys.path.insert(0,'tools'); import live
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); R,u,F=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); B=int(sys.argv[4]) if len(sys.argv)>4 else 120
U={r[0]:r[1:] for r in q.execute('select u,def,team from d_unit where replay_id=?',(R,))}; D=live.deffacts(); T=U[u][1]
side=lambda t:t//3
P=collections.defaultdict(dict)
for f,k,x,z,hp in q.execute('select f,u,x,z,hp from d_pos where replay_id=? and f between ? and ?',(R,F-B*30-300,F)): P[k][f]=(x,z,hp)
at=lambda k,f:next((P[k][g] for g in sorted(P[k],reverse=True) if g<=f),None)
for f in range(F-B*30,F+1,300):
    me=at(u,f)
    if not me: continue
    n=[collections.Counter(),collections.Counter()]
    for k in P:
        if k==u or k not in U or not D.get(U[k][0],{}).get('armed'): continue
        a=at(k,f)
        if a and math.dist(a[:2],me[:2])<700: n[side(U[k][1])!=side(T)][live.hum(U[k][0])]+=1
    print(f'{f//1800}:{f//30%60:02d}',tuple(round(v,2) if v else v for v in me),'| ours',dict(n[0].most_common(5)),'| theirs',dict(n[1].most_common(6)))
for r in q.execute('select f,cmd,params,opts from d_cmd where replay_id=? and u=? and f between ? and ? order by f',(R,u,F-B*30,F)).fetchall()[-14:]: print(f'{r[0]//1800}:{r[0]//30%60:02d}',r[1:])
