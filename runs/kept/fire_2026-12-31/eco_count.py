"""The grower's buildings by minute beside Liduric's: python -P -X utf8 eco_count.py <run dir> ..."""
import sys,sqlite3,re,collections
q=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True)
def cls(n):
    if re.fullmatch(r'(arm|cor|leg)win\w*',n): return 'wind'
    if re.fullmatch(r'(arm|cor|leg)(makr|econv)',n): return 'conv'
    if re.fullmatch(r'(arm|cor|leg)(mmkr|adveconv)',n): return 'advconv'
    if re.fullmatch(r'(arm|cor|leg)(fus|afus|ckfus)',n): return 'reactor'
    if re.fullmatch(r'(arm|cor|leg)(advsol|solar)',n): return 'solar'
    if re.fullmatch(r'(arm|cor|leg)(mex|moho)\w*',n): return 'mex'
    if re.fullmatch(r'(arm|cor|leg)nanotc\w*',n): return 'turret'
    if re.fullmatch(r'(arm|cor|leg)(ack|acv|aca)',n): return 'advcon'
T=(8,12,14,16,18,20); K=('wind','solar','conv','advconv','reactor','mex','turret','advcon')
def show(name,ev):
    print(name); 
    for t in T: print(f'  {t:2}m',' '.join(f'{k}={sum(1 for a,b in ev if a==k and b<=t*60)}' for k in K))
show('Liduric',[(cls(d),f/30) for d,f in q.execute("select def,done_f from d_unit where replay_id='ours-bar' and team=0 and done_f>0")])
for r in sys.argv[1:]:
    ev=[]
    for l in open(r+'/infolog.txt',encoding='utf8',errors='replace'):
        if '[ANV] built ' not in l: continue
        m=re.search(r'\[ANV\] built (\w+) t=(\d+)s(.*@t(\d))?',l)
        if m and m[4] in (None,'0'): ev.append((cls(m[1]),int(m[2])))
    show(r,ev)
