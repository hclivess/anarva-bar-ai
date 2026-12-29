"""What does each side lose in its first ten minutes, to whom, and was it outnumbered? `python -P -X utf8 tools/first_losses.py <run> ...`

Only what the other side killed (counted without it, v1a235 read 9,756 against the engine's 6,517). Metal by class (a frame counts as far as it was built), the killer's class, and the fighters within 600 at the death: `outnumbered`
when theirs weigh over 1.3 times ours with the one that died, `alone` when nobody's are there."""
import sys,sqlite3,collections,math
sys.path.insert(0,'tools'); import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in c.execute("select name,cost_m,armed,builder,static,air,range,speed,hp from unitdefs")}
def cl(n):
    u=U.get(n)
    if not u: return '?'
    return 'building' if u[3] and u[2] else 'builder' if u[2] else 'tower' if u[3] and u[1] else 'building' if u[3] else 'air' if u[4] else 'fighter' if u[1] else 'other'
A=collections.Counter();B=collections.Counter()
for run in sys.argv[1:]:
    units,deaths=watch.track(run)[:2]; L=collections.Counter();K=collections.Counter()
    for d in deaths:
        f,uid,o,t,n,x,z,built,kid,kk=d[:10]
        if f>18000 or n not in U or str(kid) in ('-','-1','','None') or (kid in units and units[kid][0]==o): continue
        v=U[n][0]*min(1,(built or 100)/100 if (built or 0)>1 else (built or 1))
        # company within 600 at death: our fighters v theirs by metal
        own=foe=0
        if cl(n) in('fighter','builder'):
            for q,(oo,tt,nn,rows) in units.items():
                if cl(nn)!='fighter' or not rows: continue
                r=[r for r in rows if f-150<=r[0]<=f]
                if r and r[-1][3]>0 and math.hypot(r[-1][1]-x,r[-1][2]-z)<600 and q!=uid:
                    if oo==o: own+=U[nn][0]
                    else: foe+=U[nn][0]
        k=(cl(n),cl(kk) if kk else '-', 'outnumbered' if foe>1.3*own+U[n][0] else 'not' if foe or own else 'alone')
        (L if o else K)[k]+=v
    A+=L;B+=K; print(run,'ours',round(sum(L.values())),{a:round(sum(v for k,v in L.items() if k[0]==a)) for a in('fighter','builder','building','tower','air')},'theirs',round(sum(K.values())),{a:round(sum(v for k,v in K.items() if k[0]==a)) for a in('fighter','builder','building','tower','air')})
print('OURS');[print('  ',*k,round(v)) for k,v in A.most_common(14)]
print('THEIRS');[print('  ',*k,round(v)) for k,v in B.most_common(8)]
