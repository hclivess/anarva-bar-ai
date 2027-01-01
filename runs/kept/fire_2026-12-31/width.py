"""How wide and deep the lump stands when it fights: for each 10 s look and player with 8+ fighters within 900 of their middle and a foe fighter within 900 of it, the spread across and along the line to the nearest foes, and the share with a foe in range; Liduric's side beside ours. python -P width.py v1a268 .."""
import sys,collections,sqlite3; sys.path.insert(0,'tools'); import watch
U={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,range,speed,builder from unitdefs')}
med=lambda v:sorted(v)[len(v)//2] if v else 0
def go(name,B):
    W=[];D=[];S=[]
    for b,(P,F) in B.items():
        if len(P)<8 or not F: continue
        cx=med([p[0] for p in P]); cz=med([p[1] for p in P]); P=[p for p in P if (p[0]-cx)**2+(p[1]-cz)**2<900**2]
        N=[f for f in F if (f[0]-cx)**2+(f[1]-cz)**2<900**2]
        if len(P)<8 or len(N)<5: continue
        fx=sum(f[0] for f in N)/len(N)-cx; fz=sum(f[1] for f in N)/len(N)-cz; l=(fx*fx+fz*fz)**.5 or 1; fx/=l; fz/=l
        al=sorted((p[0]-cx)*fx+(p[1]-cz)*fz for p in P); ac=sorted(-(p[0]-cx)*fz+(p[1]-cz)*fx for p in P); q=lambda v:v[int(.8*len(v))]-v[int(.2*len(v))]
        W.append(q(ac)); D.append(q(al)); S.append(sum(any((p[0]-f[0])**2+(p[1]-f[1])**2<=(p[2]*1.05)**2 for f in F) for p in P)/len(P))
    print(f'{name}: {len(W)} looks, across {med(W):.0f}, deep {med(D):.0f}, wider than deep {100*sum(a>b for a,b in zip(W,D))/max(1,len(W)):.0f} %, with a foe in range {100*sum(S)/max(1,len(S)):.0f} %')
for run in sys.argv[1:]:
    units,*_=watch.track(run); O=collections.defaultdict(lambda:([],[])); T=collections.defaultdict(lambda:([],[])); A=collections.defaultdict(dict)
    for u,(o,tm,k,tr) in units.items():
        d=U.get(k)
        if d and d[1] and 'com' not in k and not d[4]:
            for x in tr: A[x[0]//300][u]=(o,tm,x[1],x[2],d[2] or 0)
    for b,U_ in A.items():
        for o,tm,x,z,r in U_.values():
            (O if o else T)[(b,tm)][0].append((x,z,r))
        for key,tab,side in((k,tab,s) for tab,s in((O,False),(T,True)) for k in list(tab) if k[0]==b): tab[key][1].extend((x,z) for o,tm,x,z,r in U_.values() if o==side)
    go(run+' ours',O); go(run+' theirs',T)
