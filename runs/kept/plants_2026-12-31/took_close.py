"""The seconds a building was forecast to take when ordered ([ANV-GO] t=) against when it stood (live_units_hist), by class. python -P -X utf8 took_close.py <run> .. [--to minute]"""
import re,sys,statistics as st,collections
sys.path.insert(0,'tools'); import watch
a=sys.argv[1:]; to=20
if '--to' in a: i=a.index('--to'); to=float(a[i+1]); del a[i:i+2]
cls=lambda k:'upgrade' if 'moho' in k else 'extractor' if 'mex' in k else 'adv plant' if re.search(r'(alab|avp|aap|asy)$',k) else 'plant' if re.search(r'(lab|vp|ap|sy|hp)$',k) else 'adv solar' if 'advsol' in k else 'reactor' if 'fus' in k else 'energy' if re.search('solar|win$|tide|geo',k) else 'other'
A=collections.defaultdict(list)
for run in a:
    U=watch.track(run)[0]; nt={str(u[1]) for u in U.values() if u[0]}; done={}; cur=0; seen=set(); first={}
    for l in open(f'runs/{run}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8'):
        p=l.rstrip('\n').split('\t')
        if len(p)==1 and p[0].isdigit(): cur=int(p[0])
        elif len(p)>=7 and p[0] in nt:
            k=(p[0],p[1],round(float(p[3])),round(float(p[4]))); seen.add(k)
            if int(p[6])>=100: done.setdefault(k,cur)
    go={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@(-?\d+),(-?\d+) v=\S+ t=([\d.]+) @t(\d)',l)
        if m and int(m[1])<=to*1800: go.setdefault((m[7],m[3],int(m[4]),int(m[5])),(int(m[1]),float(m[6])))
    for (t,k,x,z),(f,s) in go.items():
        q=[c for c in seen if (c[0]==t or cls(k)=='upgrade') and c[1]==k and abs(c[2]-x)+abs(c[3]-z)<=48]
        if not q: A[cls(k)].append((s,None,'never begun')); continue
        d=[done[c]-f for c in q if c in done and done[c]>=f]
        A[cls(k)].append((s,min(d)/30 if d else None,'' if d else 'begun, never done'))
print('kind          ordered  stood  begun,never done | median forecast s, real s, real/forecast quartiles')
for c,v in sorted(A.items(),key=lambda x:-len(x[1])):
    r=[(s,d) for s,d,_ in v if d is not None]; q=[round(x,1) for x in st.quantiles([d/max(s,1) for s,d in r],n=4)] if len(r)>1 else '-'
    print(f'{c:13} {len(v):6} {len(r):6} {sum(x[2].startswith("begun") for x in v):8}          | {st.median(s for s,_ in r) if r else 0:6.0f} {st.median(d for _,d in r) if r else 0:6.0f}  {q}')
