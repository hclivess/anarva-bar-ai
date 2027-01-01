# Dropped trips of the growing player's builders by what ended them (`walk_jobs.py`'s trips): way walked and seconds lost for each. `<a> <b> <run>...`
import sys,re,collections,bisect; sys.path.insert(0,'tools'); import watch
a,b=int(sys.argv[1])*1800,int(sys.argv[2])*1800
C=collections.defaultdict(lambda:[0,0.,0.]); allsec=0; homes=collections.Counter()
for run in sys.argv[3:]:
    U=watch.track(run)[0]; J=collections.defaultdict(list); E=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-PICK\] f=(\d+) u=(\d+) [^\n]*?\| (\w+):(\w+)@(\d+),(\d+) v=(-?[\d.]+)',l)
        if m:
            x=(int(m[1]),m[3],m[4],int(m[5]),int(m[6]),float(m[7])); L=J[int(m[2])]
            if L and abs(L[-1][3]-x[3])+abs(L[-1][4]-x[4])<300 and L[-1][1]==x[1]: continue
            if x[5]>0: L.append(x)
            continue
        m=re.search(r'\[ANV-SAFE\] f=(\d+) \w+ #(\d+) leave',l) 
        if m: E[int(m[2])].append((int(m[1]),'flees')); continue
        m=re.search(r'\[ANV-PLAN\] f=(\d+) u=(\d+) ([^@\n]*)',l)
        if m: E[int(m[2])].append((int(m[1]),'plan: '+re.sub(r'[-\d.,]+','N',m[3])[:60]))
    for u,L in J.items():
        if u not in U or U[u][1]!=0: continue
        rows=U[u][3]; F=[r[0] for r in rows]; allsec+=sum(1 for f in F if a<=f<b)*(F[1]-F[0] if len(F)>1 else 0)/30
        for i,(f,role,k,x,z,v) in enumerate(L[:-1]):
            if not a<=f<b: continue
            end=L[i+1][0]; s=rows[bisect.bisect_left(F,f):bisect.bisect_left(F,end)+1]
            if not s or min(((r[1]-x)**2+(r[2]-z)**2)**.5 for r in s)<350: continue
            way=sum(((p[1]-q[1])**2+(p[2]-q[2])**2)**.5 for p,q in zip(s,s[1:]))
            ev=[w for g,w in E[u] if f<g<=end+5]; fl=ev.count('flees'); homes[min(fl,5)]+=1
            why='flees' if fl else (ev[-1] if ev else 'other/none logged')
            c=C[why]; c[0]+=1; c[1]+=way; c[2]+=(end-f)/30
tot=sum(c[2] for c in C.values())
print(f'{sum(c[0] for c in C.values())} dropped, {tot:.0f} builder-seconds of {allsec:.0f} ({100*tot/allsec:.0f}%)')
for w,c in sorted(C.items(),key=lambda x:-x[1][2])[:10]: print(f'{c[0]:4} trips  way {c[1]/1000:5.0f}k  {c[2]:6.0f} s ({100*c[2]/tot:.0f}%)  {w}')
print('flights a dropped trip:',dict(sorted(homes.items())))
