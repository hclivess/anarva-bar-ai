"""Space, both sides: when a building falls to the other side, how far the nearest fighter of its owners' side stands and what share of that side's fighters is
within 900; how much ground a side's buildings span for each fighter; how far extractors lie from the side's nearest five fighters."""
import sys,collections,statistics as S,bisect,math
sys.path.insert(0,'tools')
import watch,sqlite3
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
cost={n:(m,b,a,s) for n,m,b,a,s in c.execute('select name,cost_m,builder,armed,speed from unitdefs')}
def side(run,lo=8,hi=25):
    U,D,last,H=watch.track(run)
    by={True:collections.defaultdict(list),False:collections.defaultdict(list)}
    for k,(ours,team,kind,pos,*_) in U.items():
        d=cost.get(kind)
        if not d or not d[2] or d[1] or 'com' in kind[3:6]: continue
        for p in pos: by[bool(ours)][p[0]].append((p[1],p[2]))
    r=[]
    for me in(True,False):
        fr=sorted(by[me]); near=[]; share=[]; none=0; cells=[]; n=0
        for d in D:
            f,i,ours,team,kind,x,z,b,kid,kk=d[:10]
            if bool(ours)!=me or not lo*1800<=f<=hi*1800 or not kk: continue
            u=cost.get(kind)
            if not u or u[3]: continue
            j=bisect.bisect_right(fr,f)-1
            if j<0: continue
            F=by[me][fr[j]]
            if not F: continue
            q=[math.hypot(a-x,b2-z) for a,b2 in F]; near.append(min(q)); share.append(sum(v<900 for v in q)/len(q)); n+=1; none+=min(q)>900
        for f in fr:
            if lo*1800<=f<=hi*1800:
                F=by[me][f]
                if len(F)>3:
                    mx,mz=S.mean(a for a,_ in F),S.mean(b for _,b in F); cells.append((len(F),S.median(math.hypot(a-mx,b-mz) for a,b in F)))
        r.append(f"{'ours  ' if me else 'theirs'} buildings lost {n:4} | nearest own fighter {S.median(near) if near else 0:5.0f} | nobody within 900: {100*none/max(n,1):3.0f}% | own fighters within 900: {100*S.mean(share) if share else 0:3.0f}% | fighters {S.median(c[0] for c in cells) if cells else 0:.0f}, spread {S.median(c[1] for c in cells) if cells else 0:5.0f}")
    return r
for run in sys.argv[1:]:
    print(run)
    for l in side(run): print('  ',l)
