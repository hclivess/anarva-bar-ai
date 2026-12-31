"""How many of the extractors that fell would K manned places have saved? A place saves one if the killer came within R of it before,
on that same way in (last 90 s), and the group with it was no stronger in metal than an equal share of half our army. Places: the K heaviest stretches of our
line; K random places on their walks on our side; K places at our own extractors that stand for the most others near. args: from to R runs"""
import sys,re,bisect,sqlite3,random
sys.path.insert(0,'tools'); import watch
a,b,R=float(sys.argv[1]),float(sys.argv[2]),float(sys.argv[3]); db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
ud={n:(m,ar,bu) for n,m,ar,bu in db.execute('select name,cost_m,armed,builder from unitdefs')}
tot={}
for run in sys.argv[4:]:
    U,D,last,H=watch.track(run)
    LN=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-LINE\] f=(\d+) t=\S+ cover=(\d+) .*?\| (.*)',l)
        if m: LN.append((int(m[1]),sorted([(float(w),float(x),float(z)) for x,z,w in re.findall(r'([\d.]+),([\d.]+):w=(\d+)',m[3])],reverse=True)))
    mob=lambda o:[(ud[u[2]][0],u[3],[p[0] for p in u[3]]) for u in U.values() if u[0]==o and u[3] and ud.get(u[2],(0,0))[1] and not u[2].endswith('com')]
    E,F=mob(False),mob(True)
    def pos(G,f):
        out=[]
        for m,Q,T in G:
            j=bisect.bisect_right(T,f)-1
            if j>=0 and T[-1]>=f: out.append((m,Q[j][1],Q[j][2]))
        return out
    mex=[d for d in D if d[2] and ('mex' in d[4] or 'moho' in d[4]) and d[7]>=100]
    ds=[d for d in mex if a*1800<=d[0]<b*1800 and str(d[8]).isdigit() and int(d[8]) in U and not U[int(d[8])][0]]
    rnd=random.Random(2)
    MX={}; cf=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)<4: cf=int(re.search(r'\d+',l)[0]); MX[cf]=[]
        elif int(c[0])<4 and ('mex' in c[1] or 'moho' in c[1]) and float(c[6])>=100: MX[cf].append((float(c[3]),float(c[4])))
    MF=sorted(MX)
    for K in(2,3,5,8):
        for name in('line','random','extractors','standing','foremost'):
            s=0
            for d in ds:
                f0=d[0]-2700; ours=pos(F,f0); army=sum(x[0] for x in ours)
                if name=='line':
                    i=bisect.bisect_right([x[0] for x in LN],f0)-1; pl=[x[1:] for x in LN[i][1][:K]] if i>=0 else []
                else:
                    soon=[(q[5],q[6]) for q in mex if q[0]>f0 and q[0]<f0+9000]  # (stand-in for the extractors standing then)
                    if name in('standing','foremost'):
                        soon=MX[MF[max(0,bisect.bisect_right(MF,f0)-1)]]
                        th=pos(E,f0); n=len(th) or 1; ex=sum(x for _,x,z in th)/n; ez=sum(z for _,x,z in th)/n
                    if name=='random':
                        e=[(x,z) for _,x,z in pos(E,f0)]; cx=[x for _,x,z in ours]; cz=[z for _,x,z in ours]
                        pl=rnd.sample(e,min(K,len(e)))
                    else:
                        pl=[]; left=soon[:]
                        while left and len(pl)<K:
                            best=max(left,key=(lambda p:-((p[0]-ex)**2+(p[1]-ez)**2)) if name=='foremost' else (lambda p:sum((p[0]-q[0])**2+(p[1]-q[1])**2<=1000**2 for q in left))); pl.append(best)
                            left=[q for q in left if (best[0]-q[0])**2+(best[1]-q[1])**2>1000**2]
                P=U[int(d[8])][3]; ok=False
                for p in P:
                    if f0<=p[0]<=d[0] and any((p[1]-x)**2+(p[2]-z)**2<=R*R for x,z in pl):
                        g=sum(m for m,x,z in pos(E,p[0]) if (x-p[1])**2+(z-p[2])**2<=360000)
                        ok=g<=army/2/K; break
                s+=ok
            t=tot.setdefault((K,name),[0,0]); t[0]+=s; t[1]+=len(ds)
for K in(2,3,5,8): print(K,'places:',', '.join(f'{n} {tot[(K,n)][0]}/{tot[(K,n)][1]}' for n in('line','random','extractors','standing','foremost')))
