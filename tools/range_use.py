"""Whether each side uses its longer guns, 2:00-14:00, every 2 s: a mobile ground fighter whose nearest enemy fighter (mobile, ground) has a
reach at least 40 shorter than its own: it shoots from outside that reach, stands inside it, or is still out of its own; and for the one
with the shorter gun, whether it closes in. Both sides alike.

python -P -X utf8 tools/range_use.py <run> ..."""
import sys,collections; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs()
for run in sys.argv[1:]:
    U=watch.track(run)[0]; fr=collections.defaultdict(list)
    for uid,u in U.items():
        d=D.get(u[2])
        if d and d[4] and not d[2] and not d[3] and not d[5] and d[1]>0:
            for s in u[3]:
                if 3600<=s[0]<=25200: fr[s[0]//60].append((bool(u[0]),uid,s[1],s[2],d[1],u[2]))
    R={s:collections.Counter() for s in(True,False)}; K={s:collections.defaultdict(lambda:[0,0]) for s in(True,False)}
    for b,A in fr.items():
        nx={x[1]:x for x in fr.get(b+1,[])}
        for s in(True,False):
            e=[x for x in A if x[0]!=s]
            if not e: continue
            E=np.array([x[2:5] for x in e])
            for x in A:
                if x[0]!=s: continue
                de=np.hypot(E[:,0]-x[2],E[:,1]-x[3]); j=int(de.argmin()); n=de[j]; r=E[j,2]
                if n>max(x[4],r)+100: continue
                if x[4]>=r+40:
                    k='inside its reach' if n<=r else 'shooting from outside it' if n<=x[4] else 'not yet in range'
                    R[s]['long',k]+=1; c=K[s][x[5]]; c[0]+=1; c[1]+=n<=r
                elif r>=x[4]+40:
                    y=nx.get(x[1]); z=nx.get(e[j][1])
                    if n<=x[4]: R[s]['short','has it in reach']+=1
                    elif y and z: R[s]['short','closing' if np.hypot(y[2]-z[2],y[3]-z[3])<n-15 else 'not closing']+=1
    print('==',run)
    for s,w in((True,'OURS  '),(False,'THEIRS')):
        p=lambda g:', '.join('%s %.0f%%'%(k[1],100*v/max(sum(q for i,q in R[s].items() if i[0]==g),1)) for k,v in R[s].most_common() if k[0]==g)
        n=lambda g:sum(q for i,q in R[s].items() if i[0]==g)
        print(w,'longer gun (%d looks): %s | shorter gun (%d looks): %s'%(n('long'),p('long'),n('short'),p('short')))
        print('       inside their reach by kind:',', '.join('%s %.0f%% of %d'%(k,100*v[1]/v[0],v[0]) for k,v in sorted(K[s].items(),key=lambda q:-q[1][0])[:5]))
