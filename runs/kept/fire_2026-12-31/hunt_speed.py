"""Do faster hunters catch more? Each `[ANV-HUNT] … n= … t= of=[kind:n+lent …]` line, the first per player and raider in 30 s: hunters' slowest-weighed speed over the raider's, and whether the raider was dead by the told time + 15 s (by anyone of ours; the killer isn't checked), and in 60 s. By speed ratio, then by told time within it. Told beside: the chance the raider dies anyway = the same raiders' deaths in the windows when not hunted isn't known, so read only the differences. args: runs"""
import sys,re,collections,sqlite3; sys.path.insert(0,'tools'); import live
sp=dict(sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,speed from unitdefs')); R=collections.defaultdict(list)
import watch
for r in sys.argv[1:]:
    U,D,last,h=watch.track(r); dead={x[1]:(x[0]) for x in D}; seen={}
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-HUNT\] f=(\d+) (\w+) #(\d+) at \S+ n=(\d+) saved=(\S+) loss=(\S+) t=(\S+) us=(\S+) them=(\S+)',l); q=re.search(r' of=\[([^\]]*)\]',l); w=l.rstrip()[-3:]
        if not m or not q: continue
        f,e,t=int(m[1]),int(m[3]),float(m[7])
        if f-seen.get((w,e),-9999)<900: continue
        seen[w,e]=f; ks=re.findall(r'([a-z]\w+):([\d.]+)\+([\d.]+)',q[1]); n=sum(float(a)+float(b) for _,a,b in ks)
        if not n or not sp.get(m[2]): continue
        v=sum((float(a)+float(b))*sp.get(k,0) for k,a,b in ks)/n/sp[m[2]]
        b='<0.8' if v<.8 else '0.8-1' if v<=1 else '1-1.3' if v<=1.3 else '>1.3'; d=dead.get(e,1e9)
        for c in('all t','t<10' if t<10 else 't 10-30' if t<30 else 't>30'): R[c,b].append((d<=f+(t+15)*30,d<=f+1800,n,float(m[5])))
for k in sorted(R): V=R[k]; print(k,len(V),'dead by told+15 s',f'{100*sum(v[0] for v in V)/len(V):.0f}%','in 60 s',f'{100*sum(v[1] for v in V)/len(V):.0f}%','hunters',round(sum(v[2] for v in V)/len(V),1),'told saved',round(sum(v[3] for v in V)/len(V)))
