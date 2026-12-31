# at each search for an attack that found none: how many were free of how many, who had the others, and what the largest target needed
import re,sys,collections,statistics as s
r,lo,hi=sys.argv[1],int(sys.argv[2])*1800,int(sys.argv[3])*1800
R=[];W=collections.Counter()
for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'RAIDP\] f=(\d+) none: free=(\d+) .*pool=(\d+)\+(\d+) away=(\d+)\(([\d/]+)\) bound=(\d+) foe=(\d+) beaten=(\d+); largest=(\d+) in (\d+) at \((-?\d+),(-?\d+)\): (.*?)(?: @t(\d))?\s*$',l)
    if m and lo<=int(m[1])<hi:
        R.append(m); W[re.sub(r'\d+','#',m[14])[:60]]+=1
g=lambda i:[int(m[i]) for m in R]
print(r,'searches',len(R),'free median',s.median(g(2)),'own',s.median(g(3)),'allies',s.median(g(4)),'away',s.median(g(5)),'foe',s.median(g(8)),'bound',s.median(g(7)))
aw=[list(map(int,m[6].split('/'))) for m in R]; print('away mend/hunt/goal/lent/escort/rest mean',[round(s.mean(a[i] for a in aw)) for i in range(6)])
print(W.most_common(6)); X=[(int(a),int(b)) for m in R for a,b in re.findall(r'us=(\d+) them=(\d+)',m[14])]
if X: print('us/them known',len(X),'median',s.median(a for a,_ in X),s.median(b for _,b in X))
