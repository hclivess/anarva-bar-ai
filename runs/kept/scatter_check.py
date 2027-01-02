# Does the gun's own scatter (sprayangle, accuracy, wobble from the unit files) explain what our shots land, where flight time alone doesn't?
# Each gun v each kind it was measured on in our real games ([ANV-LAND], 30 shots or more): told share v landed share, error in log, by kind of shot
import re,collections,os,sys,math
sys.path.insert(0,'tools'); import academy
U=academy.units()
we={}
for l in open('docs/wiki/real-games.md',encoding='utf8'):
    c=[x.strip() for x in l.split('|')]
    if len(c)>8 and re.match(r'v1a\d+$',c[1]): we[c[1]]={'Armada':'arm','Cortex':'cor','Legion':'leg'}.get(c[5])
P=collections.defaultdict(lambda:[0,0.0]); W={}
for run,side in we.items():
    p=f'runs/{run}/g00/infolog_all.txt'; p=p if os.path.exists(p) else f'runs/{run}/g00/infolog.txt'
    if not side or not os.path.exists(p): continue
    last={}
    for l in open(p,encoding='utf8',errors='replace'):
        if 'ANV-LAND]' in l:
            m=re.search(r'\] f=\d+ (\w+) on (\w+) shots=(\d+) share=([\d.]+)',l)
            if m and m[1].startswith(side): last[l.rstrip()[-3:],m[1],m[2]]=(int(m[3]),float(m[4]))
    for (_,w,v),(n,s) in last.items(): q=P[w,v]; q[0]+=n; q[1]+=n*s
for u,d in U.items():
    for k,w in (d.get('weapondefs') or {}).items():
        if isinstance(w,dict): W[f'{u}_{k}'.lower()]=w
f=lambda w,k,z=0.0: float(w[k]) if isinstance(w.get(k),(int,float)) else z
def flight(w,d):
    # a rocket starts at startvelocity and gains weaponacceleration a second up to weaponvelocity; one that goes up first climbs for its weapontimer
    v=f(w,'weaponvelocity'); u=f(w,'startvelocity',v) or v; a=f(w,'weaponacceleration')
    if w.get('weapontype') not in('MissileLauncher','StarburstLauncher') or u>=v or a<=0: t=d/max(v,1)
    else:
        t1=(v-u)/a; s1=u*t1+a*t1*t1/2
        t=(-u+math.sqrt(u*u+2*a*d))/a if s1>=d else t1+(d-s1)/v
    return t+(f(w,'weapontimer') if w.get('weapontype')=='StarburstLauncher' else 0)
def told(w,t,scatter):
    ty=w.get('weapontype'); rng=f(w,'range'); v=f(w,'weaponvelocity',f(w,'startvelocity'))
    if ty in('BeamLaser','LightningCannon'): return None
    if w.get('tracks') is True or not v: return None
    sp=f(t,'speed'); rad=8*max(f(t,'footprintx',2),f(t,'footprintz',2))/2; aoe=f(w,'areaofeffect')/2
    fly=rng/v; miss=sp*fly*.5*(1-min(1,f(w,'predictboost')))+f(w,'targetmoveerror')*sp*3*math.pi/16
    if scatter:
        miss+=sp*max(0,flight(w,rng)-fly)     # led for the flight at full speed only
        ang=math.hypot(f(w,'sprayangle'),f(w,'accuracy'))*math.pi/32768   # 65536 units a turn
        miss=math.hypot(miss,ang*.59*rng)
    return min(1,(rad+aoe)/max(miss,1e-6))
E=collections.defaultdict(list)
for (w,v),(n,s) in P.items():
    if n<30 or w not in W or v not in U: continue
    a,b=told(W[w],U[v],0),told(W[w],U[v],1)
    if a is None: continue
    r=max(s/n,.01); k=W[w]['weapontype']+(' salvo' if f(W[w],'burst',1)*f(W[w],'projectiles',1)>1 else '')
    E[k].append((r,a,b,n,w,v)); E['ALL'].append((r,a,b,n,w,v))
med=lambda x:sorted(x)[len(x)//2]
for k,x in sorted(E.items(),key=lambda q:-len(q[1])):
    print(f'{k:26} pairs {len(x):4} landed {med([e[0] for e in x]):.2f} told now {med([e[1] for e in x]):.2f} with scatter and true flight {med([e[2] for e in x]):.2f} | typical error now x{math.exp(med([abs(math.log(e[0]/e[1])) for e in x])):.2f} with both x{math.exp(med([abs(math.log(e[0]/e[2])) for e in x])):.2f}')
for w in ('armsptk_adv_rocket','legmed_legmed_missile','corshiva_shiva_rocket','armmerl_armtruck_rocket'):
    d=W.get(w); print(w,d and {k:d.get(k) for k in('sprayangle','accuracy','wobble','dance','tracks','burst','projectiles','weaponvelocity','areaofeffect','trajectoryheight','flighttime')})
