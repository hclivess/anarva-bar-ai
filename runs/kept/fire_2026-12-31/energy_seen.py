# what share of their true energy (and of their metal in buildings) one of ours had ever had in sight, flat: python -P -X utf8 energy_seen.py <run>
import sys,sqlite3; sys.path.insert(0,'tools'); import live
run=sys.argv[1]
E={'win':10.5,'tide':15,'solar':20,'advsol':80,'fus':750,'ckfus':750,'uwfus':850,'afus':3000,'geo':300,'ageo':1250}
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); D={n:r for n,*r in q.execute('select name,cost_m,static,sight,air from unitdefs')}
H=live.history(run); K=H['kinds']; F=H['frames']; seen={}; last={}
step=1
for j in range(0,len(F),step):
    S=H['snaps'][j]; eyes=[(r[1],r[2],(D.get(K[r[0]][1],(0,0,0,0))[2] or 0)**2) for r in S if K[r[0]][0]<4 and r[4]>=100]
    now=[(K[r[0]][1],r[1],r[2]) for r in S if K[r[0]][0]>=4 and D.get(K[r[0]][1],(0,0,0,0))[1]]
    for b in now:
        if b not in seen and any((b[1]-x)**2+(b[2]-z)**2<=s for x,z,s in eyes): seen[b]=F[j]
    for m in range(10,55,5):
        if F[j]<=m*1800<F[min(j+step,len(F)-1)]:
            e=[(E[b[0][3:]],b in seen) for b in now if b[0][3:] in E]; v=[(D[b[0]][0] or 0,b in seen) for b in now]
            big=[(b in seen) for b in now if b[0][3:] in('fus','ckfus','afus')]
            fast=sum(1 for r in S if K[r[0]][0]<4 and D.get(K[r[0]][1],(0,0,0,0))[3])
            print(m,'min: energy seen %.0f%% of %.0f'%(100*sum(a for a,s in e if s)/max(sum(a for a,_ in e),1),sum(a for a,_ in e)),'| building metal seen %.0f%%'%(100*sum(a for a,s in v if s)/max(sum(a for a,_ in v),1)),'| reactors seen',sum(big),'of',len(big),'| our aircraft',fast)
