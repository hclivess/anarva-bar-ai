import re,collections
for run in('v1a247','v1a244','v1a241','v1a238'):
    A=collections.defaultdict(list); S=collections.Counter(); big=0; O={}; T={}; lost=[]
    for l in open(f'runs/{run}/g00/infolog.txt',errors='replace'):
        m=re.search(r'RAIDP\] f=(\d+) none: free=(\d+).*?pool=(\d+)\+(\d+) away=(\d+)\((\d+)/(\d+)/(\d+)/(\d+)/(\d+)/(\d+)\)',l)
        if m:
            v=list(map(int,m.groups())); A[v[0]//9000].append(v[1:])
            q=re.search(r'largest=(\d+) in (\d+).*?: (\d+) for (\d+) of it: v=(-?[\d.]+) worth=(\d+)/(\d+) fell=(\d+) loss=(\d+) held=(\d+).*? us=(\d+) them=(\d+)(.*)',l)
            if q: lost.append([v[0]]+[float(x) for x in q.groups()[4:12]]+[float((re.search(r'cost=(\d+)',q[13]) or [0,0])[1])])
        m=re.search(r'RAIDP\] f=(\d+) sent n=(\d+)',l)
        if m: S[int(m[1])//9000]+=1; big+=int(m[2])>=10
        if '[HARNESS]' in l and 'army_m=' in l:
            f=int(re.search(r' f=0*(\d+)',l)[1]); t=int(re.search(r'team=(\d)',l)[1]); D=O if t<4 else T; k=f//9000; D.setdefault(k,collections.Counter())[f]+=float(re.search(r'\barmy_m=([\d.]+)',l)[1])
    print(run,'goals sent',sum(S.values()),'of 10+',big)
    for k in sorted(A):
        v=A[k]; n=len(v); mean=lambda i:sum(x[i] for x in v)/n
        o=sum(O.get(k,{0:0}).values())/max(len(O.get(k,{0:0})),1); t=sum(T.get(k,{0:0}).values())/max(len(T.get(k,{0:0})),1)
        print(f'  {k*5:2d}-{k*5+5}: army {o:.0f} v {t:.0f} | own fighters {mean(1):.0f} +{mean(2):.0f} allied free {mean(0):.0f} | mend {mean(4):.1f} hunt {mean(5):.1f} goal {mean(6):.1f} lent {mean(7):.1f} escort {mean(8):.1f} rest {mean(9):.1f}')
    if lost:
        n=len(lost); w=[sum(x[i] for x in lost)/n for i in range(1,10)]
        print('  largest target turned down, mean of',n,': worth %.0f of %.0f + fell %.0f - loss %.0f - held %.0f; us %.0f them %.0f'%(w[1],w[2],w[3],w[4],w[5],w[6],w[7]))
        print('  turned down with us > them:',sum(x[7]>x[8] for x in lost),'; would pay without held:',sum(x[2]+x[4]>x[5] for x in lost),'; pays with half the loss:',sum(x[2]+x[4]>x[5]/2+x[6] for x in lost))
