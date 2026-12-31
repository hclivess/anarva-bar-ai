"""After a Solar/Wind ordered while the Advanced Solar `waits on energy`: what the same builder ordered next, and how long until its next Advanced Solar."""
import re,collections,sys,statistics as S
for run in sys.argv[1:]:
    C=collections.Counter(); gaps=[]; chain=collections.Counter(); st={}; pend={}; never=0
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-(EWAIT|GO)\] f=(\d+) u=(\d+)',l)
        if not m: continue
        f=int(m[2]); t=re.search(r'@t(\d)',l); u=(m[3],t[1] if t else '0')
        if m[1]=='EWAIT':
            if 'armadvsol@' in l: st[u]=f
            continue
        g=re.search(r'u=\d+ (\w+)@',l)
        if not g or f>31*1800 or f<6*1800: continue
        k=g[1]
        if u in pend:
            p=pend[u]; p[1]+=1
            if p[1]==1: C[k]+=1
            if k=='armadvsol': gaps.append((f-p[0])/30); chain[p[1]]+=1; del pend[u]
        if k in('armsolar','armwin') and st.get(u,-999)>f-60 and u not in pend: pend[u]=[f,0]
    print(run,'next order:',C.most_common(8)); print('  Advanced Solar came later',len(gaps),'median s',round(S.median(gaps)) if gaps else None,'after n orders',sorted(chain.items())[:6],'| never',len(pend))
