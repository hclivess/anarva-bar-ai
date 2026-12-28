"""How near each way of reading the ended attack parties comes to what the next one took: `python -X utf8 tools/party_backtest.py`

Reads the closing lines of v1a200 to v1a214 in order (`tools/attacks.py`), forecasts each party from those of its game before
it, and sums the misses: by the target alone (`like_book`, until v1a214), by size, and in steps (`army::party_does`)."""
import sys,collections; sys.path.insert(0,'tools')
from attacks import rows,SIZES
like=lambda a,b:max(min(a,b),1e-6)/max(max(a,b),1e-6)
def est(past,w,n,known,mode):
    P=[p for p in past if p[2]>0 and (p[4]=='known')==known]
    def step(prior,k):
        s=sum(k(p)*p[2] for p in P);t=sum(k(p)*p[5] for p in P); return (t+w*prior)/(s+w)
    a=lambda p:1; b=lambda p:like(p[2],w); c=lambda p:like(p[1],n); d=lambda p:b(p)*c(p)
    seq={'target':[b],'size':[c],'target>both':[b,d],'all>target':[a,b],'all>size':[a,c],'all>both':[a,d],'all>target>both':[a,b,d]}[mode]
    x=1
    for k in seq: x=step(x,k)
    return x
modes=['target','size','target>both','all>target','all>size','all>both','all>target>both']
T={m:collections.defaultdict(lambda:[0,0,0]) for m in modes}
G={m:[] for m in modes}
for r in range(200,215):
    try: R=list(rows(f'runs/v1a{r}/g00/infolog.txt'))
    except OSError: continue
    miss=collections.Counter()
    for i,(f,n,w,l,sp,took,lost) in enumerate(R):
        if w<=0: continue
        for m in modes:
            p=w*est(R[max(0,i-64):i],w,n,sp=='known',m)
            q=T[m][next(b for a,b in SIZES if n<=a)]; q[0]+=p;q[1]+=took;q[2]+=abs(p-took); miss[m]+=abs(p-took)
    for m in modes: G[m].append(miss[m])
for m in modes:
    d=T[m]; print('%-16s'%m,'miss %7d'%sum(q[2] for q in d.values()),'told/took by size',' '.join('%s:%.1f'%(b,d[b][0]/max(1,d[b][1])) for _,b in SIZES),'| better than target in',sum(x<y for x,y in zip(G[m],G['target'])),'of',len(G[m]))
print('LOSS')
for name,seq in {'target':'b','all>target>both':'abd','all>target':'ab'}.items():
    miss=told=lo=0
    for r in range(200,215):
        try: R=list(rows(f'runs/v1a{r}/g00/infolog.txt'))
        except OSError: continue
        for i,(f,n,w,l,sp,took,lost) in enumerate(R):
            if w<=0 or l<=0: continue
            x=1;P=[p for p in R[max(0,i-64):i] if p[3]>0 and p[2]>0]
            for k in seq:
                kk={'a':lambda p:1,'b':lambda p:like(p[2],w),'d':lambda p:like(p[2],w)*like(p[1],n)}[k]
                s=sum(kk(p)*p[3] for p in P);t=sum(kk(p)*p[6] for p in P); x=(t+l*x)/(s+l)
            told+=l*x;lo+=lost;miss+=abs(l*x-lost)
    print(name,'told %d lost %d miss %d'%(told,lo,miss))
