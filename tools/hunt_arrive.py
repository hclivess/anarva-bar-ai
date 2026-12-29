"""Are a hunt's hunters there together? `python -P -X utf8 tools/hunt_arrive.py <run> ...`

A hunt is priced as all its hunters in one fight. For each of three or more: the share within 500 of the first of them that has the
raider in reach, for one player's own hunts and those joined with allies, with company of theirs within 900 of the raider or without,
and the share on a guard 4 s before. Hunts whose raider was never reached are left out."""
import collections, math, re, sqlite3, sys

sys.path.insert(0, "tools")
import watch

c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in c.execute("select name,cost_m,armed,builder,static,air,range,speed,hp from unitdefs")}
def fi(n): u=U.get(n); return bool(u and u[1] and not u[2] and not u[3] and not u[4])
for run in sys.argv[1:]:
    units=watch.track(run)[0]; T={u:({r[0]:r[1:6] for r in rows},n,o) for u,(o,t,n,rows) in units.items() if not isinstance(u,tuple)}
    foes=[u for u,v in T.items() if not v[2] and fi(v[1])]
    kind={};calls={};S=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-STANCE\] f=(\d+) squad=#(\d+) n=\d+ at=\S+ (\w+) to=\S+ #(\d+)',l)
        if m: kind[(m[1],m[2],l.rstrip()[-1])]=(m[3],int(m[4]))
        m=re.search(r'\] f=(\d+) joint #(\d+) .*called=(\S*) .*@t(\d)',l)
        if m: calls[(m[1],int(m[2]),m[4])]=[int(q) for q in m[3].split(',') if q]
        m=re.search(r'\[ANV-SENT\] f=(\d+) squad=#(\d+) members=(\S+).*@t(\d)',l)
        if m: S.append((m[1],m[2],[int(q) for q in m[3].split(',')],m[4]))
    R=collections.defaultdict(list)
    for f,sq,own,t in S:
        k=kind.get((f,sq,t)); 
        if not k or k[0]!='hunt' or k[1] not in T: continue
        cal=calls.get((f,k[1],t),[]); H=own+cal; f0=int(f)
        if len(H)<3: continue
        tr=T[k[1]][0]; hit=None
        for g in sorted(x for x in tr if f0<=x<=f0+3000):
            x,z=tr[g][:2]
            for h in H:
                p=T[h][0].get(g) if h in T else None
                if p and math.hypot(p[0]-x,p[1]-z)<=max(U[T[h][1]][5],200)+50: hit=(g,p[:2]);break
            if hit: break
        if not hit: continue
        g,p=hit
        comp=any(g in T[e][0] and e!=k[1] and math.dist(T[e][0][g][:2],p)<900 for e in foes)
        def sh(L): 
            L=[q for q in L if q in T and g in T[q][0]]; return sum(math.dist(T[q][0][g][:2],p)<=500 for q in L)/max(len(L),1)
        # guards among them at contact and 4 s before
        gd=[T[q][0].get(g-120,(0,)*5)[3]==25 for q in H if q in T]
        R[('own only' if not cal else 'joint')+(' company' if comp else ' lone')].append((sh(own),sh(cal) if cal else 0,sh(H),sum(gd)/max(len(gd),1)))
    for k in sorted(R): v=R[k];n=len(v);print(run,k,n,'own there %.2f called there %.2f all %.2f guarding 4s before %.2f'%tuple(sum(q[i] for q in v)/n for i in range(4)))
