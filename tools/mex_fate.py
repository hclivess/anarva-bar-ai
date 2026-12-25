"""What became of our extractors: built, lost and to what, builders lost, orders per spot. mex_fate.py <infolog> [to minute]"""
import re,sys
from collections import Counter,defaultdict
to=float(sys.argv[2]) if len(sys.argv)>2 else 99
b=Counter();lost=defaultdict(Counter);age=[];go=defaultdict(list);bcon=defaultdict(Counter);born={};lm=Counter()
s=[]
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    if '[ANV' not in l: continue
    t=re.search(r'@t(\d)',l); t=t[1] if t else '?'
    m=re.search(r'\[ANV\] (built|lost) (\w+) t=(\d+)s(.*)',l)
    if m:
        k,d,sec,rest=m[1],m[2],int(m[3]),m[4]
        if sec>to*60: continue
        mex=re.match(r'(arm|cor|leg)(mex|moho|exp|mext15|mexsolar|amex)',d)
        if mex:
            if k=='built': b[t]+=1
            else:
                by=re.search(r'by=(\S+)',rest); lost[t][by[1] if by else '?']+=1
                if len(s)<3: s.append(l.strip()[-260:])
        elif k=='lost' and re.search(r'(ck|cv|ca|com|ch|cs)$',d):
            by=re.search(r'by=(\S+)',rest); bcon[t][d+'<'+(by[1] if by else '?')]+=1
    m=re.search(r'\[ANV-GO\] f=(\d+) u=(\S+) (\w*(?:mex|exp|moho)\w*)@(-?\d+),(-?\d+)',l)
    if m and int(m[1])<=to*1800: go[t,m[4],m[5]].append((int(m[1])//30,m[2]))
print('built',dict(b)); 
for t in sorted(lost): print('lost t'+t,sum(lost[t].values()),lost[t].most_common(8))
for t in sorted(bcon): print('builders lost t'+t,bcon[t].most_common(7))
n=Counter(k[0] for k in go); o=Counter()
for k,v in go.items(): o[k[0]]+=len(v)
print('spots ordered',dict(n),'orders',dict(o))
for k,v in sorted(go.items(),key=lambda x:-len(x[1]))[:5]: print(k,len(v),v[:9])
print(*s,sep='\n')
