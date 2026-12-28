"""What each side's new fighters are: `python -P -X utf8 tools/tiers.py <run> [<run> ...]`.

By five minutes, ours v theirs: the metal of the fighters that first stood then, the share of it in advanced kinds (tech
level 2 and up), and the mean reach by metal, aircraft left out and one gun counted to 1,300 at most."""
import sys,collections,sqlite3; sys.path.insert(0,'tools')
import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
u={n:(m,r or 0,s,b,t or 1,a) for n,m,r,s,b,t,a in c.execute('select name,cost_m,range,static,builder,tl,air from unitdefs')}
F=lambda n:n in u and u[n][1]>0 and not u[n][2] and not u[n][3]
for run in sys.argv[1:]:
    T,D,_,_=watch.track(run); A=collections.defaultdict(lambda:[0,0,0,0.0])
    for v in T.values():
        if F(v[2]) and v[3]:
            m,r,_,_,t,air=u[v[2]]; q=A[(v[3][0][0]//9000*5,bool(v[0]))]
            q[0]+=m; q[1]+=m*(t>=2); q[2]+=m*bool(air); q[3]+=m*min(r,1300)*(not air)
    print(run,' '.join('%d: %s'%(k,' v '.join('%dk %d%%adv r%d'%(A[(k,o)][0]/1000,100*A[(k,o)][1]/max(1,A[(k,o)][0]),A[(k,o)][3]/max(1,A[(k,o)][0]-A[(k,o)][2])) for o in (True,False)))+' |' for k in sorted({k for k,_ in A}) if k<45))
