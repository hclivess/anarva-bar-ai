# first factory: build seconds the plan told (b=) v seconds from the builder's order at the site to its being built (less the walk told)
import re,os,sys,statistics as S
LAB=r'(?:arm|cor|leg)(?:lab|vp|hp|ap|sy)'
def one(p):
    said={};go={};out=[]
    for l in open(p,errors='replace'):
        t=re.search(r'@t(\d)\s*$',l); t=t[1] if t else '0'
        if 'ANV-ORDER] f=' in l and ' order ' in l:
            m=re.search(r'f=(\d+) .* order (.*)',l); k=re.search(r'lab@\S+?\(v=\S+ b=(\d+) w=(\d+)',m[2])
            if k: said[t]=(int(m[1]),int(k[1]),int(k[2]))
        elif 'ANV-GO] f=' in l and t not in go:
            m=re.search(r'ANV-GO\] f=(\d+) u=\d+ '+LAB+'@',l)
            if m: go[t]=(int(m[1]),said.get(t))
        elif '[ANV] built ' in l:
            m=re.search(r'built '+LAB+r' t=(\d+)s',l)
            if m and t in go and go[t] and go[t][1]: f,s=go.pop(t); go[t]=None; out.append((f/30,s[1],s[2],int(m[1])-f/30))
        if re.search(r'stats f=(9\d{3}|\d{5})',l): break
    return out
for name,ps in (('1v1 real',[f'runs/v1a{n}/g00' for n in list(range(167,188))+[243,245]]),('4v4 real',[f'runs/v1a{n}/g00' for n in range(224,245) if n!=243]),('memory 1v1',[f'runs/sim/f3_{t}_{v}_{s}/g00' for t in(243,245,187) for v in('back','x1') for s in range(1,7)])):
    a=[x for p in ps if os.path.exists(p+'/infolog.txt') for x in one(p+'/infolog.txt')]
    if not a: print(name,'none'); continue
    print(name,len(a),'told b+w',round(S.median(b+w for _,b,w,_ in a)),'true',round(S.median(r for *_,r in a)),'| ratio true/told quartiles',[round(q,2) for q in S.quantiles([r/max(1,b+w) for _,b,w,r in a],n=4)]); print('  ',[(round(f),b,w,round(r)) for f,b,w,r in a[:9]])
