"""When is the way to their factories open? For each minute of a recorded game: of 24 straight ways from the edge of our army's middle to each of their plants, how many pass no fighter or tower of theirs within 500 (a scout at 150 a second, foes where they stand as it passes). args: runs"""
import re,sys,sqlite3,bisect,math
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={n:(m,ar,bu,s or 0) for n,m,ar,bu,s in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
PL=re.compile(r'(lab|vp|ap|hp|sy)$')
for run in sys.argv[1:]:
    U=watch.track(run)[0]; S={}; f=None
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)<4: f=int(re.search(r'\d+',l)[0]); S[f]=[]
        elif float(c[6])>=100: S[f].append((int(c[0])<4,c[1],float(c[3]),float(c[4])))
    E=[(u[3],[p[0] for p in u[3]]) for u in U.values() if not u[0] and u[3] and ud.get(u[2],(0,0,0))[1] and not u[2].endswith('com')]
    ks=sorted(S); out=[]
    for m in range(2,13):
        s=S[ks[bisect.bisect_right(ks,m*1800)-1]]; ours=[(x,z) for o,k,x,z in s if o and PL.search(k)]; pl=[(x,z) for o,k,x,z in s if not o and PL.search(k)]
        tw=[(x,z) for o,k,x,z in s if not o and ud.get(k,(0,0,0,1))[1] and not ud[k][3]]
        ok=n=0
        for px,pz in pl:
            for ax,az in ours:
                L=math.hypot(px-ax,pz-az); nx,nz=-(pz-az)/L,(px-ax)/L
                for b in(-1500,-750,0,750,1500):
                    n+=1; good=True
                    steps=int(L/300)
                    for i in range(1,steps):
                        t=i/steps
                        if (1-t)*L<600: break  # within sight of the plant: seen
                        w=b*4*t*(1-t); x,z=ax+(px-ax)*t+nx*w,az+(pz-az)*t+nz*w; g=m*1800+t*L/150*30
                        if any((x-X)**2+(z-Z)**2<250000 for X,Z in tw): good=False; break
                        for P,T in E:
                            j=bisect.bisect_right(T,g)-1
                            if j>=0 and T[-1]>=g and (P[j][1]-x)**2+(P[j][2]-z)**2<250000: good=False; break
                        if not good: break
                    ok+=good
        out.append(f'{m}:{ok}/{n}')
    print(run,' '.join(out))
