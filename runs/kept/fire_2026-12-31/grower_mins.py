# The growing player's (team 0) minutes, versions side by side: income, energy, static metal, metal lost; `<seeds> <v1> <v2>`
import re,sys
def rows(v,s):
    t=open(f'runs/sim/es_{v}_{s}/g00/infolog.txt',encoding='utf8',errors='replace').read()
    o={}
    for m in re.finditer(r'stats f=(\d+) ([^\n]*)',t):
        d=dict(re.findall(r'(\w+)=([-\d./]+)',m[2]))
        if d.get('team')=='0': o[int(m[1])//1800]=d
    return o
for s in sys.argv[1].split(','):
    R=[rows(v,s) for v in sys.argv[2:]]
    for mn in (4,6,7,8,9,10,11,12,14,16,18,20):
        print(s,mn,' | '.join(' '.join(f'{k}={float(r[mn][k]):.0f}' for k in ('m_inc','e_inc','static_m','army_m','lost_m')) if mn in r else '-' for r in R))
