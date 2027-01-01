"""Do the guards stand at their stretch (`[ANV-FRONT]`)? By two minutes and player: its fighters' metal within the line's reach of its post, of all it has
on the ground, and what the others are on (`[ANV-RAIDP] away=`): python -P -X utf8 held.py sim/<run>"""
import os,sys,re,bisect,sqlite3; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import watch
run=sys.argv[1]; q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,air from unitdefs")}
ok=lambda k:k in U and U[k][2] and not U[k][1] and not U[k][3] and not U[k][4]
L=[open(f'runs/{run}/g00/infolog'+(f'_t{t}' if t else '')+'.txt',encoding='utf8',errors='replace').read() if t==0 or os.path.exists(f'runs/{run}/g00/infolog_t{t}.txt') else '' for t in range(4)]
if not L[1]: L=['\n'.join(x for x in L[0].split('\n') if x.endswith(f'@t{t}')) for t in range(4)]
T=watch.track(run)[0]; last=max(v[3][-1][0] for v in T.values()); W={i:v for i,v in T.items() if v[0] and ok(v[2])}; G={i:[p[0] for p in v[3]] for i,v in W.items()}
for t in range(4):
    H=[(int(m[1]),None if m[2]=='none' else tuple(map(float,m[2].split(','))),float(m[3])) for m in re.finditer(r'ANV-FRONT\] f=(\d+) holds (\S+) of \d+ reach=(\d+)',L[t])]
    o=[]
    for m in range(4,min(last//1800,40)+1,2):
        k=bisect.bisect_right([h[0] for h in H],m*1800)-1; P=[]
        for i,v in W.items():
            if v[1]!=t: continue
            j=bisect.bisect_right(G[i],m*1800)-1
            if j>=0 and m*1800-G[i][j]<=450: P.append((v[3][j][1],v[3][j][2],U[v[2]][0]))
        al=sum(p[2] for p in P)
        if k<0 or not H[k][1]: o.append(f'{m}: - /{al:.0f}'); continue
        c,r=H[k][1],H[k][2]; o.append(f'{m}: {sum(p[2] for p in P if ((p[0]-c[0])**2+(p[1]-c[1])**2)**.5<=r)/max(al,1):.0%}/{al:.0f}')
    A=[list(map(int,m.groups())) for m in re.finditer(r'away=\d+\((\d+)/(\d+)/(\d+)/(\d+)/(\d+)/(\d+)\)',L[t])]; n=max(len(A),1)
    print(f'T{t} moved {max(len(H)-1,0)} |',' '.join(o),'| away mend/hunt/goal/lent/escort/rest',[round(sum(a[i] for a in A)/n,1) for i in range(6)])
