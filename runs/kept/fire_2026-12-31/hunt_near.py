"""Hunts told (`[ANV-HUNT] kind #id at (x,z) n=.. us= them=`) 5:00 on: how many, and hunters in them, with the raider within 2 reaches of a place on the front that is held
(any guard's), and how strong they went: python -I -X utf8 hunt_near.py <folder>..."""
import re,sys,bisect,statistics as S
for d in sys.argv[1:]:
    H={};E=[]
    for t in (1,2,3):
        L=open(f'{d}/g00/infolog_t{t}.txt',encoding='utf8',errors='replace').read()
        H[t]=[(int(m[1]),tuple(map(float,m[2].split(','))),float(m[3])) for m in re.finditer(r'ANV-FRONT\] f=(\d+) holds (\d\S+) of \d+ reach=(\d+)',L)]
        E+=[(int(m[1]),t,float(m[2]),float(m[3]),int(m[4]),float(m[5]),float(m[6])) for m in re.finditer(r'ANV-HUNT\] f=(\d+) \S+ #\d+ at \((-?\d+),(-?\d+)\) n=(\d+) saved=[^\n]*? us=(\d+) them=(\d+)',L)]
    for a,b in((9000,18000),(18000,36000)):
        o={True:[],False:[]}
        for f,t,x,z,n,us,th in E:
            if not a<=f<b: continue
            near=False
            for h in H.values():
                k=bisect.bisect_right([q[0] for q in h],f)-1
                if k>=0 and ((x-h[k][1][0])**2+(z-h[k][1][1])**2)**.5<=2*h[k][2]: near=True
            o[near].append((n,us,th))
        for k,v in o.items():
            if v: print(d[-7:],f'{a//1800}-{b//1800} min','near a held place' if k else 'elsewhere',len(v),'hunts, hunters',sum(x[0] for x in v),'median',S.median(x[0] for x in v),'us/them median',round(S.median(x[1]/max(x[2],1) for x in v),2),'against 500+ strength',sum(x[2]>=500 for x in v))
