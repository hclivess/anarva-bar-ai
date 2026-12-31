"""Each order for an advanced extractor to 20:00: finished, by whom also ordered, or why left. python -I ups.py <run dir>"""
import re,sys,glob,collections,statistics as S
out=collections.Counter(); secs=collections.defaultdict(list); ex=[]
for p in sorted(glob.glob(sys.argv[1]+'/infolog*.txt')):
    G=collections.defaultdict(list); L=collections.defaultdict(list); B=[]
    for l in open(p,encoding='utf8',errors='replace'):
        m=re.search(r'\[(ANV-\w+)\] f=(\d+)',l)
        if m:
            u=re.search(r'\bu=(\d+)',l)
            if u: L[u[1]].append((int(m[2]),l[l.index('[ANV'):].strip()))
            q=re.search(r'\[ANV-GO\] f=(\d+) u=(\d+) \w{3}(\w+)@(-?\d+),(-?\d+).*?t=([\d.]+)',l)
            if q: G[q[2]].append((int(q[1]),q[3],(int(q[4]),int(q[5])),float(q[6])))
        q=re.search(r'\[ANV\] built \w{3}moho t=(\d+)',l)
        if q: B.append(int(q[1]))
    B.sort()
    for u,q in G.items():
        for i,(f,k,at,t) in enumerate(q):
            if k!='moho' or f>36000: continue
            nx=q[i+1] if i+1<len(q) else None; e=nx[0] if nx else None
            same=nx and nx[2]==at
            fin=any(b*30-45<=(e or 9e9) and abs(b*30-(e or b*30))<60 and b*30>f for b in B) if e else any(b*30>f and b*30-f<(t+90)*30 for b in B)
            r='same place ordered again' if same else 'finished about then' if fin and e else 'last order, one finished in time' if fin else 'last order, none finished' if not e else 'left for '+nx[1]
            out[r]+=1; secs[r].append(((e or f+t*30)-f)/30)
            if r.startswith('left') or same: ex.append((u,f,e,nx,L[u],t))
print(sys.argv[1],'finished',len(B),'|',', '.join(f'{k}: {v} ({S.median(secs[k]):.0f} s)' for k,v in out.most_common()))
if len(sys.argv)>2:
    for u,f,e,nx,l,t in ex[:9]: print(u,f,'told',t,'->',e,nx[1],nx[2]); [print('      ',x[:210]) for g,x in l if e-3<=g<=e and re.match(r'\[ANV-(PLAN|WAY|DECIDE|RESCUE|FIRE|TAKE|NOWORK|SAFE|OUTSTEP|HOLD|CLAIM|SWAP|ASSIST)',x)][:4]
