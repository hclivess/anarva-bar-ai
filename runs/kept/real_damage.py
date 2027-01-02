# What our units' weapons really land, over our real games: [ANV-LAND] (ours counted as fired) against the file's damage ([ANV-DEF]). Usage: real_damage.py [min shots]
import re,collections,os,sys
need=int(sys.argv[1]) if len(sys.argv)>1 else 300
we={}
for l in open('docs/wiki/real-games.md',encoding='utf8'):
    c=[x.strip() for x in l.split('|')]
    if len(c)>8 and re.match(r'v1a\d+$',c[1]): we[c[1]]={'Armada':'arm','Cortex':'cor','Legion':'leg'}.get(c[5])
W={}; got=collections.defaultdict(lambda:[0,0.0,set()]); tgt=collections.defaultdict(lambda:[0,0.0])
for run,side in we.items():
    p=f'runs/{run}/g00/infolog_all.txt'; p=p if os.path.exists(p) else f'runs/{run}/g00/infolog.txt'
    if not side or not os.path.exists(p): continue
    last={}
    for l in open(p,encoding='utf8',errors='replace'):
        if 'ANV-DEF]' in l:
            u=re.search(r'ANV-DEF\] (\w+)',l)
            for w,ty,r,d,x,t in re.findall(r'(\w+):(\w+):r(\d+):d([\d.]+):x([\d.]+):t([\d.]+)',l): W[w]=(u[1],float(d)*float(x)/max(float(t),.03),ty,float(x),float(r))
        elif 'ANV-LAND]' in l:
            m=re.search(r'\] f=\d+ (\w+) on (\w+) shots=(\d+) share=([\d.]+)',l)
            if m and m[1].startswith(side): last[l.rstrip()[-3:],m[1],m[2]]=(int(m[3]),float(m[4]))
    for (_,w,v),(n,s) in last.items():
        g=got[w]; g[0]+=n; g[1]+=n*s; g[2].add(run); q=tgt[w,v]; q[0]+=n; q[1]+=n*s
import sqlite3
mob={n for n,s in sqlite3.connect('runs/replays_deep.db').execute('select name,speed from unitdefs') if (s or 0)>0}
sys.path.insert(0,'tools'); import live
# the shot: how it flies, and how many at once
def shot(ty,x):
    k={'BeamLaser':'beam','LaserCannon':'laser bolt','EmgCannon':'bullets','Cannon':'shell','MissileLauncher':'rocket','StarburstLauncher':'rocket up and over','LightningCannon':'lightning','Flame':'flame','TorpedoLauncher':'torpedo','AircraftBomb':'bomb','Melee':'melee','DGun':'D-gun'}.get(ty,ty)
    return k+(' salvo' if x>1 and k in('shell','rocket','rocket up and over','torpedo','bomb') else '')
cls=collections.defaultdict(lambda:[0.0,0.0,set()])
for w,g in got.items():
    if w in W and W[w][0] in mob:
        c=cls[shot(W[w][2],W[w][3])]; c[0]+=g[0]*W[w][1]; c[1]+=g[1]*W[w][1]; c[2].add(W[w][0])
rows=[(W[w][0],W[w][1],g[1]/g[0],g[0],len(g[2]),w) for w,g in got.items() if w in W and g[0]>=need]
print(len(rows),'weapons with',need,'shots or more in',len(we),'games')
for kind,f in (('units',lambda u:u in mob),('towers',lambda u:u not in mob)):
    r=sorted((x for x in rows if f(x[0])),key=lambda x:x[2]); print(kind)
    for u,d,s,n,k,w in r: print(f'  {live.hum(u)[:24]:24} paper {d:6.0f} lands {s:4.0%} real {d*s:6.0f}  {shot(W[w][2],W[w][3])}, reach {W[w][4]:.0f} ({n} shots, {k} games)')
print('by the kind of shot, units only, each weighed by its damage')
for k,c in sorted(cls.items(),key=lambda x:-x[1][1]/max(x[1][0],1)): print(f'  {k:26} lands {c[1]/max(c[0],1):4.0%}  {len(c[2])} kinds')
