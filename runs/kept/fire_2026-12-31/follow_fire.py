"""Fighters with a foe fighter near (within 1,000), by the order they hold: how many have one in gun range, and how the distance changes in the next 10 s. python -P follow_fire.py v1a268 [v1a266 ..]"""
import sys,collections,sqlite3; sys.path.insert(0,'tools'); import watch
U={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,range,speed,builder from unitdefs')}
N={10:'move',20:'attack',25:'follow',0:'none',16:'fight',40:'repair'}
for run in sys.argv[1:]:
    units,*_=watch.track(run); B=collections.defaultdict(lambda:{True:[],False:[]})
    for u,(o,tm,k,tr) in units.items():
        d=U.get(k)
        if not d or not d[1] or 'com' in k or d[4]: continue
        for x in tr: B[x[0]//300][o].append((x[1],x[2],d[2] or 0,x[4],u))
    R=collections.defaultdict(lambda:[0,0,0,0.0]); P={}
    for b in sorted(B):
        F=B[b][False]; seen=set()
        for x,z,r,c,u in B[b][True]:
            if u in seen: continue
            seen.add(u); d=min((((x-a[0])**2+(z-a[1])**2)**.5 for a in F),default=9e9)
            if u in P and P[u][0]==b-1: q=R[P[u][2]]; q[2]+=1; q[3]+=min(d,2000)-P[u][1]
            P.pop(u,None)
            if d<1000: w=R[N.get(c,'build' if c<0 else str(c))]; w[0]+=1; w[1]+=d<=r*1.05; P[u]=(b,d,N.get(c,str(c)))
    print(run,' | '.join(f'{k}: {v[0]} looks, in range {100*v[1]/v[0]:.0f} %, 10 s later {v[3]/max(1,v[2]):+.0f}' for k,v in sorted(R.items(),key=lambda x:-x[1][0])[:5] if v[0]))
