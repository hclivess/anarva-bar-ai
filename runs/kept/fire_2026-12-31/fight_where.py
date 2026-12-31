"""Fights (mobile deaths joined within 900 and 15 s, no Commanders) by what stands within 1,200 of the middle: towers and other buildings of either side (live_units_hist, the snapshot before). args: from_minute to_minute runs.."""
import sys,sqlite3,collections,bisect
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
lo,to=[float(x)*1800 for x in sys.argv[1:3]]; B=collections.defaultdict(lambda:[0,0,0,0,0,0]); Tm=collections.defaultdict(lambda:[0,0])
for run in sys.argv[3:]:
    U,D,last,H=watch.track(run); snaps=[]
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6:
            n=[x for x in q[0].replace('=',' ').split() if x.isdigit()]
            if n: snaps.append((int(n[0]),[]))
        elif snaps:
            k=q[1] if q[1] in ud else q[2]
            if k in ud and not ud[k][3]:
                try: snaps[-1][1].append((int(q[0])<4,float(q[3]),float(q[4]),bool(ud[k][1]),ud[k][0]))
                except ValueError: pass
    F=[s[0] for s in snaps]
    L=sorted((d[0],d[5],d[6],bool(d[2]),ud[d[4]][0]) for d in D if d[4] in ud and ud[d[4]][3] and not d[4].endswith('com') and d[7]>=100 and lo<=d[0]<to)
    Z=[(d[0],d[5],d[6],bool(d[2]),ud[d[4]][0]*d[7]/100) for d in D if d[4] in ud and not ud[d[4]][3] and str(d[8]) not in('','-1','None') and lo<=d[0]<to]
    p=list(range(len(L)))
    def f(a):
        while p[a]!=a: p[a]=p[p[a]]; a=p[a]
        return a
    for a in range(len(L)):
        for b in range(a+1,len(L)):
            if L[b][0]-L[a][0]>450: break
            if (L[a][1]-L[b][1])**2+(L[a][2]-L[b][2])**2<810000: p[f(b)]=f(a)
    G=collections.defaultdict(list)
    for a,x in enumerate(L): G[f(a)].append(x)
    for g in G.values():
        x0=sum(x[1] for x in g)/len(g); z0=sum(x[2] for x in g)/len(g); j=bisect.bisect_right(F,g[0][0])-1
        N=[x for x in (snaps[j][1] if j>=0 else []) if (x[1]-x0)**2+(x[2]-z0)**2<1440000]
        o=sum(x[4] for x in N if x[0]); t=sum(x[4] for x in N if not x[0]); tw=sum(x[4] for x in N if not x[0] and x[3])>=150; ow=sum(x[4] for x in N if x[0] and x[3])>=150
        k=('beside theirs, with their towers' if tw else 'beside theirs, no tower') if t>2*o and t>0 else ('beside ours, with our towers' if ow else 'beside ours, no tower') if o>2*t and o>0 else 'beside both' if o+t else 'open ground'
        A=sum(x[4] for x in g if x[3]); C=sum(x[4] for x in g if not x[3]); q=B[k]; q[0]+=1; q[1]+=A; q[2]+=C; q[3]+=(A+C>=500)
        for z in list(Z):
            if g[0][0]-300<=z[0]<=g[-1][0]+900 and (z[1]-x0)**2+(z[2]-z0)**2<1440000: q[4 if z[3] else 5]+=z[4]; Z.remove(z)
print('snapshots',len(snaps),'last game')
n=sum(q[1] for q in B.values())
for k,q in sorted(B.items(),key=lambda y:-y[1][1]): print(f'{k:>34}: {q[0]} fights ({q[3]} large), lost {q[1]:.0f} ({100*q[1]/n:.0f}%) killed {q[2]:.0f} = {q[2]/max(1,q[1]):.2f} | buildings lost {q[4]:.0f} destroyed {q[5]:.0f} | all {(q[2]+q[5])/max(1,q[1]+q[4]):.2f}, net {q[2]+q[5]-q[1]-q[4]:.0f}')
