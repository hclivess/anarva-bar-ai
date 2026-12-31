"""With "fall" as the first word: who stood there when a building fell, instead.
Who stands there when ground fighters of the other side come within R of a building of a side that had none so near for a minute: the metal of its
own fighters within R then and 20 s later, against theirs; 8:00 to 25:00. python -P met.py players | ours <runs>"""
import sys,sqlite3,collections,math,statistics as S,numpy as np
sys.path.insert(0,'tools')
FALL=sys.argv[1]=='fall'
if FALL: del sys.argv[1]
R=900; c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={n:(m,a,b,s,air) for n,m,a,b,s,air in c.execute('select name,cost_m,armed,builder,speed,air from unitdefs')}
fighter=lambda k: k in U and U[k][1] and U[k][3] and not U[k][2] and not U[k][4] and 'com' not in k[3:6]
def meets(P,B,sides):
    """P[slot][side]=[(x,z,metal)], B=[(side,x,z,from slot,to slot)]; a raid is told once a building's cell a minute"""
    out={s:[] for s in sides}; last={}
    if FALL:
        for s,x,z,a,b in B:
            k=b-1 if b in P else b
            if k not in P: continue
            g=lambda q: sum(m for a2,b2,m in P[k][q] if math.hypot(a2-x,b2-z)<=R)
            o=[q for q in sides if q!=s][0]; m,h=g(s),g(o)
            if h: out[s].append((m,m,h))
        return out
    A={k:{s:np.array(v[s],float).reshape(-1,3) for s in sides} for k,v in P.items()}
    for k in sorted(A):
        for s,x,z,a,b in B:
            if not a<=k<b: continue
            o=[q for q in sides if q!=s][0]; T=A[k][o]
            if not len(T): continue
            near=np.hypot(T[:,0]-x,T[:,1]-z)<=R
            if not near.any(): continue
            c0=(s,int(x//R),int(z//R)); new=all(k-last.get((s,c0[1]+i,c0[2]+j),-99)>6 for i in(-1,0,1) for j in(-1,0,1)); last[c0]=k
            if not new: continue
            def mine(kk):
                M=A.get(kk,A[k])[s]; return float(M[np.hypot(M[:,0]-x,M[:,1]-z)<=R][:,2].sum()) if len(M) else 0.0
            out[s].append((mine(k),mine(k+2),float(T[near][:,2].sum())))
    return out
def tell(name,L):
    if not L: return
    print(f"{name:14} raids {len(L):5} theirs {S.median(x[2] for x in L):5.0f} metal | nobody there {100*sum(x[0]==0 for x in L)/len(L):3.0f}%, after 20 s {100*sum(x[1]==0 for x in L)/len(L):3.0f}% | as strong {100*sum(x[0]>=x[2] for x in L)/len(L):3.0f}%, after 20 s {100*sum(x[1]>=x[2] for x in L)/len(L):3.0f}% | ours/theirs metal there, median {S.median(x[0]/x[2] for x in L):.2f}")
def players():
    w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True); T=collections.defaultdict(dict)
    for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
    tot={True:[],False:[]}; n=0
    for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
        q=T.get(r)
        if not q: continue
        m=collections.Counter(a for a,_ in q.values())
        if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
        D={u:(k,t,x,z,d,e) for u,k,t,x,z,d,e in c.execute('select u,def,team,x,z,done_f,died_f from d_unit where replay_id=? and done_f>0',(r,)) if t in q}
        sides=list(m); P=collections.defaultdict(lambda:{s:[] for s in sides}); seen=set()
        for f,u,x,z in c.execute('select f,u,x,z from d_pos where replay_id=? and f between 14400 and 45000',(r,)):
            i=D.get(u); k=f//300
            if i and fighter(i[0]) and f>=i[4] and (k,u) not in seen: seen.add((k,u)); P[k][q[i[1]][0]].append((x,z,U[i[0]][0]))
        if not P: continue
        n+=1; B=[(q[i[1]][0],i[2],i[3],i[4]//300,int((i[5] or 9e9)//300)) for i in D.values() if i[0] in U and not U[i[0]][3]]
        o=meets(P,B,sides)
        for s in sides: tot[bool(next(v[1] for v in q.values() if v[0]==s))]+=o[s]
    print('games',n); tell('players won',tot[True]); tell('players lost',tot[False])
def ours(run):
    import watch
    X,D,last,H=watch.track(run); P=collections.defaultdict(lambda:{0:[],1:[]}); seen=set()
    for u,(o,team,k,pos,*_) in X.items():
        if fighter(k):
            for p in pos:
                s=int(p[0]//300)
                if 48<=s<=150 and (s,u) not in seen: seen.add((s,u)); P[s][0 if o else 1].append((p[1],p[2],U[k][0]))
    B={}; f=0
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)<6: f=int(p[0]) if p[0].isdigit() else f; continue
        k=p[1] if p[1] in U else p[2]
        if k in U and not U[k][3] and float(p[6])>=100:
            b=B.setdefault((int(p[0])//4,k,p[3],p[4]),[f//300,0]); b[1]=f//300
    V=[(s,float(x),float(z),a,b+3) for (s,k,x,z),(a,b) in B.items()]
    if FALL: V=[(0 if d[2] else 1,d[5],d[6],0,d[0]//300) for d in D if d[4] in U and not U[d[4]][3] and d[9] and 14400<=d[0]<=45000 and float(d[7] or 0)>=100]
    o=meets(P,V,[0,1]); tell(run+' ours',o[0]); tell(run+' BARb',o[1])
players() if sys.argv[1]=='players' else [ours(r) for r in sys.argv[2:]]
