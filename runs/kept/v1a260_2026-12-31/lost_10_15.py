import sys,collections,sqlite3; sys.path.insert(0,'tools'); import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,f,b,a) for n,m,s,f,b,a in c.execute('select name,cost_m,speed,factory,builder,armed from unitdefs')}
X,D,last,H=watch.track('v1a260')
def g(k):
    m,s,f,b,a=U.get(k,(0,0,0,0,0)); return 'plant' if f else 'builder' if b and s else 'fighter' if s else 'tower' if a else 'extractor' if k[3:] in('mex','moho') else 'energy' if k[3:] in('solar','win','advsol','tide') else 'other'
for s,n in((1,'ours'),(0,'theirs')):
    V=collections.Counter(); K=collections.Counter(); T=collections.Counter(); M=collections.Counter()
    for f,i,o,t,k,x,z,b,kid,kk in D:
        if 18000<=f<27000 and bool(o)==bool(s): m=U.get(k,(0,))[0]*b/100; V[g(k)]+=m; K[kk]+=m; T[t]+=m; M[f//1800]+=m
    print(n,'lost 10-15 min',round(sum(V.values())),{k:round(v) for k,v in V.most_common(7)},'| killers',[(k,round(v)) for k,v in K.most_common(8)],'| by player',dict((k,round(v)) for k,v in T.items()),'| by minute',{k:round(M[k]) for k in sorted(M)})
# each fighter of ours lost 10-15 min: what it was doing, metal of fighters in 900 reach both sides, where
import bisect,math
def at(v,f):
    p=v[3]; i=bisect.bisect(p,(f+1,))-1
    return p[i] if i>=0 and f-p[i][0]<150 else None
ar=[v for v in X.values() if v[2] in U and U[v[2]][1] and U[v[2]][4] and not U[v[2]][3]]
B=collections.defaultdict(lambda:[0,0,0]); O=collections.Counter(); P=[]
for f,i,o,t,k,x,z,b,kid,kk in D:
    if not(18000<=f<27000) or not o or g(k)!='fighter': continue
    q=[0,0]
    for v in ar:
        p=at(v,f-60)
        if p and math.hypot(p[1]-x,p[2]-z)<900: q[0 if v[0] else 1]+=U[v[2]][0]*p[3]/100
    m=U[k][0]; r=q[0]/max(q[1],1); kb='towers only' if q[1]<50 else '<0.5' if r<.5 else '0.5-0.8' if r<.8 else '0.8-1.25' if r<1.25 else '1.25-2' if r<2 else '>2'
    B[kb][0]+=m; B[kb][1]+=1; O[X[i][3][-1][4] if i in X and X[i][3] else -1]+=m; P.append((f,round(x/1000),round(z/1000),m))
print('fighters lost by odds of what stood within 900',{k:(round(v[0]),v[1]) for k,v in B.items()},'orders',dict(O))
C=collections.Counter()
for f,x,z,m in P: C[f//1800,x,z]+=m
print('places (min, x, z in 1000s)',C.most_common(9))
# last thing the log said of each fighter of ours lost 9-15 min while weaker than half: the tag naming it before its death
import re
want={i:f for f,i,o,t,k,x,z,b,kid,kk in D if 16200<=f<27000 and o and g(k)=='fighter'}
last={}
for l in open('runs/v1a260/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'\[(ANV-\w+)\] f=(\d+)',l)
    if not m or not 14000<=int(m[2])<27000: continue
    f=int(m[2])
    for n in set(re.findall(r'(?<![\d.@,])\d{3,5}(?![\d.])',l[m.end():])):
        i=int(n)
        if i in want and f<=want[i]: last.setdefault(i,[]).append((f,m[1]))
C=collections.Counter(); metal=collections.Counter()
for i,f in want.items():
    q=[x for x in last.get(i,[]) if x[1] in('ANV-RAID','ANV-RAIDP','ANV-HUNT','ANV-CALL','ANV-FRONT','ANV-ARMY','ANV-MEND','ANV-ESCORT','ANV-LEND','ANV-HOME','ANV-GOAL','ANV-PARTY','ANV-FIGHT','ANV-JOIN','ANV-POST')]
    k=q[-1][1] if q else 'none of the army lines'; C[k]+=1; metal[k]+=U[X[i][2]][0] if i in X else 0
print('last army line naming the unit',C.most_common(9),{k:round(v) for k,v in metal.most_common(6)})
print('any line at all',collections.Counter((last.get(i) or [(0,'never named')])[-1][1] for i in want).most_common(10))
