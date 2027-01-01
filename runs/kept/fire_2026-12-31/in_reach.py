"""Every 10 s round a falling base: of our fighters within 1,600, how many have a foe (fighter) in gun range, how far the rest are from the nearest, where the two lumps are, buildings lost. python -P in_reach.py v1a268 0 1510 1748 19:30 21:10"""
import sys,collections; sys.path.insert(0,'tools'); import live,watch,sqlite3
run=sys.argv[1]; team,cx,cz=map(int,sys.argv[2:5]); S=lambda t:int(t.split(':')[0])*1800+int(t.split(':')[1])*30; a,b=S(sys.argv[5]),S(sys.argv[6])
U={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,range,speed from unitdefs')}
D=live.track_deaths(run); D=D['rows'] if isinstance(D,dict) else D
units,*_=watch.track(run); med=lambda v:sorted(v)[len(v)//2] if v else 0
for t in range(a,b+1,300):
    P={True:[],False:[]}
    for u,(ours,tm,kind,tr) in units.items():
        if not U.get(kind,(0,0))[1] or 'com' in kind or tr[-1][0]<t: continue
        p=[q for q in tr if q[0]<=t]
        if p and t-p[-1][0]<=300 and (p[-1][1]-cx)**2+(p[-1][2]-cz)**2<1600**2: P[ours].append((p[-1][1],p[-1][2],U[kind][2] or 0,U[kind][0] or 0,tm,kind,p[-1][4]))
    near=lambda p,Q:min((((p[0]-q[0])**2+(p[1]-q[1])**2)**.5 for q in Q),default=9999)
    r=[(near(p,P[False]),p) for p in P[True]]; fire=[x for x in r if x[0]<=x[1][2]*1.05]; tf=[p for p in P[False] if near(p,P[True])<=p[2]*1.05]
    l=[x for x in D if t-300<x[0]<=t]; bl=sum(1 for x in l if x[1]==team and not U.get(x[2],(0,0,0,1))[3]); fo=sum(U.get(x[2],(0,))[0] or 0 for x in l if x[1]<4 and U.get(x[2],(0,0,0,0))[3] and (x[3]-cx)**2+(x[4]-cz)**2<1600**2); ft=sum(U.get(x[2],(0,))[0] or 0 for x in l if x[1]>=4 and U.get(x[2],(0,0,0,0))[3] and (x[3]-cx)**2+(x[4]-cz)**2<1600**2)
    by=collections.Counter(x[1][4] for x in r); bf=collections.Counter(x[1][4] for x in fire)
    print(f'{t//1800}:{t//30%60:02d} ours {len(r)} ({sum(x[1][3] for x in r):.0f}) foe in range {len(fire)} ({sum(x[1][3] for x in fire):.0f}), by player '+' '.join(f'{k}:{bf[k]}/{v}' for k,v in sorted(by.items())),f'| others off by median {med([x[0] for x in r if x not in fire]):.0f}',f'| at ({med([p[0] for p in P[True]])},{med([p[1] for p in P[True]])}) theirs ({med([p[0] for p in P[False]])},{med([p[1] for p in P[False]])}) {len(P[False])} ({sum(p[3] for p in P[False]):.0f}), {len(tf)} with ours in range | buildings lost {bl}, units lost {fo} v {ft}')
