"""Halts of a replay ([ANV-HALT]) against the record: how many of the halted fell within 30 s in the game as it was played, and how many of our fighters that fell at under half the odds had been halted in the 30 s
before. python -P -X utf8 halts_right.py <run> <from> <to> <replay log> .."""
import sys,sqlite3,collections,math,bisect,re
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air from unitdefs')}
run=sys.argv[1]; lo,hi=float(sys.argv[2])*1800,float(sys.argv[3])*1800; fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4,5))
U,D=watch.track(run)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}; F=[k for k,u in U.items() if fi(u[2])]; H=[]
for p in sys.argv[4:]:
    for l in open(p,encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-HALT\] f=(\d+) #(\d+) by=(\w+)',l)
        if m and lo<=int(m[1])<hi: H.append((int(m[1]),int(m[2]),m[3]))
def where(k,f):
    a,P=at[k]; i=bisect.bisect_right(a,f)-1
    return P[i] if i>=0 and f-a[i]<=90 else None
dead={int(r[1]):r for r in D}; first={}
for f,u,b in H:
    if f-first.get(u,(-9999,))[-1]>600: first.setdefault((u,'n'),[]).append((f,b))
    first[u]=(f,)
E=[(u[0],f,b) for u,v in first.items() if isinstance(u,tuple) for f,b in v]; c=collections.Counter(); d=collections.Counter()
for u,f,b in E: c[b]+=1; d[b]+=u in dead and f<=dead[u][0]<=f+900
print('halted walks',len(E),'fell within 30 s',sum(d.values()),{b:f'{d[b]}/{c[b]}' for b in c})
n=k=n2=k2=0
for r in D:
    if not r[2] or not lo<=r[0]<hi or not fi(r[4]) or r[7]<100: continue
    g=[0,0]
    for q in F:
        p=where(q,r[0]-15)
        if p and math.hypot(p[1]-r[5],p[2]-r[6])<=900: g[0 if U[q][0] else 1]+=I[U[q][2]][0]
    hit=any(u==int(r[1]) and r[0]-900<=f<=r[0] for f,u,_ in H); n2+=1; k2+=hit
    if g[0]<.5*g[1]: n+=1; k+=hit
print('fell at under half',n,'halted before',k,'| all fallen fighters',n2,'halted before',k2)
