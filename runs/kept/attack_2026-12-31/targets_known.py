"""Per game, 3-min spans: enemy buildings a player knew when looking for a goal ([ANV-RAIDP] none lines: buildings= + extractors= + towers=, median and share of looks with none known), its free fighters, parties sent (n of N), and the true number of enemy buildings standing. args: runs"""
import re,sys,collections
for run in sys.argv[1:]:
    K=collections.defaultdict(list); S=collections.defaultdict(list); B={}; f=0
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<6:
            if q[0].strip().isdigit(): f=int(q[0]); B[f]=0
            if f>28800: break
        elif int(q[0])>3 and len(q)>6 and q[6]=='100' and re.search(r'(mex|moho|solar|advsol|win|tide|fus|lab|vp|ap|hp|sy|nanotc|makr|econv|stor|llt|lht|hlt|rad|rl)$',q[1]): B[f]+=1
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-RAIDP\] f=0*(\d+) none.*?free=(\d+) towers=(\d+) buildings=(\d+) extractors=(\d+)',l)
        if m and int(m[1])<28800: g=[int(x) for x in m.groups()]; K[g[0]//5400].append((sum(g[2:]),g[1]))
        m=re.search(r'\[ANV-RAIDP\] f=0*(\d+) sent n=(\d+) of (\d+)',l)
        if m and int(m[1])<28800: S[int(m[1])//5400].append((int(m[2]),int(m[3])))
    med=lambda v:sorted(v)[len(v)//2] if v else 0
    print(run,' | '.join(f"{b*3}-{b*3+3}m known {med([x[0] for x in K[b]])} (none {100*sum(x[0]==0 for x in K[b])//max(len(K[b]),1)}%) true {B[min(B,key=lambda x:abs(x-b*5400-2700))]} free {med([x[1] for x in K[b]])} sent {len(S[b])} of {med([x[0] for x in S[b]])}/{med([x[1] for x in S[b]])}" for b in range(1,8)))
