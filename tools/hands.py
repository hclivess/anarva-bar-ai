# same unit kind in our hands and in theirs: metal killed (by last hit) and lost per metal fielded, pooled over games
import sys,collections; sys.path.insert(0,'tools')
import hands_track
D=hands_track.D; G=sys.argv[2].split(','); T=float(sys.argv[1])*1800
F=collections.defaultdict(lambda:[0.,0.,0.,0]) # (side,kind)->made,lost,killed,n
tot=collections.Counter()
for g in G:
    try: u,ds,last,gone=hands_track.track(g)
    except Exception as e: print(g,'unreadable',e); continue
    for i,v in u.items():
        if v[2] not in D or not v[3]: continue
        d=D[v[2]]
        if d.building or not d.armed or v[3][0][0]>T: continue
        c=F[(v[0],v[2])]; c[0]+=d[0]; c[3]+=1
    for x in ds:
        f,uid,ours,kind,built,kk=x[0],x[1],x[2],x[4],x[7],x[9]
        if f>T or kind not in D: continue
        m=D[kind][0]
        if kind in D and not D[kind][2] and D[kind][4]: F[(ours,kind)][1]+=m
        tot[(ours,'all lost')]+=m
        if kk in D:
            k=D[kk]
            w='building' if k[2] else ('air' if k[3] else 'ground') if k[4] else 'unarmed'
            tot[(not ours,'killed by '+w)]+=m
            if not k[2] and k[4]: F[(not ours,kk)][2]+=m
        else: tot[(not ours,'killed by nobody named')]+=m
for s in (True,False): print('us  ' if s else 'them',{k[1]:round(v) for k,v in sorted(tot.items(),key=str) if k[0]==s})
S={s:[sum(v[i] for (a,_),v in F.items() if a==s) for i in range(3)] for s in (True,False)}
for s in S: print('us' if s else 'them','fielded %d lost %d killed %d: killed a metal fielded %.2f'%(*S[s],S[s][2]/max(1,S[s][0])))
com=[k for (s,k) in F if s and (False,k) in F and F[(True,k)][3]>=8 and F[(False,k)][3]>=8]
print('kinds both sides fielded 8+ of; killed and lost per metal fielded')
a=[0.]*5
for k in sorted(com,key=lambda k:-F[(True,k)][0])[:22]:
    o,t=F[(True,k)],F[(False,k)]
    print('%-10s cost %5d reach %5d | us n=%4d kill %.2f lost %.2f | them n=%4d kill %.2f lost %.2f'%(k,D[k][0],D[k][1],o[3],o[2]/o[0],o[1]/o[0],t[3],t[2]/t[0],t[1]/t[0]))
for k in com:
    o,t=F[(True,k)],F[(False,k)]; a[0]+=o[0]; a[1]+=o[2]; a[2]+=o[0]*t[2]/t[0]; a[3]+=t[0]; a[4]+=t[2]
print('common kinds: our metal %d (%.0f%% of ours): in OUR hands kill %.2f; the same mix at THEIR rate %.2f; their own mix of these %.2f'%(a[0],100*a[0]/S[True][0],a[1]/a[0],a[2]/a[0],a[4]/a[3]))
