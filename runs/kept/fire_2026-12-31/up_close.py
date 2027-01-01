"""Closes `up=` (the chance a building stands through its horizon) of the first line of each [ANV-PICK] against the building's life:
python -P -X utf8 up_close.py <run name under runs/> ... (team 0 only, built 8:00 on)"""
import sys,re,collections; sys.path.insert(0,'tools'); import live
for run in sys.argv[1:]:
    D=live.track_deaths(run); D=D.get('rows',D) if isinstance(D,dict) else D
    dead=collections.defaultdict(list)
    H=live.history(run); K=H['kinds']; end=H['frames'][-1]
    code={i:(k[0],k[1]) for i,k in enumerate(K)}
    first={};last={}
    for f,s in zip(H['frames'],H['snaps']):
        for r in s:
            t,c=code[r[0]]
            if t!=0 or r[4]<100: continue
            k=(c,round(r[1]/16),round(r[2]/16)); first.setdefault(k,f); last[k]=f
    B=collections.defaultdict(list); seen=set()
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if '[ANV-PICK]' not in l or ('@t' in l[-6:] and not l.rstrip().endswith('@t0')): continue
        m=re.search(r'f=(\d+).*?\| ?(\w+):(\w+)@(\d+),(\d+) v=(-?\d+)(.*?)(?: \| |$)',l)
        if not m: continue
        u=re.search(r'\[up_risk=(-?\d+) up=([\d.]+)',m[7]); h=re.search(r'H=(\d+)',l)
        if not u or not h: continue
        k=(m[3],round(int(m[4])/16),round(int(m[5])/16))
        c=[q for q in first if q[0]==k[0] and abs(q[1]-k[1])<=3 and abs(q[2]-k[2])<=3]
        if not c or c[0] in seen: continue
        q=c[0]; seen.add(q); f0=first[q]; lim=min(600*30,int(h[1])*30)
        if f0<14400 or f0+lim>end: continue
        B[m[2]].append((float(u[2]),last[q]>=f0+lim-300))
    print(run)
    for w,v in sorted(B.items(),key=lambda x:-len(x[1]))[:8]:
        print(f'   {w:8} n={len(v):3} told up (over its horizon) {sum(x[0] for x in v)/len(v):.2f} | stood 10 min later {sum(x[1] for x in v)/len(v):.2f}')
    a=[x for v in B.values() for x in v]
    for lo,hi in ((0,.25),(.25,.5),(.5,.75),(.75,1.01)):
        s=[x[1] for x in a if lo<=x[0]<hi]
        if s: print(f'   told {lo:.2f}-{min(hi,1):.2f}: n={len(s)} stood {sum(s)/len(s):.2f}')
