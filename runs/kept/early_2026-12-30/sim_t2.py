# memory 4v4s: advanced plants, constructors, extractors, tier 2 fighters built by all four players (their four logs), and the median seconds of an upgrade's order to its end
import re,sys,sqlite3,collections,statistics as S,os
C={r[0]:r[1:] for r in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,builder,armed,static,tl from unitdefs')}
for d in sys.argv[1:]:
    n=collections.Counter(); W=[]
    for x in('','_t1','_t2','_t3'):
        p=f'runs/sim/{d}/g00/infolog{x}.txt'
        if not os.path.exists(p): continue
        G=[]
        for l in open(p,errors='replace'):
            m=re.search(r'\[ANV\] built (\w+) t=(\d+)s',l)
            if m and m[1] in C:
                c=C[m[1]]; k=m[1]
                if re.search('moho$',k):
                    n['upgrades']+=1
                    if G: W.append(int(m[2])-min(G,key=lambda g:abs(int(m[2])-g-60))) 
                elif re.search(r'^(arm|cor|leg)a(vp|lab|ap|sy)$',k): n['adv plants']+=1
                elif c[1] and not c[3] and (c[4] or 1)>=2: n['adv constructors']+=1
                elif c[2] and not c[3] and not k.endswith('com'): n['T2 fighters metal' if (c[4] or 1)>=2 else 'T1 fighters metal']+=c[0]
                elif re.search('mex$',k): n['extractors']+=1
            m=re.search(r'ANV-GO\] f=(\d+) u=\d+ \w+moho@',l)
            if m: G.append(int(m[1])//30)
    print(d,{k:round(v) for k,v in sorted(n.items())})
