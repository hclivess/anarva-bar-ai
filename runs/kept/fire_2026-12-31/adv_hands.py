# What the growing player's builders do, by kind, minutes <a>-<b>: shares of looks building / helping / walking / reclaiming / no order. `<a> <b> <run>...`
import sys,collections; sys.path.insert(0,'tools'); import watch
a,b=int(sys.argv[1]),int(sys.argv[2])
for run in sys.argv[3:]:
    U,D,last,_=watch.track(run); C=collections.defaultdict(collections.Counter); P={}
    for u,(ours,team,kind,rows) in U.items():
        if not ours or team!=0 or kind not in('armack','armck','armrectr','armfark'): continue
        p=None
        for f,x,z,hp,o,t in rows:
            if a*1800<=f<b*1800:
                moved=p and ((x-p[0])**2+(z-p[1])**2)**.5>20
                w='none' if o==0 else 'walking' if moved else 'building' if o<0 else 'helping' if o in(25,40) else 'reclaim' if o==90 else 'other'
                C[kind][w]+=1
            p=(x,z)
    for k,c in C.items():
        n=sum(c.values()); print(run[-7:],k,n,' '.join(f'{w} {100*v/n:.0f}%' for w,v in c.most_common()))
