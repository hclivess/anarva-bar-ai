"""Practice games side by side at 10, 15 and 19 minutes and how each scaled: python -I sims.py <seed> <version> <version> ..."""
import re,sys,glob,collections
s=sys.argv[1]
for v in sys.argv[2:]:
    L={}; d=f'runs/sim/es_{v}_{s}/g00/'
    try: log=open(d+'infolog.txt',encoding='utf8',errors='replace').read().split('\n')
    except OSError: continue
    for l in log:
        m=re.search(r'\[HARNESS\] stats f=(\d+).*?team=(\d)(.*)',l)
        if m: L[int(m[1])//1800,int(m[2])]=[float((re.search(rf'\b{k}=(-?\d[\d.]*)',m[3]) or [0,0])[1]) for k in('army_m','m_inc','e_inc','killed_m','lost_m')]
    for M in(10,15,19):
        q=lambda a:[round(sum(L[M,t][i] for t in a if (M,t) in L)) for i in range(5)]
        print(v,s,M,'army,metal,energy,killed,lost',q(range(4)),'theirs',q(range(4,8))[:3])
    B=collections.Counter(); fus=[]; old=0; pa=0
    for p in [d+'infolog.txt']+[d+f'infolog_t{t}.txt' for t in(1,2,3)]:
        for l in open(p,encoding='utf8',errors='replace'):
            m=re.search(r'\[ANV\] built arm(solar|win|advsol|fus|ckfus|afus|moho|nanotc) t=(\d+)',l)
            if m:
                B[m[1]]+=1
                if 'fus' in m[1]: fus.append(f'{int(m[2])//60}:{int(m[2])%60:02d}')
            old+='[ANV-OLD]' in l; pa+='[ANV-PACED]' in l and 'lab #' not in l
    print('   ',dict(B),'fusions',fus,'reclaimed',old,'paced',pa)
