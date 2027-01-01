# what was said of a wind generator in the look in which a builder picked a Solar: python -I -X utf8 solar_why.py <run>
import re,collections,sys
from pathlib import Path
L=Path(f'runs/{sys.argv[1]}/g00/infolog.txt').read_text(encoding='utf8',errors='replace').split('\n')
say={};n=collections.Counter();ex=[]
for l in L:
    m=re.search(r'\[ANV-(BELOW|PICK)\] f=(\d+) u=(\d+)',l)
    if not m: continue
    u,f=m[3],int(m[2])
    if f>36000: break
    if m[1]=='BELOW':
        w=re.search(r'legwin:([a-z_]+)(\[[^\]]*\])?',l); say[u]=(f,w[1] if w else 'absent',(w[2] or '') if w else '')
    elif '| energy:legsolar@' in l:
        s=say.get(u); k=('same look' if s and f-s[0]<=2 else 'older' if s else 'none',s[1] if s else '-'); n[k]+=1
        body=l[l.index('| energy:legsolar@'):]
        v=re.search(r' v=(-?[\d.]+) t=(\d+)',body); sh=re.search(r'short=([\d.]+)',body)
        if f>9000: ex.append((f'{f/1800:.1f}',u,v and v.groups(),sh and sh[1],s and (f-s[0],)+s[1:],re.findall(r' [yx]:(\w+@\S+)',l)[:3]))
print(dict(n)); [print(x) for x in ex[::max(1,len(ex)//9)]]
