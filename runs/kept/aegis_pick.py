# The anti-nukes weighed in a replay: value, what they save, by place, and those ordered. Usage: aegis_pick.py <decide output>...
import re,sys
for p in sys.argv[1:]:
    r=[]; o=[]; f=0
    for l in open(p,encoding='utf8',errors='replace'):
        m=re.search(r'\] f=(\d+)',l); f=int(m[1]) if m else f
        for m in re.finditer(r'antinuke:legabm@(\d+),(\d+) v=(-?\d+) t=\d+\[saved=(-?\d+) lost=(\d+)->(\d+) blasts=(\d+) nukes=(\d+) landed=(\d+) guards=(\d+)',l): r.append((f,*map(int,m.groups())))
        m=re.search(r'ANV-ORDER\] f=(\d+) u=\d+ build legabm at \((\d+),(\d+)\)',l)
        if m: o.append((int(m[1])//1800,int(m[2]),int(m[3])))
    pos=[x for x in r if x[3]>0]
    print(p,'weighed',len(r),'worth it',len(pos),'of those past x=2370',sum(x[1]>2370 for x in pos),'ordered',o)
    for x in sorted(r,key=lambda x:-x[3])[:4]+sorted((x for x in r if x[1]>2370),key=lambda x:-x[3])[:5]: print(f'  {x[0]//1800}min at {x[1]},{x[2]} value {x[3]} saves {x[4]} of {x[5]} blasts {x[7]} nukes {x[8]} guards {x[10]}')
