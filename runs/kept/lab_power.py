# Build power round each side's advanced labs (the lab and the Construction Turrets that reach it) in real 4v4s, and how long a heavy takes with it
import sys,sqlite3,statistics as st
sys.path.insert(0,'tools'); import live
C={n:(m,e,t,bp) for n,m,e,t,bp in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,cost_e,buildtime,buildpower from unitdefs')}
for k in ('cormort','corpyro','corsumo','corgol','corhal','armfboy','armsptk')+tuple(n for n in C if live.hum(n) in('Mammoth','Tzar','Razorback') and n not in('corgol',)):
    if k in C: m,e,t,_=C[k]; print(f'{live.hum(k):12} {k:10} {m:5.0f} metal, build time {t:7.0f} = {t/m:5.1f} a metal; with 600 build power {t/600:5.0f} s, {m*600/t:5.1f} metal/s')
ADV={p+k for p in('arm','cor') for k in('alab','avp')}|{'legalab','legavp'}; N={'armnanotc','cornanotc','legnanotc'}
for a in (15,20,25,30,35):
    R=[[],[]]; A=[[],[]]
    for run in sys.argv[1:]:
        h=live.history(run); ks=h['kinds']; i=next((i for i,f in enumerate(h['frames']) if f>=a*1800),None)
        if i is None: continue
        L=[[],[]]; T=[[],[]]
        for k,x,z,hp,bt,*_ in h['snaps'][i]:
            u,s=ks[k][1],int(ks[k][0]>=4)
            if bt>=100 and u in ADV: L[s].append((x,z,u))
            if bt>=100 and u in N: T[s].append((x,z))
        for s in(0,1):
            A[s].append(len(T[s]))
            for x,z,u in L[s]: R[s].append((C[u][3] or 300)+200*sum((x-p)**2+(z-q)**2<=450**2 for p,q in T[s]))
    print(f'{a}:00',' | '.join(f"{('ours','BARb')[s]} {len(R[s])} adv labs, build power at one: median {st.median(R[s]) if R[s] else 0:.0f}, mean {st.mean(R[s]) if R[s] else 0:.0f}; turrets a side {st.mean(A[s]) if A[s] else 0:.1f}" for s in(0,1)))
