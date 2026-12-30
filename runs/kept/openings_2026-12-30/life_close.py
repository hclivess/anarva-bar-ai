import re,os,collections,sys
sys.path.insert(0,'tools')
import watch
t=lambda s:'%d:%02d'%(s//60,s%60)
CON=re.compile(r'(armck|armcv|armca|armch|armcsa|corck|corcv|corca|corch|corcsa|cormuskrat|armbeaver|legck|legcv|legca|legch|legotter)$')
A=collections.defaultdict(list)
for n in (231,232,233,234,235,236,238,239,240,241,242,244):
    r=f'v1a{n}'; p=f'runs/{r}/g00/infolog.txt'
    if not os.path.exists(p): continue
    try: U,D=watch.track(r)[:2]
    except Exception: continue
    end=max(d[0] for d in D)
    dead=collections.defaultdict(list)
    for d in D: dead[str(d[1])].append(d[0])
    said=[]
    for l in open(p,errors='replace'):
        if '[ANV-FAC]' not in l or ' next ' not in l and ' execute ' not in l: continue
        m=re.search(r'\[ANV-FAC\] f=(\d+) \S+ (\w+) ',l)
        if not m or not CON.match(m[2]): continue
        k=re.search(r'\| .*?'+m[2]+r'=[^|]*?life=(\w+)',l); T=re.search(r'@t(\d)',l)
        if k and T: said.append((int(m[1])//30,T[1],m[2],k[1]))
    born=collections.defaultdict(list)
    for i,(o,tm,k,p2) in U.items():
        if o and CON.match(k) and p2:
            b=p2[0][0]; uid=str(i[0] if isinstance(i,tuple) else i)
            q=[x for x in dead.get(uid,[]) if x>=b]
            e=min(q) if q else None
            A['air' if re.search('ca$',k) else 'ground'].append((b/30,(e-b)/30 if e else None,(end-b)/30))
    for s,T,k,lf in said: A['say_'+('air' if k.endswith('ca') else 'ground')].append((s,None if lf=='inf' else float(lf)))
for g in('air','ground'):
    for lo,hi in((0,180),(180,360),(360,600),(600,1200)):
        v=[x for x in A[g] if lo<=x[0]<hi]; s=[x[1] for x in A['say_'+g] if lo<=x[0]<hi]
        if not v: continue
        def dead_by(T): 
            z=[x for x in v if x[2]>=T or x[1] is not None]; return 100*sum(1 for x in z if x[1] is not None and x[1]<=T)/max(1,len(z))
        fin=sorted(x for x in s if x is not None)
        print(g,f'{lo//60}-{hi//60} min: made {len(v)}, dead within 2/5/10 min {dead_by(120):.0f}/{dead_by(300):.0f}/{dead_by(600):.0f} % | picks {len(s)}, life told inf {100*sum(1 for x in s if x is None)/max(1,len(s)):.0f} %, else median s',fin[len(fin)//2] if fin else '-')
