"""Does reach pay: metal raised in ground fighters by reach class, ours and theirs, and what each class killed (metal of what has a named killer, buildings too) and lost, per metal raised; by 10-minute window of raising share. Then the kinds. args: runs"""
import sys,collections,sqlite3; sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in db.execute('select name,cost_m,armed,speed,range,air from unitdefs')}
mob=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not ud[k][4] and not k.endswith('com')
cl=lambda k:(lambda r:'a <350' if r<350 else 'b 350-600' if r<600 else 'c 600-900' if r<900 else 'd 900+')(ud[k][3])
R=[collections.Counter(),collections.Counter()];K=[collections.Counter(),collections.Counter()];L=[collections.Counter(),collections.Counter()]
r=[collections.Counter(),collections.Counter()];k_=[collections.Counter(),collections.Counter()];W=[collections.defaultdict(collections.Counter),collections.defaultdict(collections.Counter)]
for run in sys.argv[1:]:
    U,D,last,h=watch.track(run)
    for u,v in U.items():
        if mob(v[2]) and v[3]: s=0 if v[0] else 1; c=ud[v[2]][0]; R[s][cl(v[2])]+=c; r[s][v[2]]+=c; W[s][min(v[3][0][0]//18000,4)][cl(v[2])]+=c
    for d in D:
        if d[4] not in ud or d[7]<100: continue
        c=ud[d[4]][0]; s=0 if d[2] else 1
        if mob(d[4]): L[s][cl(d[4])]+=c
        if d[9] and mob(d[9]): K[1-s][cl(d[9])]+=c; k_[1-s][d[9]]+=c
for s,n in((0,'OURS'),(1,'THEIRS')):
    T=sum(R[s].values()); print(n,f'raised {T:.0f}',' | '.join(f'{q[2:]}: {100*R[s][q]/T:.0f}% kills {K[s][q]/max(R[s][q],1):.2f} a metal, lost {100*L[s][q]/max(R[s][q],1):.0f}%' for q in sorted(R[s])))
    print('  by 10 min',{f'{10*m}+':{q[2:]:f'{100*v/sum(x.values()):.0f}%' for q,v in sorted(x.items())} for m,x in sorted(W[s].items())})
    print('  kinds',', '.join(f'{a} {ud[a][3]:.0f}: {b:.0f} kills {k_[s][a]/b:.2f}' for a,b in r[s].most_common(12)))
