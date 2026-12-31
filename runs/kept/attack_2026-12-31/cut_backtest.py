"""Every ended party of a game in order: what the forecast told, what the record's cut (likeness in three steps, `party_does`; a party's metal by its count, all the log has) would have made of it, and
what it took; by party size. Seen goals and guesses apart as in the code. args: runs"""
import re,sys,collections
B=[(1,2),(3,9),(10,19),(20,39),(40,999)]; T=collections.defaultdict(lambda:[0,0.0,0.0,0.0,0.0,0.0,0])
like=lambda a,b:max(min(a,b),1e-9)/max(a,b,1e-9)
for run in sys.argv[1:]:
    E=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?[\d.]+) loss=(-?[\d.]+) spot=(\w+): took=(-?[\d.]+) lost=(-?[\d.]+)',l)
        if not m: continue
        n,w,lo,tk,ls=int(m[2]),float(m[3]),float(m[4]),float(m[6]),float(m[7]); seen=m[5]=='known'
        if w<=0: continue
        def step(start,by):
            t,d=w,start
            for e in E:
                if e[4]==seen: k=by(e); t+=k*e[1]; d+=k*e[2]
            return w*d/t
        a=step(w,lambda e:1); b=step(a,lambda e:like(e[1],w)); c=step(b,lambda e:like(e[1],w)*like(e[0],n))
        if seen:
            for i,(x,y) in enumerate(B):
                if x<=n<=y:
                    r=T[i]; r[0]+=1; r[1]+=w; r[2]+=c; r[3]+=tk; r[4]+=lo; r[5]+=ls; r[6]+=tk>0
        E.append((n,w,tk,ls,seen))
for i,(x,y) in enumerate(B):
    r=T[i]
    if r[0]: print(f'{x}-{y}: parties {r[0]}, took anything {r[6]} | told {r[1]:.0f}, after the cut {r[2]:.0f}, took {r[3]:.0f} (told x{r[3]/r[1]:.2f}, cut x{r[3]/max(1,r[2]):.2f}) | loss told {r[4]:.0f}, lost {r[5]:.0f}')
