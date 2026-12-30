import sys,re,bisect,math,collections,sqlite3
sys.path.insert(0,'tools'); import watch
cost=dict(sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m from unitdefs'))
run=sys.argv[1]; U=watch.track(run)[0]
for path in sys.argv[2:]:
    home=None; tot=collections.Counter(); K=collections.Counter(); first=collections.Counter(); minute=collections.Counter()
    for l in open(path,errors='replace'):
        h=re.match(r'\[f=-\d+\] 4 Vec3 \{ x: ([-\d.]+), y: [-\d.]+, z: ([-\d.]+)',l)
        if h and not home: home=(float(h[1]),float(h[2]))
        m=re.match(r'\[f=(\d+)\] 42 (\d+) Vec3 \{ x: ([-\d.]+), y: [-\d.]+, z: ([-\d.]+).*~(\w+\.rs:\d+)',l)
        if not m or int(m[2]) not in U: continue
        f,u=int(m[1]),int(m[2]); P=U[u][3]; i=bisect.bisect([p[0] for p in P],f)-1
        if i<0: continue
        a=P[i][1:3]; b=(float(m[3]),float(m[4])); d=math.dist(a,home)-math.dist(b,home); k=m[5]
        if k=='army.rs:6869': first['back' if d>=400 else 'level' if d>-400 else 'forward']+=1
        if d>=400:
            v=cost.get(U[u][2],0)*d/1000; tot[k]+=v
            if k.startswith('army.rs:114'): K[U[u][2]]+=v; minute[f//1800]+=v
    print(path.split('/')[-1],dict(first)); print('  formation by kind',[(k,round(v)) for k,v in K.most_common(5)],'minute',[(k,round(v)) for k,v in minute.most_common(5)])
