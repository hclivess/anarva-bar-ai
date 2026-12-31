"""Our fighters that fell with over twice their metal of ours within 900: what killed them (plane, tower, ground unit, our own, unknown), from how far, how many of our armed units within 900 had an attack
order or stood within their own range of a foe. python -P -X utf8 strong_killers.py <from> <to> <run> .."""
import sys,sqlite3,collections,math,bisect,statistics as st
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air,range from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800
G=collections.Counter(); GK=collections.Counter(); dist=[]; share=[]; hp=[]; N=0; alone=0
for run in sys.argv[3:]:
    U,D=watch.track(run)[:2]; C=collections.Counter(); CK=collections.Counter()
    at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}
    def where(k,f):
        if k not in at: return None
        fr,P=at[k]; i=bisect.bisect_right(fr,f)-1
        return P[i] if i>=0 and f-fr[i]<=90 else None
    for r in D:
        if not r[2] or not lo<=r[0]<hi or r[4] not in I or I[r[4]][2] or I[r[4]][3] or I[r[4]][4] or I[r[4]][5] or not I[r[4]][1] or r[4].endswith('com'): continue
        f,x,z=r[0],r[5],r[6]; me=foe=0; ours=[]; foes=[]
        for k,u in U.items():
            if u[2] not in I or not I[u[2]][1] or I[u[2]][5]: continue
            p=where(k,f-15)
            if not p or math.hypot(p[1]-x,p[2]-z)>900: continue
            if u[0]: me+=I[u[2]][0]; ours.append((u[2],p,k))
            else: foe+=I[u[2]][0]; foes.append((u[2],p))
        if me<2*max(foe,1): continue
        m=I[r[4]][0]; kid=int(r[8]) if r[8].lstrip('-').isdigit() else None; kn=r[9]
        if kid==int(r[1]): c='itself'
        elif kid is None or kn in('-','') : c='unknown'
        elif kid in U and U[kid][0]: c='our own'
        elif kn in I: c='plane' if I[kn][5] else 'tower' if I[kn][4] else 'Commander' if kn.endswith('com') else 'ground unit'
        else: c='unknown'
        C[c]+=m; CK[kn]+=m
        kp=where(kid,f) if kid else None
        if c=='ground unit' and kp:
            dist.append(math.hypot(kp[1]-x,kp[2]-z)/max(I[kn][6],1)); N+=1
            can=sum(1 for n,p,k in ours if math.hypot(p[1]-kp[1],p[2]-kp[2])<=I[n][6]); share.append(can/max(len(ours),1))
    print(run,{k:round(v) for k,v in C.most_common()},'|',CK.most_common(7)); G+=C; GK+=CK
print('all',{k:round(v) for k,v in G.most_common()}); print('killer ground units',N,'killer at (share of its range)',[round(q,2) for q in st.quantiles(dist,n=4)],'share of our near fighters with the killer in reach',[round(q,2) for q in st.quantiles(share,n=4)])
