"""Fighters and towers between two minutes, by kind: made, lost, and what each kind killed, plain metal; then each side's fighters' share with an enemy fighter or tower inside their own reach, at each look where any fight is on, and how many of the side's fighters stand within 900 of the fight. args: <from> <to> run"""
import sys,collections,math,sqlite3; sys.path.insert(0,'tools'); import watch,live,indicators as I
F=live.deffacts(); a,b=float(sys.argv[1])*1800,float(sys.argv[2])*1800; run=sys.argv[3]
U,D,last,h=watch.track(run); dead={r[1]:r[0] for r in D}
war=lambda k:k in F and F[k]['armed'] and (I.cls(k,F[k]) in('fighters','towers') or k[3:]=='com')
made=collections.Counter();lost=collections.Counter();kill=collections.Counter()
for u,v in U.items():
    if war(v[2]) and not F[v[2]]['static'] and v[3] and v[3][0][0]<=b and dead.get(u,1e9)>a and v[2][3:]!='com': made[bool(v[0]),v[2]]+=1
for r in live.track_deaths(run):
    f,t,d,x,z,bt,kt,kd=r
    if a<=f<=b and bt>=100 and d in F:
        o=t<4; lost[o,d]+=1; kill[not o,kd.lstrip('~')]+=F[d]['cost']
for o in(True,False):
    print('ours' if o else 'BARb',' | '.join(f"{live.hum(k)} {n}, lost {lost[o,k]} ({lost[o,k]*F[k]['cost']:.0f}), killed {kill[o,k]:.0f}" for (s,k),n in sorted(made.items(),key=lambda e:-e[1]*F[e[0][1]]['cost']) if s==o and n*F[k]['cost']>300))
def at(v,f):
    p=None
    for q in v[3]:
        if q[0]>f: break
        p=q
    return p
tot=collections.defaultdict(float)
for f in range(int(a),int(b),300):
    S=[]
    for u,v in U.items():
        if war(v[2]) and not F[v[2]]['static'] and not F[v[2]]['air'] and v[3] and v[3][0][0]<=f and dead.get(u,1e9)>f:
            p=at(v,f); S.append((bool(v[0]),p[1],p[2],F[v[2]]['cost'] if v[2][3:]!='com' else 0,F[v[2]]['range'],u,p[4]))
    O=[s for s in S if s[0]];T=[s for s in S if not s[0]]
    for X,Y,n in((O,T,'ours'),(T,O,'BARb')):
        for s in X:
            m=min((math.hypot(s[1]-y[1],s[2]-y[2]) for y in Y),default=1e9)
            tot[n,'all']+=s[3]; 
            if m<=s[4]: tot[n,'firing']+=s[3]
            elif m<900: tot[n,'near, out of reach']+=s[3]
            if m<900:
                w=sum(x[3] for x in X if math.hypot(s[1]-x[1],s[2]-x[2])<600); e=sum(y[3] for y in Y if math.hypot(s[1]-y[1],s[2]-y[2])<900)
                tot[n,'in contact']+=s[3]; tot[n,'outnumbered' if e>w else 'stronger']+=s[3]
k=(b-a)/300
for n in('ours','BARb'): print(n,'fighter metal a look:',{c:round(v/k) for (m,c),v in tot.items() if m==n})
