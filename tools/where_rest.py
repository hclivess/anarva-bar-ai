import sys,collections,bisect,statistics as st; sys.path.insert(0,'tools')
import watch,fights
run=sys.argv[1]; a0,b0=int(sys.argv[2]),int(sys.argv[3]); U,D=watch.track(run)[:2]; K=fights.defs(); info=lambda k:K.get(k) or (0,)*7
pos=collections.defaultdict(list)
for i,(o,tm,k,p) in U.items():
    b=info(k)
    if b[5] or b[2] or not b[4]: continue
    for q in p: pos[q[0]].append((o,tm,b[0],q[1],q[2],q[4]))
fr=sorted(pos)
for side in(True,False):
    R=collections.defaultdict(list); W=0
    for d in D:
        f,i,ours,team,k,x,z=d[:7]; a=info(k)
        if bool(ours)!=side or a[5] or a[3] or a[2] or not a0*1800<=f<b0*1800: continue
        j=bisect.bisect_right(fr,f-150)-1
        me=[(p,((p[3]-x)**2+(p[4]-z)**2)**.5) for p in pos[fr[j]] if bool(p[0])==side]; fo=[(p,((p[3]-x)**2+(p[4]-z)**2)**.5) for p in pos[fr[j]] if bool(p[0])!=side]
        tot=sum(p[2] for p,_ in me) or 1; W+=a[0]
        R['whole army'].append(tot); R['share within 700'].append(100*sum(p[2] for p,r in me if r<700)/tot)
        R['700-1500'].append(100*sum(p[2] for p,r in me if 700<=r<1500)/tot); R['beyond 1500'].append(100*sum(p[2] for p,r in me if r>=1500)/tot)
        near=[p for p,r in me if r<700]; R['players there'].append(len({p[1] for p in near}))
        R['foe share within 700'].append(100*sum(p[2] for p,r in fo if r<700)/(sum(p[2] for p,_ in fo) or 1)); R['foe players there'].append(len({p[1] for p,r in fo if r<700}))
        R['foe there/all ours'].append(sum(p[2] for p,r in fo if r<700)/tot)
    print('OURS' if side else 'BARb','deaths',len(R['whole army']),'metal',int(W),{k:round(st.mean(v),1) for k,v in R.items()})
