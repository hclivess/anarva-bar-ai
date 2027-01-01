"""The grower's extractor upgrades open at once 11:00-16:00 (mean of [ANV-FRAMES] looks; one under way in two looks counts as lingering), the metal left in all its open frames in
seconds of its income, against metal/s at 16:00 and 20:00, over all es_* games with a grower"""
import re,glob,os,sys,statistics as S,collections,sqlite3; os.chdir('C:/Users/cyphernormie/bar'); C=dict(sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m from unitdefs'))
R=[];seen=set()
for d in sorted(glob.glob('runs/sim/es_*')):
    p=d+'/g00/infolog.txt'
    if not os.path.exists(p): continue
    L=open(p,encoding='utf8',errors='replace').read()
    if not re.search(r'ANV-ROLE\] f=\d+ grows',L): continue
    y={int(m[1])//1800:float(m[2]) for m in re.finditer(r'stats f=(\d+) dead=\w+ team=0 [^\n]*?m_inc=([\d.]+)',L)}
    if 20 not in y or (y[20],y[14]) in seen: continue
    seen.add((y[20],y[14])); up=[];left=[]; looks=collections.Counter()
    for m in re.finditer(r'\[ANV-FRAMES\] f=(\d+) n=\d+ ([^\n]*?) @t0',L):
        t=int(m[1])//1800
        if not 11<=t<=16: continue
        a=b=0
        for e in m[2].split():
            k=e.split('@')[0]; x=e.split(':')
            if len(x)<2: continue
            b+=C.get(k,0)*(1-float(x[1]))
            if re.search('moho$',k): a+=1; looks[e.split(':')[0]]+=1
        up.append(a); left.append(b/max(y.get(t,1),1))
    if up: R.append((S.mean(up),S.mean(left),sum(1 for n in looks.values() if n>1),y[12],y[16],y[20],os.path.basename(d)))
def rank(x):
    o=sorted(x); return [(o.index(v)+len(o)-1-o[::-1].index(v))/2 for v in x]
def rho(a,b):
    a,b=rank(a),rank(b); u,v=S.mean(a),S.mean(b); return sum((x-u)*(z-v) for x,z in zip(a,b))/(sum((x-u)**2 for x in a)*sum((z-v)**2 for z in b))**.5
print(len(R),'games')
for n,i in(('upgrades open at once',0),('seconds of income in open frames',1),('upgrades open over 2+ looks',2)): print(f'{n}: with metal/s 12:00 {rho([r[i] for r in R],[r[3] for r in R]):+.2f}, 16:00 {rho([r[i] for r in R],[r[4] for r in R]):+.2f}, 20:00 {rho([r[i] for r in R],[r[5] for r in R]):+.2f}')
R.sort(key=lambda r:r[1]); k=len(R)//3
for n,X in(('least open',R[:k]),('middle',R[k:-k]),('most open',R[-k:])): print(n,f'{S.median(r[1] for r in X):.0f} s of income open; metal/s 12:00 {S.median(r[3] for r in X):.0f}, 16:00 {S.median(r[4] for r in X):.0f}, 20:00 {S.median(r[5] for r in X):.0f}')
g=[r[5]/max(r[3],1) for r in R]; print(f'growth 12:00 to 20:00 with seconds open {rho([r[1] for r in R],g):+.2f}, with income at 12:00 {rho([r[3] for r in R],g):+.2f}')
T=sorted(R,key=lambda r:r[3]); 
for n,X in(('poorer half at 12:00',T[:len(T)//2]),('richer half',T[len(T)//2:])):
    X=sorted(X,key=lambda r:r[1]); k=len(X)//2; print(n,f'few open: {S.median(r[3] for r in X[:k]):.0f} to {S.median(r[5] for r in X[:k]):.0f} metal/s, many open: {S.median(r[3] for r in X[k:]):.0f} to {S.median(r[5] for r in X[k:]):.0f}')
