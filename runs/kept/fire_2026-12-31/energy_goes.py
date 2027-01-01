"""Where a player's energy and metal went, by what was finished in a span: python energy_goes.py <from> <to> ha_1 ..."""
import re,sys,sqlite3,collections
c=sqlite3.connect('runs/replays_deep.db'); U={r[0]:r[1:] for r in c.execute('select name,cost_m,cost_e,armed,builder,factory,speed,air from unitdefs')}
def cls(d):
    m,e,armed,b,fac,sp,air=U[d]; sp=sp or 0
    if 'mak' in d or 'mmkr' in d or 'conv' in d: return 'converters'
    if d.endswith('moho') or 'mex' in d: return 'extractors'
    if any(k in d for k in('win','solar','fus','tide','geo')) and not sp: return 'generators'
    if fac: return 'labs'
    if b or 'nanotc' in d or 'rectr' in d or 'fark' in d: return 'builders'
    if sp: return 'fighters'
    return 'towers' if armed else 'other'
a,b=int(sys.argv[1]),int(sys.argv[2])
def tell(n,rows):
    E=collections.Counter(); M=collections.Counter(); N=collections.Counter()
    for d in rows:
        if d in U: E[cls(d)]+=U[d][1] or 0; M[cls(d)]+=U[d][0] or 0; N[d]+=1
    print(n,'energy:',' '.join(f'{k}:{v/1000:.0f}k' for k,v in E.most_common()),'| metal:',' '.join(f'{k}:{v/1000:.1f}k' for k,v in M.most_common()))
    print('    fighters/builders:',' '.join(f'{k}:{v}' for k,v in N.most_common(40) if cls(k) in('fighters','builders'))[:200])
tell('Liduric',[r[0] for r in c.execute("select def from d_unit where replay_id='ours-bar' and team=0 and done_f between ? and ?",(a*1800,b*1800))])
for g in sys.argv[3:]:
    L=open(f'runs/sim/es_{g}/g00/infolog.txt',encoding='utf8',errors='replace').read()
    tell(g,[d for d,t in re.findall(r'\[ANV\] built (\w+) t=(\d+)s',L) if a*60<=int(t)<b*60])
