"""How a real 4v4 stands, by five minutes. arg: run"""
import re,sys
L={};Y={}
for l in open(f'runs/{sys.argv[1]}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'\[HARNESS\] stats f=(\d+).*?team=(\d)(.*)',l)
    if m: L.setdefault(int(m[1])//1800,{})[int(m[2])]={k:float(x) for k,x in re.findall(r'\b(\w+)=(-?\d[\d.]*)',m[3])}
    m=re.search(r'\[HARNESS\] lying f=(\d+) wrecks=(\d+) metal=(\d+)',l)
    if m: Y[int(m[1])//1800]=int(m[3])
    if '[HARNESS] RESULT' in l: print(l.strip()[-160:])
last=max(L)
for mi in [x for x in sorted(L) if x and (x%5==0 or x==last)]:
    q=L[mi]; s=lambda k,r:sum(q[t].get(k,0) for t in r if t in q)
    inc=lambda r:sum(sum(L[x][t].get('m_inc',0) for t in r if t in L[x]) for x in range(max(1,mi-4),mi+1) if x in L)/5
    o,e=range(4),range(4,8)
    print(mi,'army',f"{s('army_m',o):.0f} v {s('army_m',e):.0f} | income {inc(o):.0f} v {inc(e):.0f} | buildings {s('static_m',o):.0f} v {s('static_m',e):.0f} | killed {s('killed_m',o):.0f} v {s('killed_m',e):.0f} | reclaimed {s('rec_m',o):.0f} v {s('rec_m',e):.0f} | lying {Y.get(mi,'-')}")
