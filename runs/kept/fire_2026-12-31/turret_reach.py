"""Share of economy buildings finished within reach (400) of a Construction Turret of the same player that stood already, and builders (mobile) by then: Liduric and our growing player. python turret_reach.py ha_1 ..."""
import sys,re,sqlite3,collections; sys.path.insert(0,'tools'); import live
E=('win','solar','advsol','fus','afus','ckfus','makr','mmkr','nanotc','mstor','estor','alab')
def tell(name,B,end=20):
    # B: (code without faction, x, z, done minute)
    T=[b for b in B if b[0]=='nanotc']
    for a,z in((0,10),(10,15),(15,20)):
        S=[b for b in B if a<=b[3]<z and b[0] in E and b[0]!='nanotc']
        near=[b for b in S if any(t[3]<=b[3] and (t[1]-b[1])**2+(t[2]-b[2])**2<=400**2 for t in T)]
        k=collections.Counter(b[0] for b in S); print(f'{name} {a}-{z} min: turrets by {z}:00 {sum(t[3]<=z for t in T)} | {len(near)} of {len(S)} put up in reach of one | '+' '.join(f'{x}:{n}' for x,n in k.most_common(7)))
c=sqlite3.connect('runs/replays_deep.db')
tell('Liduric',[(d[3:],x,z,f/1800) for d,x,z,f in c.execute("select def,x,z,done_f from d_unit where replay_id='ours-bar' and team=0 and done_f is not null and x is not null")])
for g in sys.argv[1:]:
    h=live.history(f'sim/es_{g}'); K=h['kinds']; seen={}
    for f,s in zip(h['frames'],h['snaps']):
        for x in s:
            if K[x[0]][0]==0 and x[4]>=100 and K[x[0]][1][3:] in E: seen.setdefault((K[x[0]][1][3:],x[1],x[2]),f/1800)
    tell(g,[(k[0],k[1],k[2],t) for k,t in seen.items()])
