"""Where a guard's fighters are ordered while its stretch is held, 5:00 on: metal-seconds by how far from its post the unit is and where its order goes
(target given: the distance of the target's place from the post): python -P -X utf8 off_post.py sim/<run>"""
import os,sys,re,bisect,sqlite3,collections; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import watch
run=sys.argv[1]; q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,air from unitdefs")}
ok=lambda k:k in U and U[k][2] and not U[k][1] and not U[k][3] and not U[k][4]
T=watch.track(run)[0]; d=lambda a,b:((a[0]-b[0])**2+(a[1]-b[1])**2)**.5
print('an example row',next(v for v in T.values() if v[0] and ok(v[2]))[3][5])
for t in (1,2,3):
    L=open(f'runs/{run}/g00/infolog_t{t}.txt',encoding='utf8',errors='replace').read()
    H=[(int(m[1]),tuple(map(float,m[2].split(',')))) for m in re.finditer(r'ANV-FRONT\] f=(\d+) holds (\d\S+)',L)]; c=collections.Counter(); n=0
    for v in T.values():
        if not(v[0] and v[1]==t and ok(v[2])): continue
        for p in v[3]:
            if p[0]<9000: continue
            k=bisect.bisect_right([h[0] for h in H],p[0])-1
            if k<0: continue
            h=H[k][1]; far=d(p[1:3],h); w=U[v[2]][0]; n+=w
            c[('at post' if far<800 else 'off 800-2000' if far<2000 else 'off 2000+')+' | '+str(p[4] if len(p)>4 else '')[:14]]+=w
    print('T',t,[(k,f'{x/n:.0%}') for k,x in c.most_common(9)])
