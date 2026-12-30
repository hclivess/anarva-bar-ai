# extractor trips dropped on the way with no foe: the plan's reason at the new pick, how far the walk had come, the value left v the new job's
import re,sys,collections,statistics as S
PICK=re.compile(r'\[ANV-PICK\] f=(\d+) u=(\d+).*?nosite=\S* \| (\w+):(\w*)@(-?\d+),(-?\d+) v=(-?[\d.]+) t=(\d+)')
tot=collections.Counter(); ex={}
for g in sys.argv[1:]:
    P=collections.defaultdict(list); why=collections.defaultdict(list); safe=collections.defaultdict(list); built=[]
    for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
        m=re.search(r'ANV-PLAN\] f=(\d+) u=(\d+) (stale: |replanned|next as planned|.{0,60})(.*)',l)
        if m: why[int(m[2])].append((int(m[1]),(m[3]+m[4])[:170])); continue
        m=re.search(r'ANV-SAFE\] f=(\d+) \w+ #(\d+) leave',l)
        if m: safe[int(m[2])].append(int(m[1])); continue
        m=PICK.search(l)
        if m: P[int(m[2])].append((int(m[1]),m[3],int(m[5]),int(m[6]),float(m[7]),int(m[8])))
    for u,v in P.items():
        for a,b in zip(v,v[1:]):
            if a[1]!='mex' or not 3600<=a[0]<27000: continue
            if (a[2]-b[2])**2+(a[3]-b[3])**2<100**2 and b[1]=='mex': continue
            s=(b[0]-a[0])/30
            if s>=0.8*a[5] or any(a[0]<=x<=b[0] for x in safe[u]): continue
            w=[y for f,y in why[u] if abs(f-b[0])<=2]
            r=re.sub(r'[-\d.]+','#',' / '.join(w) or 'no plan line')
            r=re.sub(r'\(.*?\)|@#,#|v=#.*|, made at.*|\w*mex\w*@?','',r)[:70]
            tot[r]+=1; ex.setdefault(r,(g,u,b[0],round(s),a[5],a[4],b[1],b[4],(w or [''])[0][:150]))
print(sum(tot.values()))
for r,n in tot.most_common(12): print(n,r,'|',ex[r])
