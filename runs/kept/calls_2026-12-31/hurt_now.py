# does the damage being done to buildings at a place tell what then falls there? from the tapes of all four of ours: worth x health taken within 900 in the last S seconds, per call for help told
import re,sys,sqlite3,math,bisect; sys.path.insert(0,'tools'); import watch
C={n:(m+e/70,s or f) for n,m,e,f,s in sqlite3.connect('runs/replays_deep.db').execute('select name,cost_m,cost_e,factory,static from unitdefs')}
Q=re.compile(r'D (\d+) (Unit_getDef|Unit_getPos|Unit_getMaxHealth|UnitDef_getName) (\d+)\s*$')
for r in sys.argv[1:]:
    U0=watch.track(r)[0]; H=[]; A=[]; K3={}
    for t in range(4):
        q={}; a={}; f=0; ev=[]; own=set()
        for l in open(f'runs/{r}/g00/tape_{t}.txt',encoding='utf8',errors='replace'):
            c=l[0]
            if c=='D':
                m=Q.match(l)
                if m: q[m[1]]=(m[2],m[3])
            elif c=='K':
                p=l.split(' ',3)
                if p[1] in q and q[p[1]] not in a: a[q[p[1]]]=p[3].strip()
            elif c=='F': f=int(l[2:])
            elif l.startswith('E 9 '): p=l.split(); ev.append((f,p[2],float(p[4]))); K3[(f,p[2],float(p[4]))]=p[3]
        names={k[1]:v for k,v in a.items() if k[0]=='UnitDef_getName'}
        if t==0: print(r,'names',list(names.items())[:2],'events',len(ev))
        for f,v,d in ev:
            k=a.get(('Unit_getDef',v)); n=names.get(k[1:]) if k else None
            n=n and n[1:]
            if n not in C or not C[n][1]: continue
            pos=a.get(('Unit_getPos',v)); mx=a.get(('Unit_getMaxHealth',v))
            if pos and mx: p=[float(x) for x in re.findall(r'-?[\d.]+(?:e-?\d+)?',pos[1:])]; A.append((f,p3)) if (p3:=K3.get((f,v,d))) else None; H.append((f,p[0],p[2],C[n][0]*d/float(re.findall(r'[\d.]+',mx)[0])))
    kd={str(k):C.get(u[2],(0,1))[0] for k,u in U0.items() if not u[0]}; first={}
    for f,x in sorted(A): first.setdefault(x,f)
    HI=sorted((f,kd.get(x,0)) for x,f in first.items())
    H.sort(); hf=[h[0] for h in H]; U,D=watch.track(r)[:2]
    B=[x for x in D if x[2] and x[4] in C and C[x[4]][1] and x[7]>=100]; S=[]
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'RAIDP\] f=(\d+) home n=\d+ at=\((-?\d+),(-?\d+)\) .*? now=(\d+)s .*saved=(-?\d+) kills=(\d+) cost=(\d+)',l)
        if not m: continue
        f,x,z,now,sv,k,c=map(float,m.groups()); s=dict(told=sv,cost=c,kills=k,late=sum(C[b[4]][0] for b in B if f+30*now<=b[0]<=f+30*now+3600 and math.hypot(b[5]-x,b[6]-z)<=900),fell=sum(C[b[4]][0] for b in B if f<=b[0]<=f+1800 and math.hypot(b[5]-x,b[6]-z)<=900))
        s['before30']=sum(C[b[4]][0] for b in B if f-900<=b[0]<f and math.hypot(b[5]-x,b[6]-z)<=900)
        for sec in(5,10,30): s[f'hurt{sec}']=sum(h[3] for h in H[bisect.bisect_left(hf,f-30*sec):bisect.bisect_right(hf,f)] if math.hypot(h[1]-x,h[2]-z)<=900)
        came=sum(w for g,w in HI if g<=f); raz=sum(C[b[4]][0] for b in B if b[0]<=f); s['rate']=raz/came if came else 0; S.append(s)
    R=dict(all=lambda s:True, told_alone=lambda s:s['told']>s['cost'], hit=lambda s:s['hurt10']>0,
      hit_rate60=lambda s:6*s['hurt10']>s['cost'], hit_rate120=lambda s:12*s['hurt10']>s['cost'], own_rate=lambda s:s['hurt10']>0 and s['rate']*s['kills']>s['cost'], own_rate_kills=lambda s:s['hurt10']>0 and (1+s['rate'])*s['kills']>s['cost'], hit_rate300=lambda s:30*s['hurt10']>s['cost'],
      hit_and_kills=lambda s:s['hurt10']>0 and s['kills']+s['told']>s['cost'], rate60_kills=lambda s:s['kills']/4+6*s['hurt10']>s['cost'])
    print('  rate at the calls',[round(s['rate'],2) for s in S[::max(1,len(S)//8)]])
    print(r,'fell from arrival on, 120 s, and in the 60 s after the call:')
    for k,w in R.items():
        q=[s for s in S if w(s)]; c=sum(s['cost'] for s in q); l=sum(s['late'] for s in q)
        print(f"  {k:14} calls {len(q):3} cost {c:7.0f} late {l:7.0f} ({100*l/max(1,sum(s['late'] for s in S)):.0f}%) per cost {l/max(1,c):.2f} fell60 {100*sum(s['fell'] for s in q)/max(1,sum(s['fell'] for s in S)):.0f}% median now {sorted(-s['now'] if 'now' in s else 0 for s in q)[len(q)//2] if q else 0}")
