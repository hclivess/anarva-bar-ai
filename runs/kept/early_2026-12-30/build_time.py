# a building's told seconds (t= of [ANV-GO]) against the true ones, order to finished (recorder: place and percent built), by kind; and how many frames of its kind stood unfinished a player
import re,sys,collections,statistics as S
g=sys.argv[1]; F=collections.defaultdict(dict); f=None; seen={}
for l in open(f'runs/{g}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
    c=l.rstrip('\n').split('\t')
    if len(c)==1 and c[0].strip().isdigit(): f=int(c[0]); continue
    if f is None or len(c)<7 or not c[0].isdigit() or int(c[0])>3: continue
    k=(c[1],round(float(c[3])/16),round(float(c[4])/16)); p=float(c[6]) if c[6].replace('.','').isdigit() else None
    if p is None: continue
    s=seen.setdefault(k,[f,None,0]); 
    if p>=100 and s[1] is None: s[1]=f
    s[2]=f
G=[]; n=collections.Counter()
for l in open(f'runs/{g}/g00/infolog.txt',errors='replace'):
    m=re.search(r'ANV-GO\] f=(\d+) u=(\d+) (\w+)@(-?\d+),(-?\d+) v=(\S+) t=([\d.]+)',l)
    if m: G.append((int(m[1]),m[3],int(m[4]),int(m[5]),float(m[7])))
R=collections.defaultdict(list)
for a,k,x,z,t in G:
    n[k]+=1
    c=[s for (kk,i,j),s in seen.items() if kk==k and abs(i-x/16)<=1 and abs(j-z/16)<=1 and s[1] and s[1]>=a and s[0]>=a-150]
    if c:
        s=min(c,key=lambda s:s[1]); R[k].append((t,(s[1]-a)/30,(s[1]-s[0])/30))
print(g,'kind: orders, finished | told s, true s (medians) | begun to done | true over told, median')
for k,v in sorted(R.items(),key=lambda x:-len(x[1])):
    if len(v)>=4: print(f'{k:11} {n[k]:3} {len(v):3} | {S.median(x[0] for x in v):4.0f} {S.median(x[1] for x in v):4.0f} | {S.median(x[2] for x in v):4.0f} | {S.median(x[1]/max(x[0],1) for x in v):.1f}')
