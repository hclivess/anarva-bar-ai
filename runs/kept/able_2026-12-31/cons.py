"""Constructors made and advanced extractors by 10/15/20 min, the team, in practice 4v4s. python -I cons.py <seed> <versions>"""
import re,sys,glob,collections
for v in sys.argv[2:]:
    a=[];k=[];m=[];x=[]
    for p in glob.glob(f'runs/sim/es_{v}_{sys.argv[1]}/g00/infolog*.txt'):
        for l in open(p,encoding='utf8',errors='replace'):
            q=re.search(r'\[ANV\] built (\w+) t=(\d+)',l)
            if q:
                n,t=q[1][3:],int(q[2]); (a if n in('acv','ack','aca') else k if n in('ck','cv','ca','ch') else m if n=='moho' else x if n=='mex' else []).append(t)
    f=lambda z:'/'.join(str(sum(t<=y for t in z)) for y in(600,900,1200))
    print(sys.argv[1],v,'advanced constructors',f(a),'plain',f(k),'extractors built',f(x),'upgraded',f(m),'first advanced at',min(a,default=0))
