"""Extractors and constructors each side lost by 15:00, by whom, and the extractors standing (4v4: teams 0-3 are ours).

python -P -X utf8 tools/ext_lost.py <run,run>"""
import sys,collections; sys.path.insert(0,'tools')
import fights,watch
D=fights.defs(); T=15*1800; M=lambda n:n.endswith('mex') or n.endswith('moho')
for r in sys.argv[1].split(','):
    u,ds,last,_=watch.track(r)
    o=[]
    for side in (1,0):
        k=[d for d in ds if d[0]<=T and bool(d[2])==bool(side) and M(d[4])]; c=[d for d in ds if d[0]<=T and bool(d[2])==bool(side) and d[4] in D and D[d[4]][5] and D[d[4]][0]<700 and not D[d[4]][3]]
        o.append('%s: extractors %d (by %s), constructors %d'%('ours lost' if side else 'theirs lost',len(k),', '.join(f'{a} {b}' for a,b in collections.Counter(str(d[-1]) for d in k).most_common(5)),len(c)))
    S=collections.defaultdict(lambda:[0,0]); f=None
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.split('\t')
        if len(p)==1:
            try:f=int(p[0])
            except: pass
        elif f in(5*1800,8*1800,10*1800,15*1800) and M(p[1]) and int(p[6])==100: S[f//1800][0 if int(p[0])<4 else 1]+=1
    print(r,' | '.join(o),'| standing ours/theirs',{k:tuple(v) for k,v in S.items()})
