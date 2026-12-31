"""Of their plants standing at 8, 12, 16 min: how many had one of our mobile units within its own sight at any time since the plant was built (positions every ~2 s; hills and
our buildings' sight left out), and by what kind first. Beside it, all raid goals sent by kind. args: runs"""
import sys,re,sqlite3,collections
import numpy as np
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
sight={n:s or 0 for n,s in db.execute('select name,sight from unitdefs')}
PL=re.compile(r'(lab|vp|ap|hp|sy|gant)$')
for run in sys.argv[1:]:
    U=watch.track(run)[0]; first={}; f=None; S={}
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)<4: f=int(re.search(r'\d+',l)[0]); S[f]=set()
        elif int(c[0])>3 and PL.search(c[1]) and float(c[6])>=100:
            k=(c[1],int(float(c[3])),int(float(c[4]))); first.setdefault(k,f); S[f].add(k)
    seen={}
    for u in U.values():
        if not u[0]: continue
        r=sight.get(u[2],0)**2
        if not u[3] or not r: continue
        A=np.array([p[:3] for p in u[3]],float)
        for k,f0 in first.items():
            w=np.nonzero((A[:,0]>=f0)&((A[:,1]-k[1])**2+(A[:,2]-k[2])**2<=r))[0]
            if len(w) and (k not in seen or A[w[0],0]<seen[k][0]): seen[k]=(A[w[0],0],u[2])
    for m in(8,12,16,20):
        s=S[max(x for x in S if x<=m*1800)]
        print(run,m,'min: plants',len(s),'seen by then',sum(k in seen and seen[k][0]<=m*1800 for k in s),'| first seen:',[(k[0],round(seen[k][0]/1800,1),seen[k][1]) for k in s if k in seen and seen[k][0]<=m*1800][:5])
    t=open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace').read()
    sys.stdout.flush()
    print('   goals sent to 20:00:',collections.Counter(g for f,g in re.findall(r'\[ANV-RAIDP\] f=(\d+) sent n=\d+ of \d+ to \S+ v=\S+ (\w+)',t) if int(f)<36000).most_common(8))
