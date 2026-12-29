"""How long do our extractors stand against what they were priced to, and what would have told it better?
`python -I -X utf8 tools/kept_close.py <run> ...`

Each plain extractor of ours begun from 1:00 to 15:00 is paired with the last pick that weighed it (`mex:... kept= held=`,
`[ANV-PICK]`) and with its life in the engine's own unit list, cut at the seconds it could stand. One never finished stood 0 s;
one still standing at the game's end before its time is left out. Then each forecast is set against the seconds stood: its rank
correlation, its mean, its mean miss and how often it lands within half to twice. `own life`, `side life`: seconds stood per one lost
up to then, by that player's or all four players' extractors; `as far out`: only those at least as far on the way to the enemy."""
import re,sys,math,collections,statistics as st
sys.path.insert(0,'tools')
R=[]
def rank(a):
    o=sorted(range(len(a)),key=lambda i:a[i]); r=[0]*len(a); i=0
    while i<len(o):
        j=i
        while j<len(o) and a[o[j]]==a[o[i]]: j+=1
        for k in range(i,j): r[o[k]]=(i+j)/2
        i=j
    return r
def rho(a,b):
    a,b=rank(a),rank(b); x,y=st.mean(a),st.mean(b)
    return sum((p-x)*(q-y) for p,q in zip(a,b))/max(1e-9,(sum((p-x)**2 for p in a)*sum((q-y)**2 for q in b))**.5)
for run in sys.argv[1:]:
    base=f'runs/{run}/g00/'; f=0; mex={}; com={}
    for l in open(base+'LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)<6:
            m=re.match(r'\s*(\d+)',l); f=int(m[1]) if m else f; continue
        if p[1].endswith('com') and p[0] not in com: com[p[0]]=(float(p[3]),float(p[4]))
        if p[0] in '0123' and p[1].endswith('mex') and not p[1].endswith('amex'):
            e=mex.setdefault((p[0],int(float(p[3])),int(float(p[4]))),[])
            if not e or f-e[-1][2]>300: e.append([f,None,f])
            e[-1][2]=f
            if e[-1][1] is None and float(p[6])>=99: e[-1][1]=f
    end=f; P=collections.defaultdict(list)
    for l in open(base+'infolog.txt',encoding='utf8',errors='replace'):
        if '[ANV-PICK]' not in l or ' @t' not in l: continue
        t,fr=l.rstrip()[-1],int(re.search(r'\bf=(\d+)',l)[1])
        for x,z,kp,cd,sf,hd,bk,wn in re.findall(r'mex:\w+mex@(\d+),(\d+) v=\S+ t=\S+? gm=\S+ kept=(\d+)/(\d+) safe=(\d+) held=([\d.]+) frame=\S+ back=(\d+) won=([\d.]+)',l):
            P[(t,int(x)//64,int(z)//64)].append((fr,float(kp),float(cd),float(sf),float(hd),float(bk),float(wn)))
    def out(x,z):
        u=min(math.hypot(x-c[0],z-c[1]) for k,c in com.items() if k in '0123'); v=min(math.hypot(x-c[0],z-c[1]) for k,c in com.items() if k in '4567'); return u/(u+v)
    L=[(t,out(x,z),d,last,last<end-300) for (t,x,z),es in mex.items() for b,d,last in es if d is not None]
    def life(b,team=None,far=None):
        q=[(min(l,b)-d,fell and l<=b) for t,o,d,l,fell in L if d<b and (team is None or t==team) and (far is None or o>=far)]
        return sum(a for a,_ in q)/30,sum(z for _,z in q)
    def ex(l,cd): return l*(1-math.exp(-cd/l)) if l>0 else 0
    for (t,x,z),es in mex.items():
        for b,d,last in es:
            q=[p for i in(-1,0,1) for j in(-1,0,1) for p in P.get((t,x//64+i,z//64+j),()) if p[0]<=b+30]
            if not q or b<1800 or b>27000: continue
            fr,kp,cd,sf,hd,bk,wn=max(q); lived=0 if d is None else (last-d)/30
            if last>=end-300 and lived<cd: continue
            
            o=out(x,z); a=life(b,t); g=life(b); h=life(b,None,o); la=a[0]/max(a[1],1); lg=g[0]/max(g[1],1); lh=(h[0]+lg)/(h[1]+1)
            R.append((hd,kp,cd,sf,bk,min(lived,cd),o,ex(la,cd),ex(lg,cd),ex(lh,cd),run))

print("extractors begun 1:00 to 15:00:", len(R), "in", " ".join(sys.argv[1:]))
for i, w, cuts in ((0, "held", (0, .1, .25, .5, .75, 1.01)), (6, "out", (0, .15, .3, .4, 1.01))):
    for a, b in zip(cuts, cuts[1:]):
        r = [x for x in R if a <= x[i] < b]
        if r:
            print(f"  {w} {a:.2f}-{b:.2f} n={len(r):3} priced {st.mean(x[1] for x in r):4.0f} s, stood {st.mean(x[5] for x in r):4.0f} s")
T=[r[5] for r in R]
for n,i in(('priced now',1),('held',0),('nearness (1-out)',6),('own life',7),('side life',8),('side life, as far out',9)):
    a=[r[i] if i!=6 else 1-r[6] for r in R]
    print(f'{n:24} rank corr {rho(a,T):+.2f}'+('' if i in(0,6) else f' mean {st.mean(a):4.0f} v {st.mean(T):4.0f} | mean miss {st.mean(abs(p-q) for p,q in zip(a,T)):4.0f} s | within half to twice {sum(q>0 and .5<=p/q<=2 for p,q in zip(a,T))/len(T):.2f}'))
for run in sys.argv[1:]:
    r=[x for x in R if x[10]==run]; print(run,len(r),*[f'{n} {rho([x[i] for x in r],[x[5] for x in r]):+.2f}' for n,i in(('priced',1),('held',0),('side far',9))])
