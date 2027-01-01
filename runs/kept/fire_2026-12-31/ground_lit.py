"""How much of the map's ground our side's radar buildings light, by minute, and how long before a raid on a building of ours its killers
were on radar: python -P -X utf8 ground_lit.py <run> ...   (radar buildings of all four, by the capture; standing and finished)"""
import os,sys,sqlite3,bisect; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); sys.path.insert(0,'tools'); import live
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
R={r[0]:r[1] for r in q.execute("select name,radar from unitdefs where static=1 and radar>0")}
for run in sys.argv[1:]:
    H=live.history(run); K=H['kinds']; out=[]
    X=[r for s in H['snaps'] for r in s]; w=max(r[1] for r in X); h=max(r[2] for r in X)
    w,h=(1024*round(w/1024+.49),1024*round(h/1024+.49)); pts=[((i+.5)*w/20,(j+.5)*h/20) for i in range(20) for j in range(20)]
    for m in range(4,40,2):
        i=bisect.bisect_right(H['frames'],m*1800)-1
        if H['frames'][-1]<m*1800: break
        L=[(r[1],r[2],R[K[r[0]][1]]) for r in H['snaps'][i] if K[r[0]][0]<4 and K[r[0]][1] in R and r[4]>=100]
        M=[(r[1],r[2]) for r in H['snaps'][i] if K[r[0]][0]<4 and ('mex' in K[r[0]][1] or 'moho' in K[r[0]][1])] or [(w/2,h/2)]
        W=[1/max(min(((x-a)**2+(z-b)**2)**.5 for a,b in M),w/20) for x,z in pts]
        L_=[any((x-a)**2+(z-b)**2<=c*c for a,b,c in L) for x,z in pts]
        out.append(f'{m}:{len(L)}/{sum(L_)/len(pts):.0%}/{sum(u for u,l in zip(W,L_) if l)/sum(W):.0%}')
    print(run,' '.join(out))
