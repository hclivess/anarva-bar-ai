"""What a base's call for fighters told against what came: theirs and ours counted, who of the called was there when the first met them, in memory games
(it reads each player's own infolog and `orders_tN.txt`).

python -P -X utf8 tools/calls_close.py sim/a,sim/b <minutes>"""
import sys,re,bisect; sys.path.insert(0,'tools')
import numpy as np, fights, watch
D=fights.defs(); W=lambda n:n in D and D[n][4] and not D[n][3] and not D[n][5] and not D[n][2]
C=[];X=[]
for run in sys.argv[1].split(','):
    maxf=int(sys.argv[2])*1800
    u,ds,last,_=watch.track(run); dead={d[1]:d for d in ds}
    T={i:[x[0] for x in v[3]] for i,v in u.items()}
    def P(i,f):
        if i in dead and dead[i][0]<f: return None
        k=bisect.bisect_right(T[i],f)-1
        return u[i][3][k] if k>=0 else None
    foe=[i for i in u if not u[i][0] and W(u[i][2])]; own=[i for i in u if u[i][0] and W(u[i][2])]
    def at(S,f,x,z,r): 
        s=0
        for i in S:
            p=P(i,f)
            if p and (p[1]-x)**2+(p[2]-z)**2<=r*r: s+=D[u[i][2]][0]
        return s
    def grp(f,x,z):
        L=[(P(i,f),D[u[i][2]][1]) for i in foe]; L=[(p[1],p[2],r) for p,r in L if p]
        reach=sum(1 for a in L if (a[0]-x)**2+(a[1]-z)**2<=a[2]**2)
        # the group: whoever's guns cover one already in it
        g=[a for a in L if (a[0]-x)**2+(a[1]-z)**2<=a[2]**2]; rest=[a for a in L if a not in g]
        while True:
            n=[a for a in rest if any((a[0]-b[0])**2+(a[1]-b[1])**2<=a[2]**2 for b in g)]
            if not n: break
            g+=n; rest=[a for a in rest if a not in n]
        return reach,len(g)
    for t in range(4):
        fn='infolog.txt' if t==0 else f'infolog_t{t}.txt'
        said={}
        for l in open(f'runs/{run}/g00/{fn}',errors='replace'):
            m=re.search(r'\[ANV-RAIDP\] f=(\d+) home n=(\d+) at=\((-?\d+),(-?\d+)\) foes=(\d+) near=(\d+) of \d+ now=(\d+)s .*?kills=(-?\d+) cost=(-?\d+)',l)
            if m: said[(int(m[1]),m[3],m[4])]=[int(m[k]) for k in (5,6,7,8,9)]
            m=re.search(r'\[ANV-HOME\] f=(\d+) (\d+) ordered to \((-?\d+),(-?\d+)\) units=\[([\d, ]+)\]',l)
            if not m or int(m[1])>maxf: continue
            f,x,z=int(m[1]),int(m[3]),int(m[4]); us=[int(q) for q in m[5].split(',')]
            us=[i for i in us if i in u and W(u[i][2])]
            if not us: continue
            M=sum(D[u[i][2]][0] for i in us)
            fc=None; arr=[]
            for g in range(f,min(f+3600,last),60):
                n=[i for i in us if (lambda p:p and (p[1]-x)**2+(p[2]-z)**2<=700**2)(P(i,g))]
                if n and fc is None and at(foe,g,x,z,900)>0: fc=(g,sum(D[u[i][2]][0] for i in n),at(foe,g,x,z,900),at(own,g,x,z,900))
            lost=sum(D[u[i][2]][0] for i in us if i in dead and dead[i][0]<=f+1800)
            fell=sum(D[d[4]][0] for d in ds if not d[2] and W(d[4]) and f<=d[0]<=f+1800 and (d[5]-x)**2+(d[6]-z)**2<=1000**2)
            n0=lambda S,g,r:sum(1 for i in S if (lambda p:p and (p[1]-x)**2+(p[2]-z)**2<=r*r)(P(i,g)))
            sd=said.get((f,m[3],m[4]))
            X.append((sd,n0(foe,f,900),n0(foe,f,1800),n0(foe,fc[0],900) if fc else 0,n0(own,f,900),n0([i for i in own if i not in us],fc[0],900) if fc else 0,len(us),n0(us,fc[0],900) if fc else 0,(fc[0]-f)/30 if fc else 0,bool(fc) and fc[3]<fc[2],grp(f,x,z)))
            C.append((M,at(foe,f,x,z,900),at(foe,f,x,z,1800),fc,lost,fell,at(own,f,x,z,900)))

Y=[x for x in X if x[0] and x[8]>=0 and x[3]]
print('calls with their line',len(Y),'of',len(X))
for n,k in (('weaker at contact',[x for x in Y if x[9]]),('stronger',[x for x in Y if not x[9]])):
    a=lambda f:'%6.1f'%np.mean([f(x) for x in k])
    print(f'{n:18} {len(k):3} calls | theirs told {a(lambda x:x[0][0])} true in 900 {a(lambda x:x[1])} in 1800 {a(lambda x:x[2])} at contact {a(lambda x:x[3])} | ours at hand told {a(lambda x:x[0][1])} true there now {a(lambda x:x[4])} at contact {a(lambda x:x[5])} | called {a(lambda x:x[6])} of them there at contact {a(lambda x:x[7])} | time told {a(lambda x:x[0][2])} s, contact after {a(lambda x:x[8])} s')
    print('      truth: guns that cover the spot',a(lambda x:x[10][0]),' the whole group, each covering another',a(lambda x:x[10][1]))
    print('      told within half to twice of who came: as now %.0f%%, by the group %.0f%%'%tuple(100*np.mean([0.5<=max(v(x),.5)/max(x[3],1)<=2 for x in k]) for v in (lambda x:x[0][0],lambda x:x[10][1])))
