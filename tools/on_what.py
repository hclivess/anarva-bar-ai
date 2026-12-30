"""What a player's fighters are on, by 3 minutes, from the looks for an attack that found none (`[ANV-RAIDP] none: ... away=`).

python -I -X utf8 tools/on_what.py <run> ..."""
import re,sys,collections
for r in sys.argv[1:]:
    S=collections.defaultdict(lambda:[0]*9)
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if 'ANV-RAIDP] f=' not in l: continue
        m=re.search(r'\] f=(\d+) none: free=(\d+).*pool=(\d+)\+\d+ away=(\d+)\((\d+)/(\d+)/(\d+)/(\d+)/(\d+)/(\d+)\)',l)
        if not m: continue
        v=S[int(m[1])//5400]; v[0]+=1
        for i in range(8): v[i+1]+=int(m[i+3])
    print(r)
    for b in sorted(S)[:7]:
        v=S[b]; n=max(v[1],1); print('  %2d-%2d min, %3d looks, fighters a player %5.1f: at rest %3.0f%% | mend %.0f%% hunt %.0f%% attack %.0f%% lent to ally %.0f%% escort %.0f%% other %.0f%%'%(b*3,b*3+3,v[0],v[1]/v[0],100*(v[1]-v[2])/n,*[100*x/n for x in v[3:9]]))
