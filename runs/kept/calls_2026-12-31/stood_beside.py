# buildings of ours that fell 15:00-25:00 with ours the stronger within 900: what those fighters did (range to the killers, orders, hp), and the mirror for BARb's buildings
import sys,sqlite3,math,collections,bisect; sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,range,air from unitdefs')}
fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4))
lo,hi=int(sys.argv[1]),int(sys.argv[2])
for r in sys.argv[3:]:
    U,D=watch.track(r)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items() if fi(u[2])}
    def near(ours,x,z,f,R):
        o=[]
        for k,(a,P) in at.items():
            if bool(U[k][0])!=ours: continue
            i=bisect.bisect_right(a,f)-1
            if i>=0 and f-a[i]<=90 and math.hypot(P[i][1]-x,P[i][2]-z)<=R: o.append((k,P[i]))
        return o
    for side in(True,False):
        n=met=0; reach=out=0; O=collections.Counter(); K=collections.Counter(); air=0
        for x in D:
            if bool(x[2])!=side or not lo*1800<=x[0]<hi*1800 or x[7]<100 or x[4] not in I or int(x[1]) in U: continue
            f=x[0]-60; A=near(side,x[5],x[6],f,900); E=near(not side,x[5],x[6],f,900)
            va=sum(I[U[k][2]][0] for k,_ in A); ve=sum(I[U[k][2]][0] for k,_ in E)
            if not E or va<ve: continue
            c=I[x[4]][0]; n+=1; met+=c; K[x[9]]+=c
            for k,p in A:
                v=I[U[k][2]][0]*c/va; d=min(math.hypot(p[1]-q[1],p[2]-q[2]) for _,q in E)
                if d<=(I[U[k][2]][5] or 0): reach+=v
                else: out+=v; O[str(p[4]).split()[0]]+=v
        print(r,'ours' if side else 'BARb',n,round(met),f'of the guards by metal: a foe in range {100*reach/max(1,met):.0f}%, none in range {100*out/max(1,met):.0f}%','| orders of those with none:',', '.join(f'{k} {100*v/max(1,out):.0f}%' for k,v in O.most_common(5)),'| killers',', '.join(f'{k} {v:.0f}' for k,v in K.most_common(6)))
