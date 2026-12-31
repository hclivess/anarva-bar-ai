# armies at a minute: metal by kind and tier for both sides, how much stands within 2,000 of its own crowd's middle, armed buildings; and who killed whom in a span
import sys,sqlite3,math,bisect,collections; sys.path.insert(0,'tools'); import watch
r=sys.argv[1]; I={n:t for n,*t in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,range,factory,static,tl,air from unitdefs')}
U,D=watch.track(r)[:2]
for mm in map(int,sys.argv[2].split(',')):
    f=mm*1800
    for ours in(1,0):
        P=[]
        for k,u in U.items():
            if bool(u[0])!=bool(ours) or u[2] not in I or not I[u[2]][1] or I[u[2]][2]: continue
            a=[p[0] for p in u[3]]; i=bisect.bisect_right(a,f)-1
            if i>=0 and f-a[i]<=120: P.append((u[2],u[1],u[3][i]))
        T=collections.Counter(); K=collections.Counter()
        for k,t,p in P: T[I[k][6]]+=I[k][0]; K[k]+=I[k][0]
        tot=sum(T.values()) or 1; best=max((sum(I[k][0] for k,_,q in P if math.hypot(q[1]-p[1],q[2]-p[2])<=1500),p[1],p[2]) for _,_,p in P[::3])
        print(f'{mm}:00','ours  ' if ours else 'theirs',round(tot),'by tier',{t:f'{100*v/tot:.0f}%' for t,v in sorted(T.items(),key=str)},f'largest crowd in 1,500: {best[0]:.0f} at ({best[1]:.0f},{best[2]:.0f})',', '.join(f'{k} {v:.0f}' for k,v in K.most_common(7)))
for a,b in(tuple(map(int,s.split('-'))) for s in sys.argv[3:]):
    for ours in(1,0):
        L=collections.Counter(); K=collections.Counter()
        for x in D:
            if bool(x[2])==bool(ours) and a*1800<=x[0]<b*1800 and x[4] in I: L[x[4]]+=I[x[4]][0]*x[7]/100; K[x[9]]+=I[x[4]][0]*x[7]/100
        print(f'{a}-{b}','ours' if ours else 'theirs','lost',round(sum(L.values())),', '.join(f'{k} {v:.0f}' for k,v in L.most_common(7)),'| to',', '.join(f'{k} {v:.0f}' for k,v in K.most_common(8)))
