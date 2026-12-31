"""Buildings of ours that fell with fighters of ours within 900 at least as strong as their ground fighters there: what killed them and from how far, and what
those fighters were ordered and whether the killer stood in their reach. 8:00 to 25:00."""
import sys,sqlite3,collections,math,statistics as S,bisect
sys.path.insert(0,'tools'); import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={n:(m,a,b,s,air,r) for n,m,a,b,s,air,r in c.execute('select name,cost_m,armed,builder,speed,air,range from unitdefs')}
com=lambda k:'com' in k[3:6]
fighter=lambda k: k in U and U[k][1] and U[k][3] and not U[k][2] and not U[k][4] and not com(k)
ORD={10:'move',20:'attack',25:'guard',16:'fight',0:'none',40:'repair',90:'reclaim'}
for run,ME in [(r,m) for r in sys.argv[1:] for m in(True,False)]:
    X,D,last,H=watch.track(run); T={u:[p[0] for p in v[3]] for u,v in X.items()}
    def at(u,f):
        t=T[u]; j=bisect.bisect_right(t,f)-1
        return X[u][3][j] if j>=0 and f-t[j]<450 else None
    kill=collections.Counter(); val=collections.Counter(); order=collections.Counter(); reach=[0,0]; way=collections.Counter(); far=[]; n=0; hurt=[]
    for d in D:
        f,i,o,team,kind,x,z,b,kid,kk=d[:10]
        if bool(o)!=ME or not 14400<=f<=45000 or kind not in U or U[kind][3] or not kk: continue
        ours=[];theirs=0
        for u,v in X.items():
            if not fighter(v[2]): continue
            p=at(u,f)
            if p and math.hypot(p[1]-x,p[2]-z)<=900:
                if bool(v[0])==ME: ours.append((v[2],p))
                else: theirs+=U[v[2]][0]
        if not ours or sum(U[k][0] for k,_ in ours)<theirs: continue
        n+=1; kk2=kk if kk in U else None
        cl='?' if not kk2 else 'commander' if com(kk) else 'aircraft' if U[kk][4] else 'tower' if not U[kk][3] else 'ours' if False else ('ground outranging' if U[kk][5]>600 else 'ground')
        kill[cl]+=1; val[cl]+=U[kind][0]
        q=None
        try: q=at(int(kid),f)
        except (ValueError,KeyError,TypeError): pass
        for k,p in ours:
            order[ORD.get(p[4],p[4])]+=1; hurt.append(p[3])
            if q and p[4]==10 and isinstance(p[5],(tuple,list)) and len(p[5])>=2:
                a,b2=math.hypot(p[1]-q[1],p[2]-q[2]),math.hypot(p[5][0]-q[1],p[5][-1]-q[2]); way['to it' if b2<U[k][5]+100 else 'nearer' if b2<a else 'away']+=1
            if q: reach[math.hypot(p[1]-q[1],p[2]-q[2])<=U[k][5]]+=1
        if q: far.append(math.hypot(q[1]-x,q[2]-z))
    tot=sum(order.values()) or 1
    print(run,'ours' if ME else 'BARb',n,'fell so; killers',dict(kill.most_common()),'metal',{k:round(v) for k,v in val.most_common()}); print('   our fighters there ordered',{k:f'{100*v/tot:.0f}%' for k,v in order.most_common(6)},'| killer in their reach',f'{100*reach[1]/max(sum(reach),1):.0f}%','| walkers go',dict(way),'| health %',round(S.median(hurt)) if hurt else None,'| killer stood',round(S.median(far)) if far else None,'off')
