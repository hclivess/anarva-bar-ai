"""Fighters by tier, both sides alike: metal made and standing by time, metal killed for each metal lost by tier of the killer, from 14:00. python -P tiers_trade.py <runs>"""
import sys,collections,sqlite3; sys.path[:0]=['tools']; import watch; from hunt_close import place
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,s,b,a,tl,bt) for n,m,s,b,a,tl,bt in c.execute('select name,cost_m,speed,builder,armed,tl,buildtime from unitdefs')}
print({k:U[k][4] for k in('armpw','corthud','armmanni','corsumo','corcat','corjugg','armthor')})
fight=lambda k:k in U and U[k][1] and U[k][3] and not U[k][2]
for run in sys.argv[1:]:
    X,D,_,_=watch.track(run)
    for side,n in((1,'ours'),(0,'theirs')):
        st={}
        for mi in(15,20,25,30,35,40):
            q=collections.Counter()
            for v in X.values():
                if bool(v[0])==bool(side) and fight(v[2]) and place(v[3],mi*1800): q[int(U[v[2]][4] or 1)]+=U[v[2]][0]
            if q: st[mi]='/'.join(f'{q[i]/sum(q.values()):.0%}' for i in(1,2,3))
        kill=collections.Counter(); lost=collections.Counter()
        for f,i,o,tm,k,x,z,b,kid,kk in D:
            if f<25200 or not fight(k): continue
            if bool(o)==bool(side): lost[int(U[k][4] or 1)]+=U[k][0]
            elif kk in U and str(kid).lstrip('-').isdigit() and int(kid) in X and bool(X[int(kid)][0])==bool(side): kill[int(U[kk][4] or 1)]+=U[k][0]
        print(run,n,'army by tier 1/2/3:',st,'| killed per metal lost, by tier',{i:f'{kill[i]/max(lost[i],1):.2f} ({lost[i]:.0f} lost)' for i in(1,2,3)})
