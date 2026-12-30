"""What became of each extractor job a constructor was given and then left, 3:00-15:00: ours stands there, it ran from a foe, it was sent to
another job on the way (nearer or not), it stood at the site and built nothing, an enemy extractor is there. Real games with the recorder.

python -P -X utf8 tools/mex_jobs.py <run> ..."""
import re,collections,sys
sys.path.insert(0,'tools')
import numpy as np, watch
PICK=re.compile(r'\[ANV-PICK\] f=(\d+) u=(\d+).*?nosite=\S* \| (\w+):(\w*)@(-?\d+),(-?\d+) v=(-?[\d.]+) t=(\d+)')
for run in sys.argv[1:]:
    U=watch.track(run)[0]
    H=[]
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)==1:
            if q[0].isdigit(): H.append((int(q[0]),[]))
        elif H and re.search('mex$|moho$',q[1]): H[-1][1].append((int(q[0])<4,int(float(q[3])),int(float(q[4])),int(q[6])))
    F=[h[0] for h in H]; P=collections.defaultdict(list); safe=collections.defaultdict(list)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-SAFE\] f=(\d+) \w+ #(\d+) leave',l)
        if m: safe[int(m[2])].append(int(m[1])); continue
        m=PICK.search(l)
        if m: P[int(m[2])].append((int(m[1]),m[3],int(m[5]),int(m[6]),float(m[7]),int(m[8])))
    C=collections.Counter(); X=[]
    for u,v in P.items():
        i=0
        while i<len(v):
            j=i
            while j+1<len(v) and v[j+1][1]==v[i][1] and abs(v[j+1][2]-v[i][2])<100 and abs(v[j+1][3]-v[i][3])<100: j+=1
            f,k,x,z,val,t=v[i]; i=j+1
            if k!='mex' or not 5400<=f<27000 or j+1>=len(v): continue
            g=v[j+1][0]
            if any(f<=s<=g for s in safe[u]): C['ran']+=1; continue
            tr=[s for s in U.get(u,(0,0,0,[]))[3]]; at=lambda q:min(tr,key=lambda s:abs(s[0]-q)) if tr else None
            a,b=at(f),at(g)
            if not a: C['no track']+=1; continue
            d0,d1=np.hypot(a[1]-x,a[2]-z),np.hypot(b[1]-x,b[2]-z)
            n=np.searchsorted(F,g); st=lambda i:[(o,p) for o,X_,Z,p in H[min(i,len(H)-1)][1] if abs(X_-x)<100 and abs(Z-z)<100]
            before,then,later=st(max(np.searchsorted(F,f)-1,0)),st(n),st(n+4)
            r='own mex stands' if any(o and p==100 for o,p in then+later) else 'enemy mex there' if any(not o for o,p in then) else 'frame left' if any(o for o,p in then) else 'at the site, nothing' if d1<250 else 'under way (%s)'%('nearer' if d1<d0-100 else 'not nearer')
            if r=='own mex stands' and any(o and p==100 for o,p in before): r='own mex stood already'
            C[r]+=1; X.append((r,(g-f)/30,t,d0,d1,v[j+1][1],val,v[j+1][4]))
    print(run,dict(C.most_common()))
    for r in ('under way (nearer)','under way (not nearer)','at the site, nothing'):
        y=[x for x in X if x[0]==r]
        if y: print('  ',r,'after s %.0f of told %.0f, dist %.0f -> %.0f'%tuple(np.median([x[i] for x in y]) for i in(1,2,3,4)),collections.Counter(x[5] for x in y).most_common(4),'new worth more in %d of %d'%(sum(x[7]>x[6] for x in y),len(y)))
