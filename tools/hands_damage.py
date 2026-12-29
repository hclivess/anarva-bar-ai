import sys,collections; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs(); T0=float(sys.argv[1])*1800; G=sys.argv[2].split(',')
A={s:collections.defaultdict(float) for s in (0,1)}
O={10:'move',20:'attack',0:'none',25:'guard',16:'fight',15:'patrol'}
for g in G:
    try: u,ds,last,_=watch.track(g)
    except Exception: continue
    T=min(T0,last); dead={x[1]:x[0] for x in ds}
    ids=[i for i,v in u.items() if v[2] in D and v[3]]; fr=np.arange(1800,T,60)
    P=np.full((len(ids),len(fr),2),np.nan,np.float32); HP=np.full((len(ids),len(fr)),np.nan,np.float32); R=np.zeros((len(ids),len(fr)),np.int16)
    for a,i in enumerate(ids):
        h=u[i][3]; f=np.array([q[0] for q in h]); st=D[u[i][2]][2]
        j=np.searchsorted(f,fr,side='right')-1; ok=(j>=0)&(fr<=dead.get(i,1e9))
        if not st: ok&=(fr-f[np.maximum(j,0)]<=150)
        P[a][ok]=np.array([(q[1],q[2]) for q in h],np.float32)[j[ok]]; HP[a][ok]=np.array([q[3] or 0 for q in h],np.float32)[j[ok]]
        R[a][ok]=np.array([int(q[4] or 0) if str(q[4] or 0).lstrip('-').isdigit() else -1 for q in h])[j[ok]]
    ours=np.array([1 if u[i][0] else 0 for i in ids]); d=[D[u[i][2]] for i in ids]
    cost=np.array([x[0] for x in d],np.float32); reach=np.array([x[1] for x in d],np.float32)
    arm=np.array([bool(x[4]) and not x[3] for x in d]); mob=np.array([bool(x[4]) and not x[2] and not x[3] and x[0]<2700 for x in d]); idx={i:a for a,i in enumerate(ids)}
    go=np.zeros((len(ids),len(fr)),bool); go[:,1:]=np.hypot(*(P[:,1:]-P[:,:-1]).transpose(2,0,1))>30
    for s in (0,1):
        me=np.where((ours==s)&arm)[0]; foe=np.where(ours!=s)[0]
        for t in range(len(fr)):
            m=me[~np.isnan(P[me,t,0])]; fo=foe[~np.isnan(P[foe,t,0])]
            if not len(m) or not len(fo): continue
            df=np.hypot(P[m,t,0][:,None]-P[fo,t,0][None],P[m,t,1][:,None]-P[fo,t,1][None])<=reach[m][:,None]
            inr=df.any(1); A[s]['all reach']+=cost[m][inr].sum()*2
            q=m[inr&mob[m]]; cnt=df[inr&mob[m]].sum(1)
            A[s]['targets']+=(cost[q]*cnt).sum()*2
            for x,w in zip(q,cost[q]):
                A[s]['r '+O.get(int(R[x,t]),'other')]+=w*2; A[s]['r '+('moving' if go[x,t] else 'standing')]+=w*2
            hit=fo[df.any(0)&(HP[fo,t]<99)&~np.isnan(HP[fo,t])]; A[s]['hurt n']+=len(hit); A[s]['hurt hp']+=HP[hit,t].sum()
    for x in ds:
        s=0 if x[2] else 1; kid=str(x[8])
        if x[0]>T or not kid.isdigit() or int(kid) not in idx or x[4] not in D: continue
        a=idx[int(kid)]
        if not mob[a]: continue
        t=min(len(fr)-1,max(0,int((x[0]-1800)//60))); c=D[x[4]][0]
        A[s]['k '+O.get(int(R[a,t]),'other')]+=c; A[s]['k '+('moving' if go[a,t] else 'standing')]+=c
    f=None; last_={}
    for l in open(f'runs/{g}/g00/LuaUI/Config/live_dmg_hist.txt',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)==1 and c[0].isdigit(): f=int(c[0])
        elif len(c)==5 and f and f<=T and c[0].isdigit(): last_[(c[0],c[1],c[2])]=(float(c[3]),float(c[4]))
    for (t,_,_),v in last_.items():
        s=1 if int(t)<4 else 0; A[s]['dmg hp']+=v[0]; A[s]['dmg m']+=v[1]
for s in (1,0):
    a=A[s]; r=a['r moving']+a['r standing']
    print('US' if s else 'THEM','damage per 1000 metal-min in reach (all guns): %d hp, worth %d metal'%(a['dmg hp']/a['all reach']*60000,a['dmg m']/a['all reach']*60000),'| damage metal %d'%a['dmg m'],'| targets in reach a unit %.1f'%(a['targets']/r),'| hurt foes in reach: mean health %.0f%%'%(a['hurt hp']/max(1,a['hurt n'])))
    for n in ('moving','standing','move','attack','none','guard','fight','patrol','other'):
        if a['r '+n]: print('   %-9s reach time %3.0f%%  killed per 1000 metal-min %d'%(n,100*a['r '+n]/r,a['k '+n]/a['r '+n]*60000))
