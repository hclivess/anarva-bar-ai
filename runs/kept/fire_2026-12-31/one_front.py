"""If the guards had stood in one body at the line's stretch worth most: how often that stretch moves, and how near each raid (400 metal and
more of our buildings) passed it in its last 3 minutes; beside it the real armies: python -P -X utf8 one_front.py <run> <from> <to min>"""
import os,sys,re,bisect,sqlite3; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import live,watch
run,a,b=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]); q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,air from unitdefs")}
L=open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace').read(); S=[]
for m in re.finditer(r'\[ANV-LINE\] f=(\d+) ([^\n]*?)\| ([^\n]*?)@t1',L):
    P=[(float(w),float(x),float(z)) for x,z,w in re.findall(r'(-?\d+),(-?\d+):w=(\d+)',m[3])]
    if P: S.append((int(m[1]),sorted(P,reverse=True)))
S.sort(); S=[s for s in S if a*1800<=s[0]<b*1800]; F=[s[0] for s in S]; print(len(S),'lines; share of worth at the top stretch',[round(s[1][0][0]/sum(p[0] for p in s[1]),2) for s in S[::max(1,len(S)//8)]])
d=lambda p,r:((p[0]-r[0])**2+(p[1]-r[1])**2)**.5
mv=[d(x[1][0][1:],y[1][0][1:]) for x,y in zip(S,S[1:])]; print('the top one moved 700+',sum(v>700 for v in mv),'times; places',[(s[0]//1800,round(s[1][0][1]),round(s[1][0][2])) for s in S[::max(1,len(S)//10)]])
T=watch.track(run)[0]; ok=lambda k:k in U and U[k][2] and not U[k][1] and not U[k][3] and not U[k][4]
W={i:v for i,v in T.items() if ok(v[2])}; G={i:[p[0] for p in v[3]] for i,v in W.items()}
def at(i,f):
    k=bisect.bisect_right(G[i],f)-1
    return None if k<0 or f-G[i][k]>600 else W[i][3][k][1:3]
R=live.track_deaths(run); R=R['rows'] if isinstance(R,dict) else R; ev=sorted((r for r in R if r[1]<4 and r[6] is not None and r[6]>=4 and a*1800<=r[0]<b*1800 and r[2] in U and U[r[2]][1]),key=lambda r:r[0]); g_=[]
for r in ev:
    for g in reversed(g_):
        if r[0]-g[-1][0]<1200 and d(r[3:5],g[-1][3:5])<1500: g.append(r); break
    else: g_.append([r])
tot=met=0
for g in g_:
    lost=sum(U[r[2]][0]*min(r[5],100)/100 for r in g)
    if lost<400: continue
    f0=g[0][0]; p=g[0][3:5]; I=[i for i in W if not W[i][0] and (c:=at(i,f0)) and d(c,p)<1000]; k=bisect.bisect_right(F,f0)-1
    if not I or k<0: continue
    top=S[k][1][0][1:]; near=[min((d(c,top) for s in range(0,181,5) if (c:=at(i,f0-s*30))),default=9999) for i in I]; n=sorted(near)[len(near)//2]
    tot+=lost; met+=lost*(n<900); print(f'{f0//1800}:{f0//30%60:02d} T{g[0][1]} lost {lost:.0f} by {len(I)}: passed the top stretch ({top[0]:.0f},{top[1]:.0f}) at {n:.0f}; any stretch at {min(sorted(min((d(c,x[1:]) for s in range(0,181,5) if (c:=at(i,f0-s*30))),default=9999) for i in I)[len(I)//2] for x in S[k][1]):.0f}')
print(f'of {tot:.0f} lost, {met:.0f} to raids that passed within 900 of it')
# a body at each of the n places that the worth of all lines so far names most (fixed from the first ten minutes' lines), and the n top ones of the moment
def passes(I,f0,x): return sorted(min((d(c,x) for s in range(0,181,5) if (c:=at(i,f0-s*30))),default=9999) for i in I)[len(I)//2]<900
for n in (1,2,3,4,7):
    w=0
    for g in g_:
        lost=sum(U[r[2]][0]*min(r[5],100)/100 for r in g); f0=g[0][0]; p=g[0][3:5]; I=[i for i in W if not W[i][0] and (c:=at(i,f0)) and d(c,p)<1000]; k=bisect.bisect_right(F,f0)-1
        if lost<400 or not I or k<0: continue
        # held for minutes: the line as it was two minutes before
        k=max(bisect.bisect_right(F,f0-3600)-1,0); C=[]
        for x in S[k][1]:
            if all(d(x[1:],c)>900 for c in C): C.append(x[1:])
            if len(C)==n: break
        w+=lost*any(passes(I,f0,c) for c in C)
    print(n,f'bodies at the top stretches 900 apart, as the line was 2 min before: met {w:.0f} of {tot:.0f} ({w/tot:.0%})')

# three guards, each claiming one stretch in turn: it keeps the stretch nearest its post (within 900), and goes to an untaken one only when that is
# worth more than its own after the walk (60 a second over HOR seconds). stay=1: never while its own is still on the line
for HOR,stay in ((300,0),(600,0),(300,1)):
    for n in (2,3,4):
        post=[None]*n; mv=0; hist=[]
        for f,P in S:
            for i in range(n):
                free=[x for x in P if all(j==i or post[j] is None or d(x[1:],post[j])>900 for j in range(n))]
                if not free: continue
                own=min((x for x in free if post[i] and d(x[1:],post[i])<=900),key=lambda x:d(x[1:],post[i]),default=None)
                val=lambda x:x[0]*max(0,1-(d(x[1:],post[i])/60/HOR if post[i] else 0))
                b=max(free,key=val)
                if own and (stay or val(b)<=own[0]): b=own
                if post[i] and d(b[1:],post[i])>900: mv+=1
                post[i]=b[1:]
            hist.append((f,list(post)))
        HF=[h[0] for h in hist]; w=0
        for g in g_:
            lost=sum(U[r[2]][0]*min(r[5],100)/100 for r in g); f0=g[0][0]; p=g[0][3:5]; I=[i for i in W if not W[i][0] and (c:=at(i,f0)) and d(c,p)<1000]; k=bisect.bisect_right(HF,f0-900)-1
            if lost<400 or not I or k<0: continue
            w+=lost*any(c and passes(I,f0,c) for c in hist[k][1])
        print(f'claimed: horizon {HOR} stay={stay} guards {n}: moved {mv} times ({mv/n:.1f} each in {b and (S[-1][0]-S[0][0])//1800} min), met {w/max(tot,1):.0%}')

# n bodies that stay, and step out to meet what passes within R of their place (900: the guns there; 1800: 15 s of walk more, 2700: 30 s). apart: no two
# places nearer than that. Held by all guards together, n=1 is Liduric's way
def passR(I,f0,x,R): return sorted(min((d(c,x) for s in range(0,181,5) if (c:=at(i,f0-s*30))),default=9999) for i in I)[len(I)//2]<R
for apart in (900,1800):
    for n in (1,2,3):
        post=[None]*n; hist=[]; mv=0
        for f,P in S:
            for i in range(n):
                free=[x for x in P if all(j==i or post[j] is None or d(x[1:],post[j])>apart for j in range(n))]
                if not free: continue
                own=min((x for x in free if post[i] and d(x[1:],post[i])<=900),key=lambda x:d(x[1:],post[i]),default=None); b=own or max(free)
                mv+=bool(post[i] and d(b[1:],post[i])>900); post[i]=b[1:]
            hist.append((f,list(post)))
        HF=[h[0] for h in hist]; o=[]
        for R in (900,1800,2700):
            w=0
            for g in g_:
                lost=sum(U[r[2]][0]*min(r[5],100)/100 for r in g); f0=g[0][0]; p=g[0][3:5]; I=[i for i in W if not W[i][0] and (c:=at(i,f0)) and d(c,p)<1000]; k=bisect.bisect_right(HF,f0-900)-1
                if lost<400 or not I or k<0: continue
                w+=lost*any(c and passR(I,f0,c,R) for c in hist[k][1])
            o.append(f'{w/max(tot,1):.0%}')
        print(f'bodies {n}, {apart} apart: moved {mv}, met within 900/1800/2700: '+' / '.join(o))
