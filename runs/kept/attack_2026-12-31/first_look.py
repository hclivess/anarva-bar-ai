"""4v4 winners of the deep replays: when their first unit came within its own sight of an enemy plant, by what kind; share of teams that had by 3/5/8 min;
and every scouting trip's cost. Our three games beside it."""
import sqlite3,collections,statistics as st,re
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); db.execute("attach 'file:runs/replays.db?mode=ro' as r")
ud={n:(s or 0,c,sp) for n,s,c,sp in db.execute('select name,sight,cost_m,speed from unitdefs')}
for k in('legscout','leggob','leglob','legcen','corfav','armfav','armflea','armpw','corak','armpeep','corfink','legfig'): print(k,'cost/speed/sight',ud.get(k,('?',)*3)[1],ud.get(k,('?',)*3)[2],ud.get(k,('?',)*3)[0],end='; ')
print()
PL=re.compile(r'(lab|vp|ap|hp|sy)$'); T=collections.defaultdict(dict)
for rid,team,ally,won in db.execute('select replay_id,team,ally,won from r.teams'): T[rid][team]=(ally,won)
deep={x[0] for x in db.execute('select distinct replay_id from d_unit')}
first=[]; kinds=collections.Counter()
for rid in deep&set(T):
    t=T[rid]
    if len(t)!=8 or not any(w==1 for _,w in t.values()): continue
    win=next(a for a,w in t.values() if w==1)
    rows=db.execute('select u,def,team,x,z,done_f from d_unit where replay_id=? and done_f is not null',(rid,)).fetchall()
    pl=[(x,z,f) for u,d,tm,x,z,f in rows if PL.search(d) and tm in t and t[tm][0]!=win and f<9000]
    own={u:d for u,d,tm,x,z,f in rows if tm in t and t[tm][0]==win and not PL.search(d)}
    best=None
    for f,u,x,z in db.execute('select f,u,x,z from d_pos where replay_id=? and f<14400 order by f',(rid,)):
        d=own.get(u)
        if d is None: continue
        s=ud.get(d,(0,))[0]
        if any(f>=pf and (x-px)**2+(z-pz)**2<=s*s for px,pz,pf in pl): best=(f/1800,d); break
    first.append(best); kinds[best[1] if best else 'none by 8 min']+=1
n=len(first); ok=[b[0] for b in first if b]
print('4v4 winners',n,'games | first sight of a plant, median min',round(st.median(ok),1) if ok else '-','| by 3/5/8 min:',[sum(x<=m for x in ok) for m in(3,5,8)],kinds.most_common(8))
