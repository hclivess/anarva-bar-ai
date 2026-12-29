# a ground fighter's rounds in contact (a foe in its reach or it in an armed foe's; 10 s out ends one): how many, how long, how each
# ends, the health it goes in with, and what of its own side stands round it: hands_rounds.py <minutes> <run,run>
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, hands_track
D=hands_track.D; T0=float(sys.argv[1])*1800; A={s:collections.defaultdict(float) for s in (0,1)}; K=collections.defaultdict(lambda:np.zeros(5)); WHO={0:collections.Counter(),1:collections.Counter()}
BK=(150,500,1000,2000,4000,1e9)
for g in sys.argv[2].split(','):
    try: u,ds,last,dead=hands_track.track(g)
    except Exception: continue
    T=min(T0,last); foe=collections.defaultdict(list); own=collections.defaultdict(list)
    for i,v in u.items():
        d=D[v[2]]; s=1 if v[0] else 0
        if d.flies: continue
        qs=[(k*60,v[3][0][1],v[3][0][2]) for k in range(int(v[3][0][0])//60,int(min(T,dead.get(i,T)))//60+1)] if d.building else v[3]
        nano='nanotc' in v[2]
        for q in qs:
            if q[0]>T: break
            foe[(1-s,q[0]//60)].append((q[1],q[2],d.reach if d.armed else 0))
            if (d.building and d.armed) or nano: own[(s,q[0]//60)].append((q[1],q[2],d.metal,nano))
            if d.armed and not d.building: own[(s,q[0]//60)].append((q[1],q[2],d.metal,2))
    foe={k:np.array(x,float) for k,x in foe.items()}; own={k:np.array(x,float) for k,x in own.items()}
    kills=collections.defaultdict(list)
    for x in ds:
        if str(x[8]).isdigit() and x[4] in D: kills[int(x[8])].append((x[0],D[x[4]].metal))
    for i,v in u.items():
        d=D[v[2]]
        if d.building or d.flies or not d.armed or d.metal>=2700: continue
        s=1 if v[0] else 0; a=A[s]; m=d.metal; qs=[q for q in v[3] if q[0]<=T and q[3] is not None]
        if not qs or v[3][0][0]>T: continue
        a['fielded']+=m; R=[]; prev=None
        for q in qs:
            E=foe.get((s,q[0]//60)); con=False; fire=False
            if E is not None:
                r=np.hypot(E[:,0]-q[1],E[:,1]-q[2]); fire=bool((r<=E[:,2]).any()); con=fire or bool((r<=d.reach).any())
            if con:
                if not R or q[0]-R[-1][1]>300: R.append([q[0],q[0],q[3],q[3],0.,0,q]); prev=q
                x=R[-1]; x[5]+=1
                if fire: a['fire s']+=2*m
                if prev is not None and prev is not q and q[3]<prev[3]: x[4]+=prev[3]-q[3]
                x[1]=q[0]; x[3]=q[3]; prev=q
        e=dead.get(i,1e9); kk=kills.get(i,[])
        for n,x in enumerate(R):
            die=e<=min(T,x[1]+300); taken=x[4]+(x[3] if die else 0)
            a['rounds']+=m; a['secs']+=2*m*x[5]; a['taken']+=taken/100*m; a['die']+=m*die; a['in hp']+=x[2]*m
            if n: a['again']+=m; a['again hp']+=x[2]*m; a['last out hp']+=R[n-1][3]*m
            if not die: a['out hp']+=x[3]*m; a['outs']+=m
            O=own.get((s,x[0]//60))
            if O is not None:
                r=np.hypot(O[:,0]-x[6][1],O[:,1]-x[6][2]); w=O[:,3]
                a['tower m']+=m*O[(r<=700)&(w==0),2].sum(); a['mates m']+=m*(O[(r<=700)&(w==2),2].sum()-m); mates=O[(r<=700)&(w==2),2].sum()-m; E=foe.get((s,x[0]//60)); b=BK.index(next(z for z in BK if mates<z)); c=K[(s,b)]; c+=(m,m*die,sum(z[1] for z in kk if x[0]<=z[0]<=x[1]+300),taken/100*m,2*m*x[5]); a['nano']+=m*bool(((r<=700)&(w==1)).any())
        if R: a['been']+=m; a['nround']+=m*len(R)
for s in (1,0):
    a=A[s]; r=a['rounds']
    print('OURS  ' if s else 'THEIRS','fielded %d; got into contact %.0f%% of it, %.2f rounds each | a round: %.1f s, health in %.0f%%, taken %.0f%% of a unit (%.2f%% a second), ends dead %.0f%%, else out at %.0f%% health | rounds after the first: in at %.0f%%, the one before left at %.0f%%'%(a['fielded'],100*a['been']/a['fielded'],a['nround']/a['been'],a['secs']/r,a['in hp']/r,100*a['taken']/r,100*a['taken']/a['secs'],100*a['die']/r,a['out hp']/a['outs'],a['again hp']/a['again'],a['last out hp']/a['again']))
    print('       at the start of a round, own within 700: fighters %.0f metal, towers %.0f metal, a Construction Turret %.0f%%'%(a['mates m']/r,a['tower m']/r,100*a['nano']/r))
for b in range(len(BK)):
    for s in (1,0):
        c=K[(s,b)]; t=sum(K[(s,z)][0] for z in range(len(BK))); L=sum(K[(s,z)][1] for z in range(len(BK)))
        print('company under %5g metal %s %3.0f%% of rounds, %3.0f%% of losses | ends dead %3.0f%%, health taken %.2f%% a second, destroyed %.2f a metal lost'%(BK[b],'ours  ' if s else 'theirs',100*c[0]/t,100*c[1]/L,100*c[1]/max(1,c[0]),100*c[3]/max(1,c[4]),c[2]/max(1,c[1])))
