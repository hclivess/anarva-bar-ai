# The same kind in our hands and in BARb's: fighters' metal killed (by and of ground fighters only) for each metal lost, real 4v4s and 1v1s, from runs/academy_duels.json. Kinds with 30 lost on both sides
import json,sqlite3,sys,math
sys.path.insert(0,'tools'); import live
C={n:(m,s,a,f,r,v) for n,m,s,a,f,r,v in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,air,range,speed from unitdefs')}
fit=lambda x:x in C and C[x][1] and C[x][2] and not C[x][3] and 'com' not in x
T={}
for g in json.load(open('runs/academy_duels.json')).values():
    for i,(w,o) in enumerate((('ours','theirs'),('theirs','ours'))):
        for k,v in g[w].items():
            t=T.setdefault(k,[0,0,0,0]); t[2*i]+=sum(C[x][0]*n for x,n in v.items() if fit(x))
        for k,v in g[o].items():
            if fit(k): 
              for x,n in v.items(): T.setdefault(x,[0,0,0,0])[2*i+1]+=n
R=[]
for k,(a,la,b,lb) in T.items():
    if k in C and C[k][1] and C[k][2] and not C[k][3] and la>=30 and lb>=30 and 'com' not in k: R.append((b/lb/max(a/la,1e-9),k,a/la/C[k][0],b/lb/C[k][0],la,lb))
R.sort()
med=lambda x:sorted(x)[len(x)//2]
print(len(R),'kinds; BARb better with',sum(r[0]>1 for r in R),'| median times better',round(med([r[0] for r in R]),2))
for lo,hi in ((0,350),(350,500),(500,5000)):
    q=[r for r in R if lo<=C[r[1]][4]<hi]
    if q: print(f'reach {lo}-{hi}: {len(q)} kinds, median times better {med([r[0] for r in q]):.2f}')
for r in R[:6]+R[-14:]: print(f'{live.hum(r[1]):14} reach {C[r[1]][4]:.0f} ours {r[2]:.2f} ({r[4]} lost) BARb {r[3]:.2f} ({r[5]} lost)  x{r[0]:.1f}')
G=[0,0]
for g in json.load(open('runs/academy_duels.json')).values():
    for i,w in enumerate(('ours','theirs')): G[i]+=sum(C[x][0]*n for k,v in g[w].items() if fit(k) for x,n in v.items() if fit(x))
print(f'all ground fighters v ground fighters: we killed {G[0]:,.0f}, they killed {G[1]:,.0f}, they trade x{G[1]/G[0]:.2f}; the same unit on each side is then worth x{(G[1]/G[0])**2:.2f} apart by itself (ours meets their better side, theirs our worse)')
