"""What a builder does after a wind generator, and how a second one was priced then. python -I after_wind.py <run>"""
import re,sys,collections,statistics as S
P=collections.defaultdict(list); G=collections.defaultdict(list)
for l in open(f'runs/{sys.argv[1]}/g00/infolog.txt',encoding='utf8',errors='replace'):
    m=re.search(r'\[ANV-GO\] f=(\d+) u=(\d+) (\w+)@(\d+),(\d+)',l)
    if m: G[m[2]].append((int(m[1]),m[3],int(m[4]),int(m[5])))
    m=re.search(r'\[ANV-PICK\] f=(\d+) u=(\d+)',l)
    if m: P[m[2]].append((int(m[1]),l))
c=collections.Counter(); W=[]; D=[]
for u,q in G.items():
    for a,b in zip(q,q[1:]):
        if a[1][3:]!='win' or a[0]>36000: continue
        c[b[1][3:]]+=1; D.append((b[0]-a[0])/30)
        p=[l for f,l in P[u] if a[0]+60<f<=b[0]+2]
        if b[1][3:]=='win' : continue
        if not p: c['  no pick logged before it']+=1; continue
        o=re.findall(r'\| (\w+):(\w+)@\S+ v=(-?[\d.]+) t=([\d.]+)\[',p[-1]); w=[x for x in o if x[1][3:]=='win']
        if not w: c['  wind not priced']+=1; why=re.search(r'\S*win=?\S*',p[-1].split(' | ')[-1]); continue
        W.append((float(w[0][2]),float(w[0][3]),float(o[0][2]),float(o[0][3]),o[0][1]))
print(c.most_common(16),'seconds to the next order',S.median(D))
print('second wind: positive',sum(x[0]>0 for x in W),'of',len(W),'its v/t',S.median(x[0]/x[1] for x in W),'chosen first v/t',S.median(x[2]/x[3] for x in W),collections.Counter(x[4] for x in W).most_common(6),'its seconds',S.median(x[1] for x in W))
if len(sys.argv)>2:
    n=0
    for u,q in G.items():
        for a,b in zip(q,q[1:]):
            if a[1][3:]!='win' or b[1][3:]=='win' or a[0]>36000: continue
            p=[(f,l) for f,l in P[u] if a[0]+60<f<=b[0]+2 and ':armwin@' in l]
            if not p: continue
            n+=1
            if n>7: sys.exit()
            f,l=p[-1]; print(f'u={u} wind f={a[0]} pick f={f} next {b[1]} f={b[0]} |',' '.join(f'{x[0][3:]} {float(x[1])/float(x[2]):.1f}' for x in re.findall(r'\| \w+:(\w+)@\S+ v=(-?[\d.]+) t=([\d.]+)\[',l)[:6]),'| tail',l[-150:].strip())
            for g in open(f'runs/{sys.argv[1]}/g00/infolog.txt',encoding='utf8',errors='replace'):
                m=re.search(r'\[(ANV-\w+)\] f=(\d+)',g)
                if m and f<=int(m[2])<=b[0]+1 and re.search(r'(u|bid|b)=%s\b'%u,g) and m[1] not in('ANV-PICK','ANV-CROWD'): print('     ',g[g.index('[ANV'):].strip()[:170])
