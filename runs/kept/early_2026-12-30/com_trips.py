# jobs a Commander of ours was really sent to: the share of its stake priced (com_risk; and com_risk+stay, all of it), against whether it died before its next order or within t+20 s
import re,sys,collections,statistics as S
sys.path.insert(0,'tools'); import watch
R=[]
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); dead={}
    for d in D:
        if d[2] and str(d[4]).endswith('com'): dead.setdefault(str(d[1]),d[0])
    com=set()
    for i,(o,t,k,tr) in U.items():
        if o and k.endswith('com'): com.add(str(i[0] if isinstance(i,tuple) else i))
    P={};G=collections.defaultdict(list)
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-PICK\] f=(\d+) u=(\d+) (.*)',l)
        if m and m[2] in com:
            for x in re.finditer(r'\| (\w+):(\w+)@(-?\d+,-?\d+) (.*?)(?=\| \w+:\w+@|$)',m[3]):
                q=re.search(r'com_risk=(-?\d+) stay=(-?\d+) way=([\d.]+) pts=\d+ (?:reach=\S+ caught=\S+ )?stake=(\d+)',x[4])
                if q: P[m[2],int(m[1]),x[2],x[3]]=(int(q[1])/max(1,int(q[4])),(int(q[1])+int(q[2]))/max(1,int(q[4])),float(q[3]))
            continue
        m=re.search(r'ANV-GO\] f=(\d+) u=(\d+) (\w+)@(-?\d+,-?\d+) v=\S+ t=([\d.]+)',l)
        if m and m[2] in com: G[m[2]].append((int(m[1]),m[3],m[4],float(m[5])))
    for u,v in G.items():
        for i,(f,k,at,t) in enumerate(v):
            p=next((P[u,f-j,k,at] for j in(0,1,2) if (u,f-j,k,at) in P),None)
            if not p: continue
            end=v[i+1][0] if i+1<len(v) else f+int(30*(t+20)); d=dead.get(u,10**9)
            R.append((p,f<=d<=min(end,f+int(30*(t+20))),g,f,u,k,t))
print(len(R),'trips made with a price,',sum(r[1] for r in R),'ended in death | priced sum com_risk',round(sum(r[0][0] for r in R),1),'with stay',round(sum(r[0][1] for r in R),1))
for a,b in((-9,.0001),(.0001,.05),(.05,.2),(.2,.5),(.5,99)):
    q=[r for r in R if a<=r[0][1]<b]
    if q: print(f'whole price {max(a,0)}-{b}: {len(q)} trips, {sum(r[1] for r in q)} dead ({100*sum(r[1] for r in q)/len(q):.1f}%), mean priced {100*S.mean(r[0][1] for r in q):.1f}%')
for r in R:
    if r[1]: print(r[2:],[round(x,2) for x in r[0]])
