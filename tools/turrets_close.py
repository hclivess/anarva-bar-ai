"""Construction turrets, ours and theirs, by ten minutes: `python -I -X utf8 tools/turrets_close.py <run> [<run> ...]`.

How many stood, how much of the time each had something unfinished (a building or a lab's unit) within 430, and how many of the
large buildings under way (20,000 build time and more) stood within 430 of one. From the recorder's look every five seconds;
in reach is not the same as working: the turret may be on something else, or wait for metal."""
import re,collections,sqlite3,sys,glob
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
u={n:(b or 0,s) for n,b,s in db.execute('select name,buildtime,static from unitdefs')}
for r in sys.argv[1:]:
    P=[p for p in glob.glob(f'runs/{r}/g00/**/live_units_hist*',recursive=True)]
    H=collections.defaultdict(collections.Counter); f=0; snap=[]
    def close(f,snap):
        for side in (0,1):
            S=[x for x in snap if (x[3]>3)==side]
            t=[x for x in S if x[0].endswith('nanotc') and x[4]>=100]
            fr=[x for x in S if x[4]<100 and x[0] in u]
            big=[x for x in fr if u[x[0]][0]>=20000 and u[x[0]][1]]
            hit=lambda a,B:any((a[1]-b[1])**2+(a[2]-b[2])**2<430**2 for b in B)
            c=H[(f//18000*10,side)]; c['s']+=1; c['t']+=len(t); c['w']+=sum(hit(a,fr) for a in t); c['b']+=len(big); c['bt']+=sum(hit(b,t) for b in big)
    for l in open(P[0],encoding='utf8',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)<7:
            if snap: close(f,snap); snap=[]
            m=re.search(r'\d+',l); f=int(m[0]) if m else f; continue
        try: snap.append((p[1],float(p[3]),float(p[4]),int(p[0]),float(p[6].strip('%'))))
        except ValueError: pass
    if snap: close(f,snap)
    print(r)
    for k in sorted(H):
        c=H[k]; s=c['s']; print('  %3d min %s turrets %5.1f, something to build in reach %3.0f%% of the time | large buildings open %.1f, in a turret\'s reach %3.0f%%'%(k[0],('ours  ','theirs')[k[1]],c['t']/s,100*c['w']/max(1,c['t']),c['b']/s,100*c['bt']/max(1,c['b'])))
