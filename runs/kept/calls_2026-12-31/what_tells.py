# what at the moment of a call for help tells how much then falls: 'fell' = worth of our buildings within 900 in the next 60 s; share of all that fell held by the top tenth of the calls ranked by each sign
import re,sys,sqlite3,math; sys.path.insert(0,'tools'); import watch,bisect
C={n:(m+e/70,m,a,b,f,s) for n,m,e,a,b,f,s in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,cost_e,armed,builder,factory,static from unitdefs')}
for r in sys.argv[1:]:
    U,D=watch.track(r)[:2]; B=[x for x in D if x[2] and x[4] in C and int(x[1]) not in U and x[7]>=100]; S=[]
    foes={k:([p[0] for p in u[3]],u[3],C[u[2]][1]) for k,u in U.items() if not u[0] and u[2] in C and C[u[2]][2] and not C[u[2]][3]}
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'RAIDP\] f=(\d+) home n=\d+ at=\((-?\d+),(-?\d+)\) foes=(\d+) .*? now=(\d+)s .*saved=(-?\d+) kills=(\d+) cost=(\d+)',l)
        if not m: continue
        f,x,z,n,now,sv,k,c=map(float,m.groups()); d=lambda b:math.hypot(b[5]-x,b[6]-z)
        real=0
        for a,P,w in foes.values():
            i=bisect.bisect_right(a,f)-1
            if i>=0 and f-a[i]<=90 and math.hypot(P[i][1]-x,P[i][2]-z)<=900: real+=w
        S.append(dict(fell=sum(C[b[4]][0] for b in B if f<=b[0]<=f+1800 and d(b)<=900),before=sum(C[b[4]][0] for b in B if f-900<=b[0]<f and d(b)<=900),
          worth_there=sum(C[b[4]][0] for b in B if b[0]>=f and d(b)<=900),foes=n,group=k,true_foes=real,soon=-now,told=sv))
    T=sum(s['fell'] for s in S); n=len(S); print(r,'calls',n,'fell',round(T),'best possible',round(100*sum(sorted((s['fell'] for s in S),reverse=True)[:n//10])/T),'%',end=' | ')
    for key in('group','true_foes','foes','before','worth_there','told','soon'):
        q=sorted(S,key=lambda s:-s[key])[:n//10]; print(key,round(100*sum(s['fell'] for s in q)/T),'%',end=', ')
    print()
