# every escort decision to 15:00: sent or none, fighters free, the danger told, and whether that constructor ran or fell in the time of its walk + 30 s
import re,sys,collections,statistics as S
sys.path.insert(0,'tools'); import watch
A=collections.defaultdict(list); held=collections.Counter(); ws=collections.Counter()
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); dead=collections.defaultdict(list)
    for d in D: dead[str(d[1])].append(d[0])
    ran=collections.defaultdict(list); E=[]
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-SAFE\] f=(\d+) \w+ #(\d+) leave',l)
        if m: ran[m[2]].append(int(m[1])); continue
        m=re.search(r'ANV-ESCORT\] f=(\d+) (\w+) .*?#(\d+)(.*)',l)
        if m and int(m[1])<27000:
            q=dict(re.findall(r'(\w+)=([\d.]+)',m[4])); ws[m[2]]+=1
            if 'danger' in q and 'walk' in q: E.append((int(m[1]),m[2],m[3],float(q['danger']),float(q['walk']),float(q.get('free',-1)),re.findall(r'held=(\S+)',m[4])))
    for f,w,u,dg,wk,fr,h in E:
        end=f+(wk+30)*30
        bad=any(f<=x<=end for x in ran[u]); de=any(f<=x<=end for x in dead[u])
        k='sent' if w!='none' else 'none, nobody free' if fr==0 else 'none, some free'
        A[k].append((dg,bad,de))
        if k=='none, nobody free' and h:
            for p in h[0].split(','): held[p.split(':')[0]]+=1
print(dict(ws))
for k,v in A.items(): print(k,len(v),'danger told',round(S.mean(x[0] for x in v),2),'| ran',f'{100*sum(x[1] for x in v)/len(v):.0f}%','| dead',f'{100*sum(x[2] for x in v)/len(v):.0f}%')
print('nobody free: held by',held.most_common(6))
v=[x for q in A.values() for x in q]
for a,b in((-1,.02),(.02,.1),(.1,.3),(.3,1.1)):
    q=[x for x in v if a<x[0]<=b]
    if q: print(f'danger {a}-{b}: {len(q)}, ran {100*sum(x[1] for x in q)/len(q):.0f}% dead {100*sum(x[2] for x in q)/len(q):.0f}%')
