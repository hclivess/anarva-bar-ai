"""Who stands on the front line the plan drew (`[ANV-LINE]`): at each minute, the stretches worth most (together half of what the line
holds up), those with a fighter of ours in reach of them (the line's own `cover`), and the part of all our ground fighters there. The
line is the latest one any of our four told; each player works it out alone and they may differ a little.

python -P -X utf8 tools/line_manned.py <from minute> <to minute> <run,run>"""
import sys,re; sys.path.insert(0,'tools')
import numpy as np, watch, fights
D=fights.defs(); a,b=int(sys.argv[1]),int(sys.argv[2])
for r in sys.argv[3].split(','):
    L=[]
    for l in open(f'runs/{r}/g00/infolog.txt',errors='replace'):
        m=re.search(r'\[ANV-LINE\] f=(\d+) .*?cover=(\d+) .*?\| (.*?) @t',l)
        if m: L.append((int(m[1]),int(m[2]),[tuple(map(float,x)) for x in re.findall(r'(\d+),(\d+):w=(\d+)',m[3])]))
    U=watch.track(r)[0]; at={}
    for u in U.values():
        d=D.get(u[2])
        if not u[0] or not d or not d[4] or d[5] or d[2]: continue
        for s in u[3]: at.setdefault(s[0],[]).append((s[1],s[2]))
    ks=np.array(sorted(at)); rows=[]
    for mn in range(a,b+1):
        f=mn*1800; now=[x for x in L if x[0]<=f]
        if not now or not len(ks): continue
        _,cover,st=now[-1]; k=ks[min(np.searchsorted(ks,f),len(ks)-1)]; p=np.array(at[k])
        st=sorted(st,key=lambda x:-x[2]); tot=sum(x[2] for x in st); top=[];s=0
        for x in st:
            if s>=tot/2: break
            top.append(x); s+=x[2]
        n=[int((np.hypot(p[:,0]-x[0],p[:,1]-x[1])<cover).sum()) for x in top]
        near=np.zeros(len(p),bool)
        for x in st: near|=np.hypot(p[:,0]-x[0],p[:,1]-x[1])<cover
        rows.append((len(st),len(top),sum(q==0 for q in n),near.mean(),len(p)))
    v=np.array(rows,float)
    if len(v): print(r,'stretches %.0f | those worth most %.1f, with nobody of ours there %.0f%% | of our %.0f fighters on any stretch %.0f%%'%(v[:,0].mean(),v[:,1].mean(),100*v[:,2].sum()/v[:,1].sum(),v[:,4].mean(),100*(v[:,3]*v[:,4]).sum()/v[:,4].sum()))
