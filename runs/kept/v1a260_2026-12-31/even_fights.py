"""Fighters lost to a named mobile killer from 14:00, both sides alike: how far the killer stood, whether the dead one's gun reached it, whether any friend's within 1,200 did, and what of the friends reached any foe. python -P even_fights.py <runs>"""
import sys,math,collections,sqlite3,statistics as S; sys.path[:0]=['tools']; import watch; from hunt_close import place
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,r) for n,m,s,b,a,r in c.execute('select name,cost_m,speed,builder,armed,range from unitdefs')}
for run in sys.argv[1:]:
    X,D,_,_=watch.track(run); F=[v for v in X.values() if v[2] in U and U[v[2]][1] and U[v[2]][3] and not U[v[2]][2]]
    for side,n in((1,'ours'),(0,'theirs')):
        t=collections.Counter(); K=collections.defaultdict(lambda:[0,0]); dist=[]
        for f,i,o,tm,k,x,z,b,kid,kk in D:
            if f<25200 or bool(o)!=bool(side) or k not in U or not U[k][1] or not U[k][3] or U[k][2]: continue
            m=U[k][0]; t['all']+=m
            q=X.get(int(kid)) if str(kid).lstrip('-').isdigit() else None
            if not q or q[2] not in U or not U[q[2]][1]: continue
            p=place(q[3],f)
            if not p: continue
            d=math.hypot(p[0]-x,p[1]-z); t['named']+=m; dist.append((d,m)); K[q[2]][0]+=m
            if d>U[k][4]+100:
                t['out of its own range']+=m
                near=[(v,place(v[3],f)) for v in F if bool(v[0])==bool(side)]
                if not any(w and math.hypot(w[0]-x,w[1]-z)<1200 and math.hypot(w[0]-p[0],w[1]-p[1])<=U[v[2]][4]+100 for v,w in near): t['out of range of all friends']+=m; K[q[2]][1]+=m
        dist.sort(); h=sum(m for _,m in dist)/2; a=0
        for d,m in dist:
            a+=m
            if a>=h: break
        print(run,n,'lost',round(t['all']),'to a named unit',round(t['named']),'from (median)',round(d),'| of it',{x:f"{t[x]/t['named']:.0%}" for x in('out of its own range','out of range of all friends')},'| killers (metal, share unanswered)',[(x,round(v[0]),f'{v[1]/v[0]:.0%}') for x,v in sorted(K.items(),key=lambda y:-y[1][0])[:7]])
