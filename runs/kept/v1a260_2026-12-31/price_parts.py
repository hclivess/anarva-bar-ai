"""What a fighter's price at the lab is made of after 15:00, by kind (medians per unit), and what the kind really razed of buildings per unit made. python -P price_parts.py <runs>"""
import sys,re,collections,sqlite3,statistics as S; sys.path[:0]=['tools']; import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,tl,st) for n,m,s,b,a,tl,st in c.execute('select name,cost_m,speed,builder,armed,tl,static from unitdefs')}
for run in sys.argv[1:]:
    R=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-FAC\] f=(\d+) next',l)
        if not m or int(m[1])<27000: continue
        for k,v,rest in re.findall(r'(\w+)=(-?[\d.]+)\(([^()]*(?:\([^()]*\))?[^()]*)\)',l):
            q={a:float(b) for a,b in re.findall(r'\b(cost|fight|raid|prey|siege|did)=(-?[\d.]+)',rest)}
            if 'fight' in q and 'cost' in q and q['cost']>0: R[k].append((float(v),q))
    X,D,_,_=watch.track(run); made=collections.Counter(v[2] for v in X.values() if v[0] and v[3][0][0]>=27000); lost=collections.Counter(); razed=collections.Counter(); killed=collections.Counter()
    for f,i,o,tm,k,x,z,b,kid,kk in D:
        if f<27000 or k not in U: continue
        if o: lost[k]+=1
        elif str(kid).lstrip('-').isdigit() and int(kid) in X and X[int(kid)][0]: (razed if not U[k][1] else killed)[kk]+=U[k][0]
    tot=collections.Counter(); 
    print(run)
    for k,v in sorted(R.items(),key=lambda x:-made[x[0]]*U.get(x[0],(0,))[0])[:12]:
        g=lambda n:S.median(q.get(n,0) for _,q in v)
        n=max(made[k],1); print(f"  {k:9} T{U[k][4]} n={made[k]:4} lost {lost[k]:4} | cost {g('cost'):5.0f} fight {g('fight'):6.0f} raid {g('raid'):5.0f} siege {g('siege'):5.0f} | raid per cost {g('raid')/g('cost'):.2f} | true per unit: razed {razed[k]/n:5.0f}, killed units {killed[k]/n:5.0f}")
