"""Large fights (500+ metal fallen, fight_sizes_real.py): damage dealt as share of the victims' cost (damage / full health x metal), both ways, against the metal that fell; from the tapes' E 9 (hits on ours) and E 17 (hits on theirs by the tape's own player). args: to_minute runs.."""
import sys,sqlite3,collections,re
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed,hp from unitdefs')}
to=float(sys.argv[1])*1800
KD=[collections.Counter(),collections.Counter()]
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run)
    L=sorted((d[0],d[5],d[6],bool(d[2]),ud[d[4]][0],d[1],d[4]) for d in D if d[4] in ud and ud[d[4]][3] and not d[4].endswith('com') and d[7]>=100 and d[0]<to)
    dead={x[5]:x[0] for x in L}
    W=[[0,0,0,0],[0,0,0,0]]; un=0  # per victim side: worth damaged, worth of it on units dead by 20:00, dead cost, damage by nobody known
    for t in range(4):
        f=0
        for l in open(f'runs/{run}/g00/tape_{t}.txt',encoding='utf8',errors='replace'):
            if l[:4]=='E 3 ':
                f=int(l.split()[2])
                if f>to: break
            elif l[:4]=='E 9 ' or l[:5]=='E 17 ':
                q=l.split(); v,a,d=int(q[2]),int(q[3]),float(q[4]); u=U.get(v)
                if not u or u[2] not in ud or not ud[u[2]][3] or u[2].endswith('com'): continue
                ours=q[1]=='9'
                if bool(u[0])!=ours: continue
                if not ours and (a not in U or U[a][1]!=t): continue
                s=0 if ours else 1; w=d/ud[u[2]][4]*ud[u[2]][0]
                W[s][0]+=w; W[s][1]+=w*(v in dead)
                if a in U: KD[1-s][U[a][2]]+=w
                elif ours: W[s][3]+=w
    for s in(0,1): W[s][2]=sum(x[4] for x in L if x[3]==(s==0))
    for s,n in((0,'hits on ours'),(1,'hits on theirs')):
        w=W[s]; print(run,n,f'worth {w[0]:.0f} | of it on units that died {w[1]:.0f} ({100*w[1]/max(1,w[0]):.0f}%) | died {w[2]} | worth hit per metal dead {w[0]/max(1,w[2]):.2f} | by unknown {w[3]:.0f}')
print('dealt by ours',[(k,round(x)) for k,x in KD[0].most_common(9)]); print('dealt by theirs',[(k,round(x)) for k,x in KD[1].most_common(9)])
