"""Which blocks of turbines blow up as a chain: each blast 89 damage, radius 90, edgeEffectiveness 0.75, health 196 (BAR armwin.lua, Unit_Explosions.lua `windboom`), falling off as Recoil does
((r-d)/(r-d*edge)), d to the hull, as GameHelper.cpp takes it. One turbine shot, or a foe's hit on a few; and the layouts Liduric built"""
import sqlite3,collections
HULL=17.0  # half the width of its collision volume (34)
def dmg(d,r=90.0,e=.75,D=89.0):
    d=max(0.0,d-HULL); return 0 if d>=r else D*(r-d)/(r-d*e)
print('damage to a neighbour: beside (48)',round(dmg(48)),'diagonal (68)',round(dmg(67.9)),'one gap (64)',round(dmg(64)),'(80)',round(dmg(80)),'; health 196')
def chain(P,hit,hp=196.0):
    H={p:hp for p in P}; Q=list(hit); gone=set(hit)
    while Q:
        a=Q.pop()
        for b in P:
            if b in gone: continue
            H[b]-=dmg(((a[0]-b[0])**2+(a[1]-b[1])**2)**.5)
            if H[b]<=0: gone.add(b); Q.append(b)
    return len(gone)
for w in(1,2,3,4):
    P=[(48*i,48*j) for i in range(24//w) for j in range(w)]; m=24//w//2
    print(f'24 turbines, {w} wide: one shot -> {chain(P,[(48*m,0)])} gone; a whole cross row shot ->',chain(P,[(48*m,48*j) for j in range(w)]),'; hurt to 150 health, one shot ->',chain(P,[(48*m,0)],150.0),'; to 100 ->',chain(P,[(48*m,0)],100.0))
q=sqlite3.connect('file:C:/Users/cyphernormie/bar/runs/replays_deep.db?mode=ro',uri=True)
W=[(int(x),int(z),f,d) for x,z,f,d in q.execute("select x,z,done_f,died_f from d_unit where replay_id='ours-bar' and team=0 and def='armwin' and done_f is not null")]
left=set(W); C=[]
while left:
    s=[left.pop()]; c=list(s)
    while s:
        a=s.pop()
        for b in [b for b in left if (a[0]-b[0])**2+(a[1]-b[1])**2<=70**2]: left.remove(b); s.append(b); c.append(b)
    C.append(c)
for c in sorted(C,key=len,reverse=True):
    x0=min(a[0] for a in c); z0=min(a[1] for a in c); g={(round((a[0]-x0)/48),round((a[1]-z0)/48)):a for a in c}; X=max(k[0] for k in g)+1; Z=max(k[1] for k in g)+1
    pts=[(a[0],a[1]) for a in c]; worst=max(chain(pts,[p]) for p in pts); print(f'{len(c)} turbines at {x0},{z0}, built {min(a[2] for a in c)//1800}-{max(a[2] for a in c)//1800} min, one shot takes at most {worst}')
    for z in range(Z): print('   ',''.join('#' if (x,z) in g else '.' for x in range(X)))
