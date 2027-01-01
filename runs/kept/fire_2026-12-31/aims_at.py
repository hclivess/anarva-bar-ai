"""Where in a walking group (two or more of its side within 300 going the same way) our guns are set, from `[ANV-AIM]` lines of a replayed game: front, middle or rear third along its walk. args: <folder> <version> runs"""
import sys,re,math,collections; sys.path.insert(0,'tools'); import watch
from ballistics import third
F,v=sys.argv[1:3]; C=collections.Counter(); n=0
for run in sys.argv[3:]:
    U,D,l,h=watch.track(run); S=collections.defaultdict(dict)
    for u,w in U.items():
        if not w[0]:
            for p,q in zip(w[3],w[3][1:]):
                dt=(q[0]-p[0])/30
                if 0<dt<=4: S[p[0]//60][u]=(p[1],p[2],(q[1]-p[1])/dt,(q[2]-p[2])/dt)
    for t in range(4):
        for l in open(f'{F}/{v}_{run}_{t}.txt',encoding='utf8',errors='replace'):
            m=re.search(r'f=(\d+) u=\d+ \S+ #(\d+)',l)
            if not m: continue
            n+=1; G=S[int(m[1])//60]; T=int(m[2])
            if T not in G: continue
            x=G[T]; s=math.hypot(x[2],x[3])
            if s<20: continue
            N=[y for w,y in G.items() if w!=T and math.dist(y[:2],x[:2])<300 and y[2]*x[2]+y[3]*x[3]>.5*s*max(math.hypot(y[2],y[3]),1)]
            if len(N)>1: C[third(sum(y[0]*x[2]+y[1]*x[3]>x[0]*x[2]+x[1]*x[3] for y in N)/len(N),('front','middle','rear'))]+=1
print(v,n,'aims; in walking groups',{k:f'{x} = {100*x/sum(C.values()):.0f}%' for k,x in sorted(C.items())})
