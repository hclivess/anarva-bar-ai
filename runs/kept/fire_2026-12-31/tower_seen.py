# our fighters lost to a tower away from our buildings: how long before had one of ours had that tower in sight? python -P -X utf8 tower_seen.py <run> <to minute>
# sight is taken flat (no hills), from a look at the map every 5 s: an upper bound of what was seen
import sys,collections,sqlite3,bisect; sys.path.insert(0,'tools'); import live
run=sys.argv[1]; end=float(sys.argv[2])
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); D={n:r for n,*r in q.execute('select name,cost_m,armed,static,builder,sight,range,radar from unitdefs')}
H=live.history(run); K=H['kinds']; F=H['frames']; Z=(0,0,0,0,0,0,0)
S=[[(K[r[0]][0],K[r[0]][1],r[1],r[2],r[4]) for r in s] for s in H['snaps']]
c=collections.Counter(); m=collections.Counter(); n=collections.Counter(); rows=[]
for f,t,k,x,z,b,kt,kk in live.track_deaths(run):
    d=D.get(k,Z); kk=str(kk or '').strip('~'); kd=D.get(kk,Z)
    if t>3 or f>end*1800 or d[2] or d[3] or not d[1] or not kd[2] or not kd[1]: continue
    i=bisect.bisect_right(F,f)-1
    if any(r[0]<4 and D.get(r[1],Z)[2] and (r[2]-x)**2+(r[3]-z)**2<810000 for r in S[i]): continue
    g=[r for r in S[i] if r[0]>3 and r[1]==kk and (r[2]-x)**2+(r[3]-z)**2<=((kd[5] or 0)+150)**2]
    if not g: c['tower not found']+=1; continue
    w=min(g,key=lambda r:(r[2]-x)**2+(r[3]-z)**2); first=None; stood=None
    for j in range(i+1):
        if stood is None and any(r[0]>3 and r[1]==kk and abs(r[2]-w[2])<9 and abs(r[3]-w[3])<9 for r in S[j]): stood=F[j]
        if stood is not None and any(r[0]<4 and r[4]>=100 and (r[2]-w[2])**2+(r[3]-w[3])**2<=(D.get(r[1],Z)[4] or 0)**2 for r in S[j]): first=F[j]; break
    ago=None if first is None else (f-first)/30
    key='never seen' if ago is None else 'seen under 10 s before' if ago<10 else '10-60 s before' if ago<60 else 'over a minute before'
    c[key]+=1; m[key]+=d[0]; rows.append((f,live.hum(k),live.hum(kk),ago and round(ago),round((f-stood)/30) if stood is not None else None))
print(run,'to',end,'min:',{k:(v,round(m[k])) for k,v in c.most_common()},'(units, metal)')
for e in rows[:9]: print(f'  {e[0]//1800}:{e[0]//30%60:02d} {e[1]} to {e[2]}, first seen {e[3]} s before, tower stood {e[4]} s')
