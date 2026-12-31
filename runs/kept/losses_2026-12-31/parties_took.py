import sys,re,bisect,sqlite3,collections,math
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static from unitdefs')}
fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4))
for run,hi in(('v1a254',25),('v1a250',12)):
    # the real game's own record: whom each party held (sent units=), from sent to end; and calls home
    G=collections.defaultdict(list); H=[]; T={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        t=(re.findall(r'@t(\d)\s*$',l) or ['0'])[0]
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) sent n=\d+ of \d+ to \(([-\d]+),([-\d]+)\)',l)
        if m:
            u=re.search(r'units=\[([\d, ]*)\]',l); T.setdefault(t,[]).append((int(m[1]),[int(x) for x in re.findall(r'\d+',u[1])] if u else [],(int(m[2]),int(m[3])),l.count('units=')))
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) end',l)
        if m and T.get(t):
            s=re.search(r'spot \(([-\d]+),([-\d]+)\)',l); q=T[t]; sp=(int(s[1]),int(s[2])) if s else None
            j=min(range(len(q)),key=lambda j:(math.dist(q[j][2],sp) if sp else 0,q[j][0])); f0,us,at,_=q.pop(j); why=re.search(r'\): ([a-z ]+?) here=',l); G[t].append((f0,int(m[1]),us,at,why[1] if why else 'dead'))
    U,D=watch.track(run)[:2]; C=collections.Counter(); K=collections.Counter(); N=collections.Counter()
    own={}
    for v in G.values():
        for f0,f1,us,at,why in v:
            N[why]+=1
            for u in us: own.setdefault(u,[]).append((f0,f1,why,at))
    dist=[]; print('units named',sum(len(x[2]) for v in G.values() for x in v),'known to the recorder',sum(u in U for v in G.values() for x in v for u in x[2]),'median secs',sorted((x[1]-x[0])/30 for v in G.values() for x in v)[len(G)*0+sum(map(len,G.values()))//2],'left open',sum(map(len,T.values())))
    for r in D:
        if r[0]>hi*1800 or r[4] not in I or r[7]<100: continue
        c=I[r[4]][0]
        if r[2] and fi(r[4]):
            C['all']+=c
            for f0,f1,why,at in own.get(int(r[1]),[]):
                if f0<=r[0]<=f1+300: C[why]+=c; dist.append(math.hypot(r[5]-at[0],r[6]-at[1])); break
        elif not r[2] and r[8].isdigit():
            for f0,f1,why,at in own.get(int(r[8]),[]):
                if f0<=r[0]<=f1+300: K[why]+=c; K['bld']+=c if not fi(r[4]) else 0; break
    print(run,'to',hi,'parties',sum(N.values()),dict(N),'\n  lost',dict(C),'\n  killed',dict(K),'\n  fell within 900 of the goal',sum(d<900 for d in dist),'of',len(dist))
