"""Goal parties of practice 4v4s by size: sent, called off, and what the four players' fighters killed and lost. args: seeds, versions"""
import re,sys,statistics as st
seeds=sys.argv[1].split(',')
for v in sys.argv[2:]:
    n=[];inf=big=looks=off=beaten=gone=0; K=[];L=[];A=[];B=[]
    for s in seeds:
        for t in range(4):
            p=f'runs/sim/es_{v}_{s}/g00/infolog'+(f'_t{t}' if t else '')+'.txt'
            for l in open(p,encoding='utf8',errors='replace'):
                if 'ANV-RAIDP' in l:
                    m=re.search(r'\] f=\d+ sent n=(\d+) of (\d+)',l)
                    if m: n.append(int(m[1]))
                    off+='called off for a larger' in l; beaten+='beaten where' in l; gone+='target is gone' in l
                    if ' none:' in l and 'largest=' in l:
                        looks+=1; h=re.search(r'held=(inf|[\d.]+)',l.split('largest=')[1])
                        if h: inf+=h[1]=='inf'; big+=h[1]!='inf' and float(h[1])>20000
        S={}
        for l in open(f'runs/sim/es_{v}_{s}/g00/infolog.txt',encoding='utf8',errors='replace'):
            m=re.search(r'\[HARNESS\] stats f=(\d+).*?team=(\d)(.*)',l)
            if m: S.setdefault(int(m[1])//1800,{})[int(m[2])]={k:float(x) for k,x in re.findall(r'\b(\w+)=(-?\d[\d.]*)',m[3])}
        q=S[19]; o=lambda k:sum(q[t][k] for t in range(4) if t in q); e=lambda k:sum(q[t][k] for t in range(4,8) if t in q)
        print(f'  {v} {s} army {o("army_m"):.0f} v {e("army_m"):.0f} income {o("m_inc"):.0f} v {e("m_inc"):.0f} killed {o("killed_m"):.0f} lost {o("lost_m"):.0f} buildings {o("static_m"):.0f} v {e("static_m"):.0f}')
    print(v,'sent',len(n),'alone',sum(x==1 for x in n),'2-4',sum(2<=x<5 for x in n),'5-14',sum(5<=x<15 for x in n),'15+',sum(x>=15 for x in n),'| called off',off,'beaten',beaten,'target gone',gone,'| looks',looks,'inf',inf,'>20k',big)
