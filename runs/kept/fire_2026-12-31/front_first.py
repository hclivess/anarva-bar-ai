"""Does aiming at the front of a walking group land more? For every 2 s look at which a shell or rocket gun (flight over 0.5 s to its target, no beam) has a target that walks (20 a second and more) with two or more of its side within 300 walking the same way: what the gun landed in the next 4 s on anyone, over what its weapon deals in 4 s. By the target's place in that group along ITS walk (front / middle / rear third) and by its place seen from the gun (nearest / middle / farthest), and how much of it fell on others than the target. The target: theirs by the attack order carried, ours by the last `[ANV-AIM]` within 10 s. Both sides' guns, ours told apart. args: runs"""
import sys,collections,math,sqlite3,bisect,re; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed,range,air from unitdefs')}
wd=collections.defaultdict(list)
for u,rg,rl,dm,ao,ve,ty in db.execute('select unit,range,reload,damage,aoe,velocity,wtype from weapondefs'): wd[u].append((dm/max(rl,.03),rg,rl,dm,ao,ve,ty))
gun={u:max(w) for u,w in wd.items()}
ok=lambda k:k in gun and k in ud and ud[k][2]>0 and not ud[k][4] and not k.endswith('com') and gun[k][5]>0 and gun[k][6] in('Cannon','MissileLauncher','LaserCannon')
A=collections.defaultdict(lambda:[0,0.,0.,0.]);Pk=collections.defaultdict(lambda:collections.defaultdict(lambda:[0,0.,0.]))
for run in sys.argv[1:]:
    U,D,last,h=watch.track(run); aim=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-AIM\] f=(\d+) u=(\d+) \S+ #(\d+)',l)
        if m: aim[int(m[2])].append((int(m[1]),int(m[3])))
    hit=collections.defaultdict(list)
    for t in range(4):
        for l in open(f'runs/{run}/g00/tape_{t}.txt',encoding='utf8',errors='replace'):
            if l[:4]=='E 3 ': f=int(l.split()[2])
            elif l[:4]=='E 9 ' or l[:5]=='E 17 ':
                q=l.split(); v,a=int(q[2]),int(q[3])
                if a in U and v in U and U[a][0]!=U[v][0] and (q[1]=='9' and U[a][1]==t or q[1]=='17' and U[v][1]==t): hit[a].append((f,v,float(q[4])))
    snap=collections.defaultdict(lambda:[{}, {}]); V={}
    for u,v in U.items():
        if v[2] not in ud or ud[v[2]][2]<=0 or ud[v[2]][4]: continue
        for i,p in enumerate(v[3][:-1]):
            n=v[3][i+1]; dt=(n[0]-p[0])/30
            if 0<dt<=4: snap[p[0]//60][0 if v[0] else 1][u]=(p[1],p[2],(n[1]-p[1])/dt,(n[2]-p[2])/dt)
    for u,v in U.items():
        if not ok(v[2]): continue
        d=gun[v[2]]; s=0 if v[0] else 1; hs=hit.get(u,[]); hf=[x[0] for x in hs]
        for p in v[3]:
            if s: T=str(p[5]); T=int(T[1:]) if T[:1]=='#' and T[1:].isdigit() else None
            else: j=bisect.bisect_right(aim[u],(p[0],1<<40))-1; T=aim[u][j][1] if j>=0 and p[0]-aim[u][j][0]<=300 else None
            if T is None: continue
            G=snap[p[0]//60][1-s]
            if T not in G: continue
            x=G[T]; sp=math.hypot(x[2],x[3]); di=math.dist((x[0],x[1]),(p[1],p[2]))
            if sp<20 or di>d[1]*1.02 or di/d[5]<0.5: continue
            C=[y for w,y in G.items() if w!=T and math.dist(y[:2],x[:2])<300 and y[2]*x[2]+y[3]*x[3]>0.5*sp*max(math.hypot(y[2],y[3]),1)]
            if len(C)<2: continue
            al=lambda y:(y[0]*x[2]+y[1]*x[3])/sp
            fr=sum(al(y)>al(x) for y in C)/len(C); ne=sum(math.dist(y[:2],(p[1],p[2]))<di for y in C)/len(C)
            a,b=bisect.bisect_left(hf,p[0]),bisect.bisect_left(hf,p[0]+120); got=sum(z[2] for z in hs[a:b]); oth=sum(z[2] for z in hs[a:b] if z[1]!=T); full=d[0]*4
            th=lambda q,n:n[0] if q<1/3 else n[1] if q<2/3 else n[2]
            for key in(('walk',th(fr,('front','middle','rear'))),('gun',th(ne,('nearest','middle','farthest')))):
                for who in((s,),(2,)):
                    r=A[who+key]; r[0]+=1; r[1]+=got/full; r[2]+=oth/full; r[3]+=di/d[1]
            r=Pk[v[2]][th(fr,('front','middle','rear'))]; r[0]+=1; r[1]+=got/full
for s,n in((2,'BOTH'),(0,'OURS'),(1,'THEIRS')):
    for w,zs in(('walk',('front','middle','rear')),('gun',('nearest','middle','farthest'))):
        print(n,w,' | '.join(f"{z}: {A[(s,w,z)][0]} looks lands {A[(s,w,z)][1]/max(A[(s,w,z)][0],1):.3f} (others {A[(s,w,z)][2]/max(A[(s,w,z)][0],1):.3f}) at {A[(s,w,z)][3]/max(A[(s,w,z)][0],1):.2f} of reach" for z in zs))
num=den=0
for k,z in Pk.items():
    f,r=z['front'],z['rear']
    if f[0]>=15 and r[0]>=15: w=f[0]*r[0]/(f[0]+r[0]); num+=w*(f[1]/f[0]); den+=w*(r[1]/r[0])
print('front over rear, each kind of gun against itself:',round(num/max(den,1e-9),2),[(k,z['front'][0],round(z['front'][1]/z['front'][0],2),round(z['rear'][1]/max(z['rear'][0],1),2)) for k,z in sorted(Pk.items(),key=lambda t:-t[1]['front'][0])[:8] if z['front'][0]])
