"""The reach of the ground fighters the 4v4 winners built, by 10 minutes, share of metal (the built table; mobile, armed, no aircraft, no builders), losers beside them; on our four maps and on all. And what a metal of each class killed (dmg table kill_m over metal built). args: none"""
import sqlite3,collections
d=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={r[0]:r[1:] for r in d.execute('select name,cost_m,armed,speed,range,air,builder from unitdefs')}
ok=lambda k:k in ud and ud[k][1] and ud[k][2]>0 and not ud[k][4] and not ud[k][5] and not k.endswith('com')
cl=lambda k:(lambda r:'<350' if r<350 else '350-600' if r<600 else '600-900' if r<900 else '900+')(ud[k][3])
b=sqlite3.connect('file:runs/replays.db?mode=ro',uri=True)
fm=collections.Counter(r[0] for r in b.execute("select format from replays")); print('formats',fm.most_common(5))
G=b.execute("select id,map from replays where format='4v4'").fetchall(); ours=[g for g,m in G if any(x in (m or '') for x in('Salt Reef','Angel Crossing','Pinewood','Comet Catcher'))]
for name,ids in(('our four maps',ours),('all 4v4',[g for g,_ in G])):
    W={1:collections.defaultdict(collections.Counter),0:collections.defaultdict(collections.Counter)}; KD=collections.Counter(); B=collections.Counter(); KM=collections.Counter(); n=0
    for g in ids:
        won=dict(b.execute('select team,won from teams where replay_id=?',(g,)).fetchall()); rows=b.execute('select frame,team,unit,metal from built where replay_id=?',(g,)).fetchall()
        if not rows: continue
        n+=1
        for f,t,u,m in rows:
            if ok(u): w=1 if won.get(t) else 0; W[w][min(f//18000,4)][cl(u)]+=m; B[cl(u)]+=m; KD[(w,u)]+=m*(f>=36000)
        for a,km in b.execute('select att,sum(kill_m) from dmg where replay_id=? group by att',(g,)):
            if ok(a): KM[cl(a)]+=km or 0
    print(name,n,'games')
    for w in(1,0):
        print(' ','winners' if w else 'losers ',{f'{10*m}+':{q:f'{100*v/sum(x.values()):.0f}%' for q,v in sorted(x.items())}|{'metal':round(sum(x.values()))} for m,x in sorted(W[w].items())})
    print('  killed a metal built',{q:round(KM[q]/B[q],2) for q in sorted(B)})
    print('  winners after 20:00:',', '.join(f'{u} {ud[u][3]:.0f}: {m:.0f}' for (w,u),m in KD.most_common(40) if w)[:420])
