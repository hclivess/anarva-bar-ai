import sys,re,collections,bisect,math,statistics as st; sys.path.insert(0,'tools')
import watch,fights
K=fights.defs(); C=collections.Counter(); O=collections.Counter(); Q=collections.defaultdict(list); n=0
for run in sys.argv[1:]:
    U,D=watch.track(run)[:2]; De=collections.defaultdict(list); pos=collections.defaultdict(list)
    for d in D: De[d[1]].append(d[0])
    for i,(o,tm,k,p) in U.items():
        if o: pos[i[0] if isinstance(i,tuple) else i].append((k,[q[0] for q in p],p))
    def at(ii,f):
        for k,fs,p in pos.get(ii,[]):
            j=bisect.bisect_right(fs,f)-1
            if j>=0 and f-fs[j]<=90: return k,p[j]
    goal=collections.defaultdict(list); seen={}
    L=open('runs/%s/g00/infolog.txt'%run,errors='replace').read().split('\n')
    for l in L:
        m=re.search(r'\[ANV-HUNT\] f=(\d+) \w+ #(\d+) at \((-?\d+),(-?\d+)\) n=',l)
        if m: goal[int(m[2])].append((int(m[1]),int(m[3]),int(m[4])))
    for l in L:
        m=re.search(r'\[ANV-REST\] f=(\d+) #(\d+) guards #(\d+), the last of the hunt on #(\d+)',l)
        if not m: continue
        f,u,last,rid=map(int,m.groups())
        gs=[x for x in goal[rid] if x[0]<=f+30]
        if not gs or f-seen.get((last,rid),-9999)<900: continue
        seen[last,rid]=f; x,z=gs[-1][1:]
        a,b=at(last,f),at(last,f+450); w=at(u,f)
        if not a: continue
        n+=1; k=K.get(a[0]) or (0,)*7
        if any(f<q<=f+450 for q in De[last]): r='the last one died within 15 s'
        elif not b: r='lost track'
        else:
            d0,d1=math.dist(a[1][1:3],(x,z)),math.dist(b[1][1:3],(x,z)); mv=math.dist(a[1][1:3],b[1][1:3])
            r='came nearer' if d1<d0-150 else 'stood still' if mv<100 else 'moved, not nearer'
            if r!='came nearer': O[str(b[1][4])]+=1
            Q['distance to goal'].append(d0); Q['moved in 15 s'].append(mv)
            if w: Q['waiting one to goal'].append(math.dist(w[1][1:3],(x,z)))
        C[r]+=1
print('waits',n,{k:'%d%%'%(100*v/n) for k,v in C.most_common()}); print('orders of the last one, not nearer:',O.most_common(5)); print({k:int(st.median(v)) for k,v in Q.items()})
