"""What each side's ground fighters do while they are clearly the stronger there, 2:00-14:00: every 2 s, each fighter with an enemy fighter
or tower within 700 of it and 1.5 to 6 times its side's metal within 700: the share with a foe in its own reach, and of the rest how many
closed in or backed off by the next look; and the metal each side lost to it. Both sides alike.

python -P -X utf8 tools/when_strong.py <run> ..."""
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs()
for run in sys.argv[1:]:
    U,deaths=watch.track(run)[:2]; DE={}
    for d in deaths: DE.setdefault(d[1],d[0])
    fr=collections.defaultdict(list)
    for uid,u in U.items():
        d=D.get(u[2])
        if not d or not d[4] or d[2] or d[5]: continue
        for s in u[3]:
            if 3600<=s[0]<=25200: fr[s[0]//60].append((bool(u[0]),uid,s[1],s[2],d[0],d[1],s[4]))
    R={s:collections.Counter() for s in(True,False)}; O={s:collections.Counter() for s in(True,False)}
    for b in sorted(fr):
        A=fr[b]; nx={x[1]:x for x in fr.get(b+1,[])}
        P={s:[x for x in A if x[0]==s] for s in(True,False)}
        if not P[True] or not P[False]: continue
        X={s:np.array([(x[2],x[3],x[4]) for x in P[s]]) for s in P}
        for s in(True,False):
            e=X[not s]; o=X[s]
            for x in P[s]:
                de=np.hypot(e[:,0]-x[2],e[:,1]-x[3]); E=e[de<700,2].sum()
                if not E: continue
                M=o[np.hypot(o[:,0]-x[2],o[:,1]-x[3])<700,2].sum(); q=M/E
                k='weaker' if q<1/1.5 else 'even' if q<1.5 else 'strong' if q<=6 else 'far stronger'
                r=R[s]; m=x[4]; r[k,'n']+=1; n=de.min()
                if DE.get(x[1],1e9)//60 in(b,b+1): r[k,'lost']+=m
                if n<=x[5]: r[k,'reach']+=1; continue
                y=nx.get(x[1])
                if y:
                    j=int(de.argmin()); f=nx.get(P[not s][j][1]); fx,fz=(f[2],f[3]) if f else (e[j,0],e[j,1])
                    n2=np.hypot(e[j,0]-y[2],e[j,1]-y[3]); r[k,'closed' if n2<n-15 else 'backed' if n2>n+15 else 'stood']+=1
                    if n2>n+15: O[s][k,x[6]]+=1
    print('==',run)
    for s,w in((True,'OURS  '),(False,'THEIRS')):
        r=R[s]
        print(w,' | '.join('%s: looks %d, foe in reach %.0f%%, else closing %.0f%% standing %.0f%% backing off %.0f%%, lost %d'%(k,r[k,'n'],100*r[k,'reach']/max(r[k,'n'],1),*[100*r[k,c]/max(r[k,'closed']+r[k,'stood']+r[k,'backed'],1) for c in('closed','stood','backed')],r[k,'lost']) for k in('weaker','even','strong')))
    print('   ours backing off while strong, by order:',[(k[1],v) for k,v in O[True].most_common() if k[0]=='strong'][:5],' theirs:',[(k[1],v) for k,v in O[False].most_common() if k[0]=='strong'][:5])
