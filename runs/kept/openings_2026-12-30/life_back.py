import re,os,collections,sys,math
sys.path.insert(0,'tools')
import watch
CON=re.compile(r'(armck|armcv|armca|armch|armcsa|corck|corcv|corca|corch|corcsa|cormuskrat|armbeaver|legck|legcv|legca|legch|legotter)$')
rows=[]
for n in (231,232,233,234,235,236,238,239,240,241,242,244):
    r=f'v1a{n}'
    if not os.path.exists(f'runs/{r}/g00/infolog.txt'): continue
    try: U,D=watch.track(r)[:2]
    except Exception: continue
    end=max(d[0] for d in D)/30; dead=collections.defaultdict(list)
    for d in D: dead[str(d[1])].append(d[0]/30)
    L=[]
    for i,(o,tm,k,p) in U.items():
        if o and CON.match(k) and p:
            b=p[0][0]/30; uid=str(i[0] if isinstance(i,tuple) else i); q=[x for x in dead.get(uid,[]) if x>=b]
            L.append((k.endswith('ca'),b,min(q) if q else None))
    for a,b,e in L:
        if b+300>end and e is None: continue
        S=sum(min(b,e2 or 1e9)-b2 for a2,b2,e2 in L if a2==a and b2<b); K=sum(1 for a2,b2,e2 in L if a2==a and e2 and e2<b)
        S2=sum(min(b,e2 or 1e9)-b2 for a2,b2,e2 in L if b2<b); K2=sum(1 for a2,b2,e2 in L if e2 and e2<b)
        rows.append((a,b,1 if e and e-b<=300 else 0,S,K,S2,K2))
P=lambda L:1-math.exp(-300/max(L,1))
H=lambda b:1650
M={'now':lambda x:1e9 if not x[4] else x[3]/x[4]}
for h in(400,800,1650): M[f'one more, h={h}']=lambda x,h=h:(x[3]+h)/(x[4]+1)
for g,nm in((True,'air'),(False,'ground')):
    for lo,hi in((0,180),(180,360),(360,600),(600,1500),(0,1500)):
        v=[x for x in rows if x[0]==g and lo<=x[1]<hi]
        if not v: continue
        out=[]
        for k,f in M.items():
            ps=[min(max(P(f(x)),.01),.99) for x in v]
            ll=-sum(math.log(p if x[2] else 1-p) for p,x in zip(ps,v))/len(v)
            out.append(f'{k}: {100*sum(ps)/len(ps):.0f}% ({ll:.2f})')
        print(nm,f'{lo//60}-{hi//60}min n={len(v)} died in 5 min {100*sum(x[2] for x in v)/len(v):.0f}% |',' | '.join(out))
