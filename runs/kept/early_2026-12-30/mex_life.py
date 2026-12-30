# extractors: seconds a builder's price said it would stand (kept=) against the seconds it stood, by when it was built. Every price read, taken or refused, v the first extractor standing on that spot after
import re,os,sys,collections,statistics as S
sys.path.insert(0,'tools'); import watch
MEX=re.compile(r'^(arm|cor|leg)mex')
def game(g):
    p=f'runs/{g}/g00/infolog.txt'
    units,deaths,*_=watch.track(g)
    end=max(u[-1][0] for *_,u in units.values() if u) if units else 0
    # extractors from the building looks: (team,x,z) -> first look finished, last look
    seen={}; fr=0
    for l in open(f'runs/{g}/g00/LuaUI/Config/live_units_hist.txt',errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)==1 and c[0].strip().isdigit(): fr=int(c[0]); continue
        if len(c)>6 and MEX.match(c[1]) and c[6]=='100':
            k=(int(c[0]),round(float(c[3])/48),round(float(c[4])/48)); v=seen.setdefault(k,[])
            if v and fr-v[-1][1]<=320: v[-1][1]=fr
            else: v.append([fr,fr])
    told=[]
    for l in open(p,errors='replace'):
        if 'ANV-PICK] f=' not in l: continue
        f=int(re.search(r'ANV-PICK\] f=(\d+)',l)[1]); 
        if f>18000: break
        t=re.search(r'@t(\d)',l); t=int(t[1]) if t else 0
        for m in re.finditer(r'mex:\w+mex@(\d+),(\d+) v=(\S+) .*?kept=(-?\d+)/(\d+) .*?held=([\d.]+).*?(?:rh=(\S+))',l):
            told.append((f,t,round(int(m[1])/48),round(int(m[2])/48),float(m[3]),float(m[4]),float(m[5]),float(m[6])))
    return seen,told,fr
rows=[]; lives=collections.defaultdict(list)
for g in sys.argv[1:]:
    try: seen,told,end=game(g)
    except Exception as e: print(g,repr(e)[:80]); continue
    n=int(g[3:]); 
    for k,v in seen.items():
        if k[0]<4 and (k[0]==0 or '4v4' in os.environ.get('F','')):
            for a,b in v:
                if a<=9000: lives[a//1800].append(((b-a)/30, b>=end-320))
    for f,t,x,z,v,kept,h,held in told:
        for (tt,a,b),L in seen.items():
            if tt==t and abs(a-x)<=1 and abs(b-z)<=1:
                q=[w for w in L if 0<=w[0]-f<=3600]
                if q: rows.append((g,t,x,z,f,v,kept,h,held,(q[0][1]-q[0][0])/30,q[0][1]>=end-320,q[0][0]))
print('built in minute: n, median life s, still standing at the end'); 
for m in sorted(lives): print(m,len(lives[m]),round(S.median(a for a,_ in lives[m])),sum(b for _,b in lives[m]))
# one row a spot and standing: the last price before it stood
last={}
for r in rows: last[(r[0],r[1],r[2],r[3],r[11])]=r
R=list(last.values()); print(len(R),'prices closed; by held told: n, median kept told / of h, median stood (capped at h)')
for lo,hi in((-1,.05),(.05,.5),(.5,.95),(.95,2)):
    q=[r for r in R if lo<r[8]<=hi]
    if q: print(f'held {lo}-{hi}',len(q),round(S.median(r[6] for r in q)),round(S.median(r[7] for r in q)),'| stood',round(S.median(min(r[9],r[7]) for r in q)),'| priced below 0:',sum(r[5]<0 for r in q))
