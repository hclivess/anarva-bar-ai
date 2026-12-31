"""Foes that fell to half health and lived 60 s (hurt_fate.py): the health they had left against what the guns of the other side with them in range could deal until they were out of every gun's reach (5 s steps, damage by what each kind really dealt a second in the same games while it fired). Mirror given. args: to_minute runs.."""
import sys,sqlite3,collections,bisect
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed,range,air,hp from unitdefs')}
to=float(sys.argv[1])*1800; games=[]; dm=collections.Counter(); se=collections.defaultdict(set); hit=collections.defaultdict(set)
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run); dead={}
    for d in D: dead.setdefault(d[1],[]).append(d[0])
    for t in range(4):
        f=0
        for l in open(f'runs/{run}/g00/tape_{t}.txt',encoding='utf8',errors='replace'):
            if l[:4]=='E 3 ':
                f=int(l.split()[2])
                if f>to+1800: break
            elif l[:4]=='E 9 ' or l[:5]=='E 17 ':
                q=l.split(); a=int(q[3]); w=U.get(a)
                if not w or (q[1]=='17' and w[1]!=t): continue
                dm[w[2]]+=float(q[4]); se[w[2]].add((run,a,f//150)); hit[run,a,f//150].add(int(q[2]))
    games.append((run,U,dead))
dps={k:dm[k]/(5*len(se[k])) for k in dm}
for o in(False,True):
    n=c=0; can=collections.Counter(); g0=g1=0; ex=[]
    for run,U,dead in games:
        F=[(i,u[2],ud[u[2]][4] or 0,u[3],[q[0] for q in u[3]]) for i,u in U.items() if u[3] and bool(u[0])!=o and u[2] in ud and ud[u[2]][1] and not ud[u[2]][2] and ud[u[2]][3]]
        for i,u in U.items():
            if u[2] not in ud or bool(u[0])!=o or not ud[u[2]][3] or ud[u[2]][5] or u[2].endswith('com') or not u[3]: continue
            P=u[3]; T=[q[0] for q in P]; k=next((a for a,q in enumerate(P) if q[3]<=50 and a and P[a-1][3]>50),None)
            if k is None or T[k]>to or any(T[k]-60<=d<=T[k]+1800 for d in dead.get(i,[])): continue
            left=P[k][3]/100*ud[u[2]][6]; deal=0; t=T[k]; free=0
            for s in range(6):
                j=bisect.bisect_right(T,t+150*s)-1; any_=0
                for a,kd,r,Q,TT in F:
                    m=bisect.bisect_right(TT,t+150*s)-1
                    if m>=0 and TT[-1]>=t+150*s and (Q[m][1]-P[j][1])**2+(Q[m][2]-P[j][2])**2<=r*r:
                        any_=1; deal+=5*dps.get(kd,0); h=hit.get((run,a,(t+150*s)//150))
                        g0+=1; g1+=bool(h and i in h); free+=bool(h and i not in h)
                if not any_: break
            n+=1; c+=ud[u[2]][0]; q=deal/max(1,left); can['1+' if q>=1 else '0.5-1' if q>=.5 else 'under 0.5']+=ud[u[2]][0]
            can['others hit']+=free
    print('THEIRS that got away' if not o else 'OURS that got away',n,f'metal {c} | guns in range could deal, of the health left:',{k:f'{100*can[k]/c:.0f}%' for k in('1+','0.5-1','under 0.5')},f'| gun-steps in range {g0}, hit it {100*g1/max(1,g0):.0f}%, hit another {100*can["others hit"]/max(1,g0):.0f}%, hit nothing {100*(g0-g1-can["others hit"])/max(1,g0):.0f}%')
