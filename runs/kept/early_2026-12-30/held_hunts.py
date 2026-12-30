# for trips with no free fighter ("none ... free=0"): is the danger near the constructor closer than what the hunters hunt? hunters' distance to the constructor's job, and metal held by each commander there
import re,sys,collections,statistics as S,bisect,sqlite3
sys.path.insert(0,'tools'); import watch
C={n:(c,b,a,st) for n,c,b,a,st in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,builder,armed,static from unitdefs')}
fighter=lambda k:k in C and C[k][2] and not C[k][3] and not C[k][1] and not k.endswith('com')
for g in sys.argv[1:]:
    U,D,*_=watch.track(g); T=[(t,k,tr,[s[0] for s in tr]) for i,(o,t,k,tr) in U.items() if o and fighter(k)]
    own=[];mates=[];n=0;alone=0
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-ESCORT\] f=(\d+) none #\d+ to=\((-?\d+),(-?\d+)\).*free=0.*@t(\d+)',l)
        if not m or int(m[1])>=27000: continue
        f,x,z,t=map(int,m.groups()); n+=1; a=b=0
        for tm,k,tr,F in T:
            i=bisect.bisect_right(F,f)-1
            if i<0 or f-F[i]>150: continue
            if ((tr[i][1]-x)**2+(tr[i][2]-z)**2)**.5<=1500:
                if tm==t: a+=C[k][0]
                else: b+=C[k][0]
        own.append(a);mates.append(b); alone+=a==0 and b>0
    if n: print(g,n,'trips, nobody free | metal within 1500 of the job: own',round(S.mean(own)),'team mates',round(S.mean(mates)),'| only a mate has any there:',alone,'| nobody at all:',sum(a+b==0 for a,b in zip(own,mates)))
