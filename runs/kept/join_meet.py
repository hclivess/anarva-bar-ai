# Attacks joined, where the group told is known to the unit: how far its metal must walk to meet at the member nearest its mean place (as
# installed) and at the heaviest 256-wide piece's unit nearest the goal (`musters`), and how much of it walks back 600 or more. Usage: <run>...
import re,sys,bisect,sqlite3,collections
sys.path.insert(0,'tools'); import watch
cost=dict(sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m from unitdefs'))
d2=lambda a,b:((a[0]-b[0])**2+(a[1]-b[1])**2)**.5
tot=collections.Counter(); n=0
for run in sys.argv[1:]:
    U,Dl=watch.track(run)[:2]; D={str(d[1]):d[0] for d in Dl}
    def at(u,f):
        r=U.get(u) or U.get(str(u))
        if not r: return None
        p=r[3]; i=bisect.bisect_right([x[0] for x in p],f)-1
        return ((p[i][1],p[i][2]),cost.get(r[2],0) or 0) if i>=0 else None
    G={}; import os
    log=f'runs/{run}/g00/infolog_all.txt'; log=log if os.path.exists(log) else f'runs/{run}/g00/infolog.txt'
    for l in open(log,encoding='utf8',errors='replace'):
        if 'ANV-RAIDP] f=' not in l: continue
        t=re.search(r'@t(\d)\s*$',l); m=re.search(r'f=(\d+) (sent|joined|end) n=(\d+)',l)
        if not t or not m: continue
        t=t[1]; f=int(m[1]); ids=re.search(r'units=\[([\d, ]*)',l); ids=[int(x) for x in ids[1].split(',') if x.strip()] if ids else []
        if m[2]=='sent': G[t]=set(ids); continue
        if m[2]=='end': G.pop(t,None); continue
        g=G.get(t); told=int(re.search(r'party of (\d+)',l)[1]); goal=tuple(float(x) for x in re.search(r'for \((-?\d+),(-?\d+)\)',l).groups())
        if g is None: continue
        ps=[p for u in g if D.get(str(u),1e9)>f and (p:=at(u,f))]; g|=set(ids)
        if told<10 or abs(len(ps)-told)>.1*told: continue
        k=len(ps); mean=(sum(p[0][0] for p in ps)/k,sum(p[0][1] for p in ps)/k); old=min((p[0] for p in ps),key=lambda p:d2(p,mean))
        c=collections.defaultdict(float)
        for p,w in ps: c[int(p[0]//256),int(p[1]//256)]+=w
        cell=max(c,key=c.get); new=min((p for p,w in ps if (int(p[0]//256),int(p[1]//256))==cell),key=lambda p:d2(p,goal))
        M=sum(w for _,w in ps); n+=1; row=[]
        for name,x in(('old',old),('new',new)):
            walk=sum(w*d2(p,x) for p,w in ps)/M; back=sum(w for p,w in ps if d2(x,goal)-d2(p,goal)>=600)/M
            tot[name,'walk']+=walk; tot[name,'back']+=back; row+=[f'{name}: to the goal {d2(x,goal):.0f} walk {walk:.0f} back {back:.0%}']
        print(run,f'{f//1800}:{f//30%60:02} P{int(t)+1} of {told}',*row,sep='  ')
print(n,'in all; mean',{k:round(v/max(n,1),2) for k,v in tot.items()})
