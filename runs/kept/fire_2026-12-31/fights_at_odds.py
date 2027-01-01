"""Whole fights, not deaths: every 2 s the fighters of both sides are joined into groups (400 apart at most), a group with both in it is a fight. By ours : theirs in metal there, mirrored: what each side loses a second per 1,000 metal of the OTHER side present (how well a side's metal kills), the share with an enemy in its reach, mean health, and the fate of who falls under half health there (dead in 10 s). `T` = a finished armed building of the smaller side within 900 of the fight's middle. args: runs"""
import sys,collections,math,sqlite3,bisect; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed,range from unitdefs')}
mob=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not k.endswith('com')
R=collections.defaultdict(lambda:[0]*12)
# per (who is larger, band, tower): looks, big metal, small metal, big lost, small lost, big in reach, small in reach, big hp*m, small hp*m
H=collections.defaultdict(lambda:[0,0])
for run in sys.argv[1:]:
    U,D,last,h=watch.track(run); dead={int(d[1]):d[0] for d in D}; snap=collections.defaultdict(list)
    for u,v in U.items():
        if mob(v[2]):
            c,_,_,rg=ud[v[2]]
            for p in v[3]:
                if p[0]<dead.get(u,1e9): snap[p[0]//60].append((u,0 if v[0] else 1,p[1],p[2],c,rg,p[3],p[0]))
    F=[];T=[]
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6:
            if q[0].strip().isdigit(): F.append(int(q[0])); T.append([])
        elif T and q[1] in ud and ud[q[1]][1] and ud[q[1]][2]==0 and float(q[6])>=100: T[-1].append((0 if int(q[0])<4 else 1,float(q[3]),float(q[4])))
    half=set()
    for k,S in snap.items():
        cell=collections.defaultdict(list)
        for i,x in enumerate(S): cell[(int(x[2]//400),int(x[3]//400))].append(i)
        par=list(range(len(S)))
        def f(i):
            while par[i]!=i: par[i]=par[par[i]]; i=par[i]
            return i
        reach=[0]*len(S)
        for i,x in enumerate(S):
            cx,cz=int(x[2]//400),int(x[3]//400); w=int(x[5]//400)+1
            for a in range(-1,2):
                for b in range(-1,2):
                    for j in cell.get((cx+a,cz+b),()):
                        if j>i and math.dist(S[j][2:4],x[2:4])<=400: par[f(i)]=f(j)
            for a in range(-w,w+1):
                if reach[i]: break
                for b in range(-w,w+1):
                    if any(S[j][1]!=x[1] and math.dist(S[j][2:4],x[2:4])<=x[5] for j in cell.get((cx+a,cz+b),())): reach[i]=1;break
        G=collections.defaultdict(list)
        for i in range(len(S)): G[f(i)].append(i)
        for g in G.values():
            M=[sum(S[i][4] for i in g if S[i][1]==s) for s in(0,1)]
            if min(M)<=0 or max(M)<500: continue
            b=0 if M[0]>=M[1] else 1; r=M[b]/M[1-b]; band='1-1.5' if r<1.5 else '1.5-2' if r<2 else '2-4' if r<4 else 'over 4'
            cx=sum(S[i][2] for i in g)/len(g); cz=sum(S[i][3] for i in g)/len(g); j=bisect.bisect_right(F,k*60)-1
            tw=any(o==1-b and math.dist((x,z),(cx,cz))<900 for o,x,z in (T[j] if j>=0 else []))
            q=R[('we' if b==0 else 'they',band,tw)]; q[0]+=1
            for i in g:
                x=S[i]; o=0 if x[1]==b else 1; q[1+o]+=x[4]
                if dead.get(x[0],1e9)<=x[7]+60: q[3+o]+=x[4]
                q[5+o]+=x[4]*reach[i]; q[7+o]+=x[4]*x[6]
                if x[6]<50 and x[0] not in half:
                    half.add(x[0]); e=H[('ours' if x[1]==0 else 'theirs','larger side' if x[1]==b else 'smaller side')]; e[0]+=x[4]; e[1]+=x[4]*(dead.get(x[0],1e9)<=x[7]+300)
for band in ('1-1.5','1.5-2','2-4','over 4'):
    for tw in (False,True):
        for w in ('we','they'):
            q=R[(w,band,tw)]
            if not q[0]: continue
            print(f"{band:7}{' T' if tw else '  '} {w:5} larger: {q[0]:6} looks; larger lost {q[3]:7.0f} smaller lost {q[4]:7.0f}; kill rate per 1,000 metal a look: larger {1000*q[4]/q[1]:5.2f} smaller {1000*q[3]/q[2]:5.2f}; in reach {100*q[5]/q[1]:3.0f}% / {100*q[6]/q[2]:3.0f}%; health {q[7]/q[1]:3.0f} / {q[8]/q[2]:3.0f}")
print('under half health, dead in 10 s:',{k:f'{100*v[1]/v[0]:.0f}% of {v[0]:.0f}' for k,v in H.items()})
