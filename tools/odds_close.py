"""Closes a large attack's odds: what it was told (`us=` against `them=`) with the metal of ours and theirs that stood where its
units died (a quarter of its deaths in), when the first of them died and over how long, and the share of our army that was there.
`python -I -X utf8 tools/odds_close.py <run> [units a party at the least, 20] [from minute] [to minute]`"""
import re,sys,sqlite3,collections,statistics as st
r = sys.argv[1]
MIN, A, B = [int(x) for x in sys.argv[2:5] + ['20', '0', '999'][len(sys.argv) - 2:]]
A, B = A * 1800, B * 1800
D={n:(m,s,rg,a) for n,m,s,rg,a in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,static,range,armed from unitdefs')}
S=[];dead={};own=collections.defaultdict(list);ordr=collections.defaultdict(list)
for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'RAIDP\] f=(\d+) sent n=(\d+) of (\d+) to \((-?\d+),(-?\d+)\) v=(\S+) (\w+) .*?loss=(\d+)/(\d+) .*? t=(\d+) us=(\d+) them=(\d+)',l)
    if m:
        u=re.findall(r'\d+',re.search(r'units=\[([^\]]*)\]',l)[1])
        for x in u: ordr[x].append(int(m[1]))
        if int(m[2])>=MIN and A<=int(m[1])<B: S.append((int(m[1]),int(m[4]),int(m[5]),int(m[8]),int(m[9]),int(m[10]),int(m[11]),int(m[12]),u))
    m=re.search(r'ANV-HOME\] f=(\d+) \d+ ordered.*units=\[([^\]]*)\]',l)
    if m:
        for x in re.findall(r'\d+',m[2]): ordr[x].append(int(m[1]))
    m=re.search(r'\[f=(\d+)\].*\[ANV\] lost (\w+) t=\d+s by=(\S+) at=\((-?\d+),(-?\d+)\).* u=(\d+)',l)
    if m: dead[m[6]]=(int(m[1]),m[2],int(m[4]),int(m[5]))
P=[]
for s in S:
    ds=sorted((dead[u][0],dead[u][2],dead[u][3],D.get(dead[u][1],(0,))[0]) for u in s[8] if u in dead and s[0]<dead[u][0]<=s[0]+(s[5]+60)*30 and not any(s[0]<o<dead[u][0] for o in ordr[u]))
    if len(ds)>=max(3,len(s[8])*0.15):
        q=ds[len(ds)//4]; P.append((s,ds,q))
need=collections.defaultdict(list)
for i,(s,ds,q) in enumerate(P): need[q[0]//150-1].append(i)
f=0;rows=[];res={}
def put():
    for i in need.get(f//150,()):
        s,ds,q=P[i];o=t=tw=oall=0
        for w,k,x,z in rows:
            d=((x-q[1])**2+(z-q[2])**2)**.5
            if w and not D[k][1]:
                oall+=D[k][0]
                if d<=700:o+=D[k][0]
            if not w and d<=max(D[k][2],300)+100:
                if D[k][1]:tw+=D[k][0]
                else:t+=D[k][0]
        res[i]=(o,t,tw,oall)
for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
    p=l.rstrip('\n').split('\t')
    if len(p)==1 and p[0].isdigit(): put();f=int(p[0]);rows=[]
    elif len(p)>6 and p[6]=='100' and p[1] in D and D[p[1]][3]: rows.append((int(p[0])<4,p[1],int(p[3]),int(p[4])))
R=[]
for i,(s,ds,q) in enumerate(P):
    if i not in res: continue
    o,t,tw,oall=res[i]; R.append((s[6]/max(s[7],1),o/max(t+tw,1),(t+tw and tw/(t+tw)),s[3],sum(x[3] for x in ds),(ds[-1][0]-ds[0][0])/30,o/max(oall,1),(ds[0][0]-s[0])/30,s[5]))
if not R:
    sys.exit(f'{r}: no such attack with deaths')
m=lambda j:st.median(x[j] for x in R)
print(r,len(S),'attacks,',len(R),'with deaths | told odds %.1f | real metal odds where they died %.1f (at least even in %d) | towers part of theirs %.0f%% | first death after %.0f s of %.0f told | deaths spread over %.0f s | ours there of all our army %.0f%%'%(m(0),m(1),sum(x[1]>=1 for x in R),100*m(2),m(7),m(8),m(5),100*m(6)))
