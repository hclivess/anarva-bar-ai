"""Every scout sent: did it live to its place, against two forecasts: (now) exp(-t / our scouts' life so far, 20 min with none dead); (new) exp(-meetings), meetings = sum over their armed that can hit it of
2 x reach x how fast the two pass each other x seconds / map area (their true numbers at the send; `budget` knows them within a fifth). args: runs"""
import re,sys,sqlite3,math
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={n:(m,ar,bu,s or 0,r or 0,air) for n,m,ar,bu,s,r,air in db.execute('select name,cost_m,armed,builder,speed,range,air from unitdefs')}
AREA={'v1a262':8192*6144.,'v1a261':0,'v1a260':0,'v1a258':0}
R=[]
for run in sys.argv[1:]:
    U=watch.track(run)[0]; P=[p for u in U.values() for p in u[3][::40]]; area=(max(p[1] for p in P)+100)*(max(p[2] for p in P)+100)
    E=[(ud[u[2]],u[3][0][0],u[3][-1][0]) for u in U.values() if not u[0] and u[3] and ud.get(u[2],(0,0))[1]]
    S={}; out=died=0.0
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-SCOUT\] f=(\d+) (send (\w+)#(\d+) to \S+ t=(\d+)|end #(\d+) (at|dead at) )',l)
        if not m: continue
        f=int(m[1])
        if m[3] and m[3] in ud:
            d=ud[m[3]]; t=float(m[5]); life=out/died if died else 1200
            foes=[e for e,a,b in E if a<=f<=b]; meet=sum(2*max(e[4],300)*math.hypot(d[3],e[3])*t/area for e in foes if not d[5] or e[4]>600 or e[5])
            S[m[4]]=(f,m[3],t,math.exp(-t/max(life,1)),math.exp(-meet),d[5])
        elif m[6] in S:
            s=S.pop(m[6]); w=(f-s[0])/30; dead='dead' in m[7]; out+=w; died+=dead
            if not dead and w<0.5*s[2]: continue   # called off on the way: says nothing
            R.append((s,not dead))
def show(n,q):
    if q: print(f'{n}: {len(q)} sent, lived {sum(l for s,l in q)} ({sum(l for s,l in q)/len(q):.0%}) | forecast now {sum(s[3] for s,l in q)/len(q):.0%}, new {sum(s[4] for s,l in q)/len(q):.0%}')
for a,b in((0,4),(4,6),(6,10),(10,20),(20,60)): show(f'walkers {a}-{b} min',[(s,l) for s,l in R if not s[5] and a*1800<=s[0]<b*1800])
for a,b in((0,10),(10,20),(20,60)): show(f'planes {a}-{b} min',[(s,l) for s,l in R if s[5] and a*1800<=s[0]<b*1800])
for i,n in((3,'now'),(4,'new')): print(n,'mean squared miss',round(sum((s[i]-l)**2 for s,l in R)/len(R),3))
