"""Extractors lost for each 1,000 s they stood, with and without an armed tower of their side in reach (every kind, and light ones alone
under 200 metal), by how far out they stand (0 at their own start, 1 at the other side's), both sides, to a minute given.

python -P -X utf8 tools/ext_hazard.py <minutes> <run,run>"""
import sys,collections,math; sys.path.insert(0,'tools')
import numpy as np, fights
D=fights.defs(); T=int(sys.argv[1])*1800; M=lambda n:n.endswith('mex')
A=collections.defaultdict(lambda:[0.0,0]); BD=((0,.15),(.15,.3),(.3,.45),(.45,1))
for r in sys.argv[2].split(','):
    F=[];f=None
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.split('\t')
        if len(p)==1:
            try:f=int(p[0])
            except: continue
            if f>T: break
            F.append((f,[]))
        elif p[1] in D and D[p[1]][3] and int(p[6])==100: F[-1][1].append((0 if int(p[0])<4 else 1,p[1],float(p[3]),float(p[4])))
    st={}
    for f,U in F:
        for s in (0,1):
            m=[(x,z) for q,n,x,z in U if q==s and M(n)]
            if s not in st and len(m)>=4: st[s]=np.mean(m[:4],0)
    prev={}
    for f,U in F:
        if len(st)<2: continue
        now={}
        tw={s:[(x,z,D[n][1]) for q,n,x,z in U if q==s and D[n][4] and D[n][1]>0] for s in (0,1)}
        for q,n,x,z in U:
            if M(n):
                a=math.dist((x,z),st[q]); b=math.dist((x,z),st[1-q]); o=a/(a+b)
                now[(q,x,z)]=(any(math.hypot(x-c,z-d)<=R for c,d,R in tw[q]),next(k for k,(u,v) in enumerate(BD) if u<=o<=v))
        # one gone while no better one took its place
        big={(q,x,z) for q,n,x,z in U if n.endswith('moho')}
        for k,(g,b) in prev.items():
            c=A[(k[0],g,b)]; c[0]+=5
            if k not in now and k not in big: c[1]+=1
        prev=now
for s,n in ((0,'OURS'),(1,'THEIRS')):
    for b,(u,v) in enumerate(BD):
        o,g=A[(s,False,b)],A[(s,True,b)]
        h=lambda c:'%5.2f a 1,000 s (%3d lost, %6.0f s)'%(1000*c[1]/max(1,c[0]),c[1],c[0])
        print('%-6s out %.2f-%.2f  open %s | tower in reach %s'%(n,u,v,h(o),h(g)))
