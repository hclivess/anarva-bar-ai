"""Are a hunt's hunters there together? `python -P -X utf8 tools/hunt_arrive.py <run> ...`

A hunt is priced as all its hunters in one fight. For each of three or more: the share within 500 of the first of them that has the
raider in reach, for one player's own hunts and those joined with allies, with company of theirs within 900 of the raider or without,
and who came to whom: how much of the last 4 s' closing the first hunter walked, how many of the absent stood, how far they were. Hunts
whose raider was never reached are left out. A unit that stands still writes no row, so its last one holds until it dies (`where`):
read at the frame itself, every hunter that waited was left out of the count (until 2027-01-02)."""
import collections, math, re, sqlite3, sys

sys.path.insert(0, "tools")
import bisect, watch

c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in c.execute("select name,cost_m,armed,builder,static,air,range,speed,hp from unitdefs")}
def fi(n): u=U.get(n); return bool(u and u[1] and not u[2] and not u[3] and not u[4])
def where(T,died,q,g):
    """Unit `q`'s row at frame `g`: its last one by then, none before its first or after its death"""
    if q not in T or died.get(q,9e9)<g: return None
    fs=T[q][3]; j=bisect.bisect_right(fs,g)-1
    return T[q][0][fs[j]] if j>=0 else None
def main(run):
    units,dead,_,_=watch.track(run); died={i:f for f,i,*_ in dead}; T={u:({r[0]:r[1:6] for r in rows},n,o,sorted(r[0] for r in rows)) for u,(o,t,n,rows) in units.items() if not isinstance(u,tuple)}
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
                p=where(T,died,h,g)
                if p and math.hypot(p[0]-x,p[1]-z)<=max(U[T[h][1]][5],200)+50: hit=(g,p[:2],h);break
            if hit: break
        if not hit: continue
        g,p,first=hit; at=lambda q,g: where(T,died,q,g)
        comp=any(e!=k[1] and (w:=at(e,g)) and math.dist(w[:2],p)<900 for e in foes)
        def sh(L): 
            L=[w for q in L if (w:=at(q,g))]; return sum(math.dist(w[:2],p)<=500 for w in L)/max(len(L),1)
        # the closing of the last 4 s: the first hunter's own part of it, against the raider's
        h0,r0,r1=at(first,g-120),at(k[1],g-120),at(k[1],g); ours=walked=0.0
        if h0 and r0 and r1:
            walked=math.dist(h0[:2],p); theirs=math.dist(r0[:2],r1[:2]); ours=walked/max(walked+theirs,1)
        away=[(w,at(q,g-120)) for q in H if (w:=at(q,g)) and math.dist(w[:2],p)>500]
        still=sum(1 for w,v in away if v and math.dist(w[:2],v[:2])<20)/max(len(away),1)
        far=sorted(math.dist(w[:2],p) for w,_ in away)
        got=sum(1 for q in H if died.get(q,9e9)<g+1800)
        R[('own only' if not cal else 'joint')+(' company' if comp else ' lone')].append((sh(own),sh(cal) if cal else 0,sh(H),ours,still,far[len(far)//2] if far else 0,len(H),got,died.get(k[1],9e9)<g+1800))
    for k in sorted(R):
        v=R[k];n=len(v);print(run,k,n,'own there %.2f called there %.2f all %.2f | first hunter walked %.2f of the closing | absent: %.2f stood, median %.0f away | %.1f hunters, %.1f dead in a minute, raider dead %.2f'%tuple(sum(q[i] for q in v)/n for i in range(9)))
        if n>=12:
            for a,b in ((0,.34),(.34,.67),(.67,1.01)):
                w=[q for q in v if a<=q[2]<b]
                if w: print(f'      {a:.0%}-{min(b,1):.0%} there: {len(w)} hunts, {sum(q[7] for q in w)/sum(q[6] for q in w):.0%} of the hunters dead in a minute, raider dead {sum(q[8] for q in w)/len(w):.0%}')


if __name__=='__main__':
    for run in sys.argv[1:]: main(run)
