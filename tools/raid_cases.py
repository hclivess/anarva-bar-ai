"""Raid by raid, the open extractors of ours that fell though a stronger group of our fighters stood within 900 (`raid_met.py`): each fighter's
distance to the nearest raider and its order at 0, 5, 10, 20, 30 s, and what our hunts said of those raiders, for the extractors that fell and that held.

python -P -X utf8 tools/raid_cases.py <run> <cases shown>"""
import sys,re,io,contextlib,collections
sys.argv=['x','2','15',sys.argv[1],*sys.argv[2:]]
src=open('tools/raid_met.py',encoding='utf8').read()
with contextlib.redirect_stdout(io.StringIO()): exec(src)
r=sys.argv[3]; P,DE=TR[r]
def at(u,g):
    k=P[u][3]; i=np.searchsorted(k,g)
    return P[u][2][k[i]] if i<len(k) and k[i]-g<=60 else None
L=[l for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace') if '[ANV' in l]
fr=np.array([int(m[1]) if (m:=re.search(r'\[f=(\d+)\]',l)) else 0 for l in L])
T=watch.track(r)[0]
cs=[e for e in EV if e[1]==0 and e[8] and not e[7] and e[5]>=e[6]*1.5]
print(len(cs),'cases')
for (_,q,f,x,z,us,them,tw,fell) in cs[:int(sys.argv[4])]:
    G=[u for u in P if P[u][0] and (s:=at(u,f)) and np.hypot(s[1]-x,s[2]-z)<NEAR]; E=[u for u in P if not P[u][0] and (s:=at(u,f)) and np.hypot(s[1]-x,s[2]-z)<NEAR]
    print('== %d:%02d mex (%d,%d) us %d them %d'%(f//1800,f//30%60,x,z,us,them),[T[u][2] for u in E])
    for u in G[:7]:
        o=[]
        for sec in(0,5,10,20,30):
            s=at(u,f+sec*30); e=[w for v in E if (w:=at(v,f+sec*30))]
            o.append('dead' if not s else '%d%s'%(min([np.hypot(s[1]-w[1],s[2]-w[2]) for w in e] or [-1]),'/%s'%s[4]))
        i,j=np.searchsorted(fr,f-300),np.searchsorted(fr,f+600)
        tags=collections.Counter(re.search(r'\[(ANV[-\w]*)\]',l)[1] for l in L[i:j] if re.search(r'(#|u=|\b)%d\b'%u,l.split('] ',3)[-1]))
        print('  ',T[u][2],'t%s'%T[u][1],'reach',D[T[u][2]][1],' '.join(o),dict(tags.most_common(4)))
print('#### HUNT')
def hunts(only):
    W=collections.Counter(); ex=[]
    for (_,q,f,x,z,us,them,tw,fell) in EV:
        if q or tw or us<them*1.5 or fell!=only: continue
        E={str(u) for u in P if not P[u][0] and (s:=at(u,f)) and np.hypot(s[1]-x,s[2]-z)<NEAR}
        i,j=np.searchsorted(fr,f-300),np.searchsorted(fr,f+900); k=collections.Counter()
        for l in L[i:j]:
            m=re.search(r'\[ANV-HUNT\] f=\d+ (.*?)(corak|cor\w+|arm\w+) #(\d+) (.*)',l)
            if m and m[3] in E:
                w=re.sub(r'at \S+','',re.sub(r'[-\d.]+','N',(m[1]+m[4])))[:46]; k[w]+=1
                if only and len(ex)<14 and w not in [e[0] for e in ex]: ex.append((w,'%d:%02d '%(f//1800,f//30%60)+l.split('[ANV-HUNT]')[1][:230].strip()))
        W['raids']+=1
        if not k: W['no HUNT line']+=1
        for w in k: W[w]+=1
    return W,ex
for only in(True,False):
    W,ex=hunts(only); print('FELL' if only else 'HELD',W.most_common(12))
    for e in ex: print('   ',e[1])
