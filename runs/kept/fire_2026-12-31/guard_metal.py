"""Whether a guard's upgrades wait for metal: its store, the price of metal its picks used, its upgrade orders from 10 to 17 min, and what
its labs chose beside. python -I -X utf8 guard_metal.py es_gy_1 [...]"""
import re,sys
at=lambda l:int(re.search(r' f=(\d+)',l)[1])
for v in sys.argv[1:]:
    R=lambda n:open(f'runs/sim/{v}/g00/infolog{n}.txt',encoding='utf8',errors='replace').read()
    H=R('')
    for t in(1,2,3):
        L=R(f'_t{t}'); num=lambda l,k: float(re.search(r'\b'+k+r'=(-?[\d.]+)',l)[1])
        st=[l for l in re.findall(r'\[HARNESS\] stats f=\d+ [^\n]*',H) if f'team={t} ' in l and 18000<=at(l)<=30600]
        pk=[l for l in re.findall(r'\[ANV-PICK\] f=\d+ [^\n]*',L) if 18000<=at(l)<=30600]
        pm=sorted(num(l,'pM') for l in pk if 'pM=' in l)
        up=[(int(f),x) for f,x in re.findall(r'\[ANV-GO\] f=(\d+) u=\d+ armmoho@(-?\d+,-?\d+)',L) if 18000<=int(f)<=30600]
        fac=[l for l in re.findall(r'\[ANV-FAC\] f=\d+ [^\n]*',L) if 18000<=at(l)<=30600]
        print(v,f'T{t} metal in store',[round(num(l,'m')) for l in st],'energy',[round(num(l,'e')) for l in st],'pM median',pm[len(pm)//2] if pm else '-','upgrade orders',len(up),'places',len({x for _,x in up}),'lab lines',len(fac))
        if t==2:
            for l in [x for x in fac if 'useM' in x][3:6]: print('   ',l[:230])
            for l in [x for x in pk if 'armmoho@' in x][2:4]: i=l.index('armmoho@'); print('   ',l[:70],'|',l[i:i+170])
