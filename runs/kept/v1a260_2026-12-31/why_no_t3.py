"""Factories standing by tier and minute both sides, and for our tier 3 plants what their picks were worth against tier 1's then, idle lines and prices of further plants. python -I why_no_t3.py <runs>"""
import sys,re,collections,sqlite3,statistics as S
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); U={n:(m,tl,fac) for n,m,tl,fac in c.execute('select name,cost_m,tl,factory from unitdefs')}
T3={'armshltx','corgant','leggant','armshltxuw','corgantuw'}; T2={'armalab','armavp','coralab','coravp','legalab','legavp','armaap','coraap','legaap','armasy','corasy'}
for run in sys.argv[1:]:
    snap=collections.defaultdict(lambda:collections.Counter()); f=0
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)<5:
            m=re.search(r'(\d+)',l); f=int(m[1]) if m else f; continue
        k=q[1]
        if k in U and U[k][2] and q[0].isdigit():
            try: done=float(q[6])>=100
            except: done=True
            if done: snap[f,int(q[0])<4][3 if k in T3 else 2 if k in T2 else 1]+=1
    fs=sorted({f for f,_ in snap}); out=[]
    for mi in(20,25,30,35,40,45):
        g=min(fs,key=lambda x:abs(x-mi*1800)) if fs else 0
        if abs(g-mi*1800)<1800: out.append(f"{mi}: "+' v '.join('/'.join(str(snap[g,s][i]) for i in(1,2,3)) for s in(True,False)))
    print(run,'factories tier 1/2/3 ours v theirs |',' | '.join(out))
    R=collections.defaultdict(list); idle=collections.Counter(); picks=collections.defaultdict(collections.Counter)
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-FAC\] f=(\d+) (next|idle) (\w+)(?: fighter v=([\d.-]+))?',l)
        if not m or not 45000<=int(m[1])<81000: continue
        b=int(m[1])//9000*5
        if m[2]=='idle': idle[b,m[3]]+=1
        elif m[4] and m[3] in U: R[b,int(U[m[3]][1] or 1)].append(float(m[4]))
    print('   value a metal of the fighter picked, by tier (n):',{b:{t:(round(S.median(R[b,t]),1),len(R[b,t])) for t in(1,2,3) if R[b,t]} for b in(25,30,35,40)},'idle',dict(collections.Counter({k:v for k,v in idle.items() if k[1] in T3}).most_common(3)))
