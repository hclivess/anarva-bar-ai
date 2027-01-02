# Where an attack's units stand each time others join it: the group's middle, its foremost and hindmost, and where they meet.
# Usage: join_where.py <run> <team 0-3> <first frame> <last frame>
import re,sys,bisect
sys.path.insert(0,'tools'); import watch
run,team,a,b=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4])
U=watch.track(run)[0]
def at(u,f):
    r=U.get(u) or U.get(str(u))
    if not r: return None
    p=r[3]; i=bisect.bisect_right([x[0] for x in p],f)-1
    return (p[i][1],p[i][2],r[2]) if i>=0 else None
D={str(d[1]):d[0] for d in watch.track(run)[1]}
g=set()
for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
    if 'ANV-RAIDP] f=' not in l or not l.rstrip().endswith(f'@t{team}'): continue
    m=re.search(r'f=(\d+) (sent|joined|end) n=(\d+)',l)
    if not m or not a<=int(m[1])<=b: continue
    f=int(m[1]); ids=re.search(r'units=\[([\d, ]*)',l); ids=[int(x) for x in ids[1].split(',') if x.strip()] if ids else []
    if m[2]=='end': g=set(); print(f,'end'); continue
    if m[2]=='sent': g=set(ids); print(f,'sent',len(g)); continue
    goal=[float(x) for x in re.search(r'for \((-?\d+),(-?\d+)\)',l).groups()]; meet=re.search(r'party of (\d+) at \((-?\d+),(-?\d+)\)',l)
    live=[u for u in g if D.get(str(u),1e9)>f]; ps=sorted((((p[0]-goal[0])**2+(p[1]-goal[1])**2)**.5 for u in live if (p:=at(u,f))))
    md=((float(meet[2])-goal[0])**2+(float(meet[3])-goal[1])**2)**.5
    q=lambda x: int(ps[min(len(ps)-1,int(x*len(ps)))]) if ps else None
    print(f'{f//1800}:{f//30%60:02} told {meet[1]}, still alive of all it ever had {len(live)}: to the goal nearest {q(0)} quarter {q(.25)} half {q(.5)} farthest {q(.99)}; meets {md:.0f}')
    g|=set(ids)
