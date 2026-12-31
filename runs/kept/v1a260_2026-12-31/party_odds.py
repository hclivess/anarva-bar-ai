"""Goal parties of practice 4v4s: the odds each was sent at against how it ended. args: seeds, version"""
import re,sys,collections
seeds=sys.argv[1].split(',')
for v in sys.argv[2:]:
    R=[]
    for s in seeds:
        for t in range(4):
            out=[]
            for l in open(f'runs/sim/es_{v}_{s}/g00/infolog'+(f'_t{t}' if t else '')+'.txt',encoding='utf8',errors='replace'):
                if 'ANV-RAIDP' not in l: continue
                m=re.search(r'\] f=(\d+) sent n=(\d+) of (\d+) to \(([-\d]+),([-\d]+)\) v=(\S+) (\S+) worth=(\d+)/(\d+).*?loss=(\d+)/(\d+) held=(\S+).*? t=(\d+) us=(\d+) them=(\d+)',l)
                if m: out.append([m[4]+','+m[5],int(m[1]),int(m[2]),int(m[3]),float(m[6]),m[7],int(m[8]),int(m[10]),int(m[11]),int(m[14])/max(1,int(m[15])),'open',int(m[9])]); continue
                m=re.search(r'\] f=(\d+) end .*?spot \(([-\d]+),([-\d]+)\):? ?(.*)',l)
                if m:
                    for r in out:
                        if r[0]==m[2]+','+m[3] and r[10]=='open': r[10]=m[4][:18]
            R+=out
    print(v,'n',len(R),collections.Counter(r[5] for r in R).most_common(6))
    for a,b in((0,1.05),(1.05,1.2),(1.2,1.5),(1.5,2.5),(2.5,1e9)):
        q=[r for r in R if a<=r[9]<b]
        if q: print(f'  odds {a}-{b}: {len(q)} sent, size {sum(r[2] for r in q)/len(q):.1f}, beaten {sum("beaten" in r[10] for r in q)}, told worth {sum(r[6] for r in q)} of {sum(r[11] for r in q)} loss {sum(r[7] for r in q)} (by the book {sum(r[8] for r in q)})')
