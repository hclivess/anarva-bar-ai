"""What each side's lost metal was, 2:00-14:00: by kind of unit, and for the fighters by whose ground they fell on (nearer the own or the
enemy's buildings) and the odds around them (armed metal, towers too, within 700, 5 s before): alone, outnumbered, even, stronger.

python -P -X utf8 tools/lost_where.py <run> ..."""
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs()
for run in sys.argv[1:]:
    U,deaths=watch.track(run)[:2]
    H=[]
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)==1:
            if q[0].isdigit(): H.append((int(q[0]),[]))
        elif H and q[1] in D and int(q[6])==100: H[-1][1].append((int(q[0])<4,q[1],float(q[3]),float(q[4])))
    F=[h[0] for h in H]
    arr=[]
    for f,u in H:
        a={}
        for s in(True,False):
            a[s,'arm']=np.array([(x,z,D[n][0]) for o,n,x,z in u if o==s and D[n][4] and not D[n][2]] or [(-1e9,-1e9,0)])
            a[s,'bld']=np.array([(x,z) for o,n,x,z in u if o==s and D[n][3]] or [(-1e9,-1e9)])
        arr.append(a)
    K={True:collections.Counter(),False:collections.Counter()}; W={True:collections.Counter(),False:collections.Counter()}; seen=set()
    for d in deaths:
        t,uid=d[0],d[1]
        if uid in seen or not 3600<=t<=25200 or uid not in U: continue
        seen.add(uid); u=U[uid]; n=u[2]
        if n not in D or not u[3]: continue
        us=bool(u[0]); m,rng,flies,stands,armed,bld,_=D[n]
        k='extractor' if n.endswith(('mex','moho')) else 'aircraft' if flies else 'builder' if bld and not stands else 'tower' if stands and armed else 'building' if stands else 'fighter' if armed else 'other'
        K[us][k]+=m
        if k!='fighter': continue
        s=min(u[3],key=lambda s:abs(s[0]-(t-150))); i=max(np.searchsorted(F,t-150)-1,0); a=arr[i]
        near=lambda A:np.hypot(A[:,0]-s[1],A[:,1]-s[2])
        o=a[us,'arm']; e=a[not us,'arm']; O=max(o[near(o)<700,2].sum(),m); E=e[near(e)<700,2].sum()
        g='own ground' if near(a[us,'bld']).min()<near(a[not us,'bld']).min() else 'enemy ground'
        W[us][g,'alone' if O<=m*1.01 and E>m else 'outnumbered' if O<E/1.5 else 'even' if O<=E*1.5 else 'stronger']+=m
    print('==',run)
    for s,w in((True,'OURS  '),(False,'THEIRS')):
        T=sum(K[s].values()); print(w,int(T),' '.join('%s %.0f'%x for x in K[s].most_common()),'| fighters:',', '.join('%s %s %.0f%%'%(k[0],k[1],100*v/max(sum(W[s].values()),1)) for k,v in W[s].most_common()))
