# Is a building site lost as often as `frame_risk` says? Each site priced (`[frame_risk= ... won=]` in the decisions' logs) against what
# became of our buildings within 200 of it in the seconds the job would have taken: python -P -X utf8 runs/kept/frame_truth.py <until min> <run>...
# A building there died in `any` of the cases (the most a new frame could suffer), and a given building in `share` of them.
import sys,re,collections,sqlite3,os
sys.path.insert(0,'tools')
import live
static={r[0] for r in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute("select name from unitdefs where static=1")}
until=float(sys.argv[1]); T=collections.defaultdict(lambda:[0,0.0,0,0.0]); seen=set()
P=re.compile(r'(\w+)@(\d+),(\d+) v=-?[\d.]+(?: t=([\d.]+))?')
Q=re.compile(r'\[frame_risk=(\d+) met=([\d.]+) came=([\d.]+) won=([\d.]+)[^\]]*?tw=(\d) turn=(\w+)[^\]]*? here=([^\]]*)\]')
def said(h):
    if not h: return 'nobody near'
    k=[x.split('x',1) for x in h.split('+')]; n=sum(float(a) for a,_ in k)
    air=all(b in ('corshad','corbw','corvamp','armthund','armkam','corhurc','legkam','corfink') for _,b in k)
    return ('planes only' if air else 'one unit' if n<=1 else '2-3 units' if n<=3 else '4 and more')
for run in sys.argv[2:]:
    H=live.history(run); kinds=H['kinds']; snaps=H['snaps']; D=[d for d in live.track_deaths(run) if d[1]<4 and d[2] in static]
    log=f'runs/{run}/g00/infolog_all.txt'
    if not os.path.exists(log): log=f'runs/{run}/g00/infolog.txt'
    for l in open(log,encoding='utf8',errors='replace'):
        if 'frame_risk=' not in l: continue
        m=re.search(r'\bf=0*(\d+)',l)
        if not m or not 1800<=int(m[1])<=until*1800: continue
        f=int(m[1])
        for part in re.split(r' \| | ; ',l):
            a,b=P.search(part),Q.search(part)
            if not a or not b: continue
            x,z,t=int(a[2]),int(a[3]),float(a[4] or 90)
            k=(run,x//200,z//200,f//900)  # one a place and half minute
            if k in seen: continue
            s=[1 for s in snaps[min(len(snaps)-1,max(0,round(f/150)-1))] if kinds[s[0]][0]<4 and kinds[s[0]][1] in static and (s[1]-x)**2+(s[2]-z)**2<200**2]
            if not s: continue
            seen.add(k)
            dead=sum(1 for d in D if f<=d[0]<=f+t*30 and (d[3]-x)**2+(d[4]-z)**2<200**2)
            lost=1-float(b[4]); came=float(b[3])
            for g in (f'told lost {min(int(lost*4),3)*25:3d}-{min(int(lost*4),3)*25+25}%', 'came=1, near: '+said(b[7]) if came>=.99 else 'came<1', 'under a tower' if b[5]=='1' else 'there now' if b[6]=='0' else f'seconds away, class {int((float(b[6])+1).__class__(b[6]).__add__(1).__int__()).bit_length()-1:2d}' if b[6]!='inf' else 'nobody comes'):
                r=T[g]; r[0]+=1; r[1]+=lost; r[2]+=dead>0; r[3]+=min(1,dead/len(s))
print(f"{'':30s}{'sites':>6s}{'told lost':>11s}{'any died':>10s}{'a given one':>13s}")
for g,(n,l,a,sh) in sorted(T.items()): print(f'{g:30s}{n:6d}{l/n:10.0%}{a/n:10.0%}{sh/n:12.0%}')
