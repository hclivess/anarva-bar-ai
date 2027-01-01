# The growing player's first minutes, two versions: metal of what it finished by class, by minute. `<minute> <starts> <version> <version>`
import re,sys,sqlite3,collections,statistics as st
c=sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True); cols=[r[1] for r in c.execute('pragma table_info(unitdefs)')]
D={r[cols.index('name')]:dict(zip(cols,r)) for r in c.execute('select * from unitdefs')}
def kind(n):
    d=D.get(n,{})
    if d.get('builder') and d.get('speed') and not d.get('factory'): return 'constructors'
    if d.get('factory'): return 'labs'
    if 'nanotc' in n: return 'constr. turrets'
    if 'mex' in n or 'moho' in n: return 'extractors'
    if re.search('sol|win|fus|geo|tide|adv.*sol',n): return 'energy'
    if 'makr' in n or 'econv' in n or 'mmkr' in n: return 'converters'
    if d.get('speed'): return 'fighters'
    return 'towers' if d.get('armed') else 'other'
T=float(sys.argv[1])*60; S=sys.argv[2].split(',')
R={}
for v in sys.argv[3:]:
    M=collections.defaultdict(list)
    for s in S:
        C=collections.Counter(); N=collections.Counter()
        for m in re.finditer(r'\[ANV\] built (\w+) t=(\d+)s[^\n]*?@t(\d)',open(f'runs/sim/es_{v}_{s}/g00/infolog.txt',encoding='utf8',errors='replace').read()):
            if m[3]=='0' and int(m[2])<=T: C[kind(m[1])]+=D.get(m[1],{}).get('cost_m',0) or 0; N[m[1]]+=1
        for k in('constructors','labs','constr. turrets','extractors','energy','converters','fighters','towers','other'): M[k].append(C[k])
    R[v]=M
a,b=sys.argv[3:5]
for k in R[a]: print(f'{k:16} {a} {st.mean(R[a][k]):6.0f}  {b} {st.mean(R[b][k]):6.0f}   {b} lower in {sum(y<x for x,y in zip(R[a][k],R[b][k]))}, higher in {sum(y>x for x,y in zip(R[a][k],R[b][k]))}')
