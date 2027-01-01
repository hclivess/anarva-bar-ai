"""The grower's metal a second at 14:00 and 20:00 by what it had built by 8:00: an Aircraft Plant, a Metal Storage, extractors, constructors (all es_* practice games with a grower)"""
import re,glob,os,statistics as S; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..'))
R=[]
for d in sorted(glob.glob('runs/sim/es_*')):
    p=d+'/g00/infolog.txt'
    if not os.path.exists(p): continue
    L=open(p,encoding='utf8',errors='replace').read()
    if not re.search(r'ANV-ROLE\] f=\d+ grows',L): continue
    i={}
    for m in re.finditer(r'stats f=(25200|36000) dead=\w+ team=0 [^\n]*?m_inc=([\d.]+)',L): i[int(m[1])]=float(m[2])
    if 25200 not in i: continue
    B=[(int(m[2]),m[1]) for m in re.finditer(r'\[ANV\] built (\S+) t=(\d+)s',L)]
    n=lambda k,t:sum(1 for s,c in B if s<t and re.fullmatch(k,c))
    ap=min((s for s,c in B if re.fullmatch('(arm|cor|leg)ap',c)),default=None)
    R.append((os.path.basename(d),ap,n('...mstor',480),n('(arm|cor|leg)(a?mex|mext15)',480),n('(arm|cor)ck|legck',480),n('...ca',480),i[25200],i.get(36000)))
for r in R: print(*r)
for name,f in(('Aircraft Plant by 8:00',lambda r:r[1] and r[1]<480),('later or never',lambda r:not(r[1] and r[1]<480)),('Metal Storage by 8:00',lambda r:r[2]>0),('none',lambda r:r[2]==0)):
    X=[r for r in R if f(r)]
    if X: print(f'{name}: {len(X)} games, metal/s at 14:00 median {S.median(r[6] for r in X):.0f}, at 20:00 {S.median([r[7] for r in X if r[7]] or [0]):.0f}')
