"""In fights (groups of fighters 400 apart at most with both sides in them) where one side has 1.5 times the metal or more: the larger side's units with nobody in reach: how far the nearest enemy is past their reach, and what they do in the next 4 s (nearer, away, along, stand), the order they carry; ours against theirs in the same place, and ours by who sent them last if <orders folder>/<run>_<t>.txt exists. args: <orders folder> <commit> runs"""
import sys,collections,math,sqlite3,bisect,os,re,subprocess; sys.path.insert(0,'tools'); import watch
O,C=sys.argv[1:3]
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed,range from unitdefs')}
mob=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not k.endswith('com')
src={}
def fn(at):
    f,n=at.split(':')
    if f not in src: src[f]=subprocess.run(['git','show',f'{C}:core-rs/src/brain/{f}'],capture_output=True).stdout.decode('utf8','replace').split('\n')
    for i in range(min(int(n),len(src[f]))-1,-1,-1):
        m=re.match(r'\s{0,4}(?:pub(?:\([a-z]+\))? )?fn (\w+)',src[f][i])
        if m: return m[1]
    return at
gap=[collections.Counter(),collections.Counter()];do=[collections.Counter(),collections.Counter()];od=[collections.Counter(),collections.Counter()];by=collections.defaultdict(collections.Counter);rng=[[0,0],[0,0]]
for run in sys.argv[3:]:
    U,D,last,h=watch.track(run); dead={int(d[1]):d[0] for d in D}; snap=collections.defaultdict(list); S0=collections.defaultdict(list)
    for t in range(4):
        p=f'{O}/{run}_{t}.txt'
        if os.path.exists(p):
            for l in open(p,encoding='utf8',errors='replace'):
                m=re.match(r'\[f=0*(-?\d+)\] (\d+) (\d+) (.*?)~(\S+)(?: \^(\S+))? @(\S*)',l)
                if m: S0[int(m[3])].append((int(m[1]),fn(m[5])))
    for u,v in U.items():
        if mob(v[2]):
            for i,p in enumerate(v[3]):
                if p[0]<dead.get(u,1e9): snap[p[0]//60].append((u,0 if v[0] else 1,p[1],p[2],ud[v[2]][0],ud[v[2]][3],i,p[0]))
    for k,S in snap.items():
        cell=collections.defaultdict(list)
        for i,x in enumerate(S): cell[(int(x[2]//400),int(x[3]//400))].append(i)
        par=list(range(len(S)))
        def f(i):
            while par[i]!=i: par[i]=par[par[i]]; i=par[i]
            return i
        for i,x in enumerate(S):
            cx,cz=int(x[2]//400),int(x[3]//400)
            for a in(-1,0,1):
                for b in(-1,0,1):
                    for j in cell.get((cx+a,cz+b),()):
                        if j>i and math.dist(S[j][2:4],x[2:4])<=400: par[f(i)]=f(j)
        G=collections.defaultdict(list)
        for i in range(len(S)): G[f(i)].append(i)
        for g in G.values():
            M=[sum(S[i][4] for i in g if S[i][1]==s) for s in(0,1)]
            if min(M)<=0 or max(M)<500: continue
            b=0 if M[0]>=M[1] else 1
            if M[b]<1.5*M[1-b]: continue
            E=[S[i] for i in g if S[i][1]!=b]
            for i in g:
                x=S[i]
                if x[1]!=b: continue
                rng[b][0]+=x[4]; rng[b][1]+=x[4]*x[5]
                n=min(E,key=lambda e:math.dist(e[2:4],x[2:4])); d=math.dist(n[2:4],x[2:4]); off=d-x[5]
                q='in reach' if off<=0 else '0-150' if off<150 else '150-400' if off<400 else '400-800' if off<800 else '800+'
                gap[b][q]+=x[4]
                if off<=0: continue
                P=U[x[0]][3]; y=P[min(x[6]+2,len(P)-1)]; e1=math.dist(n[2:4],y[1:3]); w='stand' if math.dist(y[1:3],x[2:4])<25 else 'nearer' if e1<d-30 else 'away' if e1>d+30 else 'along'
                do[b][w]+=x[4]; od[b][str(P[x[6]][4])]+=x[4]
                if b==0 and x[0] in S0:
                    s=[z for z in S0[x[0]] if z[0]<=x[7]]
                    if s: by[s[-1][1]][w]+=x[4]
pc=lambda c:{k:f'{100*v/sum(c.values()):.0f}%' for k,v in c.most_common(7)}
for b,n in((0,'OURS'),(1,'THEIRS')): print(n,'mean reach',round(rng[b][1]/max(rng[b][0],1)),'| past reach',pc(gap[b]),'| out of reach: next 4 s',pc(do[b]),'| order',pc(od[b]))
T=sum(sum(v.values()) for v in by.values())
for k,v in sorted(by.items(),key=lambda t:-sum(t[1].values()))[:9]: print(' ours sent by',k,f'{100*sum(v.values())/T:.0f}%',pc(v))
