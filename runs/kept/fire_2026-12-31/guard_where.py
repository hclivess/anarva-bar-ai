"""For raids on the grower's base: the raiders' metal near it, ours near it, and where the rest of our fighters stood, every 30 s round it:
python -P -X utf8 guard_where.py <run> <m:ss>@<x>,<z> ..."""
import sys,sqlite3,collections; sys.path.insert(0,'tools'); import live,watch
run=sys.argv[1]
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in q.execute("select name,cost_m,static,armed,builder,speed,air from unitdefs")}
T=watch.track(run)[0]
fi={i:v for i,v in T.items() if v[2] in U and U[v[2]][2] and not U[v[2]][3] and not U[v[2]][5]}
import bisect
F={i:[p[0] for p in v[3]] for i,v in fi.items()}
def at(i,f):
    k=bisect.bisect_right(F[i],f)-1
    if k<0 or f-F[i][k]>900: return None
    return fi[i][3][k]
for a in sys.argv[2:]:
    t,p=a.split('@'); m,s=t.split(':'); f0=(int(m)*60+int(s))*30; x,z=map(float,p.split(','))
    print(f'== raid {t} at ({x:.0f},{z:.0f})')
    for d in (-90,-60,-30,0,30,60):
        f=f0+d*30; th=0;us=0;teams=collections.Counter();where=collections.Counter();tot=0;first=None
        for i,v in fi.items():
            q_=at(i,f)
            if not q_ : continue
            r=((q_[1]-x)**2+(q_[2]-z)**2)**.5; c=U[v[2]][0]
            if v[0]:
                tot+=c; us+=c if r<1200 else 0
                where['<1200' if r<1200 else '<2500' if r<2500 else '<4500' if r<4500 else 'further']+=c
                if r<1200: teams[v[1]]+=c
            elif r<1200: th+=c
            elif r<3000: where['THEIRS 1200-3000']+=c
        print(f'  {d:+4}s theirs there {th:6.0f} | ours there {us:6.0f} {dict(teams)} of {tot:.0f} |',{k:round(v) for k,v in where.items()})
