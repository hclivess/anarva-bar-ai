"""What the hunts at the falling base were told (v1a268 T3, 19:55-20:50): medians of the refused, and who was sent: python hunt_parts.py ha qd"""
import re,sys,collections
for v in sys.argv[1:]:
    R=[]; go=[]
    for l in open(f'C:/Users/cyphernormie/bar/runs/kept/hunt_{v}.txt',encoding='utf8',errors='replace'):
        m=re.search(r'\[ANV-HUNT\] f=(\d+) (left )?(\w+) #\d+ at \((\d+),(\d+)\)',l)
        if not m or not 35850<=int(m[1])<=37500 or (int(m[4])-1510)**2+(int(m[5])-1748)**2>1700**2: continue
        n=re.search(r' saved=(\S+) loss=(\S+)',l); k=re.search(r'\bn=(\d+) ',l); p=re.search(r' parts=\[([^\]]*)\]',l); t=re.search(r'them=(\d+)',l)
        if not n or not t or int(t[1])<5000: continue
        row=(int(m[1]),float(n[1]),float(n[2]),int(k[1]) if k else 0,[float(x) for x in p[1].split(',')] if p else [0]*8)
        (R if m[2] else go).append(row)
    md=lambda f,X:sorted(f(r) for r in X)[len(X)//2] if X else 0
    print(v,f'refused {len(R)}: saved {md(lambda r:r[1],R):.0f} loss {md(lambda r:r[2],R):.0f} razing {md(lambda r:r[4][3],R):.0f} met {md(lambda r:r[4][6],R):.2f} | sent {len(go)}:',[(f'{r[0]//1800}:{r[0]//30%60:02d}',f'n={r[3]}',f'saved {r[1]:.0f} loss {r[2]:.0f}') for r in go[:6]])
