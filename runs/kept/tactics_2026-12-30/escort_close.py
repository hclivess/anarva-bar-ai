"""Escorts closed against the record: trips weighed with an escort sent (`go`) and without (`none`), the danger forecast against the constructors that died within the trip's time (go: `left`, none: the median of those),
and the metal of the escorts that fell. python -P -X utf8 escort_close.py <run> .."""
import sys,re,glob,sqlite3,collections,statistics as st
sys.path.insert(0,'tools'); import watch
C=dict(sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m from unitdefs')); T=collections.Counter()
for run in sys.argv[1:]:
    U,D=watch.track(run)[:2]; dead={int(r[1]):r[0] for r in D}; G=[];N={};E={}
    for p in sorted(glob.glob(f'runs/{run}/g00/infolog*.txt')):
        for l in open(p,encoding='utf8',errors='replace'):
            m=re.search(r'\[ANV-ESCORT\] f=(\d+) (go|none) #(\d+) .*?danger=([\d.]+) stake=(\d+)(?: net=(-?\d+) left=(\d+))?.*?free=(\d+)',l)
            if m:
                f,b,d,s=int(m[1]),int(m[3]),float(m[4]),float(m[5])
                if m[2]=='go': G.append((f,b,d,s,float(m[7]),re.findall(r'\d+',l.split('units=')[-1]) if 'units=' in l else []))
                else: N.setdefault((b,f//900),(f,b,d,s,int(m[8])))
            m=re.search(r'\[ANV-ESCORT\] f=(\d+) sent #(\d+)',l)
            if m: E[int(m[2])]=int(m[1])
    left=st.median(g[4] for g in G)
    for lo,hi in((0,10),(10,20),(20,60)):
        g=[x for x in G if lo<=x[0]/1800<hi]; n=[x for x in N.values() if lo<=x[0]/1800<hi]
        for k,v,q in(('go',g,lambda x:x[4]),('none',n,lambda x:left)):
            if v: print(run,f'{lo}-{hi} min',k,len(v),'trips, danger said',round(sum(x[2] for x in v),1),'died',sum(x[1] in dead and x[0]<=dead[x[1]]<=x[0]+q(x)*30 for x in v),'median left',round(left))
    print(run,'escort fighters sent',len(E),'fell within 60 s of being sent',sum(u in dead and f<=dead[u]<=f+1800 for u,f in E.items()),'metal',round(sum(C.get(U[u][2],0) for u,f in E.items() if u in U and u in dead and f<=dead[u]<=f+1800)))
