"""Who stood by while a fighter died outnumbered: `python -P -X utf8 tools/bystand.py <run> [<run> ...]`.

For each fighter's death from 5:00 to 20:00, both sides, by its metal: whether the foes within 700 outweighed its own side
there, and whether those of its own player or of its allies standing within 2,000 would have turned that. From the true places
(live_track), a unit's metal at the health it has. A side that loses a fight ends it outnumbered, so read ours beside theirs.
v1a214 (losing): 51% of ours could have been turned, 20% of theirs."""
import sys,collections,sqlite3; sys.path.insert(0,'tools')
import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
u={n:(m,r or 0,s,b) for n,m,r,s,b in c.execute('select name,cost_m,range,static,builder from unitdefs')}
F=lambda n:(lambda x:x[1]>0 and not x[2] and not x[3])(u.get(n,(0,0,0,0)))
for run in sys.argv[1:]:
    T,D,last,h=watch.track(run); G=collections.defaultdict(list)
    for i,v in T.items():
        if F(v[2]):
            for p in v[3]: G[p[0]//60].append((bool(v[0]),v[1],p[1],p[2],u[v[2]][0]*(p[3] or 100)/100))
    for me in (True,False):
        w=collections.Counter()
        for d in D:
            if not isinstance(d[0],int) or not 5*1800<=d[0]<20*1800 or bool(d[2])!=me or not F(d[4]): continue
            m0=u[d[4]][0]; a=b=o=al=0
            for s,t,x,z,m in G.get(d[0]//60-1,()):
                r=(x-d[5])**2+(z-d[6])**2
                if r<=490000:
                    if s==me: a+=m
                    else: b+=m
                elif r<=4e6 and s==me:
                    if t==d[3]: o+=m
                    else: al+=m
            if b<=a: w['not outnumbered']+=m0
            elif a+o>b: w['own bystanders would turn it']+=m0
            elif a+al>b: w['an ally\'s would turn it']+=m0
            elif a+o+al>b: w['both together would']+=m0
            else: w['outnumbered even with all within 2000']+=m0
        t=sum(w.values()); print(run,'ours  ' if me else 'theirs',{k:'%d%%'%(100*v/t) for k,v in w.most_common()},round(t))
