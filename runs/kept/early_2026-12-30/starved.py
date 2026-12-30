# how many building frames of a player stand on low priority at once ([ANV-PRIO]), by minute; the metal in them that waits; and seconds with 3 or more. args: infologs
import re,sys,sqlite3,collections
C={r[0]:(r[1],r[2]) for r in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,speed from unitdefs')}
for p in sys.argv[1:]:
    last={}; T=collections.Counter(); N=collections.Counter(); many=0; kinds=collections.Counter()
    for l in open(p,errors='replace'):
        m=re.search(r'\[ANV-PRIO\] f=(\d+) .*? \| (.*?)(@t\d+)?\s*$',l)
        if not m: continue
        f=int(m[1]); t=m[3] or (re.search(r'AI <([^>]*)>',l) or [0,'?'])[1]
        low=[k for k,u,lo in re.findall(r'(\w+)#(-?\d+)=[\d.]+:[\d.]+/[\d.]+(-?)',m[2]) if lo and k in C and not C[k][1]]
        if t in last:
            a,b=last[t]; dt=min(f-a,900)/30; mi=a//1800//3*3; T[mi]+=dt; N[mi]+=dt*len(b)
            if len(b)>=3:
                many+=dt
                for k in b: kinds[k]+=dt
        last[t]=(f,low)
    print(p.split('runs/')[-1][:28],'mean frames on low by 3 min:',{k:round(N[k]/T[k],1) for k in sorted(T) if k<21},'| 3+ at once',f'{100*many/max(sum(T.values()),1):.0f}%',[k for k,_ in kinds.most_common(5)])
