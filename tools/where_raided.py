"""How often our finished buildings are razed to 20:00, by how many of ours stand within 500 of them and how many towers reach there.

python -P -X utf8 tools/where_raided.py v1a272 v1a271 [more runs]

Seven 4v4s (v1a266-272): one that stands nearly alone is razed 15.0 times in 100 minutes without a tower and 12.8 with one; among twenty or more
1.2 and 0.9. Standing alone is what kills it, not the missing tower. Counted without who stands near, towers read as halving the losses: they stand
in the base."""
import sys,collections,sqlite3,math,bisect
sys.path.insert(0,'tools'); import live
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); D={r[0]:r[1:] for r in c.execute('select name,cost_m,armed,builder,static,range from unitdefs')}
E=collections.Counter();N=collections.Counter();M=collections.Counter()
cls=lambda n:'alone 1-3' if n<=3 else '4-9' if n<10 else '10-19' if n<20 else '20+'
for run in sys.argv[1:]:
    h=live.history(run); K=h['kinds']; S=h['snaps']; F=h['frames']
    half=(1+max(k[0] for k in K))//2
    st={i for i,k in enumerate(K) if k[0]<half and k[1] in D and D[k[1]][3]}; tw={i for i in st if D[K[i][1]][1]}
    def near(i,x,z):
        B=[u for u in S[i] if u[0] in st and u[4]>=100]
        return sum(math.hypot(u[1]-x,u[2]-z)<500 for u in B), sum(u[0] in tw and math.hypot(u[1]-x,u[2]-z)<D[K[u[0]][1]][4] for u in B)
    for r in live.track_deaths(run):
        if r[1]<half and r[2] in D and D[r[2]][3] and not D[r[2]][1] and r[6] is not None and r[6]>=half and (r[5] or 0)>=100 and r[0]<20*1800:
            i=bisect.bisect_left(F,r[0]-900)-1
            if i<0: continue
            n,t=near(i,r[3],r[4]); g=(cls(n),min(t,2)); N[g]+=1; M[g]+=D[r[2]][0]
    for i in range(0,len(F),24):
        if F[i]>=20*1800: break
        for u in S[i]:
            if u[0] in st and u[0] not in tw and u[4]>=100: n,t=near(i,u[1],u[2]); E[(cls(n),min(t,2))]+=2
for g in sorted(E): print('%-10s towers %s%s: %4d razed (%6.0f m) in %5d building-minutes = %5.1f per 100'%(g[0],g[1],'+' if g[1]==2 else ' ',N[g],M[g],E[g],100*N[g]/E[g]))
