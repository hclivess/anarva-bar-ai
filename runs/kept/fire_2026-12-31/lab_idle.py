"""The grower's labs: seconds 4:00-8:00 in which it has one and nothing new comes out or is under way is not logged; counted here as builders finished 4:00-8:00 and the last `idle` of a lab with
the builder's price, beside the income later: python -I -X utf8 lab_idle.py"""
import re,glob,os,statistics as S; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); R=[];seen=set()
for d in sorted(glob.glob('runs/sim/es_*')):
    p=d+'/g00/infolog.txt'
    if not os.path.exists(p): continue
    L=open(p,encoding='utf8',errors='replace').read()
    if not re.search(r'ANV-ROLE\] f=\d+ grows',L): continue
    y={int(m[1]):float(m[2]) for m in re.finditer(r'stats f=(25200|36000) dead=\w+ team=0 [^\n]*?m_inc=([\d.]+)',L)}
    if 25200 not in y or y[25200] in seen: continue
    seen.add(y[25200]); B=sorted(int(m[2]) for m in re.finditer(r'\[ANV\] built (\S+) t=(\d+)s',L) if re.search('rectr|necro|rezbot|flea|[kca]$|peep|fav|war|pw$',m[1]) and not re.search('win$|mex$|makr$|com$',m[1]))
    T=[240]+[t for t in B if 240<=t<480]+[480]; gap=max(b-a for a,b in zip(T,T[1:]))
    I=[(int(m[1]),m[2]) for m in re.finditer(r'ANV-FAC\] f=(\d+) idle \S+ #\d+[^\n]*?\| \|? ?(\S+c[kv]=[-\d.]+)',L) if 7200<=int(m[1])<14400]
    R.append((gap,os.path.basename(d),y[25200],y.get(36000),len(I),I[:2]))
R.sort()
for n,X in(('longest gap between units 4:00-8:00, shortest third',R[:len(R)//3]),('middle',R[len(R)//3:-(len(R)//3)]),('longest third',R[-(len(R)//3):])): print(n,f'{S.median(r[0] for r in X):.0f} s, metal/s 14:00 {S.median(r[2] for r in X):.0f}, 20:00 {S.median([r[3] for r in X if r[3]]):.0f}',len(X))
for r in R[-7:]: print(r)
