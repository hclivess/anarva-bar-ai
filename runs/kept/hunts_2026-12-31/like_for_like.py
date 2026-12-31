import sys,re,math,collections,sqlite3,statistics as S; sys.path.insert(0,'tools'); import watch; from hunt_close import place
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,r) for n,m,s,b,a,r in c.execute('select name,cost_m,speed,builder,armed,range from unitdefs')}
for run in sys.argv[1:]:
    X,D,_,_=watch.track(run); F=[(i,v) for i,v in X.items() if v[2] in U and U[v[2]][1] and U[v[2]][3]]
    R=[]; miss=collections.Counter(); told_k=collections.Counter()
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-HUNT\] f=(\d+) \w+ #(\d+) at \((-?\d+),(-?\d+)\) n=(\d+) saved=\S+ loss=\S+ t=([\d.]+) us=([\d.]+) them=([\d.]+).*? of=\[([^\]]*)\]',l)
        if not m or not 16200<=int(m[1])<27000: continue
        f=int(m[1]); r=place(X[int(m[2])][3],f) if int(m[2]) in X else None
        if not r: continue
        k={a:(float(b),float(w)) for a,b,w in re.findall(r'(\w+):([\d.]+)\+([\d.]+)',m[9])}
        told=sum(U[a][0]*b for a,(b,w) in k.items() if a in U and U[a][1]); way=sum(U[a][0]*w for a,(b,w) in k.items() if a in U and U[a][1])
        T=collections.Counter()
        for i,v in F:
            if not v[0]:
                p=place(v[3],f)
                if p and math.hypot(p[0]-r[0],p[1]-r[1])<=U[v[2]][4]+100: T[v[2]]+=1
        true=sum(U[a][0]*n for a,n in T.items()); R.append((told,true,way,math.hypot(r[0]-int(m[3]),r[1]-int(m[4]))))
        for a in set(T)|set(k):
            if a in U and U[a][1]: miss[a]+=(T[a]-k.get(a,(0,0))[0])*U[a][0]; told_k[a]+=k.get(a,(0,0))[0]*U[a][0]
    n=len(R); print(run,n,'hunts: foes whose guns reach the raider, metal: told',round(S.median(x[0] for x in R)),'+ on the way',round(S.median(x[2] for x in R)),'true',round(S.median(x[1] for x in R)),'| sum told/true',round(sum(x[0] for x in R)/max(sum(x[1] for x in R),1),2),'| within half to twice',f"{sum(.5<=(x[0]+1)/(x[1]+1)<=2 for x in R)/n:.0%}",'told under half',f"{sum((x[0]+1)/(x[1]+1)<.5 for x in R)/n:.0%}",'over twice',f"{sum((x[0]+1)/(x[1]+1)>2 for x in R)/n:.0%}",'| raider off its told place',round(S.median(x[3] for x in R)))
    print('   missed by kind (true-told, metal)',[(a,round(v/n)) for a,v in miss.most_common(5)],'told too many',[(a,round(v/n)) for a,v in miss.most_common()[-4:]])
