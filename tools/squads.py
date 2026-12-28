"""What our hunting squads met: `python -P -X utf8 tools/squads.py <run> [<run> ...]`.

Each squad the army sent from 5:00 to 25:00 (`[ANV-STANCE]`, `[ANV-SENT]`): its size, and its metal beside the fighters of
theirs truly within 900 of its target when it was told to be there. `lost`: its members dead by 30 s after. A unit sent again
is counted with each squad it was in, so `sent` and `lost` are sums over squads, not metal of the game."""
import sys,re,collections,sqlite3,statistics as st; sys.path.insert(0,'tools')
import watch
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
u={n:(m,r or 0,s,b) for n,m,r,s,b in c.execute('select name,cost_m,range,static,builder from unitdefs')}
F=lambda n:(lambda x:x[1]>0 and not x[2] and not x[3])(u.get(n,(0,0,0,0)))
for run in sys.argv[1:]:
    T,D,last,h=watch.track(run); G=collections.defaultdict(list);kind={};dead={}
    for i,v in T.items():
        if v[0]: kind[(v[1],str(i))]=v[2]
        if F(v[2]):
            for p in v[3]: G[p[0]//60].append((bool(v[0]),p[1],p[2],u[v[2]][0]*(p[3] or 100)/100))
    for d in D:
        if isinstance(d[0],int) and d[2]: dead[(d[3],str(d[1]))]=(d[0],u.get(d[4],(0,))[0])
    S={};R=[]
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if '[ANV-STANCE]' in l:
            x=l[l.index('[ANV-STANCE]'):]; m=re.search(r'f=(\d+) squad=#(\d+) n=(\d+) at=\(\d+,\d+\) (\w+) to=\((\d+),(\d+)\).*?walk=(\d+)s',x)
            t=l.rstrip()[-1]
            if m and t.isdigit(): S[(int(t),m[2],int(m[1]))]=(int(m[3]),m[4],int(m[5]),int(m[6]),int(m[7]))
        elif '[ANV-SENT]' in l:
            x=l[l.index('[ANV-SENT]'):]; m=re.search(r'f=(\d+) squad=#(\d+) members=([\d,]+)',x); t=l.rstrip()[-1]
            if m and t.isdigit():
                f=int(m[1]); s=S.get((int(t),m[2],f))
                if s and 9000<=f<45000:
                    ids=m[3].split(','); w=sum(u.get(kind.get((int(t),i)),(0,))[0] for i in ids)
                    foe=sum(q[3] for q in G.get((f+s[4]*30)//60,()) if not q[0] and (q[1]-s[2])**2+(q[2]-s[3])**2<=900**2)
                    lost=sum(dead[(int(t),i)][1] for i in ids if (int(t),i) in dead and f<=dead[(int(t),i)][0]<=f+(s[4]+30)*30)
                    R.append((s[0],w,foe,lost,f))
    print(run,'squads',len(R),'size median',st.median(r[0] for r in R),'of 1-3:%d%%'%(100*sum(r[0]<=3 for r in R)/len(R)))
    for nm,cut in(('met >2x its metal',lambda r:r[2]>2*r[1]),('met 1-2x',lambda r:r[1]<r[2]<=2*r[1]),('met less',lambda r:r[2]<=r[1])):
        q=[r for r in R if cut(r)]
        print('  ',nm,len(q),'(%d%%)'%(100*len(q)/len(R)),'sent',round(sum(r[1] for r in q)),'lost',round(sum(r[3] for r in q)))
