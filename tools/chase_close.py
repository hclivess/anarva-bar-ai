"""Our chases of raiders closed with what happened, 2:00-15:00, by the seconds foretold: how many hunters, and how often the raider was dead by then.

python -P -X utf8 tools/chase_close.py <run> ..."""
import re,sys,collections
sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs()
for r in sys.argv[1:]:
    T=watch.track(r); U=T[0]; DE={x[1]:x[0] for x in T[1]}
    H={}
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if 'ANV-HUNT] f=' not in l or ' left ' in l: continue
        m=re.search(r'\] f=(\d+) (\w+) #(\d+) at \((-?\d+),(-?\d+)\) n=(\d+) .*? t=(\d+) .*@t(\d)',l)
        if m and 3600<=int(m[1])<27000: H.setdefault((m[8],int(m[3])),[]).append((int(m[1]),int(m[6]),int(m[7]),m[2]))
    B=collections.defaultdict(lambda:[0,0,0,0,0,0.])
    for (t,u),v in H.items():
        # one hunt: lines at most 30 s apart
        i=0
        while i<len(v):
            j=i
            while j+1<len(v) and v[j+1][0]-v[j][0]<=900: j+=1
            f,n,s,k=v[i]; b=B['0-20' if s<=20 else '20-45' if s<=45 else '45-90' if s<=90 else 'over 90']
            d=DE.get(u,1e9); b[0]+=1; b[1]+=n; b[2]+=d<=f+s*30+300; b[3]+=v[j][0]-f; b[4]+=n*(v[j][0]-f)/30; b[5]+=D[k][0] if k in D and d<=f+s*30+300 else 0
            i=j+1
    print(r)
    for k in('0-20','20-45','45-90','over 90'):
        b=B[k]
        if b[0]: print('  foretold %8s s: %4d hunts, %.1f hunters, raider dead by then +10 s %3.0f%%, metal killed %6.0f, hunter-seconds %6.0f'%(k,b[0],b[1]/b[0],100*b[2]/b[0],b[5],b[4]))
