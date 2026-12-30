import re,os,collections,sys
sys.path.insert(0,'tools')
import watch,sqlite3
c={n:(m,s) for n,m,s in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,speed from unitdefs')}
B=[(60,150),(150,240),(240,360),(360,480)]
tot=collections.defaultdict(lambda:[0,0,0,0,0])
for n in (233,234,235,236,238,239,240,241,242,244):
    r=f'v1a{n}'; p=f'runs/{r}/g00/infolog.txt'
    if not os.path.exists(p): continue
    try: D=watch.track(r)[1]
    except Exception as e: print(r,'no track',e); continue
    first={}
    for l in open(p,errors='replace'):
        if '[ANV-FAC]' not in l: continue
        m=re.search(r'\[ANV-FAC\] f=(\d+) ',l); T=re.search(r'@t(\d)',l); k=re.search(r' raid=(-?\d+) .*?takes=(-?\d+)/(-?\d+)',l); fe=re.search(r' fs=(\d+) fe=(\d+)',l)
        if not(m and T and k): continue
        s=int(m[1])//30
        for b in B:
            if b[0]<=s<b[1]: first.setdefault((T[1],b),(s,int(k[2]),int(k[3]),int(k[1]),fe and int(fe[2])))
    en={}
    for l in open(p,errors='replace'):
        m=re.search(r'HARNESS\] stats f=(\d+) .*team=(\d) .*?army_m=([\d.]+)',l)
        if m and int(m[2])>3: en[int(m[1])//1800]=en.get(int(m[1])//1800,0)+float(m[3])
    row=[]
    for (T,b),(s,tk,st,rd,fe) in first.items():
        lost=sum(c.get(d[4],(0,1))[0]*min(1,float(d[7] or 100)/100) for d in D if d[2] and str(d[3])==T and s*30<=d[0]<(s+300)*30 and (c.get(d[4],(0,1))[1]==0 or re.search(r'(ck|cv|ca|csa|ch)$',d[4])))
        x=tot[b]; x[0]+=1; x[1]+=tk; x[2]+=lost; x[3]+=fe or 0; x[4]+=en.get(s//60,0)/4
print('told at (s): n, told taken (worth), lost next 300 s buildings+constructors (plain metal), their fighters believed, their army true a player')
for b in B:
    x=tot[b]; print(b,x[0],*('%.0f'%(v/max(1,x[0])) for v in x[1:]))
