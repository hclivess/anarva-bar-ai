"""Economy of each player of a deep capture, minute by minute: metal and energy made a second, metal in store; extractors, upgraded ones, build power standing, fighters' metal made; firsts. args: <replay id> [names of teams, comma separated]"""
import sqlite3,sys,collections
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); R=sys.argv[1]; N=dict(enumerate((sys.argv[2] if len(sys.argv)>2 else '').split(',')))
C=[x[1] for x in q.execute('pragma table_info(d_res)')]; pick=lambda *o: next((c for c in o if c in C),None)
mi,ei,ms=pick('m_inc','minc','m_income'),pick('e_inc','einc','e_income'),pick('m','m_cur','m_sto')
if not(mi and ei and ms): sys.exit(f'columns {C}')
D={r[0]:r for r in q.execute('select name,cost_m,buildpower,factory,armed,static,air,builder,cost_e from unitdefs')}
U=q.execute("select u,def,team,born_f,being_built,done_f,died_f from d_unit where replay_id=?",(R,)).fetchall(); teams=sorted({u[2] for u in U if u[2]<6})
ex=lambda d:d[3:] in('mex','amex','mext15','mexbal'); up=lambda d:'moho' in d
for t in teams:
    print('==',t,N.get(t,'')); 
    for m in (2,4,6,8,10,12,14,16,18,20,24,28,32,36,40):
        f=m*1800; r=q.execute(f'select avg({mi}),avg({ei}),avg({ms}) from d_res where replay_id=? and team=? and f between ? and ?',(R,t,f-900,f)).fetchone()
        if not r or r[0] is None: continue
        S=[u for u in U if u[2]==t and u[5] is not None and u[5]<=f and (u[6] is None or u[6]>f) and u[1] in D]
        made=[u for u in U if u[2]==t and u[5] is not None and u[5]<=f and u[1] in D]
        fi=sum(D[u[1]][1] for u in made if D[u[1]][4] and not D[u[1]][5] and not D[u[1]][7]); tw=sum(D[u[1]][1] for u in made if D[u[1]][4] and D[u[1]][5])
        print(f'{m:3d} metal {r[0]:6.1f} energy {r[1]:7.0f} store {r[2]:6.0f} | ext {sum(ex(u[1]) for u in S):3d} up {sum(up(u[1]) for u in S):3d} | bp {sum(D[u[1]][2] or 0 for u in S if not D[u[1]][3]):6.0f} labs {sum(bool(D[u[1]][3]) for u in S):2d} | fighters made {fi:7.0f} towers {tw:6.0f}')
