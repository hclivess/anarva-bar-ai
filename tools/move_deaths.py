"""Where the fighters that fell on a move order were sent, and by whom: see docs/wiki/tools.md"""
import sys,re,bisect,collections,os; sys.path.insert(0,'tools')
import numpy as np, fights,watch
D=fights.defs(); f=lambda n:n in D and D[n][4] and not D[n][3] and not D[n][5] and not D[n][2]
run,pre,maxf=sys.argv[1],sys.argv[2],int(sys.argv[3])*1800
u,ds,last,_=watch.track(run); fr={i:[r[0] for r in v[3]] for i,v in u.items()}; dead={d[1]:d[0] for d in ds}
S=collections.defaultdict(list)
for t in range(4):
    for l in open(f"{os.environ['TEMP']}/{pre}_{t}.txt",encoding='utf8',errors='replace'):
        m=re.match(r'\[f=0*(-?\d+)\] (\d+) (\d+) (.*?)~(\S+)(?: \^(\S+))? @(\S*)',l)
        if m and 'game.rs' not in m[5]:
            p=re.search(r'x: ([-\d.]+), y: [-\d.]+, z: ([-\d.]+)',m[4]); S[int(m[3])].append((int(m[1]),int(m[2]),(float(p[1]),float(p[2])) if p else None,m[7]))
def at(i,t):
    """Where unit i stood at frame t"""
    j=bisect.bisect_right(fr[i],t)-1
    return u[i][3][j] if j>=0 and t-fr[i][j]<=300 else None
foes=[i for i,v in u.items() if not v[0] and f(v[2])]
def near(p,t):
    """The nearest foe of place p at frame t: distance, id, reach"""
    b=(1e9,None,0)
    for i in foes:
        if dead.get(i,1<<30)<=t: continue
        r=at(i,t)
        if r:
            d=np.hypot(r[1]-p[0],r[2]-p[1])
            if d<b[0]: b=(d,i,D[u[i][2]][1])
    return b
A=collections.defaultdict(lambda:[0,0]); secs=[];tot=0
for d in ds:
    if d[0]>maxf or not d[2] or not f(d[4]): continue
    s=S.get(d[1],[]); j=bisect.bisect_left([x[0] for x in s],d[0])-1
    if j<0 or s[j][1]!=42 or not s[j][2]: continue
    t,_,to,part=s[j]; r=at(d[1],t); w=D[d[4]][0]; own=D[d[4]][1]
    if not r: continue
    walk=np.hypot(to[0]-r[1],to[1]-r[2]); n=near((r[1],r[2]),t); ne=near(to,t)
    a='foe in our range' if n[0]<=own else 'in a foe\'s range only' if n[0]<=n[2] else 'foe within 1200' if n[0]<=1200 else 'no foe near'
    q='to a place nearer the foe' if ne[0]<n[0]-50 else 'away from the foe' if ne[0]>n[0]+50 else 'sideways'
    L='step (<own range)' if walk<=own else 'march'
    A[(a,L,q)][0]+=w; A[(a,L,q)][1]+=1; tot+=w; secs.append(((d[0]-t)/30,w))
secs.sort(); c=0
for x,w in secs:
    c+=w
    if c>=tot/2: print('died on a move:',round(tot),'half of it within',round(x,1),'s of the order'); break
for k,v in sorted(A.items(),key=lambda x:-x[1][0])[:14]: print(f"{100*v[0]/tot:3.0f}% {v[1]:4} units | as ordered: {k[0]:24} {k[1]:18} {k[2]}")
print('--- who sent them away')
W={}
for d in ds:
    if d[0]>maxf or not d[2] or not f(d[4]): continue
    s=S.get(d[1],[]); j=bisect.bisect_left([x[0] for x in s],d[0])-1
    if j<0 or s[j][1]!=42 or not s[j][2]: continue
    t,_,to,part=s[j]; r=at(d[1],t)
    if not r: continue
    n=near((r[1],r[2]),t); ne=near(to,t)
    if n[0]<=1200 and ne[0]>n[0]+50: W[d[1]]=(t,to,D[d[4]][0],r[3],d[4],n[0],np.hypot(to[0]-r[1],to[1]-r[2]))
hit=collections.defaultdict(collections.Counter); first={}
pat=re.compile(r'\d+')
for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'\[(ANV-[A-Z]+)\] f=(\d+)',l)
    if not m: continue
    t=int(m[2])
    if t>maxf: break
    for x in set(pat.findall(l[l.find(m[1]):][:3000])):
        x=int(x)
        if x in W and abs(W[x][0]-t)<=8: hit[x][m[1]]+=1; first.setdefault((m[1]),[]).append((x,l[l.find('[ANV'):][:260].strip()))
