"""What passes each stretch in small groups, and what our army could spare. Raiders' metal within 600 of the killer as it passed. args: from to runs"""
import sys,re,bisect,sqlite3,statistics as st
sys.path.insert(0,'tools'); import watch
a,b=float(sys.argv[1]),float(sys.argv[2]); db=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
ud={n:(m,ar) for n,m,ar in db.execute('select name,cost_m,armed from unitdefs')}
for run in sys.argv[3:]:
    U,D,last,H=watch.track(run)
    E=[(u[2],u[3],[p[0] for p in u[3]]) for u in U.values() if not u[0] and u[3] and ud.get(u[2],(0,0))[1]]
    W=[]
    for d in D:
        if d[2] and a*1800<=d[0]<b*1800 and ('mex' in d[4] or 'moho' in d[4]) and d[7]>=100 and str(d[8]).isdigit() and int(d[8]) in U:
            P=U[int(d[8])][3]; T=[p[0] for p in P]; f=d[0]-900; i=bisect.bisect_right(T,f)-1
            if i<0: continue
            m=0
            for k,Q,t in E:
                j=bisect.bisect_right(t,f)-1
                if j>=0 and t[-1]>=f and (Q[j][1]-P[i][1])**2+(Q[j][2]-P[i][2])**2<=360000: m+=ud[k][0]
            W.append(m)
    W.sort(); q=lambda x:W[int(x*(len(W)-1))]
    print(run,'raiding group 30 s before, metal: quarter',q(.25),'half',q(.5),'three quarters',q(.75),'nine tenths',q(.9))
