"""Both sides alike: a fighter falls to a ground unit where its side has over twice the metal of armed ground units within 900. How many of its side's fighters there had the killer in reach at the time, and
what the others did: their order and whether they came nearer the killer over the 3 s before and after. python -P -X utf8 not_in_reach.py <from> <to> <run> .."""
import sys,sqlite3,collections,math,bisect,statistics as st
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air,range,speed from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800
ON={0:'no order',10:'move',20:'attack',25:'guard',40:'repair',16:'fight',15:'patrol'}
tot={}
for run in sys.argv[3:]:
    U,D=watch.track(run)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}
    def where(k,f):
        fr,P=at[k]; i=bisect.bisect_right(fr,f)-1
        return P[i] if i>=0 and f-fr[i]<=90 else None
    F=[k for k,u in U.items() if u[2] in I and I[u[2]][1] and not I[u[2]][5] and not I[u[2]][4] and not I[u[2]][2]]
    for r in D:
        if not lo<=r[0]<hi or r[4] not in I or int(r[1]) not in at: continue
        q=I[r[4]]
        if not q[1] or q[2] or q[3] or q[4] or q[5] or not r[8].isdigit() or int(r[8]) not in at: continue
        kid=int(r[8]); side=bool(r[2])
        if bool(U[kid][0])==side or U[kid][2] not in I or I[U[kid][2]][5]: continue
        f,x,z=r[0],r[5],r[6]; mine=[]; me=foe=0; kp=where(kid,f)
        if not kp: continue
        for k in F:
            p=where(k,f-15)
            if not p or math.hypot(p[1]-x,p[2]-z)>900: continue
            m=I[U[k][2]][0]
            if bool(U[k][0])==side: me+=m; mine.append((k,p))
            else: foe+=m
        o='over twice' if me>=2*max(foe,1) else 'even to twice' if me>=foe else None
        if not o or len(mine)<3: continue
        T=tot.setdefault((side,o),dict(n=0,sh=[],ord=collections.Counter(),mv=collections.Counter(),hurt=0)); T['n']+=1
        inr=0
        for k,p in mine:
            if k==int(r[1]): continue
            d=math.hypot(p[1]-kp[1],p[2]-kp[2])
            if d<=I[U[k][2]][6]: inr+=1; continue
            a,b=where(k,f-90),where(k,f+90); T['ord'][ON.get(p[4],'build/other' )]+=1
            if a and b:
                da,db=math.hypot(a[1]-kp[1],a[2]-kp[2]),math.hypot(b[1]-kp[1],b[2]-kp[2]); s=I[U[k][2]][7]*6*.25
                T['mv']['nearer' if da-db>s else 'away' if db-da>s else 'stays']+=1
        T['sh'].append(inr/max(len(mine)-1,1))
for (s,o),T in sorted(tot.items(),key=str):
    pc=lambda c:{k:f'{100*v/sum(c.values()):.0f}%' for k,v in c.most_common(6)}
    print('ours  ' if s else 'BARb  ',o,'deaths',T['n'],'in reach quartiles',[round(q,2) for q in st.quantiles(T['sh'],n=4)],'mean',round(st.mean(T['sh']),2),'| the others: order',pc(T['ord']),'moved',pc(T['mv']))
