# each time a constructor ran (2:00-12:00): our fighters' metal within 700/1500/3000 of it, all we had, the foes' there within 1000, and what our nearest fighters were doing
import re,sys,collections,statistics as S,bisect,sqlite3
sys.path.insert(0,'tools'); import watch
C={n:(c,s,b,a,st) for n,c,s,b,a,st in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,speed,builder,armed,static from unitdefs')}
fighter=lambda k:k in C and C[k][3] and not C[k][4] and not C[k][2] and not k.endswith('com')
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); T=[]
    for id_,(ours,team,kind,tr) in U.items():
        if fighter(kind): T.append((ours,team,kind,tr,[s[0] for s in tr]))
    ev=[];last={}
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-SAFE\] f=(\d+) (\w+) #(\d+) leave at \((-?\d+),(-?\d+)\)',l)
        if m and not m[2].endswith('com'):
            f=int(m[1])
            if 3600<=f<=21600 and f-last.get(m[3],-9999)>300: ev.append((f,int(m[4]),int(m[5])))
            last[m[3]]=f
    R=[];act=collections.Counter()
    for f,x,z in ev:
        us=[0,0,0,0]; th=0
        for ours,team,kind,tr,F in T:
            i=bisect.bisect_right(F,f)-1
            if i<0 or f-F[i]>150: continue
            d=((tr[i][1]-x)**2+(tr[i][2]-z)**2)**.5; c=C[kind][0]
            if ours:
                us[3]+=c
                for k,r in enumerate((700,1500,3000)):
                    if d<=r: us[k]+=c
                if d<=1500: act[str(tr[i][4]).split()[0]]+=c
            elif d<=1000: th+=c
        R.append(us+[th])
    if not R: continue
    q=lambda i:round(S.median(r[i] for r in R))
    print(g,len(R),'runs | median metal of ours within 700/1500/3000/all',q(0),q(1),q(2),q(3),'| theirs within 1000',q(4),'| ours in 1500 at least theirs',sum(r[1]>=r[4]>0 for r in R),'| in 3000',sum(r[2]>=r[4]>0 for r in R),'| orders of ours in 1500 (metal)',act.most_common(5))
