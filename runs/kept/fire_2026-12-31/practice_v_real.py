"""The harness's own numbers a minute, our side over both sides' sum in %, for practice and real 4v4s at 5, 10, 15, 20 min: army, buildings, metal income (mean of three minutes), killed over lost. args: g00 folders' runs under runs/"""
import re,sys,statistics as st
for r in sys.argv[1:]:
    g={}
    for l in open(f'runs/{r}/g00/infolog.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[HARNESS\] stats f=(\d+) .*?team=(\d) .*?army_m=([\d.]+) static_m=([\d.]+) m_inc=([\d.]+) e_inc=([\d.]+)',l)
        if m:
            k=re.search(r'killed_m=([\d.]+) lost_m=([\d.]+)',l); x=g.setdefault(int(m[1])//1800,{})
            x[int(m[2])]=[float(m[i]) for i in(3,4,5,6)]+([float(k[1]),float(k[2])] if k else [0,0])
    o=[]
    for t in(5,10,15,20):
        def s(i,a,b,T): return sum(v[i] for u in T for q,v in g.get(u,{}).items() if a<=q<b)
        sh=lambda i,T:100*s(i,0,4,T)/max(1,s(i,0,8,T))
        inc=[t-1,t,t+1] if t<20 else [18,19,20]
        o.append(f'{t}: army {sh(0,[t]):.0f} ({s(0,0,4,[t])/1000:.1f}k v {s(0,4,8,[t])/1000:.1f}k) bld {sh(1,[t]):.0f} inc {sh(2,inc):.0f} ({s(2,0,4,inc)/3:.0f} v {s(2,4,8,inc)/3:.0f}) k/l {s(4,0,4,[t])/max(1,s(5,0,4,[t])):.2f}')
    print(r,' | '.join(o))
