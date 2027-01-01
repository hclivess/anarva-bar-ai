"""What goes with the grower's metal/s at 20:00 over all es_* games with a grower (rank correlation; each different game once; noise at 37 games: about +-0.33 for one look,
more when many are looked at): python -P -X utf8 eco_goes_with.py"""
import re,glob,os,sys,statistics as S,collections,pickle; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); R=[];seen=set()
for d in sorted(glob.glob('runs/sim/es_*')):
    p=d+'/g00/infolog.txt'
    if not os.path.exists(p): continue
    L=open(p,encoding='utf8',errors='replace').read()
    if not re.search(r'ANV-ROLE\] f=\d+ grows',L): continue
    st={}
    for m in re.finditer(r'stats f=(\d+) dead=\w+ team=(\d) units=(\d+) army_m=(\d+) static_m=(\d+) m_inc=([\d.]+) e_inc=(\d+) m=(\d+)/\d+ e=(\d+)/(\d+) killed_m=(\d+) lost_m=(\d+)',L):
        st[(int(m[1])//1800,int(m[2]))]=[float(x) for x in m.groups()[3:]]
    if (20,0) not in st: continue
    y=st[(20,0)][2]; key=(y,st[(14,0)][2] if (14,0) in st else 0)
    if key in seen: continue
    seen.add(key); B=[(int(m[2]),m[1]) for m in re.finditer(r'\[ANV\] built (\S+) t=(\d+)s',L)]
    n=lambda pat,t:sum(1 for s,k in B if s<t*60 and re.search(pat,k))
    r={'y':y,'name':os.path.basename(d)}
    for t in (8,12,16):
        if (t,0) not in st: continue
        a=st[(t,0)]; r.update({f'metal/s {t}':a[2],f'energy/s {t}':a[3],f'grower lost by {t}':a[-1],f'guards army {t}':sum(st[(t,k)][0] for k in(1,2,3) if (t,k) in st),f'guards lost by {t}':sum(st[(t,k)][-1] for k in(1,2,3) if (t,k) in st),f'guards metal/s {t}':sum(st[(t,k)][2] for k in(1,2,3) if (t,k) in st)})
        r.update({f'extractors built by {t}':n('a?mex|mext15',t),f'advanced extractors by {t}':n('moho',t),f'constructors by {t}':n('^(arm|cor|leg)a?c[kvas]$',t),f'turrets by {t}':n('nanotc',t),f'towers by {t}':n('llt|hlt|guard|beamer|rl$|claw|dl$',t),f'wind+solar by {t}':n('win$|solar|advsol|tide',t),f'reactors by {t}':n('fus$',t)})
    a=st[(20,0)]; r['grower lost by 20']=a[-1]; r['guards lost by 20']=sum(st[(20,k)][-1] for k in(1,2,3) if (20,k) in st); R.append(r)
def rank(x): 
    o=sorted(x); return [(o.index(v)+len(o)-1-o[::-1].index(v))/2 for v in x]
def rho(a,b):
    a,b=rank(a),rank(b); ma,mb=S.mean(a),S.mean(b); q=(sum((x-ma)**2 for x in a)*sum((y-mb)**2 for y in b))**.5; return sum((x-ma)*(y-mb) for x,y in zip(a,b))/q if q else 0
K=[k for k in {k:1 for r in R for k in r} if k not in('y','name')]; o=[]
for k in K:
    X=[r for r in R if k in r]; o.append((rho([r[k] for r in X],[r['y'] for r in X]),k,len(X)))
o.sort(key=lambda x:-abs(x[0])); print(len(R),'games')
for c,k,n in o[:20]: print(f'{c:+.2f} {k}')
print('weak:',', '.join(f'{k} {c:+.2f}' for c,k,n in o if abs(c)<.15)[:700])
