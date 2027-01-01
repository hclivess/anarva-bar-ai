"""The grower's income at 14:00 and 20:00 against when its first advanced lab stood, how long that took from its frame, and the metal idle 5:00-10:00 (all es_* games with a grower; one per game and start)"""
import re,glob,os,statistics as S; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..')); R=[];seen=set()
for d in sorted(glob.glob('runs/sim/es_*')):
    p=d+'/g00/infolog.txt'
    if not os.path.exists(p): continue
    L=open(p,encoding='utf8',errors='replace').read()
    if not re.search(r'ANV-ROLE\] f=\d+ grows',L): continue
    st={int(m[1]):(float(m[2]),float(m[3])) for m in re.finditer(r'stats f=(\d+) dead=\w+ team=0 [^\n]*?m_inc=([\d.]+) e_inc=\d+ m=(\d+)/',L)}
    if 25200 not in st: continue
    dn=[int(m[1]) for m in re.finditer(r'built (?:arm|cor|leg)a(?:lab|vp|ap) t=(\d+)s',L)]; fr=re.search(r'f=(\d+)[^\n]*frame=(?:arm|cor|leg)a(?:lab|vp|ap)#',L)
    idle=S.mean(st[f][1] for f in range(9000,18001,1800) if f in st); k=(round(st[25200][0],1),round(idle))
    if k in seen: continue
    seen.add(k); R.append((os.path.basename(d),min(dn) if dn else 1800,int(fr[1])//30 if fr else None,idle,st[25200][0],st.get(36000,(None,))[0]))
def rank(x): o=sorted(range(len(x)),key=lambda i:x[i]); r=[0]*len(x); [r.__setitem__(i,k) for k,i in enumerate(o)]; return r
def rho(a,b): a,b=rank(a),rank(b); ma=S.mean(a); return sum((x-ma)*(y-ma) for x,y in zip(a,b))/sum((x-ma)**2 for x in a)
print(len(R),'different games'); 
for n,i in(('lab stands',1),('metal idle',3)):
    X=[r for r in R]; Y=[r for r in R if r[5] is not None]
    print(f'{n}: rank correlation with metal/s at 14:00 {rho([r[i] for r in X],[r[4] for r in X]):+.2f}, at 20:00 {rho([r[i] for r in Y],[r[5] for r in Y]):+.2f} ({len(Y)})')
R.sort(key=lambda r:r[1]); k=len(R)//3
for n,X in(('earliest third',R[:k]),('middle',R[k:-k]),('latest third',R[-k:])): print(n,f'lab at {S.median(r[1] for r in X)//60:.0f}:{S.median(r[1] for r in X)%60:02.0f}, metal/s 14:00 {S.median(r[4] for r in X):.0f}, 20:00 {S.median([r[5] for r in X if r[5] is not None] or [0]):.0f}, idle {S.median(r[3] for r in X):.0f}')
b=[r[1]-r[2] for r in R if r[2] and r[1]<1800]; print('frame to lab: median',S.median(b),'s, quarters',S.quantiles(b,n=4))
