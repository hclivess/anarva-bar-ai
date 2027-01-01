# The growing player's builders' flights by how far off the fire was told (`fire_at`) and whether the builder had taken a hit within that time + 10 s
import re,sys,bisect,collections; sys.path.insert(0,'tools'); import watch
B=collections.defaultdict(lambda:[0,0,0])
for run in sys.argv[1:]:
    U=watch.track(run)[0]; last={}
    for m in re.finditer(r'\[ANV-SAFE\] f=(\d+) (\w+) #(\d+) leave at [^\n]*? dps_in=(\d+) t_die=([\d.]+) fire_at=([\d.]+)',open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace').read()):
        f,u,fa=int(m[1]),int(m[3]),float(m[6])
        if u not in U or 'com' in m[2] or f-last.get(u,-9999)<300: continue
        last[u]=f; rows=U[u][3]; F=[r[0] for r in rows]; i=bisect.bisect_left(F,f); j=bisect.bisect_left(F,f+int(fa*30)+300)
        if i>=len(rows): continue
        hp=rows[max(0,i-1)][3]; hit=any(r[3]<hp-1 for r in rows[i:j+1]); dead=F[-1]<f+int(fa*30)+300 and F[-1]<35000
        k=next(x for x in (1,5,10,20,40,1e9) if fa<=x); b=B[k]; b[0]+=1; b[1]+=hit or dead; b[2]+=dead
for k,(n,h,d) in sorted(B.items()): print(f'fire told within {k:.0f} s: {n} flights, hit or dead {100*h/n:.0f}%, dead {100*d/n:.0f}%')
