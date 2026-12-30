"""Why extractors stand still: per player and 5 minutes, the extractors built, upgraded and lost, the constructors finished and lost, what jobs the
builders were given (`[ANV-PICK]`, the first job of each line), and the best extractor job each line turned down with its value.

python -P -X utf8 tools/mex_still.py <infolog> [team ...]"""
import re,sys,collections
T=sys.argv[2:] or list('4567')
W=collections.defaultdict(collections.Counter); J=collections.defaultdict(collections.Counter); L={}
for l in open(sys.argv[1],errors='replace'):
    t=re.search(r'@t(\d+)\s*$',l)
    if not t or t[1] not in T: continue
    m=re.search(r'\[ANV\] (built|lost) (\w+) t=(\d+)s',l)
    if m:
        n=m[2]; c='adv' if n.endswith('moho') else 'mex' if n.endswith('mex') else 'con' if re.match(r'(arm|cor|leg)a?c[kvas]$',n) else None
        if c: W[(t[1],int(m[3])//300*5)][m[1]+' '+c]+=1
        continue
    m=re.search(r'\[ANV-PICK\] f=(\d+) u=(\d+).*?nosite=(\S*) \| (\w+):(\w*)@(\S+) v=(-?[\d.]+)',l)
    if m:
        k=(t[1],int(m[1])//9000*5); J[k][m[4]]+=1; L.setdefault(k,[]).append(l)
for k in sorted(W,key=lambda k:(k[0],k[1])): print('t%s %2d-%2d min'%(k[0],k[1],k[1]+5),dict(W[k]),'| jobs',dict(J[k].most_common(8)))
