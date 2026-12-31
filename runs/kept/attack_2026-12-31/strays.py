"""How far their fighters really are after T seconds from where they stood, against the furthest they could have run (speed x T). args: runs"""
import sys,sqlite3,bisect
import numpy as np
sys.path.insert(0,'tools'); import watch
db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); ud={n:(m,ar,bu,sp) for n,m,ar,bu,sp in db.execute('select name,cost_m,armed,builder,speed from unitdefs')}
R={T:([],[]) for T in(15,30,60,120,240)}
for run in sys.argv[1:]:
    for u in watch.track(run)[0].values():
        d=ud.get(u[2],(0,0,0,0))
        if u[0] or not u[3] or not d[1] or d[2] or not d[3] or u[2].endswith('com'): continue
        A=np.array([p[:3] for p in u[3]],float)
        for T in R:
            j=np.searchsorted(A[:,0],A[::10,0]+T*30); i=np.arange(0,len(A),10); ok=j<len(A); i,j=i[ok],j[ok]
            if len(i): q=np.hypot(A[j,1]-A[i,1],A[j,2]-A[i,2]); R[T][0].extend(q); R[T][1].extend(q/(d[3]*T))
for T,(q,s) in R.items(): print(T,'s: gone (median, 80th, 95th)',*np.percentile(q,(50,80,95)).round(),'| share of the furthest possible',*np.percentile(s,(50,80,95)).round(2))
