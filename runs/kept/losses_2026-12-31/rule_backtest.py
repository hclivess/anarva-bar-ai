"""Back-test on recorded real games: a fighter of ours on the move is about to walk into a known force when the foes our side has in sight or on radar (or saw under 10 s ago) that can bring their guns (range and 10 s of walking) to where it will be in
10 s weigh over `k` times ours that can, none of them and it in each other's range yet. How often, how many of its deaths follow within 30 s, and what they killed near.
python -P -X utf8 rule_backtest.py <from> <to> <run> .."""
import sys,sqlite3,collections,math,bisect
sys.path.insert(0,'tools'); import watch
I={r[0]:r[1:] for r in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,armed,builder,factory,static,air,range,speed from unitdefs')}
lo,hi=float(sys.argv[1])*1800,float(sys.argv[2])*1800; fi=lambda k:k in I and I[k][1] and not any(I[k][j] for j in(2,3,4,5))
Tot=collections.defaultdict(lambda:[0,0,0,0,0,0])
for run in sys.argv[3:]:
    U,D=watch.track(run)[:2]; at={k:([p[0] for p in u[3]],u[3]) for k,u in U.items()}; F=[k for k,u in U.items() if fi(u[2])]
    ev=collections.defaultdict(list); f=0
    for l in open(f'runs/{run}/g00/tape_0.txt',encoding='utf8',errors='replace'):
        if l.startswith('E '):
            p=l.split()
            if p[1]=='3': f=int(p[2])
            elif p[1] in('13','14','15','16'): ev[int(p[2])].append((f,p[1]))
            if f>hi: break
    ptr=collections.Counter(); st={}   # id -> [los,radar,last known]
    dead={int(r[1]):r for r in D}
    def where(k,f):
        a,P=at[k]; i=bisect.bisect_right(a,f)-1
        return P[i] if i>=0 and f-a[i]<=60 else None
    last={}
    for f in range(int(lo),int(hi),60):
        me=[];foe=[]
        for k in F:
            p=where(k,f)
            if not p: continue
            m=I[U[k][2]][0]
            if U[k][0]: me.append((k,p[1],p[2],m,I[U[k][2]][6]+I[U[k][2]][7]*10))
            else:
                s=st.setdefault(k,[0,0,-9999])
                while ptr[k]<len(ev[k]) and ev[k][ptr[k]][0]<=f:
                    e=ev[k][ptr[k]][1]; ptr[k]+=1
                    if e=='13': s[0]=1
                    elif e=='14': s[0]=0;s[2]=f
                    elif e=='15': s[1]=1
                    else: s[1]=0;s[2]=f
                if s[0] or s[1] or f-s[2]<300: foe.append((p[1],p[2],m,I[U[k][2]][6]+I[U[k][2]][7]*10,I[U[k][2]][6]))
        for k,x,z,m,p in me:
            q=where(k,f-60)
            if not q: continue
            vx,vz=(x-q[1])/2,(z-q[2])/2; v=math.hypot(vx,vz)
            if v<15: continue
            for ah in(10,):
                ax,az=x+vx*ah,z+vz*ah
                # nearer to them only
                fs=[q for q in foe if math.hypot(q[0]-ax,q[1]-az)<=q[3]]
                them=sum(q[2] for q in fs)
                if not them: continue
                near=min(math.hypot(q[0]-x,q[1]-z)-max(q[4],I[U[k][2]][6]) for q in fs)
                us=sum(c for _,a,b,c,e in me if math.hypot(a-ax,b-az)<=e)
                for kk in(1,1.5,2,3):
                    c='far' if near>0 else 'near'; T=Tot[(kk,c)]
                    if them>kk*us:
                        key=(kk,c,k)
                        if f-last.get(key,-9999)>600:
                            T[0]+=1; T[1]+=m; r=dead.get(k)
                            if r and f<=r[0]<=f+900: T[2]+=1; T[3]+=m
                        last[key]=f
    for r in D:
        if r[2] and lo<=r[0]<hi and fi(r[4]) and r[7]>=100:
            Tot['lost'][0]+=1; Tot['lost'][1]+=I[r[4]][0]
            for kk in(1,1.5,2,3):
                if any(last.get((kk,c,int(r[1])),-9999)>=r[0]-900 for c in('far',)): Tot[(kk,'caught')][0]+=1; Tot[(kk,'caught')][1]+=I[r[4]][0]
print('all fighters lost',Tot['lost'][:2])
for k,T in sorted(((k,T) for k,T in Tot.items() if k!='lost'),key=str): print(k,'fires',T[0],'metal',round(T[1]),'| died within 30 s',T[2],f'{100*T[2]/max(T[0],1):.0f}%','metal',round(T[3]))
