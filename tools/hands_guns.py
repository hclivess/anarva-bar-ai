# damage each kind really deals a second with a target in its reach, in our hands and in theirs, from every hit the engine told our
# AIs of (tape events 17: ours on theirs, 9: theirs on ours): hands_guns.py <minutes> <run,run>
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, hands_track
D=hands_track.D; T0=float(sys.argv[1])*1800
A=collections.defaultdict(lambda:np.zeros(6)) # (side,kind): secs in reach, damage, secs in reach with no hit within 4 s either way, units, damage while no target near, secs under fire
lost=np.zeros(3)
for g in sys.argv[2].split(','):
    try: u,ds,last,dead=hands_track.track(g)
    except Exception: continue
    T=min(T0,last); hit=collections.defaultdict(list); f=0
    for t in range(4):
        f=0
        try: fh=open(f'runs/{g}/g00/tape_{t}.txt',encoding='utf8',errors='replace')
        except OSError: continue
        for l in fh:
            if l[:2]!='E ': continue
            c=l.split()
            if c[1]=='3':
                f=int(float(c[2]))
                if f>T: break
            elif c[1]=='17': hit[int(c[3])].append((f,float(c[4])))
            elif c[1]=='9':
                lost[0]+=float(c[4])
                if int(c[3])<0: lost[1]+=float(c[4])
                else: hit[int(c[3])].append((f,float(c[4])))
    at=collections.defaultdict(list)
    for i,v in u.items():
        d=D[v[2]]; s=1 if v[0] else 0
        if d.flies: continue
        qs=[(k*60,v[3][0][1],v[3][0][2]) for k in range(int(v[3][0][0])//60,int(min(T,dead.get(i,T)))//60+1)] if d.building else v[3]
        for q in qs:
            if q[0]<=T: at[(s,q[0]//60)].append((q[1],q[2]))
    at={k:np.array(v) for k,v in at.items()}
    for i,v in u.items():
        d=D[v[2]]
        if d.building or d.flies or not d.armed or d.metal>=2700: continue
        s=1 if v[0] else 0; a=A[(s,v[2])]; a[3]+=v[3][0][0]<=T; h=hit.get(i,[]); hf=np.array([x[0] for x in h]) if h else np.zeros(0)
        a[1]+=sum(x[1] for x in h)
        for q in v[3]:
            if q[0]>T: break
            E=at.get((1-s,q[0]//60))
            if E is None: continue
            if (np.hypot(E[:,0]-q[1],E[:,1]-q[2])<=d.reach).any():
                a[0]+=2
                if not len(hf) or np.abs(hf-q[0]).min()>120: a[2]+=2
print('hits on us by an attacker we could not see: %.0f%% of the damage taken (missing from theirs)'%(100*lost[1]/max(1,lost[0])))
com=[k for (s,k) in A if s and (0,k) in A and min(A[(1,k)][0],A[(0,k)][0])>=120]
W=np.zeros(5)
for k in sorted(com,key=lambda k:-A[(1,k)][0]*D[k].metal)[:26]:
    o,t=A[(1,k)],A[(0,k)]
    print('%-9s reach %4d | ours n=%4d %6.0f s in reach, damage a second %5.1f, no hit within 4 s %3.0f%% | theirs n=%4d %6.0f s, %5.1f, %3.0f%% | theirs/ours %.2f'%(k,D[k].reach,o[3],o[0],o[1]/o[0],100*o[2]/o[0],t[3],t[0],t[1]/t[0],100*t[2]/t[0],(t[1]/t[0])/max(.01,o[1]/o[0])))
for k in com:
    o,t=A[(1,k)],A[(0,k)]; W+=(o[1],o[0]*t[1]/t[0],o[2],o[0],o[0]*t[2]/t[0])
print('shared kinds, weighed by our own seconds: ours %.1f a second, theirs %.1f (%.2f x); no hit within 4 s %.0f%% v %.0f%%'%(W[0]/W[3],W[1]/W[3],W[1]/W[0],100*W[2]/W[3],100*W[4]/W[3]))
for s in (1,0):
    M=sum(D[k].metal*a[0] for (x,k),a in A.items() if x==s); Q=sum(a[1] for (x,k),a in A.items() if x==s); F=sum(D[k].metal*a[3] for (x,k),a in A.items() if x==s)
    print('OURS' if s else 'THEIRS','all mobile ground fighters: %.0f damage a 1,000 metal-seconds in reach; %.1f s in reach per unit, by metal'%(1000*Q/M,M/F))
    for k,a in sorted(((k,a) for (x,k),a in A.items() if x==s),key=lambda z:-z[1][0]*D[z[0]].metal)[:14]:
        print('   %-9s %4.0f metal | %4.1f%% of metal built, %4.1f%% of metal in reach | %5.0f damage a 1,000 metal-seconds | %5.1f s in reach a unit'%(k,D[k].metal,100*D[k].metal*a[3]/F,100*D[k].metal*a[0]/M,1000*a[1]/(D[k].metal*max(1,a[0])),a[0]/max(1,a[3])))
