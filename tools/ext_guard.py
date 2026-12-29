"""How many of each side's extractors stand in reach of an armed tower of their own at 5, 8, 10 and 15 minutes, and the towers' metal (4v4: teams 0-3 are ours).

python -P -X utf8 tools/ext_guard.py <run,run>"""
import sys,collections,math; sys.path.insert(0,'tools')
import fights
D=fights.defs(); M=lambda n:n.endswith('mex') or n.endswith('moho')
for r in sys.argv[1].split(','):
    f=None; B=collections.defaultdict(list)
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.split('\t')
        if len(p)==1:
            try:f=int(p[0])
            except: pass
        elif f in(5*1800,8*1800,10*1800,15*1800) and p[1] in D and int(p[6])==100: B[f//1800].append((0 if int(p[0])<4 else 1,p[1],float(p[3]),float(p[4])))
    o=[]
    for m,U in sorted(B.items()):
        x=[]
        for s in (0,1):
            tw=[(a,b,D[n][1],D[n][0]) for q,n,a,b in U if q==s and D[n][3] and D[n][4] and D[n][1]>0]; me=[(a,b) for q,n,a,b in U if q==s and M(n)]
            g=sum(any(math.hypot(a-c,b-d)<=rr for c,d,rr,_ in tw) for a,b in me)
            x.append('%d towers %d metal, guard %d of %d'%(len(tw),sum(t[3] for t in tw),g,len(me)))
        o.append(f'{m}:00 ours {x[0]} / theirs {x[1]}')
    print(r,' | '.join(o))
