import re,os,sqlite3,collections
d={n:(m,s,r) for n,m,s,r in sqlite3.connect('file:runs/replays_deep.db?mode=ro',uri=True).execute('select name,cost_m,speed,0 from unitdefs')}
rows=[]
for n in range(228,245):
    r=f'v1a{n}'; p=f'runs/{r}/g00/LuaUI/Config/live_units_hist.txt'; inf=f'runs/{r}/g00/infolog.txt'
    if not os.path.exists(p) or not os.path.exists(inf): continue
    f=0; seen={}; lab={}; at5=collections.Counter()
    for l in open(p,errors='replace'):
        q=l.rstrip('\n').split('\t')
        if len(q)==1: f=int(q[0]) if q[0].isdigit() else f; continue
        if f>9100: break
        if q[0] not in '0123': continue
        done=len(q)<7 or q[6] in('','100') or not q[6].replace('.','').isdigit()
        if q[1][3:]=='mex' and done:
            seen.setdefault((q[0],q[3],q[4]),f)
            if f==9000: at5[q[0]]+=1
        m=re.fullmatch(r'...(lab|vp|ap|hp|sy|fhp|dl)',q[1])
        if (m or q[1]=='legjim') and q[0] not in lab and done: lab[q[0]]=(q[1][3:],f//30)
    arm={}; pr={}
    for l in open(inf,errors='replace'):
        m=re.search(r'HARNESS\] stats f=9000 .*team=(\d)',l)
        if m: arm[m[1]]=(float(re.search(r'army_m=([\d.]+)',l)[1]),float(re.search(r'm_inc=([\d.]+)',l)[1]),float(re.search(r'lost_m=([\d.]+)',l)[1]))
        if '[ANV-ORDER]' in l and 'sim h=' in l:
            fr=int(re.search(r' f=(\d+)',l)[1]); T=re.search(r'@t(\d)',l)
            if fr<900 and T:
                b=re.findall(r':got=(-?\d+)\[([^\]]*)\]',l)
                if b:
                    g=max(b,key=lambda x:int(x[0])); x=re.search(r'xt=([\d@/]+)',g[1])
                    if x: pr[T[1]]=sum(1 for y in x[1].split('/') if fr//30+int(y.split('@')[1])<=300)+0
    if len(arm)<4: continue
    for T,(k,s) in lab.items(): rows.append((r,T,k,s,at5[T],pr.get(T),*arm.get(T,(0,0,0))))
g=collections.defaultdict(list)
for x in rows: g[{'ap':'aircraft'}.get(x[2],'bots' if x[2]=='lab' else 'vehicles' if x[2]=='vp' else 'hover/ship')].append(x)
for k,v in g.items():
    a=lambda i:sum((x[i] or 0) for x in v)/len(v)
    pv=[x for x in v if x[5] is not None]
    print(k.ljust(11),len(v),'players: factory done %.0f s, extractors standing 5:00 %.1f, promised by 5:00 (first plan, incl.? ) %.1f, army %.0f, metal/s %.1f, lost %.0f'%(a(3),a(4),sum(x[5] for x in pv)/max(1,len(pv)),a(6),a(7),a(8)))
by=collections.defaultdict(list)
for x in rows: by[x[0]].append(x[2])
print({k:' '.join(v) for k,v in by.items()})
