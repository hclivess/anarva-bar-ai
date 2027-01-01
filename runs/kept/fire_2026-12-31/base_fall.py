"""A player's base falling: generators in the order they died with killer and the neighbour that died just before; and who of both sides' armed units stood near, with their health and order. python -P base_fall.py v1a268 0 20:00 21:00"""
import sys,collections; sys.path.insert(0,'tools'); import live,watch,sqlite3
run,team=sys.argv[1],int(sys.argv[2]); S=lambda t:int(t.split(':')[0])*1800+int(t.split(':')[1])*30; a,b=S(sys.argv[3]),S(sys.argv[4])
c=sqlite3.connect('runs/replays_deep.db'); U={r[0]:r[1:] for r in c.execute('select name,cost_m,armed,range,speed from unitdefs')}
mm=lambda f:f'{f//1800}:{f//30%60:02d}'
D=live.track_deaths(run); D=D['rows'] if isinstance(D,dict) else D
G=[x for x in D if x[1]==team and a<=x[0]<b and not U.get(x[2],(0,0,0,1))[3]]
ch=0
for i,x in enumerate(G):
    if x[7] not in (None,'','-'): continue
    n=[y for y in G if y is not x and 0<=x[0]-y[0]<=15 and (y[3]-x[3])**2+(y[4]-x[4])**2<=90**2]; ch+=bool(n)
print('buildings lost',len(G),'no killer named',sum(x[7] in (None,'','-') for x in G),'of those with a neighbour (90) gone in the half second before',ch)
print('kinds without killer',collections.Counter(live.hum(x[2]) for x in G if x[7] in (None,'','-')).most_common(6),'| times',collections.Counter(mm(x[0]) for x in G if x[7] in (None,'','-')).most_common(6))
units,_,last,_=watch.track(run); cx=sum(x[3] for x in G)/len(G); cz=sum(x[4] for x in G)/len(G); print(f'middle ({cx:.0f},{cz:.0f})')
for t in range(a-2700,b+1,900):
    o=[]
    for side in(True,False):
        k=collections.Counter(); m=0; od=collections.Counter(); far=0
        for u,(ours,tm,kind,tr) in units.items():
            if ours!=side or not U.get(kind,(0,0))[1] or 'com' in kind: continue
            p=[q for q in tr if q[0]<=t]
            if not p or t-p[-1][0]>300 or tr[-1][0]<t: continue
            d=((p[-1][1]-cx)**2+(p[-1][2]-cz)**2)**.5
            if d<1600: k[live.hum(kind)+(f'@{tm}' if side else '')]+=1; m+=U[kind][0] or 0; od[p[-1][4]]+=1
            elif side: far+=U[kind][0] or 0
        o.append(f"{'ours' if side else 'theirs'} {sum(k.values())} ({m:.0f}) orders {dict(od.most_common(3))} {dict(k.most_common(5))}"+(f' elsewhere {far:.0f}' if side else ''))
    print(mm(t),' | '.join(o))
