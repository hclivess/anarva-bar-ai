"""Under which order (the line of ours that gave it) our fighters died and what they killed, in memory games (`orders_tN.txt` with `live_track.txt`).

python -P -X utf8 tools/order_losses.py sim/a,sim/b <minutes>"""
import sys,re,bisect,collections,os; sys.path.insert(0,'tools')
import fights,watch
D=fights.defs(); f=lambda n:n in D and D[n][4] and not D[n][3] and not D[n][5]
maxf=int(sys.argv[2])*1800
A=collections.defaultdict(lambda:[0,0,0]);K=collections.Counter();ok=n=0
for run in sys.argv[1].split(","):
    u,ds,last,_=watch.track(run)
    S=collections.defaultdict(list)
    for t in range(4):
        for l in open(f"runs/{run}/g00/orders_t{t}.txt",encoding='utf8',errors='replace'):
            m=re.match(r'\[f=0*(-?\d+)\] (\d+) (\d+) (.*?)~(\S+)(?: \^(\S+))? @(\S*)',l)
            if m and 'game.rs' not in m[5]: S[int(m[3])].append((int(m[1]),int(m[2]),m[5]+' ^'+(m[6] or '-'),m[7],m[4][:60]))
    fr={i:[r[0] for r in v[3]] for i,v in u.items()}
    for d in ds:
        if d[0]>maxf or not f(d[4]): continue
        if d[2]:
            s=S.get(d[1],[]); j=bisect.bisect_left([x[0] for x in s],d[0])-1
            g=bisect.bisect_right(fr.get(d[1],[]),d[0])-1; o=u[d[1]][3][g][4] if g>=0 else None
            r=s[j] if j>=0 else None
            if r: A[(r[2],'','')][0]+=D[d[4]][0]; A[(r[2],'','')][2]+=1
            else: A[('no order found','','')][0]+=D[d[4]][0]
        else:
            try:k=int(d[8])
            except Exception: continue
            if k in u and u[k][0]:
                s=S.get(k,[]); j=bisect.bisect_left([x[0] for x in s],d[0])-1
                g=bisect.bisect_right(fr.get(k,[]),d[0])-1; o=u[k][3][g][4] if g>=0 else None
                r=s[j] if j>=0 else ('','','no order found','')
                A[(r[2],'','')][1]+=D[d[4]][0]
tot=sum(a[0] for a in A.values())
print('lost',round(tot))
for k,a in sorted(A.items(),key=lambda x:-x[1][0])[:22]: print(f"{k[0]:28} @{k[1]:12} holding {k[2]}: lost {a[0]:8,.0f} ({100*a[0]/tot:2.0f}%, {a[2]} units) killed {a[1]:8,.0f}  {a[1]/a[0] if a[0] else 0:.2f}")
