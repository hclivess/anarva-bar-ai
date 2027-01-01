"""Versions beside each other on the same seeds: means of grower, guards and foes at some minutes: army and buildings standing, killed, lost
(metal), metal and energy a second, upgraded extractors. python -I -X utf8 side_sum.py es_ 1,3,4 10,16,20 ng gy ha"""
import re,sys,os
pre,seeds,mins,vs=sys.argv[1],sys.argv[2].split(','),sys.argv[3].split(','),sys.argv[4:]
K=('army_m','static_m','killed_m','lost_m','m_inc','e_inc')
logs={(v,s):open(p,encoding='utf8',errors='replace').read() for v in vs for s in seeds if os.path.exists(p:=f'runs/sim/{pre}{v}_{s}/g00/infolog.txt')}
for m in mins:
    f=int(m)*1800; rows={}
    for k,L in logs.items():
        r={}
        for l in re.findall(r'\[HARNESS\] stats f=%d [^\n]*'%f,L): r[int(re.search(r'team=(\d+)',l)[1])]=[float(re.search(r'\b'+x+r'=(-?[\d.]+)',l)[1]) for x in K]
        up={int(t):int(u) for t,u in re.findall(r'\[HARNESS\] tech f=%d team=(\d+) mex=\d+/(\d+)'%f,L)}
        if r: rows[k]=(r,up)
    # only seeds every version has reached
    have=[s for s in seeds if all((v,s) in rows for v in vs)]
    for v in vs if have else []:
        out=[]
        for n,ts in(('T0',(0,)),('guards',(1,2,3)),('foes',(4,5,6,7))):
            mean=lambda g: round(sum(g(rows[v,s]) for s in have)/len(have),1 if n=='T0' else 0)
            out.append(n+' '+' '.join(f'{mean(lambda x:sum(x[0][t][i] for t in ts if t in x[0])):.0f}' for i in range(6))+f' up {mean(lambda x:sum(x[1].get(t,0) for t in ts)):.0f}')
        print(f'{m} min, seeds {have}, {v}:',' | '.join(out))
