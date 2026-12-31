"""What each advanced constructor of ours did, in 30 s steps: its order (build kind, move, repair, guard, reclaim, none). python -P -X utf8 adv_con_days.py <run> [to minute]"""
import sys,re,collections
sys.path.insert(0,'tools'); import watch
CON={'armack','armacv','armaca','corack','coracv','coraca','legack','legacv','legaca'}
run=sys.argv[1]; to=float(sys.argv[2]) if len(sys.argv)>2 else 20
ids={}
for l in open(f'runs/{run}/g00/tape_0.txt',encoding='utf8',errors='replace'):
    m=re.match(r'D \d+ UnitDef_getName (\d+)',l)
    if m: k=int(m[1])
    elif l.startswith('K ') and False: pass
U,D=watch.track(run)[:2]; dead={int(r[1]):r for r in D}
N={10:'move',25:'guard',40:'repair',90:'reclaim',0:'-',20:'attack'}
T=collections.Counter()
for k,u in sorted(U.items(),key=lambda x:x[1][3][0][0] if x[1][3] else 0):
    if not u[0] or u[2] not in CON or not u[3] or u[3][0][0]>to*1800: continue
    s=[]; prev=None
    for p in u[3]:
        if p[0]>to*1800: break
        o=p[4]; w=N.get(o,'build' if isinstance(o,int) and o<0 else str(o)); T[w]+=1
        if w!=prev: s.append(f'{p[0]//1800}:{p[0]%1800//30:02d} {w}{o if w=="build" else ""}'); prev=w
    d=dead.get(k); print(f'#{k} p{u[1]} {u[2]}',' '.join(s)[:330],f'| dead {d[0]//1800}:{d[0]%1800//30:02d}' if d else '')
print({k:f'{100*v/sum(T.values()):.0f}%' for k,v in T.most_common()})
