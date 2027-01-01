# What goes with the growing player's metal income at 20:00 over all practice 4v4s with the role: rank correlation of each early feature, then the
# best and the worst games side by side. Finished games only
import re,glob,os,numpy as np
V='ha hf gy na og nd pd pf qb qe qh mf mb mc md'.split()
R=[]
for p in glob.glob('runs/sim/es_*_*/g00/infolog.txt'):
    n=p.replace('\\','/').split('/')[2]; v,s=n.split('_')[1:3]
    if v not in V or (v in('ha','qh') and int(s)>5): continue
    t=open(p,encoding='utf8',errors='replace').read()
    st={}
    for m in re.finditer(r'stats f=(\d+) ([^\n]*?team=0 [^\n]*)',t): st[int(m[1])//1800]=dict(re.findall(r'(\w+)=([-\d.]+)',m[2]))
    if 19 not in st: continue
    last=max(k for k in st if k<=20)
    B=[(m[1],int(m[2])) for m in re.finditer(r'\[ANV\] built (\w+) t=(\d+)s([^\n]*)',t) if '@t' not in m[3] or '@t0' in m[3]]
    first=lambda rx:min([x[1] for x in B if re.fullmatch(rx,x[0])] or [1200])
    num=lambda rx,to:sum(1 for x in B if re.fullmatch(rx,x[0]) and x[1]<to)
    g=lambda mn,k:float(st.get(mn,{}).get(k,0))
    F=dict(advlab=first(r'(arm|cor|leg)(alab|avp|aap)'),advcon=first(r'(arm|cor|leg)ac[kva]'),moho1=first(r'(arm|cor|leg)moho'),moho12=num(r'\w+moho',720),moho15=num(r'\w+moho',900),
      mex10=num(r'\w+a?mex',600),con8=num(r'(arm|cor|leg)c[kvas]',480),nano12=num(r'\w+nanotc',720),inc8=g(8,'m_inc'),e8=g(8,'e_inc'),e12=g(12,'e_inc'),static10=g(10,'static_m'),
      lost12=g(12,'lost_m'),lost20=g(last,'lost_m'),fus=first(r'(arm|cor|leg)(ck)?fus'),labs=num(r'(arm|cor|leg)(lab|vp|ap)',600),made=sum(float(st[k].get('m_inc',0)) for k in st if k<=12))
    R.append((g(last,'m_inc'),n,F))
R.sort(reverse=True); print(len(R),'games; income at 20:', ' '.join(f'{r[0]:.0f}' for r in R))
rk=lambda a:np.array([np.mean([(x<v)+(x==v)/2 for x in a]) for v in a])
y=rk([r[0] for r in R])
for k in sorted(R[0][2],key=lambda k:-abs(np.corrcoef(y,rk([r[2][k] for r in R]))[0,1])):
    c=np.corrcoef(y,rk([r[2][k] for r in R]))[0,1]; h=len(R)//3
    print(f'{k:9} {c:+.2f}  best third {np.median([r[2][k] for r in R[:h]]):7.0f}  worst third {np.median([r[2][k] for r in R[-h:]]):7.0f}')
