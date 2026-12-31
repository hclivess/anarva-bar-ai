"""The Commander's extractor prices to 6:00: when another builder was told to have the spot (other=) against when an extractor of ours stood there (whoever built it)."""
import re,sys,statistics as S,glob
sys.path.insert(0,'tools')
al=[]
for r in sys.argv[1:]:
    built=[]; f=0
    for l in open(f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt',encoding='utf8',errors='replace'):
        p=l.rstrip('\n').split('\t')
        if len(p)<6: f=int(p[0]) if p[0].isdigit() else f; continue
        k=p[1] if p[1][3:] in('mex','moho') else p[2]
        if k[3:] in('mex','moho') and int(p[0])<4 and float(p[6])>=100: built.append((f,float(p[3]),float(p[4])))
    last=f; seen=set(); row=[]
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-PICK\] f=(\d+) ',l)
        if not m or int(m[1])>10800: continue
        t0=int(m[1])
        for x,z,o in re.findall(r'mex:\w+@(\d+),(\d+) v=-?\d+ .*?other=(\d+)',l):
            if (t0//300,x,z) in seen: continue
            seen.add((t0//300,x,z)); x,z=int(x),int(z)
            s=min((b[0] for b in built if abs(b[1]-x)+abs(b[2]-z)<30 and b[0]>=t0),default=None)
            row.append((int(o),(s-t0)/30 if s else None,(last-t0)/30))
    ok=[(o,s) for o,s,_ in row if s is not None]; al+=row
    print(r,len(row),'told/stood s',[(o,round(s) if s is not None else '-') for o,s,_ in row][:9])
q=[(o,s if s is not None else e) for o,s,e in al if s is not None or e>300]
print('all',len(q),'median told',S.median(o for o,_ in q),'stood at least',S.median(s for _,s in q),'| within half to twice',f'{100*sum(o/2<=s<=2*o for o,s in q)/len(q):.0f}%','| later than twice',f'{100*sum(s>2*o for o,s in q)/len(q):.0f}%')
