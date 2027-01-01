"""Metal in store and its price when a Solar or a turbine was picked (player 0): python solar_metal.py pf_1 pf_3"""
import re,sys
med=lambda v:sorted(v)[len(v)//2] if v else None
for g in sys.argv[1:]:
    L=open(f'runs/sim/es_{g}/g00/infolog.txt',encoding='utf8',errors='replace').read()
    st={int(m[1])//1800:(float(m[2]),float(m[3]),float(m[4])) for m in re.finditer(r'stats f=(\d+) dead=\S+ team=0 [^\n]*?m_inc=([\d.]+)[^\n]*? m=([\d.]+)/([\d.]+)',L)}
    R={}
    for m in re.finditer(r'\[ANV-PICK\] f=(\d+) u=\d+ ([^\n]*)',L):
        o=re.search(r'\| energy:(\w+)@\S+ v=(-?\d+) t=(\d+)\[',m[2]); first=re.search(r'\| (\w+):(\w+)@',m[2]); p=re.search(r'pM=([\d.]+)',m[2])
        if o and first and first[2]==o[1] and o[1] in('armsolar','armadvsol','armwin') and p: R.setdefault(o[1],[]).append((int(m[1]),float(p[1]),int(o[2]),int(o[3])))
    print(g,'store by minute',' '.join(f'{k}:{v[1]:.0f}' for k,v in sorted(st.items())[:20]))
    for k,v in R.items():
        near=[st[x[0]//1800][1] for x in v if x[0]//1800 in st]
        print('  ',k,'picks',len(v),'| metal price median',med([x[1] for x in v]),'| at price 1.0:',sum(x[1]<=1.01 for x in v),'| store median',med(near),'| under 100 in store:',sum(x<100 for x in near),'| value median',med([x[2] for x in v]),'seconds',med([x[3] for x in v]))
