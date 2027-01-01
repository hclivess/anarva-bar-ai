"""Metal of our buildings destroyed by the enemy, the grower's (team 0) and the three guards', to TO minutes (20), by how far each was built: python -P -X utf8 base_lost.py <run> ..."""
import os,sys,sqlite3,bisect; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import live
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={r[0]:r[1] for r in q.execute("select name,cost_m from unitdefs where static=1")}
for run in sys.argv[1:]:
    H=live.history(run); K=H['kinds']; end=int(os.environ.get('TO','20'))*1800
    def built(r):
        # (a memory game's death rows say 100 % of every frame: what the last look before it saw of it)
        i=max(bisect.bisect_left(H['frames'],r[0])-1,0)
        v=[x[4] for x in H['snaps'][i] if K[x[0]][1]==r[2] and abs(x[1]-r[3])+abs(x[2]-r[4])<40]
        return max(0,min(v[0],100)) if v else min(r[5],100) if r[5]<100 else 0
    R=live.track_deaths(run); R=R['rows'] if isinstance(R,dict) else R; g=o=n=0
    for r in R:
        f,t,k,b,kt=r[0],r[1],r[2],r[5],r[6]
        if t<4 and k in U and f<=end and (kt is None or kt>=4):
            m=U[k]*built(r)/100
            if kt is None: n+=m
            elif t==0: g+=m
            else: o+=m
    print(run,f'grower {g:.0f} guards {o:.0f} killer unknown {n:.0f}')
