"""The costliest fights (deaths within 600 and 10 s together) of ours at under half the odds: the true metal within 900, and the log's lines that name the fallen in the 40 s before.
python -P -X utf8 believed.py <from> <to> <run> [n]"""
import sys,sqlite3,collections,math,bisect,re
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800; run=sys.argv[3]; N=int(sys.argv[4]) if len(sys.argv)>4 else 6
fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4,5))
U,D=watch.track(run)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}; F=[k for k,u in U.items() if fi(u[2])]
def where(k,f):
    a,P=at[k]; i=bisect.bisect_right(a,f)-1
    return P[i] if i>=0 and f-a[i]<=90 else None
G=[]
for r in sorted(D):
    if not r[2] or not lo<=r[0]<hi or not fi(r[4]) or r[7]<100: continue
    g=[0,0]
    for k in F:
        p=where(k,r[0]-15)
        if p and math.hypot(p[1]-r[5],p[2]-r[6])<=900: g[0 if U[k][0] else 1]+=I[U[k][2]][0]
    if g[0]>=.5*g[1]: continue
    for c in G:
        if r[0]-c[-1][0]<=300 and math.hypot(r[5]-c[-1][5],r[6]-c[-1][6])<=600: c.append((*r,g)); break
    else: G.append([(*r,g)])
G.sort(key=lambda c:-sum(I[x[4]][0] for x in c)); L=[]
for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'(\[ANV-(?:HUNT|RAID|RAIDP|FORM|POST|MEND|TEAM|FIGHT|JOIN|ARMY|ESCORT|HOME|GO)\] f=(\d+) .*)',l)
    if m and lo-1500<int(m[2])<hi: L.append((int(m[2]),m[1]))
for c in G[:N]:
    f=c[0][0]; ids={x[1] for x in c}; print(f'== {f//1800}:{f%1800//30:02d} at ({c[0][5]:.0f},{c[0][6]:.0f}) fell',[f'{x[4]}#{x[1]}p{x[3]}' for x in c],'ours:theirs within 900',c[0][-1])
    n=0
    for g,l in reversed([x for x in L if f-1200<=x[0]<=f]):
        if any(re.search(rf'#?\b{i}\b',l) for i in ids) and n<4: n+=1; i=next(m.start() for q in ids for m in[re.search(rf'\b{q}\b',l)] if m); print('   ',l[:190],'…' if i>190 else '',l[max(190,i-60):i+90] if i>190 else '')