T=collections.Counter(); 
for x,(t,to,w,hp,n,dn,wk) in W.items():
    for k in(hit[x] or {'(no line)':1}): T[k]+=w
tot=sum(v[2] for v in W.values()); print('sent away',len(W),'units',round(tot),'health when sent: median',np.median([v[3] for v in W.values()]),'below 50%:',f"{100*sum(v[2] for v in W.values() if v[3]<50)/tot:.0f}%",'walk median',round(np.median([v[6] for v in W.values()])))
for k,v in T.most_common(12): print(f'  {k:16} {100*v/tot:.0f}%')
for k,_ in T.most_common(6):
    for x in first.get(k,[])[:2]: print('   e.g.',W[x[0]][4],x[1])
print('=== mend lines of those who died'); R=[]
for x,l in first.get('ANV-MEND',[]):
    m=re.search(r'#%d (\w+) hp=([\d.]+) to \S+ (\w+) walk=(\d+) secs=(\d+) gain=(\d+) earns=([\d.-]+) t_die=(\S+) lasts=(\d+) under=([\d.]+)'%x,l)
    if m:
        dd=[d for d in ds if d[1]==x][0]; R.append((W[x][2],float(m[2]),int(m[4]),m[8],float(m[10]),(dd[0]-W[x][0])/30,W[x][5],m[1],int(m[6]),float(m[7]),int(m[9])))
t=sum(r[0] for r in R) or 1
print(len(R),'units',round(t),'| t_die=inf',f"{100*sum(r[0] for r in R if r[3]=='inf')/t:.0f}%",'| under fire 0',f"{100*sum(r[0] for r in R if r[4]==0)/t:.0f}%",'| hp>=0.8',f"{100*sum(r[0] for r in R if r[1]>=.8)/t:.0f}%",'| median walk',np.median([r[2] for r in R]),'s, died after',np.median([r[5] for r in R]),'s, foe at',round(np.median([r[6] for r in R])))
for r in sorted(R,key=lambda r:-r[0])[:14]: print(r[7],'hp',r[1],'walk',r[2],'gain',r[8],'earns',r[9],'t_die',r[3],'lasts',r[10],'under',r[4],'died after',round(r[5],1),'foe at',round(r[6]))
print('### marched in'); M={}
for d in ds:
    if d[0]>maxf or not d[2] or not f(d[4]): continue
    s=S.get(d[1],[]); j=bisect.bisect_left([x[0] for x in s],d[0])-1
    if j<0 or s[j][1]!=42 or not s[j][2]: continue
    t,_,to,part=s[j]; r=at(d[1],t)
    if not r: continue
    n=near((r[1],r[2]),t); ne=near(to,t)
    if n[0]>D[d[4]][1] and ne[0]<n[0]-50:
        own=D[d[4]][1]; first=None; con=0;tot2=0;hp=None
        for q in u[d[1]][3]:
            if t<=q[0]<=d[0]:
                m=near((q[1],q[2]),q[0]); tot2+=1
                if m[0]<=own: con+=1; first=first or q[0]
                elif m[0]<=m[2] and first is None: first=q[0]
        M[d[1]]=(D[d[4]][0],(d[0]-t)/30,(d[0]-first)/30 if first else None,con/max(tot2,1),t,to,d[4])
w=sum(m[0] for m in M.values()); print(len(M),'units',round(w),'| secs from order to death',np.median([m[1] for m in M.values()]),'| from first contact to death',np.median([m[2] for m in M.values() if m[2] is not None]),'none in contact at a sample',sum(m[2] is None for m in M.values()))
why=collections.Counter(); eg={}
for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'\[(ANV-[A-Z]+)\] f=(\d+)',l)
    if not m: continue
    t=int(m[2])
    if t>maxf: break
    for x in set(pat.findall(l[l.find(m[1]):][:4000])):
        x=int(x)
        if x in M and abs(M[x][4]-t)<=8:
            why[m[1]]+=M[x][0]; eg.setdefault(m[1],l[l.find('[ANV'):][:230].strip())
for k,v in why.most_common(9): print(f'  {k:14}{100*v/w:.0f}%  {eg[k]}')
c=collections.Counter((m[4]//150,round(m[5][0]/400),round(m[5][1]/400)) for m in M.values()); print('sent together (same 5 s, same place):',sorted(c.values(),reverse=True)[:14])
