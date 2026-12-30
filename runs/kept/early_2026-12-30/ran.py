# constructors that left a job for safety, 2:00-15:00: the foes named, their metal, how far, whether it was hit / dead in the next 30 s, and how long until it had a build job again
import re,sys,collections,statistics as S
sys.path.insert(0,'tools'); import watch
import sqlite3
C=dict(sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m from unitdefs'))
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); dead={}
    for d in D:
        if d[2]: dead.setdefault(str(d[1]),[]).append(d[0])
    ev=[];last={};go=collections.defaultdict(list)
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-SAFE\] f=(\d+) (\w+) #(\d+) leave at \((-?\d+),(-?\d+)\) to \((-?\d+),(-?\d+)\) hp=(\d+) .*?foes=(\d+) \[(.*?)\]',l)
        if m and not m[2].endswith('com'):
            f=int(m[1]); u=m[3]
            if 3600<=f<=27000 and f-last.get(u,-9999)>300: ev.append((f,u,m[2],int(m[9]),re.findall(r'(\w+)#\d+:\d+@(\d+)',m[10])))
            last[u]=f
        m=re.search(r'ANV-GO\] f=(\d+) u=(\d+)',l)
        if m: go[m[2]].append(int(m[1]))
    n=len(ev); 
    if not n: print(g,'none'); continue
    one=sum(e[3]==1 for e in ev); near=[min([int(x) for _,x in e[4]] or [9999]) for e in ev]
    kinds=collections.Counter(k for e in ev for k,_ in e[4][:1]); cheap=sum(sum(C.get(k,0) for k,_ in e[4])<=C.get(e[2],0) for e in ev)
    died=sum(any(0<=x-e[0]<=900 for x in dead.get(e[1],[])) for e in ev); back=[min([x-e[0] for x in go[e[1]] if x>e[0]] or [99999])/30 for e in ev]
    per=collections.Counter(e[1] for e in ev)
    print(g,'left',n,'by',len(per),'constructors | one foe',one,'| foes worth no more than it',cheap,'| nearest foe median',S.median(near),'| dead in 30 s',died,'| next job after s, median',round(S.median(back)),'| most by one',per.most_common(3),'| first foe',kinds.most_common(7))
