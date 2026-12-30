# finished extractors (basic + advanced) of each side at some minutes, spots of the map, and spots free that are nearer our starts than theirs
import re,sys,collections
MEX=re.compile(r'^(arm|cor|leg)(mex|mext15|amex|uwmex|exploiter)'); ADV=re.compile(r'^(arm|cor|leg)(moho|uwmme|mohoconf|mohobp)')
for g in sys.argv[1:]:
    snap={};fr=0;pos=set()
    for l in open(f'runs/{g}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)==1 and c[0].strip().isdigit(): fr=int(c[0]); continue
        if len(c)>6 and c[6]=='100':
            k='m' if MEX.match(c[1]) else 'M' if ADV.match(c[1]) else 'c' if re.match(r'(arm|cor|leg)com$',c[1]) else None
            if k in('m','M'): pos.add((round(float(c[3])/64),round(float(c[4])/64))); snap.setdefault(fr,[]).append((int(c[0]),k,float(c[3]),float(c[4])))
    out=[]
    for m in(2,3,5,8,10,14):
        fs=[f for f in snap if f<=m*1800]
        if not fs or max(snap)<m*1800-400: continue
        s=snap[max(fs)]; n=lambda side,k:sum((t<4)==side and q==k for t,q,*_ in s)
        out.append(f"{m}: {n(1,'m')}+{n(1,'M')} v {n(0,'m')}+{n(0,'M')}")
    print(g,'spots ever used',len(pos),'|','  '.join(out))
