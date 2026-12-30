# runs of a constructor where our fighters within 1500 outweigh the foes within 1000: the foe nearest the constructor, 10/20/30 s on: do our near fighters close on it, is it dead, what order had they; and how the reach and speed compare
import re,sys,collections,statistics as S,bisect,sqlite3
sys.path.insert(0,'tools'); import watch
C={n:(c,s,b,a,st,r) for n,c,s,b,a,st,r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,builder,armed,static,range from unitdefs')}
fighter=lambda k:k in C and C[k][3] and not C[k][4] and not C[k][2] and not k.endswith('com')
tot=collections.Counter(); sp=[]; ex=[]
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); T=[(str(i[0] if isinstance(i,tuple) else i),o,t,k,tr,[s[0] for s in tr]) for i,(o,t,k,tr) in U.items() if fighter(k)]
    dead=collections.defaultdict(list)
    for d in D: dead[str(d[1])].append((d[0],d[8]))
    at=lambda t,f:(lambda i:t[4][i] if i>=0 and f-t[5][i]<=150 else None)(bisect.bisect_right(t[5],f)-1)
    last={};ev=[]
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-SAFE\] f=(\d+) (\w+) #(\d+) leave at \((-?\d+),(-?\d+)\)',l)
        if m and not m[2].endswith('com'):
            f=int(m[1]); 
            if 3600<=f<=21600 and f-last.get(m[3],-9999)>300: ev.append((f,int(m[4]),int(m[5]),m[3]))
            last[m[3]]=f
    for f,x,z,u in ev:
        ours=[];foes=[]
        for t in T:
            s=at(t,f)
            if not s: continue
            d=((s[1]-x)**2+(s[2]-z)**2)**.5
            if t[1] and d<=1500: ours.append((d,t,s))
            if not t[1] and d<=1000: foes.append((d,t,s))
        if not foes or sum(C[t[3]][0] for _,t,_ in ours)<sum(C[t[3]][0] for _,t,_ in foes): continue
        _,ft,fs=min(foes,key=lambda q:q[0]); tot['cases']+=1
        tot['foe dead in 30 s']+=any(0<=a-f<=900 for a,_ in dead[ft[0]]); tot['constructor dead in 30 s']+=any(0<=a-f<=900 for a,_ in dead[u])
        dist=lambda ff:[(((lambda a,b:((a[1]-b[1])**2+(a[2]-b[2])**2)**.5)(p,q)),t) for _,t,_ in ours for p,q in[(at(t,f+ff),at(ft,f+ff))] if p and q]
        a,b=dist(0),dist(450)
        if a and b:
            m=sum(C[t[3]][0] for _,t in a); cl=sum(C[t[3]][0] for d1,t in b if d1<dict((id(q),d) for d,q in a).get(id(t),0)-150); tot['share closing on it, sum']+=cl/m; tot['with share']+=1
            inr=sum(C[t[3]][0] for d1,t in b if d1<=C[t[3]][5])/m; tot['in own reach of it after 15 s, sum']+=inr
            tg=sum(C[t[3]][0] for _,t,s in ours if str(s[5]).lstrip('#')==ft[0])/m; tot['told to attack it, sum']+=tg
        tot['faster foe']+=C[ft[3]][1]>S.median([C[t[3]][1] for _,t,_ in ours]); tot['first '+ft[3]]+=1
        if len(ex)<5: ex.append((g,f//30,(x,z),ft[3],[(t[3],t[2],round(d),s[4]) for d,t,s in ours][:5]))
n=tot['cases']; w=max(1,tot['with share']); print(n,'cases'); 
for k,v in tot.items():
    if k.endswith('sum'): print(k[:-5],f'{100*v/w:.0f}%')
    elif not k.startswith('first'): print(k,v)
print([(k[6:],v) for k,v in tot.most_common() if k.startswith('first')][:9]); print(*ex,sep='\n')
