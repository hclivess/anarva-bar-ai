# For each attack "called off for a larger one": how many were in it, how many in the one that took its place. Usage: off_size.py <run>...
import re,sys
for run in sys.argv[1:]:
    off={}; sent={}
    for l in open(f'runs/{run}/g00/infolog.txt',encoding='utf8',errors='replace'):
        if 'ANV-RAIDP] f=' not in l: continue
        t=re.search(r'@t(\d)\s*$',l); t=t[1] if t else '?'
        m=re.search(r'f=(\d+) sent n=(\d+)',l)
        if m: sent[int(m[1]),t]=int(m[2])
        m=re.search(r'f=(\d+) end n=(\d+).*called off',l)
        if m: off[int(m[1]),t]=int(m[2])
    r=[(k,off[k],sent.get(k)) for k in sorted(off)]
    print(run,'called off',len(r),'for a smaller',sum(1 for x in r if x[2] and x[2]<x[1]),'units',' '.join(f'{k[0]//1800}:{k[0]//30%60:02}P{int(k[1])+1 if k[1]!="?" else "?"}:{a}->{b}' for k,a,b in r))
