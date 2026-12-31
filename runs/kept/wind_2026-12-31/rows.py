"""Wind generators in rows: how many one builder raises one after another, and how far apart; winners of recorded team games
(mean wind 8-12.5 only) against ours. Also wind and Solars finished by 5 and 10 min, a player. python -P rows.py <runs>"""
import sqlite3,collections,statistics as S,re,sys,math
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
S_={n for n,s,f in c.execute('select name,speed,factory from unitdefs') if s==0}
def rows(J):
    out=[];d=[]
    for q in J.values():
        q.sort(); n=0; last=None
        for f,k,x,z in q+[(9e9,'',0,0)]:
            if k[3:]=='win':
                if n: d.append(math.hypot(x-last[0],z-last[1]))
                n+=1; last=(x,z)
            else:
                if n: out.append(n)
                n=0
    return out,d
def show(n,out,d,e): print(f"{n}: rows {len(out)}, mean {S.mean(out):.1f}, wind built in a row of 3 or more {sum(x for x in out if x>2)/sum(out):.0%}, next one {S.median(d) if d else 0:.0f} away | a player by 5/10 min: wind {e[0]:.1f}/{e[1]:.1f} Solars {e[2]:.1f}/{e[3]:.1f}")
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
O=[];D=[];E=[]
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r)
    if not q: continue
    m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    N=sum(1 for v in q.values() if v[1])
    wd=[x[0] for x in c.execute('select wind from d_res where replay_id=? and f<27000 and wind is not null',(r,))]
    if not N or not wd or not 8<=S.mean(wd)<=12.5: continue
    J=collections.defaultdict(list); e=[0]*4
    for t,k,b,x,z,bf,df in c.execute('select team,def,builder_u,x,z,born_f,done_f from d_unit where replay_id=? and born_f<18000 and builder_u is not null',(r,)):
        if t in q and q[t][1] and k in S_:
            J[b].append((bf,k,x,z))
            if k[3:] in('win','solar') and df: i=0 if k[3:]=='win' else 2; e[i]+=(df<=9000)/N; e[i+1]+=(df<=18000)/N
    o,d=rows(J); O+=o; D+=d; E.append(e)
show(f'winners ({len(E)} games)',O,D,[S.median(x[i] for x in E) for i in range(4)])
for run in sys.argv[1:]:
    J=collections.defaultdict(list); e=[0]*4
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@(\d+),(\d+)',l)
        if m and int(m[1])<18000: J[m[2]].append((int(m[1]),m[3],int(m[4]),int(m[5])))
        m=re.search(r'\[ANV\] built \w\w\w(win|solar) t=(\d+)',l)
        if m: i=0 if m[1]=='win' else 2; e[i]+=(int(m[2])<=300)/4; e[i+1]+=(int(m[2])<=600)/4
    o,d=rows(J)
    if o: show(run,o,d,e)
