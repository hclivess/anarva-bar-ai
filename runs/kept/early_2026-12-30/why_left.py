# runs of a constructor (2:00-12:00) with ours within 1500 outweighing the foes within 1000: what each of our four players' last hunt line said of the nearest foe in the 10 s before to 5 s after
import re,sys,collections,bisect,sqlite3
sys.path.insert(0,'tools'); import watch
C={n:(c,s,b,a,st) for n,c,s,b,a,st in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,builder,armed,static from unitdefs')}
ok=lambda k:k in C and C[k][3] and not C[k][4] and not C[k][2] and not k.endswith('com')
N=collections.Counter(); B=collections.Counter(); ex=[]; n=0
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); T=[(str(i[0] if isinstance(i,tuple) else i),o,t,k,tr,[s[0] for s in tr]) for i,(o,t,k,tr) in U.items() if ok(k)]
    H=collections.defaultdict(list); last={}; ev=[]
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-HUNT\] f=(\d+) (.*?#(\d+).*)@t(\d)',l)
        if m:
            s=m[2]; e=m[3]
            q=re.search(r'end #\d+ on #(\d+)',s); e=q[1] if q else e
            H[e].append((int(m[1]),m[4],re.sub(r'\d+','#',re.sub(r'^\S+ \S+ #\d+ at \(.*?\) ','',s))[:26] if s.startswith('left') else ('ended' if q else 'HUNTED'),s[:150])); continue
        m=re.search(r'ANV-SAFE\] f=(\d+) (\w+) #(\d+) leave at \((-?\d+),(-?\d+)\).*@t(\d)',l)
        if m and not m[2].endswith('com'):
            f=int(m[1])
            if 3600<=f<=21600 and f-last.get(m[3],-9999)>300: ev.append((f,int(m[4]),int(m[5]),m[6]))
            last[m[3]]=f
    for f,x,z,t in ev:
        a=b=0; foes=[]
        for i_,o,tm,k,tr,F in T:
            i=bisect.bisect_right(F,f)-1
            if i<0 or f-F[i]>150: continue
            d=((tr[i][1]-x)**2+(tr[i][2]-z)**2)**.5
            if o and d<=1500: a+=C[k][0]
            if not o and d<=1000: b+=C[k][0]; foes.append((d,i_,k))
        if not foes or a<b: continue
        n+=1; d,e,k=min(foes); L=[h for h in H[e] if f-300<=h[0]<=f+150]; seen={}
        for h in L: seen[h[1]]=h
        best='HUNTED' if any(h[2]=='HUNTED' for h in seen.values()) else (seen[t][2] if t in seen else 'only mates looked' if seen else 'no line at all')
        N[best]+=1
        for h in seen.values(): B[h[2]]+=1
        if t in seen and len(ex)<6 and 'no win' in best: ex.append(seen[t][3])
print(n,'cases; the constructor\'s own player said:',N.most_common(9)); print('all four players:',B.most_common(7)); print(*ex,sep='\n')
