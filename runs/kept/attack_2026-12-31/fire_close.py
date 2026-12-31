"""Closes the fire the target choice counts on ([ANV-AIM] rate, damage a second): for every aim until the gun's next one, the foe's or the gun's death, or 20 s: 5 s steps with the foe within the gun's range, promised rate x seconds against what that gun's hits really took off it (tape E 17). args: to_minute runs.."""
import sys,sqlite3,collections,bisect,re
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,range from unitdefs')}
to=float(sys.argv[1])*1800; K=collections.defaultdict(lambda:[0,0,0]); drop=collections.Counter(); Z=collections.defaultdict(lambda:[0,0,0]); W=collections.Counter(); M=collections.Counter(); M2=collections.Counter(); V=collections.defaultdict(lambda:[0,0])
for run in sys.argv[2:]:
    U,D,last,H=watch.track(run); dead={}
    for d in D: dead[d[1]]=d[0]
    hit=collections.Counter(); tot=collections.Counter()
    for t in range(4):
        f=0
        for l in open(f'runs/{run}/g00/tape_{t}.txt',encoding='utf8',errors='replace'):
            if l[:4]=='E 3 ':
                f=int(l.split()[2])
                if f>to: break
            elif l[:5]=='E 17 ':
                q=l.split(); a=int(q[3])
                if a in U and U[a][1]==t: hit[a,int(q[2]),f//150]+=float(q[4]); tot[a,f//150]+=float(q[4])
    A=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-AIM\] f=(\d+) u=(\d+) (\w+) #(\d+) (\w+) threat=(-?\d+) rate=([\d.]+) left=(-?\d+)',l)
        if m and int(m[1])<to: A[int(m[2])].append((int(m[1]),int(m[4]),float(m[7]),m[3],m[5],float(m[8])))
    pos=lambda i,f:(lambda P,j:P[j] if j>=0 else None)(U[i][3],bisect.bisect_right([q[0] for q in U[i][3]],f)-1) if i in U and U[i][3] else None
    for u,S in A.items():
        for n,(f,e,r,k,ek,left) in enumerate(S):
            end=min(S[n+1][0] if n+1<len(S) else 1e9,dead.get(u,1e9),dead.get(e,1e9),f+600)
            if n+1<len(S) and end==S[n+1][0] and S[n+1][1]!=e and dead.get(e,1e9)>end:
                p,q=pos(u,end),pos(e,end); inr=p and q and (p[1]-q[1])**2+(p[2]-q[2])**2<=(ud.get(k,(0,0))[1] or 0)**2
                drop['left alive in range' if inr else 'left alive out of range']+=1
                if inr and q[3]<=50: drop['  of these at half health or less']+=1
            for b in range(f//150+1,int(end//150)):
                p,q=pos(u,b*150),pos(e,b*150)
                if p and q and (p[1]-q[1])**2+(p[2]-q[2])**2<=(ud.get(k,(0,0))[1] or 0)**2:
                    K[k][0]+=1; K[k][1]+=r*5; K[k][2]+=hit[u,e,b]
                    V[k][0]+=tot[u,b]
                    d=((p[1]-q[1])**2+(p[2]-q[2])**2)**.5/((ud.get(k,(0,1))[1]) or 1)
                    s='hits it' if hit[u,e,b] else 'hits another' if tot[u,b] else 'hits nothing'
                    Z[s][0]+=1; Z[s][1]+=r*5; Z[s][2]+=hit[u,e,b]
                    mv=(lambda a,c:bool(a and c and (a[1]-c[1])**2+(a[2]-c[2])**2>900))(pos(u,b*150-150),p); M[mv,'deep' if d<.8 else 'edge',s]+=1; M2[mv,p[4],s]+=1
                    if s=='hits nothing': W['order '+str(p[4])]+=r*5; W['deep in range' if d<.8 else 'at the edge']+=r*5; W['moved' if (lambda a,c:a and c and (a[1]-c[1])**2+(a[2]-c[2])**2>900)(pos(u,b*150-150),p) else 'stood']+=r*5; W['first 5 s of the aim' if b*150-f<=150 else 'later']+=r*5
P_=sum(x[1] for x in K.values()); H_=sum(x[2] for x in K.values()); T_=sum(x[0] for x in V.values())
print(f'promised {P_:.0f} landed on the foe aimed at {H_:.0f} = {H_/P_:.2f}; by the same guns on anyone {T_:.0f} = {T_/P_:.2f}; steps {sum(x[0] for x in K.values())}')
print(dict(drop))
print([(k,x[0],round(x[2]/max(1,x[1]),2)) for k,x in sorted(K.items(),key=lambda y:-y[1][1])[:16]])
for s,x in Z.items(): print(s,x[0],f'steps, promised {x[1]:.0f}, landed {x[2]:.0f} = {x[2]/max(1,x[1]):.2f}')
q=Z['hits nothing'][1]; print('hits nothing, by promised:',{k:f'{100*v/q:.0f}%' for k,v in W.most_common()})
for mv in(True,False):
    for e in('deep','edge'):
        n=sum(M[mv,e,s] for s in Z); print('moved' if mv else 'stood',e,n,'steps, hit it',f"{100*M[mv,e,'hits it']/max(1,n):.0f}%")
    print('   by order:',{o:(sum(M2[mv,o,s] for s in Z),f"{100*M2[mv,o,'hits it']/max(1,sum(M2[mv,o,s] for s in Z)):.0f}%") for o in(10,20,25,0)})
