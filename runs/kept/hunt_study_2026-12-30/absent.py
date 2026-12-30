import sys,re,collections,bisect,math,statistics as st; sys.path.insert(0,'tools')
import watch,fights
K=fights.defs(); C=collections.Counter(); M=collections.Counter(); G=collections.defaultdict(list); why=collections.Counter(); Z=collections.Counter()
g=lambda k:(lambda b:b and b[4] and not b[5] and not b[2] and not b[3])(K.get(k))
for run in sys.argv[1:]:
    U,D=watch.track(run)[:2]; De=collections.defaultdict(list); pos=collections.defaultdict(list)
    for d in D: De[d[1]].append(d[0])
    for i,(o,tm,k,p) in U.items():
        if o and g(k): pos[i[0] if isinstance(i,tuple) else i].append((k,[q[0] for q in p],p))
    def at(ii,f):
        for k,fs,p in pos.get(ii,[]):
            j=bisect.bisect_right(fs,f)-1
            if j>=0 and f-fs[j]<=90: return k,p[j]
    called={}; last={}; ends=collections.defaultdict(list)
    L=open('runs/%s/g00/infolog.txt'%run,errors='replace').read().split('\n')
    for l in L:
        m=re.search(r'\[ANV-HUNT\] f=(\d+) end #(\d+) on #(\d+) (.*?)(?: \(|:| @|$)',l)
        if m: ends[int(m[2])].append((int(m[1]),int(m[3]),m[4],'none' if ': none' in l else 'other raider' if 'now on' in l else ''))
    joins=collections.defaultdict(list); rest=collections.defaultdict(list)
    for l in L:
        m=re.search(r'\[ANV-TEAM\] f=(\d+) joins (.*?) on #(\d+)',l)
        if m:
            for u in re.findall(r'\d+',m[2]): joins[int(u)].append((int(m[1]),int(m[3])))
        m=re.search(r'\[ANV-REST\] f=(\d+) #(\d+) guards #(\d+), the last of the hunt on #(\d+)',l)
        if m: rest[int(m[2])].append((int(m[1]),int(m[4])))
    for l in L:
        m=re.search(r'\[ANV-TEAM\] f=(\d+) joint #(\d+) .*?called=([\d,]+)',l)
        if m: called[int(m[1]),int(m[2])]=[int(x) for x in m[3].split(',')]
        m=re.search(r'\[ANV-STANCE\] f=(\d+) squad=#(\d+) n=(\d+) at=\((-?\d+),(-?\d+)\) hunt to=\((-?\d+),(-?\d+)\) #(\d+) .*?walk=(\d+)s ',l)
        if not m: continue
        f,sq,n,ax,az,x,z,rid,w=map(int,m.groups())
        J=called.get((f,rid))
        if not J or f-last.get(rid,-9999)<900 or w>50: continue
        last[rid]=f; T=f+w*30
        for ii in J:
            s=at(ii,f+30); e=at(ii,T)
            if not s: continue
            c=K[s[0]][0]
            if any(f<x<=T for x in De[ii]): r='fell on the way'
            elif not e: r='lost track'
            else:
                d0,d1=math.dist(s[1][1:3],(x,z)),math.dist(e[1][1:3],(x,z)); r='there' if d1<900 else None
                if not r:
                    en=[q for q in ends[ii] if f<=q[0]<=T and q[1]==rid]
                    never=not any(True for q in en) 
                    if en: r='hunt ended first'; why[en[0][2][:46]+' -> '+en[0][3]]+=c; G['ended after s'].append((en[0][0]-f)/30)
                    elif d1<d0*.5: r='still coming, over half way'
                    elif d1<d0*.9: r='still coming, under half way'
                    else: r='no nearer than at the start'; M[str(e[1][4])]+=c; ok=any(f<=q[0]<=T and q[1]==rid for q in joins[ii]); wt=any(f<=q[0]<=T and q[1]==rid for q in rest[ii]); oth=[q for q in joins[ii] if f<=q[0]<=T and q[1]!=rid]; Z['waits for the last hunter' if wt else 'joined, not waiting' if ok else 'joined another raider instead' if oth else 'never joined']+=c
            C[r]+=c
t=sum(C.values()); print({k:'%d%%'%(100*v/t) for k,v in C.most_common()})
w=sum(why.values()) or 1; print('why ended:',[(k,'%d%%'%(100*v/w)) for k,v in why.most_common(8)]); print('ended after s: median',st.median(G['ended after s']) if G['ended after s'] else None)
m=sum(M.values()) or 1; print('no nearer, by order at arrival:',[(k,'%d%%'%(100*v/m)) for k,v in M.most_common(5)])

z=sum(Z.values()); print('no nearer:',{k:'%d%%'%(100*v/z) for k,v in Z.most_common()})
