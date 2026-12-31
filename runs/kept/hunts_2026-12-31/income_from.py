"""Where each side's metal came from, by 5 minutes: extractors, converters and wrecks (reclaim), metal a second. python -I income_from.py <runs>"""
import re,sys,collections
for run in sys.argv[1:]:
    L=collections.defaultdict(dict)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[HARNESS\] stats f=(\d+).*?team=(\d)(.*)',l)
        if m: L[int(m[2])][int(m[1])//1800]={k:float(v) for k,v in re.findall(r'(\w+)=(-?\d[\d.]*)',m[3])}
    if run==sys.argv[1]: print(sorted(L[0][10])[:40])
    for s,n in((range(4),'ours'),(range(4,8),'theirs')):
        out=[]
        for a,b in((5,10),(10,15),(15,20),(20,25),(25,30)):
            if any(b not in L[t] for t in s): continue
            rec=sum(L[t][b].get('rec_m',0)-L[t][a].get('rec_m',0) for t in s)/((b-a)*60); inc=sum(sum(L[t][q].get('m_inc',0) for q in range(a+1,b+1) if q in L[t])/(b-a) for t in s)
            out.append(f'{a}-{b}: income {inc:.0f}, reclaimed {rec:.0f}')
        print(run,n,' | '.join(out))
