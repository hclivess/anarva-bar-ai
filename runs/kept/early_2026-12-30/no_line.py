# the raiders "no line at all" (why_left.py): kind, first hunt line on it ever, its nearest hunt line in time, distance to the constructor
import re,sys,collections,bisect
exec(open('runs/kept/early_2026-12-30/why_left.py').read().split('N=collections')[0])
K=collections.Counter(); G=[]
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); T=[(str(i[0] if isinstance(i,tuple) else i),o,t,k,tr,[s[0] for s in tr]) for i,(o,t,k,tr) in U.items() if ok(k)]
    H=collections.defaultdict(list); last={}; ev=[]
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-HUNT\] f=(\d+) (.*?#(\d+).*)@t(\d)',l)
        if m:
            q=re.search(r'end #\d+ on #(\d+)',m[2]); H[q[1] if q else m[3]].append(int(m[1])); continue
        m=re.search(r'ANV-SAFE\] f=(\d+) (\w+) #(\d+) leave at \((-?\d+),(-?\d+)\)',l)
        if m and not m[2].endswith('com'):
            f=int(m[1])
            if 3600<=f<=21600 and f-last.get(m[3],-9999)>300: ev.append((f,int(m[4]),int(m[5])))
            last[m[3]]=f
    for f,x,z in ev:
        a=b=0; foes=[]
        for i_,o,tm,k,tr,F in T:
            i=bisect.bisect_right(F,f)-1
            if i<0 or f-F[i]>150: continue
            d=((tr[i][1]-x)**2+(tr[i][2]-z)**2)**.5
            if o and d<=1500: a+=C[k][0]
            if not o and d<=1000: b+=C[k][0]; foes.append((d,i_,k))
        if not foes or a<b: continue
        d,e,k=min(foes)
        if any(f-300<=h<=f+150 for h in H[e]): continue
        K[k]+=1; G.append((g,f//30,k,round(d),'never' if not H[e] else round(min((abs(h-f),h-f) for h in H[e])[1]/30)))
print(K.most_common()); print(*G,sep='\n')
