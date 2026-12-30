# the opening's promise xt=n@t (extractors at open spots by this plan, each player) v extractors of that player standing then
import re,os,sys,collections,statistics as S
sys.path.insert(0,'tools')
res=collections.defaultdict(list); held=[]
MEX=re.compile(r'^(arm|cor|leg)(mex|mext15|moho|amex|exploiter)')
for n in range(231,245):
    r=f'runs/v1a{n}/g00'; p=r+'/infolog.txt'; h=r+'/LuaUI/Config/live_units_hist.txt'
    if n in(243,) or not os.path.exists(p) or not os.path.exists(h): continue
    prom={}
    for l in open(p,errors='replace'):
        if 'ANV-ORDER' in l and ' sim h=' in l:
            f=re.search(r'ANV-ORDER\] f=(\d+)',l); T=re.search(r'@t(\d)',l); x=re.search(r'xt=([\d@/]+)',l)
            if f and T and x and int(T[1]) not in prom: prom[int(T[1])]=(int(f[1])/30,[(int(a),float(b)) for a,b in(q.split('@') for q in x[1].split('/') if '@' in q)])
        m=re.search(r'HARNESS\] stats f=(\d+)',l)
        if m and int(m[1])>30000: break
    snaps=[];cur=None
    for l in open(h,errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)==1 and c[0].strip().isdigit():
            if int(c[0])>30000: break
            cur=collections.Counter(); snaps.append((int(c[0])/30,cur))
        elif len(c)>6 and cur is not None and MEX.match(c[1]) and c[6]=='100': cur[int(c[0])]+=1
    for T,(f0,L) in prom.items():
        for k,t in L:
            s=[c for a,c in snaps if a>=t+f0]
            if s: res[k].append((t+f0,s[0][T]))
print('promised n : by (median s) : really had then, mean : games x players')
for k in sorted(res): v=res[k]; print(k,round(S.median(a for a,_ in v)),round(S.mean(b for _,b in v),1),len(v))
