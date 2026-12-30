import sys,re,os,collections,sqlite3,math
sys.path.insert(0,'tools')
import watch
c={n:(m,s) for n,m,s in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,speed from unitdefs')}
COM=('armcom','corcom','legcom')
import fights
F=fights.defs()
for who,flag in(('OURS killing their raiders',False),('BARb killing ours',True)):
    k=collections.Counter(); m=collections.Counter(); made=collections.Counter()
    for n in range(231,245):
        r=f'v1a{n}'
        if not os.path.exists(f'runs/{r}/g00/infolog.txt'): continue
        try: U,D=watch.track(r)[:2]
        except Exception: continue
        for i,(o,tm,kd,p) in U.items():
            if o!=flag and p and p[0][0]<8*1800 and kd in F and F[kd][4] and not F[kd][5] and c.get(kd,(0,0))[1]>0 and not F[kd][2] and kd not in COM: made[round(c[kd][1])//25*25]+=c[kd][0]
        for d in D:
            if d[2]!=flag or d[0]>8*1800 or d[4] in COM or d[4] not in F or not F[d[4]][4] or F[d[4]][5] or F[d[4]][2]: continue
            v=c.get(d[4],(0,0)); q=d[9]
            if v[1]<=0: continue
            g='unnamed' if q not in c else 'Commander' if q in COM else 'building' if c[q][1]==0 else 'aircraft' if q in F and F[q][2] else 'faster fighter' if c[q][1]>v[1] else 'slower/equal fighter'
            k[g]+=1; m[g]+=v[0]
    print(who,'to 8:00:',{a:(k[a],round(b)) for a,b in m.most_common()})
