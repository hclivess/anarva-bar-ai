import sys,collections; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs(); T0=float(sys.argv[1])*1800; G=sys.argv[2].split(',')
kinds={}
A={s:collections.defaultdict(float) for s in (0,1)}
def cls(k):
    d=D.get(k)
    if d is None: return 'other'
    if d[2]: return 'tower' if d[4] else ('extractor' if 'mex' in k or 'moho' in k else 'building')
    if 'com' in k and d[0]>2000: return 'commander'
    return 'fighter' if d[4] else 'constructor'
sets=[]
for g in G:
    try: u,ds,last,_=watch.track(g)
    except Exception as e: continue
    T=min(T0,last); dead={x[1]:x[0] for x in ds}
    ids=[i for i,v in u.items() if v[2] in D and v[3]]
    step=60; fr=np.arange(1800,T,step)
    P=np.full((len(ids),len(fr),2),np.nan,np.float32)
    for a,i in enumerate(ids):
        h=u[i][3]; f=np.array([q[0] for q in h]); e=dead.get(i,1e9 if not D[u[i][2]][2] else 1e9)
        j=np.searchsorted(f,fr,side='right')-1
        ok=(j>=0)&(fr<=e)
        if not D[u[i][2]][2]: ok&=(fr-f[np.maximum(j,0)]<=150)
        xy=np.array([(q[1],q[2]) for q in h],np.float32); P[a][ok]=xy[j[ok]]
    ours=np.array([1 if u[i][0] else 0 for i in ids]); d=[D[u[i][2]] for i in ids]
    cost=np.array([x[0] for x in d],np.float32); reach=np.array([x[1] for x in d],np.float32)
    arm=np.array([bool(x[4]) and not x[3] for x in d]); mob=np.array([bool(x[4]) and not x[2] and not x[3] and x[0]<2700 for x in d])
    idx={i:a for a,i in enumerate(ids)}
    st={}
    for s in (0,1):
        me=np.where((ours==s)&mob)[0]; fr_m=np.where((ours==s)&arm)[0]; foe=np.where((ours!=s))[0]; foea=np.where((ours!=s)&arm)[0]
        for t in range(len(fr)):
            m=me[~np.isnan(P[me,t,0])]; 
            if not len(m): continue
            A[s]['msec']+=cost[m].sum()*2
            fo=foe[~np.isnan(P[foe,t,0])]
            if not len(fo): continue
            dist=lambda a,b: np.hypot(P[a,t,0][:,None]-P[b,t,0][None],P[a,t,1][:,None]-P[b,t,1][None])
            df=dist(m,fo); inr=(df<=reach[m][:,None]).any(1); shot=((df<=reach[fo][None])&arm[fo][None]).any(1)
            fa=foea[~np.isnan(P[foea,t,0])]; fm=fr_m[~np.isnan(P[fr_m,t,0])]
            ow=(dist(m,fm)<=700)@cost[fm]; th=(dist(m,fa)<=900)@cost[fa] if len(fa) else np.zeros(len(m))
            A[s]['in_reach']+=cost[m][inr].sum()*2; A[s]['under_fire']+=cost[m][shot].sum()*2; A[s]['fire_only']+=cost[m][shot&~inr].sum()*2; A[s]['hit_only']+=cost[m][inr&~shot].sum()*2
            c=inr|shot; r=ow/np.maximum(th,1)
            for n,lo,hi in (('odds<0.5',0,.5),('0.5-0.8',.5,.8),('0.8-1.25',.8,1.25),('1.25-2',1.25,2),('>2',2,1e9)):
                A[s]['t '+n]+=cost[m][c&(r>=lo)&(r<hi)].sum()*2
        # kills by this side's mobile ground fighters: the odds round the victim
    for x in ds:
        f,uid,vo,kind,kid=x[0],x[1],1 if x[2] else 0,x[4],str(x[8])
        if f>T: continue
        s=1-vo
        if not kid.isdigit() or int(kid) not in idx: continue
        a=idx[int(kid)]
        if not mob[a] or kind not in D: continue
        A[s]['killed']+=D[kind][0]; A[s]['k '+cls(kind)]+=D[kind][0]
        t=min(len(fr)-1,max(0,int((f-1800)//step)))
        q=P[a,t]
        if np.isnan(q[0]): continue
        w=lambda sel,rad: cost[sel][np.hypot(P[sel,t,0]-q[0],P[sel,t,1]-q[1])<=rad].sum()
        r=w(np.where((ours==s)&arm)[0],700)/max(1,w(np.where((ours!=s)&arm)[0],900))
        A[s]['kill at '+('odds<0.5' if r<.5 else '0.5-0.8' if r<.8 else '0.8-1.25' if r<1.25 else '1.25-2' if r<2 else '>2')]+=D[kind][0]
for s in (1,0):
    a=A[s]; M=a['msec']; K=a['killed']; print('US' if s else 'THEM','killed %d'%K,'| kills per 1000 metal-min alive %.1f'%(K/M*60000),'| share of life: in own reach %.1f%% under fire %.1f%% shot at with nothing in reach %.1f%% hitting unanswered %.1f%%'%tuple(100*a[k]/M for k in ('in_reach','under_fire','fire_only','hit_only')),'| killed per 1000 metal-min in reach %.0f'%(K/a['in_reach']*60000))
    c=sum(a['t '+n] for n in ('odds<0.5','0.5-0.8','0.8-1.25','1.25-2','>2'))
    for n in ('odds<0.5','0.5-0.8','0.8-1.25','1.25-2','>2'): print('   ',n,'contact time %.0f%%'%(100*a['t '+n]/c),'kills %.0f%%'%(100*a['kill at '+n]/max(1,K)),'killed per 1000 metal-min %.0f'%(a['kill at '+n]/max(1,a['t '+n])*60000))
    print('    victims',{k[2:]:'%.0f%%'%(100*v/K) for k,v in sorted(a.items(),key=lambda x:-x[1]) if k.startswith('k ')})
