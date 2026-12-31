"""Metal in armed buildings, and the share of a side's other buildings that stand within the reach of one of its own, by minute."""
import sys,sqlite3,math
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={n:(m,a,r,s,t) for n,m,a,r,s,t in c.execute('select name,cost_m,armed,range,speed,air from unitdefs')}
for run in sys.argv[1:]:
    want={M*1800:M for M in(10,15,20,25)}; f=None; B={}; done=set()
    def out(M):
        r=[]
        for me in(True,False):
            q=[b for b in B if (b[0]<4)==me and b[1] in U and not U[b[1]][3]]
            tw=[b for b in q if U[b[1]][1] and U[b[1]][2] and 0<U[b[1]][2]<3000]; ot=[b for b in q if not U[b[1]][1]]
            cov=sum(any(math.hypot(b[2]-t[2],b[3]-t[3])<=U[t[1]][2] for t in tw) for b in ot)
            r.append(f"{'ours' if me else 'theirs'} {len(tw)} towers {sum(U[t[1]][0] for t in tw):.0f} metal, cover {100*cov/max(len(ot),1):.0f}% of {len(ot)}")
        print(' ',M,'min',' | '.join(r))
    B=[]; 
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)<6:
            if f is not None:
                for w,M in want.items():
                    if M not in done and f>=w and B: done.add(M); print(run) if len(done)==1 else None; out(M)
            d=''.join(ch for ch in l if ch.isdigit())
            f=int(d) if d else f; B=[]
            continue
        try: B.append((int(p[0]),p[1] if p[1] in U else p[2],float(p[3]),float(p[4]))) if float(p[6])>=100 else None
        except (ValueError,IndexError): pass
