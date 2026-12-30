# every advanced constructor of ours: born, died, and its orders one after the other with how each ended (next order's time), 8:00-18:00
import re,sys,collections
sys.path.insert(0,'tools'); import watch
g=sys.argv[1]; U,D,*_=watch.track(g); C2=re.compile(r'^(arm|cor|leg)(ack|acv|aca)$')
con={str(i[0] if isinstance(i,tuple) else i).lstrip('#'):(t,k,tr[0][0],tr[-1][0]) for i,(o,t,k,tr) in U.items() if o and C2.match(k)}
O=collections.defaultdict(list)
for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
    m=re.search(r'ANV-(GO|ASSIST|SAFE|NOWORK|RECLAIM|REPAIR|WRECK|GUARD)\] f=(\d+) (?:u=|\w+ #)(\d+) (.{0,60})',l)
    if m and m[3] in con:
        x=m[4]; w=re.match(r'(\w+)@',x)
        s=w[1] if m[1]=='GO' and w else ('ran' if m[1]=='SAFE' and x.startswith('leave') else None if m[1]=='SAFE' else m[1].lower() if 'under the lead' not in x else None)
        if s and (not O[m[3]] or O[m[3]][-1][1]!=s or int(m[2])-O[m[3]][-1][0]>450): O[m[3]].append((int(m[2]),s))
T=collections.Counter()
for u,(t,k,a,b) in sorted(con.items(),key=lambda x:x[1][2]):
    v=O[u]; 
    for (f,s),(f2,_) in zip(v,v[1:]+[(b,'')]): T[s]+=max(0,f2-f)/30
    print(f'{k} T{t} {a//1800}:{a//30%60:02d}-{b//1800}:{b//30%60:02d}',' '.join(f'{f//1800}:{f//30%60:02d}{s}' for f,s in v)[:210])
s=sum(T.values()); print('seconds by order:',[(k,round(v),f'{100*v/s:.0f}%') for k,v in T.most_common(9)])
