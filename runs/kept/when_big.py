# Which units over 1,500 metal each side finished at 20-35 min, and when each side's first advanced lab / plant and first tier-3 factory stood; real 4v4s
import sys,collections,sqlite3
sys.path.insert(0,'tools'); import live,watch
C={n:(m,s,a,f) for n,m,s,a,f in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,armed,air from unitdefs')}
ADV={p+k for p in('arm','cor') for k in('alab','avp')}|{'legalab','legavp'}; T3={'armshltx','corgant','leggant'}
big=[collections.Counter(),collections.Counter()]
for run in sys.argv[1:]:
    U=watch.track(run)[0]; h=live.history(run); ks=h['kinds']; first=[{},{}]; n=[collections.Counter(),collections.Counter()]
    for f,snap in zip(h['frames'],h['snaps']):
        now=[collections.Counter(),collections.Counter()]
        for k,x,z,hp,bt,*_ in snap:
            u=ks[k][1]; s=int(ks[k][0]>=4); w='T3' if u in T3 else 'adv' if u in ADV else None
            if w and bt>=100: first[s].setdefault(w,f); now[s][w]+=1
        if abs(f-45000)<75: n=now
    for u in U.values():
        if u[3] and u[2] in C and C[u[2]][0]>=1500 and C[u[2]][2] and not C[u[2]][3] and 'com' not in u[2] and 36000<=u[3][0][0]<63000: big[not u[0]][u[2]]+=1
    t=lambda s,w:f"{first[s][w]//1800}:{first[s][w]//30%60:02}" if w in first[s] else '-'
    print(run,' | '.join(f"{('ours','BARb')[s]} adv lab {t(s,'adv')}, T3 factory {t(s,'T3')}; at 25:00 {n[s]['adv']} adv, {n[s]['T3']} T3" for s in(0,1)))
for s in(0,1): print(('ours','BARb')[s],'over 1,500 metal finished 20-35 min:',', '.join(f'{live.hum(k)} {v} ({C[k][0]:.0f})' for k,v in big[s].most_common(9)))
