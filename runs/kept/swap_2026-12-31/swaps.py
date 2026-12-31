"""Of the parties called off for a larger one: what share of the new party came from that one party, and how long that one had been out."""
import re,sys,collections,statistics as S
for run in sys.argv[1:]:
    out=collections.defaultdict(list); off=collections.defaultdict(list); R=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-RAIDP\] f=(\d+) (sent|end|home) n=(\d+)(.*)',l)
        if not m: continue
        f=int(m[1]); t=(re.search(r'@t(\d)\s*$',l) or [0,'0'])[1]
        if m[2]=='sent':
            u=set(eval(re.search(r'units=(\[.*?\])',l)[1])); out[t].append((f,u))
        elif 'called off for a larger' in l: off[t,f].append(int(m[3]))
    for (t,f),ns in off.items():
        new=next((u for g,u in out[t] if g==f),None)
        if not new: continue
        old=[(g,u) for g,u in out[t] if g<f and f-g<9000 and u&new][-6:]
        g,u=max(old,key=lambda x:len(x[1]&new),default=(f,set()))
        R.append((len(u&new)/len(new),(f-g)/30,len(new)))
    b=collections.Counter('all' if r[0]==1 else 'half and more' if r[0]>=.5 else 'under half' for r in R)
    print(run,'matched',len(R),dict(b))
    for k,q in(('half and more',lambda r:r>=.5),('under half',lambda r:r<.5)):
        x=[r for r in R if q(r[0])]
        if x: print('  ',k,'median seconds out',round(S.median(r[1] for r in x)),'median size',S.median(r[2] for r in x))
