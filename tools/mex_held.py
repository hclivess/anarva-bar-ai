"""The extractor jobs our builders took: how long the job said the extractor would be held against how long it stood.
`held` and `kept` are the job's own (`kept=a/b`: worth kept of the worth it would have, never lost). Real games, up to a minute given.

python -P -X utf8 tools/mex_held.py <minutes> <run,run>"""
import re,sys,collections; sys.path.insert(0,'tools')
import numpy as np, watch
T=int(sys.argv[1])*1800; R=[]
for r in sys.argv[2].split(','):
    J={}
    for l in open(f'runs/{r}/g00/infolog.txt',errors='replace'):
        m=re.search(r'\[ANV-PICK\] f=(\d+) .*?\| mex:(\w+)@(-?\d+),(-?\d+) v=(-?[\d.]+) t=(\d+)\[(.*?)\]',l)
        if m and int(m[1])<=T and m.start()>=0:
            k=dict(re.findall(r'(\w+)=([^ ]+)',m[7])); a,b=(float(x) for x in k['kept'].split('/')) if '/' in k.get('kept','') else (0,0)
            if b>0 and k.get('up')=='0': J.setdefault((int(m[3]),int(m[4])),[]).append((int(m[1]),float(k.get('held',-1)),a/b))
    u,ds,last,dead=watch.track(r)[:4]; died={}
    for d in ds:
        if d[2] and (d[4].endswith('mex')): died.setdefault((round(d[5]/32),round(d[6]/32)),[]).append(d[0])
    S={}; f=None
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.split('\t')
        if len(p)==1:
            try:f=int(p[0])
            except: pass
        elif int(p[0])<4 and p[1].endswith('mex') and int(p[6])==100: S.setdefault((float(p[3]),float(p[4])),[]).append(f)
    for (x,z),fs in S.items():
        # each stand: from its first sight done to a gap of over 10 s
        runs=[[fs[0],fs[0]]]
        for f in fs[1:]:
            if f-runs[-1][1]>300: runs.append([f,f])
            else: runs[-1][1]=f
        for a,b in runs:
            if a>T: continue
            j=[q for k,v in J.items() if abs(k[0]-x)<=48 and abs(k[1]-z)<=48 for q in v if a-5400<=q[0]<=a]
            if j: q=max(j); R.append((q[1],q[2],(b-a)/1800,b<last-600))
A=np.array(R,float); print('extractors with their job',len(A))
for lo,hi in ((0,.5),(.5,.8),(.8,.95),(.95,1.01)):
    s=A[(A[:,0]>=lo)&(A[:,0]<hi)]
    if len(s): print('held told %.2f-%.2f: %3d | kept told %.2f of its worth | gone within 3 min %3.0f%%, 5 min %3.0f%%, 10 min %3.0f%% | median stand %.1f min'%(lo,min(hi,1),len(s),s[:,1].mean(),*[100*np.mean((s[:,3]==1)&(s[:,2]<=m)) for m in(3,5,10)],np.median(s[:,2])))
