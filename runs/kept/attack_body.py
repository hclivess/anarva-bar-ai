# how one attack moved and who of it fought: python -P -X utf8 runs/kept/attack_body.py <run> <sent frame> [step s]
import sys,re,math,sqlite3,collections
sys.path.insert(0,'tools'); import watch
run,f0=sys.argv[1],int(sys.argv[2]); step=int(sys.argv[3]) if len(sys.argv)>3 else 20
U,D,last,_=watch.track(run)
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); cost,rng={},{}
for n,m,r in c.execute('select name,cost_m,range from unitdefs'): cost[n]=m or 0; rng[n]=r or 0
import os
p=f'runs/{run}/g00/infolog.txt'; ids=None
for l in open(p,encoding='utf8',errors='replace'):
    if f'ANV-RAIDP] f={f0} sent' in l:
        ids=[int(x) for x in re.search(r'units=\[([^\]]*)',l)[1].split(',')]; g=re.search(r'to \((-?\d+),(-?\d+)\)',l); goal=(int(g[1]),int(g[2])); legs=re.search(r'legs=\[([^\]]*)',l)[1]
print('goal',goal,'legs',legs[:260])
dead={d[1]:(d[0],d[6] if False else d[5],d[9]) for d in D}
def at(r,f):
    b=None
    for x in r:
        if x[0]>f: break
        b=x
    return b
foes=[(i,u) for i,u in U.items() if not u[0]]
for f in range(f0,min(last,f0+int(330*30)),step*30):
    P=[(i,at(U[i][3],f)) for i in ids if i in U and dead.get(i,(1e9,))[0]>f]; P=[(i,x) for i,x in P if x]
    if len(P)<5: break
    E=[(u[2],at(u[3],f)) for i,u in foes if dead.get(i,(1e9,))[0]>f]; E=[(k,x) for k,x in E if x and cost.get(k,0)>0 and rng.get(k,0)>0]
    xs=sorted(x[1] for _,x in P); zs=sorted(x[2] for _,x in P); cx,cz=xs[len(xs)//2],zs[len(zs)//2]
    d=sorted(math.hypot(x[1]-cx,x[2]-cz) for _,x in P)
    m=sum(cost.get(U[i][2],0) for i,_ in P); near=fire=0; hot=set()
    for i,x in P:
        r=rng.get(U[i][2],0); q=min((math.hypot(x[1]-y[1],x[2]-y[2]) for _,y in E),default=1e9)
        if q<=r: fire+=cost.get(U[i][2],0)
    em=sum(cost[k] for k,y in E if math.hypot(y[1]-cx,y[2]-cz)<=1500)
    o=collections.Counter(str(x[4]) for _,x in P)
    print('%d:%02d'%(f//1800,f//30%60),'n',len(P),'metal %d'%m,'mid %d,%d'%(cx,cz),'half in %d 80%% in %d'%(d[len(d)//2],d[int(len(d)*.8)]),'to goal %d'%math.hypot(cx-goal[0],cz-goal[1]),'mobile foe in range %d%%'%(100*fire/max(m,1)),'theirs within 1500 %d'%em,o.most_common(3))
