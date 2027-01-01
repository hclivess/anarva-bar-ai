# What the growing player's metal went into by minute M (finished things, by class), best third of the games against the worst by income at 20:00,
# and each class's share's rank correlation with it. `<M>`
import re,glob,sqlite3,sys,numpy as np
M=int(sys.argv[1]); V='ha hf gy na og nd pd pf qb qe qh mf mb mc md'.split()
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
U={r[0]:r[1:] for r in c.execute('select name,cost_m,builder,factory,armed,air,static from unitdefs')}
def cls(k):
    if k not in U: return 'other'
    m,b,f,a,air,st=U[k]
    if re.search('moho$',k): return 'upgrade'
    if 'mex' in k: return 'extractor'
    if f: return 'lab'
    if 'nanotc' in k: return 'turret'
    if b: return 'constructor'
    if re.search(r'(solar|advsol|win|tide|fus|geo|mmkr|makr|fmkr|estor|advconv|econv)$',k): return 'energy'
    if re.search('mstor$',k): return 'mstore'
    if a: return 'defence' if st else 'fighters'
    return 'other'
R=[]
for p in glob.glob('runs/sim/es_*_*/g00/infolog.txt'):
    n=p.replace('\\','/').split('/')[2]; v,s=n.split('_')[1:3]
    if v not in V or int(s)>5: continue
    t=open(p,encoding='utf8',errors='replace').read()
    inc={int(m[1])//1800:float(m[2]) for m in re.finditer(r'stats f=(\d+)[^\n]*?team=0 [^\n]*?m_inc=([\d.]+)',t)}
    if 19 not in inc: continue
    d={}
    for m in re.finditer(r'\[ANV\] built (\w+) t=(\d+)s([^\n]*)',t):
        if int(m[2])<M*60 and ('@t' not in m[3] or '@t0' in m[3]) and m[1] in U: d[cls(m[1])]=d.get(cls(m[1]),0)+U[m[1]][0]
    R.append((inc[max(k for k in inc if k<=20)],n,d))
R.sort(key=lambda r:-r[0]); h=len(R)//3; rk=lambda a:np.array([np.mean([(x<v)+(x==v)/2 for x in a]) for v in a]); y=rk([r[0] for r in R])
K=sorted({k for r in R for k in r[2]},key=lambda k:-np.mean([r[2].get(k,0) for r in R]))
print(len(R),'games, metal finished by',M)
for k in K+['all']:
    x=[sum(r[2].values()) if k=='all' else r[2].get(k,0) for r in R]
    print(f'{k:12} best {np.mean(x[:h]):6.0f}  worst {np.mean(x[-h:]):6.0f}  corr {np.corrcoef(y,rk(x))[0,1]:+.2f}')

# Liduric (team 0 of ours-bar) and his side's other two, the same classes
for tm in (0,1,2):
    d={}
    for k,n in c.execute("select def,count(*) from d_unit where replay_id='ours-bar' and team=? and done_f>0 and done_f<? and builder_u is not null group by def",(tm,M*1800)):
        if k in U: d[cls(k)]=d.get(cls(k),0)+U[k][0]*n
    print('ours-bar',tm,'all',round(sum(d.values())),' '.join(f'{k}={round(v)}' for k,v in sorted(d.items(),key=lambda x:-x[1])))
