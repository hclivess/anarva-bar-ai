"""Where the winners' metal comes from at 10/12/15 min, a player (recorded team games): extractors by their spot's metal (ratio basic 1, advanced 4), converters by what the energy feeds, the rest (wrecks, reclaim, shares)."""
import sqlite3,collections,statistics as S
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); w=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
T=collections.defaultdict(dict)
for r,t,a,won in w.execute('select replay_id,team,ally,won from teams'): T[r][t]=(a,won)
R=collections.defaultdict(list)
for (r,) in c.execute('select distinct replay_id from d_meta').fetchall():
    q=T.get(r)
    if not q: continue
    m=collections.Counter(a for a,_ in q.values())
    if len(m)!=2 or min(m.values())<3 or max(m.values())>5: continue
    W=[t for t,v in q.items() if v[1]]; N=len(W)
    if not N: continue
    sp=c.execute('select x,z,metal from d_spot where replay_id=?',(r,)).fetchall()
    B=[x for x in c.execute("select team,def,x,z,done_f,died_f from d_unit where replay_id=? and done_f>0 and (def like '___mex' or def like '___moho' or def like '___mext15' or def like '%makr' or def like '%conv')",(r,)) if x[0] in W]
    end=c.execute('select max(f) from d_res where replay_id=?',(r,)).fetchone()[0] or 0
    dr=c.execute("select f,gone_f,metal from d_feat where replay_id=? and gone_f is not null and metal>0",(r,)).fetchall() if False else []
    for mi in(8,10,12,15,18):
        f=mi*1800
        if end<f: continue
        n=collections.Counter()
        for t,k,x,z,a,b in B:
            if a<=f<(b or 9e9): n['adv' if k[3:]=='moho' else 'conv' if ('makr' in k or 'conv' in k) else 'basic']+=1/N
        inc=[x for x in c.execute('select team,avg(m_inc),avg(m_share) from d_res where replay_id=? and f between ? and ? group by team',(r,f-900,f+900)) if x[0] in W]
        R[mi].append((r[:6],n,sum(x[1] for x in inc)/N))
for mi in R: print(mi,'min n',len(R[mi]),'| metal/s median',round(S.median(x[2] for x in R[mi]),1),'mean',round(S.mean(x[2] for x in R[mi]),1),'|',' '.join(f"{k} {S.median(x[1][k] for x in R[mi]):.1f}" for k in('basic','adv','conv')))
print('sides at 15 min:',[(a,round(i),round(n['basic'],1),round(n['adv'],1),round(n['conv'],1)) for a,n,i in sorted(R[15],key=lambda x:-x[2])])
