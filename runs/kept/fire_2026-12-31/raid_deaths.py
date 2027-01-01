# what killed our fighters away from our own buildings, by small parties and towers/Commanders: python -P -X utf8 raid_deaths.py <run> [to minute]
import sys,collections,sqlite3; sys.path.insert(0,'tools'); import live
run=sys.argv[1]; end=float(sys.argv[2]) if len(sys.argv)>2 else 30
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); D={n:(m or 0,a,s,b) for n,m,a,s,b in q.execute('select name,cost_m,armed,static,builder from unitdefs')}
H=live.history(run); K=H['kinds']
def snap(f):
    i=min(range(len(H['frames'])),key=lambda i:abs(H['frames'][i]-f)); return H['snaps'][i]
c=collections.defaultdict(lambda:[0,0]); who=collections.Counter(); ex=[]
for f,t,k,x,z,b,kt,kk in live.track_deaths(run):
    d=D.get(k)
    if t>3 or f>end*1800 or not d or d[3] or d[2] or not d[1]: continue
    S=snap(f); home=any(K[r[0]][0]<4 and D.get(K[r[0]][1],(0,0,0,0))[2] and (r[1]-x)**2+(r[2]-z)**2<900**2 for r in S)
    kk=str(kk or '').strip('~'); kd=D.get(kk,(0,0,0,0))
    by='Commander' if kk.endswith('com') else 'tower' if kd[2] else 'unit' if kd[0] else 'not known'
    w=('at our buildings' if home else 'out'); c[w,by][0]+=1; c[w,by][1]+=d[0]
    if not home and by in('tower','Commander'):
        who[live.hum(kk)]+=d[0]; n=sum(K[r[0]][0]<4 and D.get(K[r[0]][1],(0,0,0,0))[1] and not D[K[r[0]][1]][2] and (r[1]-x)**2+(r[2]-z)**2<600**2 for r in S); ex.append((f,live.hum(k),live.hum(kk),n))
for k,v in sorted(c.items()): print(k,v[0],'units',round(v[1]),'metal')
print('towers and Commanders, metal taken out there',who.most_common(8)); 
b=collections.Counter('alone or 2' if e[3]<=2 else '3-9' if e[3]<10 else '10+' for e in ex); print('with how many of ours within 600',dict(b))
for e in ex[::max(1,len(ex)//8)][:8]: print(f'{e[0]//1800}:{e[0]//30%60:02d}',*e[1:])
