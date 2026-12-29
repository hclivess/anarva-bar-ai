"""What each side kills for the metal it loses, by the order the fighter held just then: python -P -X utf8 tools/order_trades.py <run> [<run> ...]"""
import sys,bisect,collections; sys.path.insert(0, 'tools')
import fights,watch
D=fights.defs(); f=lambda n:n in D and D[n][4] and not D[n][3] and not D[n][5]
N={0:'none',10:'move',16:'fight',20:'attack',25:'guard',15:'patrol'}
T=[{k:collections.Counter() for k in('time','lost','kill','kn','lr')} for _ in(0,1)]
for run in sys.argv[1:]:
    u,ds,last,_=watch.track(run); fr={i:[r[0] for r in v[3]] for i,v in u.items()}
    def order(i,t):
        """The order unit `i` held at frame `t`"""
        if i not in fr: return None
        j=bisect.bisect_right(fr[i],t)-1
        return N.get(u[i][3][j][4],str(u[i][3][j][4])) if j>=0 else None
    for i,v in u.items():
        if f(v[2]):
            for r in v[3]: T[0 if v[0] else 1]['time'][N.get(r[4],str(r[4]))]+=D[v[2]][0]
    for d in ds:
        if not f(d[4]): continue
        s=0 if d[2] else 1; w=D[d[4]][0]; o=order(d[1],d[0]); T[s]['lost'][o]+=w
        try: k=int(d[8])
        except Exception: continue
        if k in u and f(u[k][2]) and bool(u[k][0])!=bool(d[2]): T[1-s]['kill'][order(k,d[0])]+=w
for s,n in((0,'ours'),(1,'theirs')):
    a=sum(T[s]['time'].values())
    print(n)
    for o,l in T[s]['lost'].most_common(7): print(f"  {o or '?':8} share of fighter time {100*T[s]['time'][o]/a:3.0f}%  lost {l:9,.0f}  killed {T[s]['kill'][o]:9,.0f}  {T[s]['kill'][o]/l:.2f}")
