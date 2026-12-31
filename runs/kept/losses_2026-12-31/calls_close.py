"""Every call of fighters to a base ([ANV-RAIDP] home + [ANV-HOME] ordered), closed: promised (saved, kills, cost) against what the called killed and lost from the order to the walk told (`now`) and 60 s more, valued as metal +
energy/70 as the log does. python -P -X utf8 calls_close.py <run> .."""
import sys,re,math,sqlite3,collections
sys.path.insert(0,'tools'); import watch
C={n:m+e/70 for n,m,e in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,cost_e from unitdefs')}
T=collections.defaultdict(lambda:[0]*9)
for run in sys.argv[1:]:
    U,D=watch.track(run)[:2]; P={}; Q=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        t=(re.findall(r'@t(\d)\s*$',l) or ['0'])[0]
        m=re.search(r'RAIDP\] f=(\d+) home n=\d+ at=\((-?\d+),(-?\d+)\) foes=(\d+) near=(\d+).*? now=(\d+)s after=\S+ saved=(-?\d+) kills=(\d+) cost=(\d+)',l)
        if m: P[(t,m[1])]=[float(x) for x in m.groups()]
        m=re.search(r'ANV-HOME\] f=(\d+) (\d+) ordered to .*units=\[([\d, ]+)',l)
        if m and (t,m[1]) in P: Q.append((P[(t,m[1])],{int(x) for x in re.findall(r'\d+',m[3])}))
    for p,us in Q:
        f0,x,z,foes,near,now,saved,kills,cost=p; f1=f0+(now+60)*30; k=l=0; far=0
        for r in D:
            if not f0<=r[0]<=f1 or r[7]<100: continue
            v=C.get(r[4],0)
            if r[2] and int(r[1]) in us: l+=v; far+=v*(math.hypot(r[5]-x,r[6]-z)>900)
            elif not r[2] and r[8].isdigit() and int(r[8]) in us: k+=v
        for g in((run,'1-5' if len(us)<6 else '6-15' if len(us)<16 else '16+'),('all','saved < kills/4' if saved<kills/4 else 'saved more')):
            a=T[g]; 
            for i,q in enumerate((1,len(us),saved,kills,k,cost,l,far,k>l)): a[i]+=q
for g,a in sorted(T.items(),key=str): print(*g,f'| calls {a[0]} units {a[1]} | promised saved {a[2]:.0f} kills {a[3]:.0f} cost {a[5]:.0f} | got kills {a[4]:.0f} lost {a[6]:.0f} (of it over 900 from the base {a[7]:.0f}) | killed more than lost in {a[8]}')
