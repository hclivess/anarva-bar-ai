"""What raid parties took and lost, by size, against what they were told. args: base (sim/es_ts_ or v1a256), 'seeds' or -"""
import re,sys,collections,glob
def rows(files):
    seen=set()
    for p in files:
        for l in open(p,encoding='utf8',errors='replace'):
            m=re.search(r'\[ANV-RAIDB\] f=(\d+) party of (\d+) weighed worth=(-?\d+) loss=(-?\d+) spot=(\w+): took=(-?\d+) lost=(-?\d+).*?(@t\d)?\s*$',l)
            if m and (m[1],m[8],m[2]) not in seen:
                seen.add((m[1],m[8],m[2])); yield int(m[2]),int(m[3]),int(m[4]),m[5],int(m[6]),int(m[7])
for name in sys.argv[1:]:
    files=[f for d in glob.glob(f'runs/{name}*' if name.endswith('_') else f'runs/{name}') for f in glob.glob(d+'/g00/infolog*.txt')]
    T=collections.defaultdict(lambda:[0]*6)
    for n,w,lo,s,t,d in rows(files):
        b='1' if n==1 else '2-4' if n<5 else '5-14' if n<15 else '15-39' if n<40 else '40+'
        for i,x in enumerate((1,w,t,lo,d,t>0)): T[b][i]+=x
    print(name); 
    for b in('1','2-4','5-14','15-39','40+'):
        c=T[b]
        if c[0]: print(f'   {b:6} {c[0]:4} parties, {c[5]:3} took something; told {c[1]:7} took {c[2]:6} | told loss {c[3]:6} lost {c[4]:6} | took per lost {c[2]/max(1,c[4]):.2f}')
