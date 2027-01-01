# What the builders really held (order from the capture) in the 5 s before each "weighed again", and whether they were moving
import sys,re,collections,bisect; sys.path.insert(0,'tools'); import watch
a,b=int(sys.argv[1])*1800,int(sys.argv[2])*1800
N={10:'move',16:'fight',20:'attack',25:'guard',40:'repair/assist',90:'reclaim',0:'idle'}
C=collections.Counter(); T=collections.defaultdict(lambda:[0.,0.,0.])
for run in sys.argv[3:]:
    U=watch.track(run)[0]
    for u,(o,t,k,rows) in U.items():
        if t!=0 or not o or not any(r[4]<0 or r[4] in(40,90,25) for r in rows): continue
        for p,q in zip(rows,rows[1:]):
            if a<=p[0]<b:
                d=((p[1]-q[1])**2+(p[2]-q[2])**2)**.5; s=(q[0]-p[0])/30; w=T['build' if p[4]<0 else N.get(p[4],p[4])]; w[0]+=s; w[1]+=s*(d/s>12); w[2]+=d
    for m in re.finditer(r'\[ANV-PLAN\] f=(\d+) u=(\d+) weighed again',open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace').read()):
        f,u=int(m[1]),int(m[2])
        if a<=f<b and u in U:
            rows=U[u][3]; i=bisect.bisect_left([r[0] for r in rows],f)
            if 0<i<len(rows):
                p,q=rows[i-1],rows[i]; mv=((p[1]-q[1])**2+(p[2]-q[2])**2)**.5/max((q[0]-p[0])/30,.1)>12
                C[('build' if p[4]<0 else N.get(p[4],p[4]),'walking' if mv else 'standing','-> '+('same' if q[4]==p[4] and q[5]==p[5] else 'changed'))]+=1
for k,n in C.most_common(12): print(n,*k)
tot=sum(w[0] for w in T.values())
for k,w in sorted(T.items(),key=lambda x:-x[1][1]): print(f'{k}: {w[0]/tot*100:.0f}% of builder time, walking {w[1]/tot*100:.0f}%, way {w[2]/1000:.0f}k')
