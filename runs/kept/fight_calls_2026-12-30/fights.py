import os,sys,sqlite3,collections,numpy as np; sys.path.insert(0,'tools')
import fights
D=fights.defs(); d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); r=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
S={}
for n in D:
    if not D[n][4] or D[n][5] or D[n][2]: continue
    u=d.execute('select hp from unitdefs where name=?',(n,)).fetchone(); w=d.execute('select sum(damage/max(reload,0.03)) from weapondefs where unit=? and damage>0',(n,)).fetchone()
    if u and w[0]: S[n]=(w[0],u[0],D[n][1],D[n][0],D[n][3])
# fights: 20 s x 900 cells around deaths of ground units; both sides' armed units within 700 at its start
X=[]
for i, in d.execute("select replay_id from d_meta where status='done'").fetchall():
    x=r.execute('select format,minutes from replays where id=?',(i,)).fetchone()
    if not x or x[0]!='4v4': continue
    al=dict(r.execute('select team,ally from teams where replay_id=?',(i,)))
    U={u:(n,al.get(t),p,q,a,b) for u,n,t,p,q,a,b in d.execute('select u,def,team,done_f,died_f,x,z from d_unit where replay_id=?',(i,)) if n in S and p is not None}
    P=collections.defaultdict(list)
    for f,u,a,b in d.execute('select f,u,x,z from d_pos where replay_id=? and f between 5400 and 45000 and f%150=0',(i,)):
        v=U.get(u)
        if v and not S[v[0]][4] and v[2]<=f: P[f].append((v[1],u,v[0],a,b))
    st=[(v[1],u,v[0],v[4],v[5],v[2],v[3] or 1e9) for u,v in U.items() if S[v[0]][4] and v[4] is not None]
    dead=sorted((v[3],u) for u,v in U.items() if v[3] and 5400<v[3]<=44000); busy=[]
    for f,u in dead:
        f0=(f//150)*150; at=next((q for q in P.get(f0,[]) if q[1]==u),None)
        if not at or any(abs(f-a)<900 and np.hypot(at[3]-b,at[4]-c)<1400 for a,b,c in busy): continue
        busy=[z for z in busy if f-z[0]<900]+[(f,at[3],at[4])]
        near=[q for q in P[f0] if np.hypot(q[3]-at[3],q[4]-at[4])<700]+[q[:5] for q in st if q[5]<=f0<q[6] and np.hypot(q[3]-at[3],q[4]-at[4])<700]
        s=[[q for q in near if q[0]==k] for k in(0,1)]
        if min(len(s[0]),len(s[1]))<3: continue
        lost=[sum(S[q[2]][3] for q in s[k] if (U[q[1]][3] or 1e9)<=f0+900) for k in(0,1)]; m=[sum(S[q[2]][3] for q in s[k]) for k in(0,1)]
        if sum(lost)<200: continue
        # inner sums that make any exponent: A = sum dps, H = sum hp, N
        X.append([[(S[q[2]][0],S[q[2]][1],S[q[2]][2],S[q[2]][3]) for q in s[k]] for k in(0,1)]+[lost,m]+[[collections.Counter(q[2] for q in s[k]) for k in(0,1)]])
import pickle; pickle.dump(X,open(os.environ['TEMP']+'/lan.pkl','wb'))
