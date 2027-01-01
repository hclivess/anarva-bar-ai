"""Whole sides of practice versions on the same seeds, and the grower: python -I -X utf8 sides.py <minutes,> <seeds,> <version> ..."""
import os,re,sys; os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..'))
K=('army_m','killed_m','lost_m','m_inc')
for m in sys.argv[1].split(','):
  for s in sys.argv[2].split(','):
    for v in sys.argv[3:]:
        p=f'runs/sim/es_{v}_{s}/g00/infolog.txt'
        if not os.path.exists(p): continue
        L=open(p,encoding='utf8',errors='replace').read(); R={}
        for l in re.findall(r'\[HARNESS\] stats f=%d [^\n]*'%(int(m)*1800),L): R[int(re.search(r'team=(\d+)',l)[1])]=[float(re.search(r'\b'+k+r'=(-?[\d.]+)',l)[1]) for k in K]
        if len(R)<8: continue
        su=lambda a:[round(sum(R[t][i] for t in a)) for i in range(4)]
        print(f'{m} min seed {s} {v:3} ours {su(range(4))} theirs {su(range(4,8))} grower {round(R[0][3])}')
